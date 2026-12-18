//! A hit counter per guard (round HK1b): the evidence a guard's retirement needs (HK0's plan, live runs L2 / L3).
//!
//! A guard's reject path (its `*_SKIP` / `*_EXIT` jump, or its early return) runs `call {hit}` into
//! [`opfor_guard_hit`], which keeps every register and the flags and passes its return address to [`note_hit`]. That
//! address lies inside the guard's naked entry, and every entry is registered by `hooks::install_detour` with the exe
//! site it was installed at ([`register`]), so the entry is the registered one with the greatest address at or below
//! it. Guards written in Rust call [`note_site`] with their site.
//!
//! The counts are logged (non-zero only, with each site's table id) at every level start (`start_queue`) and at exit
//! ([`report`]): cumulative for the session.

use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

struct Entry {
    entry: usize,
    site: usize,
    hits: AtomicU32,
}

/// Registered (entry, site) pairs, collected while the host installs its hooks (before the engine runs).
static PENDING: Mutex<Vec<(usize, usize)>> = Mutex::new(Vec::new());
/// The sealed, sorted table, built on first use after the installs.
static TABLE: OnceLock<Vec<Entry>> = OnceLock::new();
/// Hits whose return address matched no registered entry (a late install).
static UNMATCHED: AtomicU32 = AtomicU32::new(0);

/// Record an installed detour: its host entry and its exe site.
pub fn register(entry: usize, site: usize) {
    if TABLE.get().is_some() {
        return;
    }
    if let Ok(mut g) = PENDING.lock() {
        g.push((entry, site));
    }
}

fn table() -> &'static [Entry] {
    TABLE.get_or_init(|| {
        let mut v: Vec<(usize, usize)> = PENDING.lock().map(|g| g.clone()).unwrap_or_default();
        v.sort_unstable();
        v.dedup_by_key(|e| e.0);
        v.into_iter()
            .map(|(entry, site)| Entry {
                entry,
                site,
                hits: AtomicU32::new(0),
            })
            .collect()
    })
}

/// The entry holding a return address: the registered entry with the greatest address at or below it.
fn entry_for(ret: usize) -> Option<&'static Entry> {
    let t = table();
    let i = t.partition_point(|e| e.entry <= ret);
    i.checked_sub(1).map(|k| &t[k])
}

/// A reject path ran in the guard entry holding `ret`.
#[unsafe(no_mangle)]
pub extern "C" fn note_hit(ret: usize) {
    match entry_for(ret) {
        Some(e) => {
            e.hits.fetch_add(1, Ordering::Relaxed);
        }
        None => {
            UNMATCHED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// The hook a host address may belong to, for the crash record (fix5 D6): the registered entry at or below it, with
/// its exe site and the distance into it. The distance tells a hit inside a small naked entry from one in later code.
#[must_use]
pub fn hook_near(addr: usize) -> Option<(usize, usize)> {
    entry_for(addr).map(|e| (e.site, addr - e.entry))
}

/// A Rust guard rejected at its exe site.
pub fn note_site(site: usize) {
    match table().iter().find(|e| e.site == site) {
        Some(e) => {
            e.hits.fetch_add(1, Ordering::Relaxed);
        }
        None => {
            UNMATCHED.fetch_add(1, Ordering::Relaxed);
        }
    }
}

/// The non-zero counts: (site, hits), sorted by site.
#[must_use]
pub fn snapshot() -> Vec<(usize, u32)> {
    let mut v: Vec<(usize, u32)> = table()
        .iter()
        .map(|e| (e.site, e.hits.load(Ordering::Relaxed)))
        .filter(|&(_, n)| n > 0)
        .collect();
    v.sort_unstable();
    v
}

/// The table id of a site (the vendored patch-site table, round HK1c).
fn site_name(site: usize) -> Option<&'static str> {
    crate::patch_sites::id_at(site)
}

/// One line per guard that has hit, with its site's table id.
#[must_use]
pub fn report_lines(why: &str) -> Vec<String> {
    let snap = snapshot();
    let mut out = vec![format!(
        "levelfix hits ({why}): {} guard(s) hit, {} registered, {} unmatched",
        snap.len(),
        table().len(),
        UNMATCHED.load(Ordering::Relaxed)
    )];
    for (site, n) in snap {
        let id = site_name(site).unwrap_or("?");
        out.push(format!("levelfix hit 0x{site:08X} {id}: {n}"));
    }
    // not a guard (never retired): the BC1FIX1 lock-order fix's count, logged with the guards' report
    out.extend(crate::render_sync::report_line());
    // ONS-LEAK-1: the containing-output lookup's count (not a guard either)
    out.extend(crate::output_ref::report_line());
    // ONS-FOCUS-1: the fullscreen retry's decisions (not a guard either)
    out.extend(crate::fullscreen_focus::report_line());
    out
}

/// Log the counts (at a level start, and at exit through `log_line_sync`).
pub fn report(why: &str, sync: bool) {
    for l in report_lines(why) {
        if sync {
            crate::log_line_sync(&l);
        } else {
            crate::log_line(&l);
        }
    }
}

/// The guards' hit call: keeps every register and the flags; the return address names the guard.
#[cfg(target_arch = "x86")]
#[unsafe(naked)]
pub unsafe extern "C" fn opfor_guard_hit() {
    std::arch::naked_asm!(
        "pushfd",
        "pushad",
        "push dword ptr [esp + 36]", // the return address into the guard (pushad 32 + pushfd 4)
        "call {note}",
        "add esp, 4",
        "popad",
        "popfd",
        "ret",
        note = sym note_hit,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hits_are_charged_to_the_entry_holding_the_return_address() {
        register(0x1000, 0x0040_1340);
        register(0x2000, 0x004C_3678);
        register(0x3000, 0x00F2_A320);
        note_hit(0x2010); // inside the second entry
        note_hit(0x2FFF);
        note_hit(0x3004);
        note_site(0x0040_1340);
        note_hit(0x0800); // below every entry
        let s = snapshot();
        assert_eq!(s, vec![(0x0040_1340, 1), (0x004C_3678, 2), (0x00F2_A320, 1)]);
        assert_eq!(UNMATCHED.load(Ordering::Relaxed), 1);
        let lines = report_lines("test");
        assert!(lines[0].contains("3 guard(s) hit, 3 registered"), "{lines:?}");
        assert_eq!(lines.len(), 4);
    }
}
