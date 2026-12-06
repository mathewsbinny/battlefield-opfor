//! A bot's primary weapon (round BOT-42).
//!
//! BOT-40's combat log read every BFBC2 and BFBC1 bot's primary as 6 rounds x 6 magazines, whatever its kit. The read
//! is right: the accessors 0x6CD540 / 0x6CD570 take the capacity and the magazine count at offsets 0x14 and 0x10 of
//! the config at `firing + 0x0C`, which are `AmmoConfigData`'s `MagazineCapacity` and `NumberOfMagazines` (typeinfo:
//! 20 and 16), and the same read gives DICE's exact values for the M9 (12 x 4), the M1911 (7 x 4), the M1 Garand
//! (8 x 6) and the Springfield (5 x 5). 6 x 6 is DICE's `AmmoConfigData` of the Saiga-12 and the USAS-12 (MP_005's
//! level bundle), shotguns every BFBC2 kit may select (`WeaponUnlocks`), not any kit's default primary (`Weapons[0]`:
//! AEK-971 30 x 4, 9A-91 20 x 4, PKM 100 x 3, M24 5 x 5). So the bots most likely carried one of those shotguns, not their kit's weapon (which one, and how the
//! game came to give it to a player with no choice, is for the live check: the `bot_primary` line names it).
//!
//! A human's choice reaches the server in the deploy screen's message (0x83A4F0 -> 0x659260), which copies the
//! chosen weapons' asset ids into the player's selection (`ServerPlayer + 0xD88`, a vector of ids by kit slot, through
//! the assign 0x6321E0). At spawn (0x72C930) the game creates the soldier, then 0x706AF0 walks the selection: each
//! id is resolved through the asset registry (`*[0x156D500]`, 0x5DEB30) and replaces the slot's weapon (0x6BCF80)
//! when it differs (ids through 0x5DEBD0). Nothing sends a bot's choice. The host now sets each bot's selection, as
//! the deploy screen does for a human, to its kit's own default primary (`SoldierEntityData.Weapons[0]`), which
//! every player of that kit carries without unlocking anything.
//!
//! Layout (BFBC2Game.exe, private decomp; addresses and plain facts only):
//! - `ServerPlayer + 0xD24`: the kit, a `SoldierEntityData` (0x72C930 reads its `MeshShaderSetNumberOverride` at
//!   offset 0x118); `Weapons` (offset 0x1B0) is a fixed-size array: count at 0x1B8, capacity at 0x1BC, a pointer
//!   to its elements at 0x1C0 (read live in BOT-42-LIVE: 9 / 9, [0] AEK-971, 9A-91, PKM or M24); `WeaponUnlocks`
//!   (offset 0x1A0) at 0x1A8 / 0x1AC, 12-byte entries (`WeaponSlot` at 0, `Weapon` at 4, `IsSelectable` at 9).
//! - A blueprint's `Object` at + 0x50 (`ObjectBlueprint`), an asset's `Name` at + 0x0C (`Asset`).
//! - A soldier slot's weapon data at `slot + 4` (0x534080).

use crate::bot_squads::GameMemory;

/// `ServerPlayer`'s selection assign (the selection, at offset 0xD88, is a vector of asset ids by kit slot):
/// thiscall on the player, one argument (a vector of ids: begin, end); it is `lea ecx, [ecx + 0xD88]` then the
/// vector assign 0x6321E0 (which copies; the source stays the caller's).
pub const PLAYER_SET_WEAPON_SELECTION_FN: usize = 0x0065_90F0;
/// The asset registry's object -> id (thiscall on `*[0x156D500]`, one argument).
pub const ASSET_ID_FN: usize = 0x005D_EBD0;
/// The asset registry's id -> object (thiscall on `*[0x156D500]`, one argument).
pub const ASSET_LOOKUP_FN: usize = 0x005D_EB30;

pub const KIT_UNLOCKS_BEGIN: usize = 0x1A8;
pub const KIT_UNLOCKS_END: usize = 0x1AC;
pub const KIT_WEAPONS_COUNT: usize = 0x1B8;
pub const KIT_WEAPONS_CAPACITY: usize = 0x1BC;
pub const KIT_WEAPONS_DATA: usize = 0x1C0;
pub const UNLOCK_STRIDE: usize = 12;
pub const UNLOCK_SLOT: usize = 0;
pub const UNLOCK_WEAPON: usize = 4;
pub const UNLOCK_SELECTABLE: usize = 9;
pub const BLUEPRINT_OBJECT: usize = 0x50;
pub const ASSET_NAME: usize = 0x0C;
pub const SLOT_DATA: usize = 0x04;

/// Kit slots read at most (BFBC2's kits have 9) and unlock entries (its largest kit has 117).
const MAX_KIT_SLOTS: usize = 16;
const MAX_UNLOCKS: usize = 256;

fn ptr(mem: &dyn GameMemory, addr: usize) -> Option<usize> {
    mem.read_u32(addr)
        .map(|v| v as usize)
        .filter(|&p| p >= 0x1_0000)
}

/// A pointer array's elements (`begin` / `end` read at the two addresses), at most `max`.
fn array(
    mem: &dyn GameMemory,
    (begin_at, end_at): (usize, usize),
    stride: usize,
    max: usize,
) -> Option<(usize, usize)> {
    let begin = ptr(mem, begin_at)?;
    let end = ptr(mem, end_at)?;
    if end < begin || !(end - begin).is_multiple_of(stride) || (end - begin) / stride > max {
        return None;
    }
    Some((begin, (end - begin) / stride))
}

/// The kit's weapon blueprint in `slot` (`Weapons[slot]`), if any.
#[must_use]
pub fn kit_weapon(mem: &dyn GameMemory, kit: usize, slot: usize) -> Option<usize> {
    let n = mem.read_u32(kit + KIT_WEAPONS_COUNT)? as usize;
    let cap = mem.read_u32(kit + KIT_WEAPONS_CAPACITY)? as usize;
    if n > cap || n > MAX_KIT_SLOTS {
        return None;
    }
    let data = ptr(mem, kit + KIT_WEAPONS_DATA)?;
    (slot < n).then(|| ptr(mem, data + 4 * slot)).flatten()
}

/// One `WeaponUnlocks` entry: the kit slot, the weapon blueprint, whether a player may select it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub struct Unlock {
    pub slot: u32,
    pub weapon: usize,
    pub selectable: bool,
}

/// The kit's weapon unlocks.
#[must_use]
pub fn kit_unlocks(mem: &dyn GameMemory, kit: usize) -> Vec<Unlock> {
    let Some((begin, n)) = array(
        mem,
        (kit + KIT_UNLOCKS_BEGIN, kit + KIT_UNLOCKS_END),
        UNLOCK_STRIDE,
        MAX_UNLOCKS,
    ) else {
        return Vec::new();
    };
    (0..n)
        .filter_map(|i| {
            let e = begin + i * UNLOCK_STRIDE;
            Some(Unlock {
                slot: mem.read_u32(e + UNLOCK_SLOT)?,
                weapon: ptr(mem, e + UNLOCK_WEAPON)?,
                selectable: mem.read_u8(e + UNLOCK_SELECTABLE)? != 0,
            })
        })
        .collect()
}

/// An asset's name (`Asset.Name`), printable ASCII only.
#[must_use]
pub fn asset_name(mem: &dyn GameMemory, asset: usize) -> Option<String> {
    let p = ptr(mem, asset + ASSET_NAME)?;
    let mut s = String::new();
    for i in 0..160 {
        match mem.read_u8(p + i)? {
            0 => break,
            b @ 0x20..=0x7E => s.push(char::from(b)),
            _ => return None,
        }
    }
    (!s.is_empty()).then_some(s)
}

/// What a weapon blueprint's id may be registered under: its object (`ObjectBlueprint.Object`) first, then the
/// blueprint itself. The caller keeps the one whose id resolves back to it.
#[must_use]
pub fn id_candidates(mem: &dyn GameMemory, blueprint: usize) -> Vec<usize> {
    let mut v = Vec::with_capacity(2);
    if let Some(o) = ptr(mem, blueprint + BLUEPRINT_OBJECT) {
        v.push(o);
    }
    v.push(blueprint);
    v
}

/// A valid registry id (0 and -1 are none).
#[must_use]
pub fn valid_id(id: u32) -> bool {
    id != 0 && id != u32::MAX
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeMap;

    #[derive(Default)]
    struct Blob(BTreeMap<usize, u8>);

    impl Blob {
        fn u32(&mut self, a: usize, v: u32) {
            for (i, b) in v.to_le_bytes().into_iter().enumerate() {
                self.0.insert(a + i, b);
            }
        }
        fn str(&mut self, a: usize, s: &str) {
            for (i, b) in s.bytes().chain([0]).enumerate() {
                self.0.insert(a + i, b);
            }
        }
    }

    impl GameMemory for Blob {
        fn read_u32(&self, a: usize) -> Option<u32> {
            let mut b = [0u8; 4];
            for (i, x) in b.iter_mut().enumerate() {
                *x = *self.0.get(&(a + i))?;
            }
            Some(u32::from_le_bytes(b))
        }
        fn read_u8(&self, a: usize) -> Option<u8> {
            self.0.get(&a).copied()
        }
    }

    /// An assault kit: `Weapons` [AEK-971, M9, null, knife]; `WeaponUnlocks` [MP-443 (1), USAS-12 (0)].
    fn kit() -> (Blob, usize) {
        let mut m = Blob::default();
        let kit = 0x10_0000;
        let weapons = 0x20_0000;
        let unlocks = 0x30_0000;
        m.u32(kit + KIT_WEAPONS_COUNT, 4);
        m.u32(kit + KIT_WEAPONS_CAPACITY, 4);
        m.u32(kit + KIT_WEAPONS_DATA, weapons as u32);
        for (i, bp) in [0x40_0000u32, 0x41_0000, 0, 0x43_0000]
            .into_iter()
            .enumerate()
        {
            m.u32(weapons + 4 * i, bp);
        }
        m.u32(0x40_0000 + BLUEPRINT_OBJECT, 0x50_0000);
        m.u32(0x40_0000 + ASSET_NAME, 0x60_0000);
        m.str(
            0x60_0000,
            "Objects/Weapons/Handheld/RU_rgl_AEK971/RU_rgl_AEK971",
        );
        m.u32(kit + KIT_UNLOCKS_BEGIN, unlocks as u32);
        m.u32(kit + KIT_UNLOCKS_END, (unlocks + 2 * UNLOCK_STRIDE) as u32);
        m.u32(unlocks + UNLOCK_SLOT, 1);
        m.u32(unlocks + UNLOCK_WEAPON, 0x44_0000);
        m.0.insert(unlocks + 8, 0);
        m.0.insert(unlocks + UNLOCK_SELECTABLE, 1);
        m.u32(unlocks + UNLOCK_STRIDE + UNLOCK_SLOT, 0);
        m.u32(unlocks + UNLOCK_STRIDE + UNLOCK_WEAPON, 0x45_0000);
        m.0.insert(unlocks + UNLOCK_STRIDE + 8, 0);
        m.0.insert(unlocks + UNLOCK_STRIDE + UNLOCK_SELECTABLE, 1);
        (m, kit)
    }

    #[test]
    fn reads_the_kits_default_primary_its_name_and_its_unlocks() {
        let (m, k) = kit();
        assert_eq!(kit_weapon(&m, k, 0), Some(0x40_0000));
        assert_eq!(kit_weapon(&m, k, 2), None, "an empty slot");
        assert_eq!(kit_weapon(&m, k, 9), None, "past the array");
        assert_eq!(
            asset_name(&m, 0x40_0000).as_deref(),
            Some("Objects/Weapons/Handheld/RU_rgl_AEK971/RU_rgl_AEK971")
        );
        assert_eq!(id_candidates(&m, 0x40_0000), vec![0x50_0000, 0x40_0000]);
        assert_eq!(id_candidates(&m, 0x41_0000), vec![0x41_0000]);
        let u = kit_unlocks(&m, k);
        assert_eq!(u.len(), 2);
        assert_eq!(
            u[1],
            Unlock {
                slot: 0,
                weapon: 0x45_0000,
                selectable: true
            }
        );
    }

    #[test]
    fn a_damaged_array_reads_as_nothing() {
        let (mut m, k) = kit();
        m.u32(k + KIT_WEAPONS_COUNT, 5);
        assert_eq!(kit_weapon(&m, k, 0), None, "count past capacity");
        m.u32(k + KIT_WEAPONS_COUNT, 4);
        m.u32(k + KIT_WEAPONS_DATA, 0x10);
        assert_eq!(kit_weapon(&m, k, 0), None, "no element pointer");
        m.u32(k + KIT_UNLOCKS_END, 0x10);
        assert!(kit_unlocks(&m, k).is_empty());
        assert!(!valid_id(0) && !valid_id(u32::MAX) && valid_id(0x1234));
    }
}
