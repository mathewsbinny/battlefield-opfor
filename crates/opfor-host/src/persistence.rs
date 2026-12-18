//! Offline Persistence, Local Stats (`user/stats.txt`, `user/stats_campaign.txt`), & Weapon/License Unlocks for
//! `opfor-host`.
//!
//! Ported from `project-opfor-bfbc2/src/dll/persistence.cpp`:
//! - Loads `user/stats.txt` (the multiplayer career, key=value float map) and `user/stats_campaign.txt` (the
//!   campaign's stats, same format) at start; the stats listener's hand-overs write them (see [`rules`]).
//! - Hooks `Unlocks::compute` (`0x008639D0`) to feed local stats into Frostbite's unlock engine.
//! - Hooks `Unlocks::applyLicenses` (`0x008527D0`) to grant `"nam"` on Vietnam and all licensed
//!   weapons (M1 Garand / M1911 / Thompson) on WW2 (1943) levels.
//!
//! **The stats hand-overs (PERS-SAVE-2, round DQ7; fixed in SP-2).** The server's stats manager hands every changed
//! stats object to the listener's slot +0x20 with a second argument: 0 = the checkpoint (0x84CAE0, every 300 s of a
//! round, `Server.DisableCheckpoints`), 1 = the finalize (0x84CB90, `Server.DisableFinalize`: the round's end 0x86FAD0
//! and every campaign save 0x687EC0, CAMP-SAVE-4). The user's rulings (2026-11-28): the campaign's stats go to their
//! own file, `stats_campaign.txt` beside `stats.txt`; the career in `stats.txt` is written only by the finalize of a
//! multiplayer round, never at a checkpoint and never from the campaign; the Onslaught round clock ends only then.
//! Before SP-2 the detour ignored the argument: every campaign save rewrote `stats.txt` from the campaign player's
//! stats, and the 300 s checkpoints ended the Onslaught clock.
//!
//! **The round's end is not a finalize (round ROUND-END-STATS).** A finalize also runs mid-round (the listener's slot
//! +0x38 0x84F2E0, live: after the human's redeploy following a death) and at the level's teardown, so the round's
//! end is hooked where DICE ends it: the scoring object's "RoundOver" handler 0x86FAD0 ([`rules::ROUND_OVER`]). Every
//! multiplayer hand-over only feeds the round's ledger ([`rules::RoundLedger`]: each counter's rise counted once);
//! the round end adds the round to the career by DICE's value kinds ([`rules::apply_round`]), writes `stats.txt`
//! once, ends the Onslaught clock and tells the bots (their level generation). A round left unfinished (quit, or a
//! new level's join) is added on quit or at that join, once.

#![allow(dead_code, non_snake_case)]

/// The hand-over rules, with no game memory (unit-tested).
pub mod rules {
    /// The listener's second argument (PERS-SAVE-2): the checkpoint, 0x84CAE0 ...
    pub const CHECKPOINT: i32 = 0;
    /// ... and the finalize, 0x84CB90.
    pub const FINALIZE: i32 = 1;
    /// The campaign's stats file, beside `stats.txt` in the same `user` folder.
    pub const CAMPAIGN_FILE: &str = "stats_campaign.txt";

    /// `XBM6-STATS` / `EP4`: Per-era `(career_stats_path, campaign_stats_path)`.
    /// BFBC2 and Vietnam keep `user/stats.txt` and `user/stats_campaign.txt` unchanged;
    /// console eras (`Bfbc1`, `Bf1943`) isolate their stats under `user/<era>/`.
    #[must_use]
    pub fn stats_paths_for_era(
        opfor_root: &std::path::Path,
        mode: opfor_vfs::ModeId,
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        let dir = match mode {
            opfor_vfs::ModeId::Bfbc1 => opfor_root.join("user").join("bfbc1"),
            opfor_vfs::ModeId::Bf1943 => opfor_root.join("user").join("bf1943"),
            opfor_vfs::ModeId::Bfbc2 | opfor_vfs::ModeId::Vietnam => opfor_root.join("user"),
        };
        (dir.join("stats.txt"), dir.join(CAMPAIGN_FILE))
    }

    /// BF43-ERA-02: an era's `(career_stats_path, campaign_stats_path)`: its engine mode's, except BF1943+, which has
    /// its own career under `user/bf1943plus/` (the Pacific awards decisions: a separate career).
    #[must_use]
    pub fn stats_paths_for_era_id(
        opfor_root: &std::path::Path,
        era: opfor_vfs::EraId,
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        match era.career_dir() {
            Some(dir) if era.base().is_some() => {
                let dir = opfor_root.join("user").join(dir);
                (dir.join("stats.txt"), dir.join(CAMPAIGN_FILE))
            }
            _ => stats_paths_for_era(opfor_root, era.mode()),
        }
    }

    /// `EP4`: Resolve `(career_stats_path, campaign_stats_path)` from an `era_table` index via
    /// `era_table::ep4_career_namespace`, keeping BC2/Vietnam untouched under `user/`.
    #[must_use]
    pub fn stats_paths_for_era_idx(
        opfor_root: &std::path::Path,
        era_idx: usize,
    ) -> (std::path::PathBuf, std::path::PathBuf) {
        let mode = match crate::era_table::ep4_career_namespace(era_idx) {
            "pacific" => opfor_vfs::ModeId::Bf1943,
            "bc1" => opfor_vfs::ModeId::Bfbc1,
            "vietnam" => opfor_vfs::ModeId::Vietnam,
            _ => opfor_vfs::ModeId::Bfbc2,
        };
        stats_paths_for_era(opfor_root, mode)
    }

    /// The session the hand-over belongs to.
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum Session {
        Campaign,
        Multiplayer,
    }

    /// What one hand-over does.
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
    pub struct Commit {
        /// write `stats_campaign.txt`
        pub campaign_file: bool,
        /// read the local multiplayer stats object into the round's ledger ([`RoundLedger`]); `stats.txt` itself is
        /// written only at the round's end ([`ROUND_OVER`]) or on quit, never by a hand-over
        pub career_ledger: bool,
    }

    /// The hand-over `handover` (the listener's argument) of a `session` stats object.
    ///
    /// Round ROUND-END-STATS: a finalize is NOT a round end. Besides the round end 0x86FAD0 it runs from the stats
    /// listener's slot +0x38 (0x84F2E0, which finalizes every changed object before it copies the listener's
    /// running copy into its argument; live: right after the human's redeploy following a death), from the level
    /// teardown (0x86ADAC in the game object's destructor 0x86ACD0) and from each campaign save (0x687EC0), among
    /// others (0x853AA3, 0x858564, 0x858594, in functions with no static references). So a
    /// multiplayer hand-over, checkpoint or finalize, only feeds the round's ledger; the round's end is
    /// [`ROUND_OVER`]. In a campaign session a finalize (a campaign save or the level's end) writes the campaign
    /// file, as before. Any other value does nothing.
    #[must_use]
    pub const fn commit(session: Session, handover: i32) -> Commit {
        match (session, handover) {
            (Session::Multiplayer, CHECKPOINT | FINALIZE) => Commit {
                campaign_file: false,
                career_ledger: true,
            },
            (Session::Campaign, FINALIZE) => Commit {
                campaign_file: true,
                career_ledger: false,
            },
            _ => Commit {
                campaign_file: false,
                career_ledger: false,
            },
        }
    }

    /// The scoring object's round end (round ROUND-END-STATS): `__thiscall(winning_team, flag)`, `ret 8`, called only
    /// by the scoring object's message handler 0x870070 for its event type 0x18 (jump table 0x8711FC, entry 24 ->
    /// 0x870E57), the event it logs as "RoundOver" ("WinningTeam", "WinningTeamCount", "Side"), at 0x870F21. It
    /// writes each player's time played, the round's outcome stats (0x857420), and finalizes (0x84CB90 at 0x86FCF6,
    /// when the stats manager exists and the scoring flag +0x2A is set).
    pub const ROUND_OVER: usize = 0x0086_FAD0;
    /// Its prologue: `sub esp, 0xFC` (6 bytes, no relative operand).
    pub const ROUND_OVER_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0xFC, 0x00, 0x00, 0x00];
    /// Two round-end calls this close together are one round end (a defensive guard; one call per round is DICE's).
    pub const ROUND_OVER_REPEAT_MS: u64 = 5_000;

    /// DICE's `PersistentValueType` (typeinfo `game_shared`: Set 0, High 1, Low 2, Increment 3, Decrement 4): how a
    /// stat is written to the career. The stats object's value node holds its template (`PersistentValueTemplateData`)
    /// at +0x24; the template's `ValueType` is at +0x18 (`WritePolicy` +0x14, read by the sync 0x7D25F0).
    #[derive(Debug, Clone, Copy, PartialEq, Eq)]
    pub enum ValueKind {
        Set,
        High,
        Low,
        Increment,
        Decrement,
    }

    impl ValueKind {
        /// DICE's raw `ValueType`; `None` for a value outside the enum.
        #[must_use]
        pub const fn from_dice(raw: u32) -> Option<Self> {
            match raw {
                0 => Some(Self::Set),
                1 => Some(Self::High),
                2 => Some(Self::Low),
                3 => Some(Self::Increment),
                4 => Some(Self::Decrement),
                _ => None,
            }
        }

        /// The kind of a stat whose template could not be read: the ratings OPFOR's career holds are Set, the
        /// unlock flags (`ul_*`) High, every other stat a counter (Increment), as `kills`, `deaths`, `teamkills` and
        /// the `sc_*` score buckets are in `MP_Template` (PERS-DATA-2).
        #[must_use]
        pub fn fallback(name: &str) -> Self {
            const SET: &[&str] = &["elo", "elo0", "elo1", "form", "rank", "level", "veteran"];
            if SET.iter().any(|s| name.eq_ignore_ascii_case(s)) {
                Self::Set
            } else if name.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("ul_")) {
                Self::High
            } else {
                Self::Increment
            }
        }
    }

    /// One read of a stats object: every value node, by name, with its kind.
    pub type ObjectRead = std::collections::BTreeMap<String, (f32, ValueKind)>;

    /// What the round changed in one stat, not yet in the career.
    #[derive(Debug, Clone, Copy, PartialEq)]
    pub enum Pending {
        /// a counter's change (Increment: > 0; Decrement: < 0)
        Add(f32),
        /// a Set stat's last value
        Set(f32),
        /// a High stat's highest value this round
        High(f32),
        /// a Low stat's lowest value this round
        Low(f32),
    }

    /// What one ledger read found.
    #[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
    pub struct Observed {
        /// stats whose value moved since the last read
        pub changed: usize,
        /// the first read of the object after its fill: every counter counted from 0, its template default (DICE
        /// zeroes the filled counters before the first hand-over, live round-end-stats r1 / r2), unless
        /// [`Observed::from_seed`]
        pub first_read: bool,
        /// on the first read: seeded counters found below their seeded value (the zeroing seen)
        pub zeroed: usize,
        /// a first read that saw no zeroing (`zeroed` 0) of an object filled with a non-empty career (REVIEW-RES3 N2):
        /// it came before DICE's zeroing (a round-over direct read with the finalize skipped, a teardown hand-over
        /// after an early quit), so it counted from the seeded values, not from 0 (the career would count twice)
        pub from_seed: bool,
        /// a later read in which the object looked reset ([`is_object_reset`]): its fallen counters are taken as the
        /// new baseline, not counted, and nothing is counted again. A round has none; one is a finding (1 per read)
        pub resets: usize,
        /// score buckets (`sc_*`) that fell while nothing else did: a score penalty, counted as a negative change
        pub penalties: usize,
    }

    /// Whether a later read whose counters fell (`fallen`: name and new value) is an object reset rather than score
    /// penalties (review ROUND-END-STATS F3, REVIEW-RES3 N3): it is when a fallen counter is not a score bucket
    /// (`kills`, `deaths`, `teamkills` ... never fall in DICE's scoring), or when every counter of the read is 0
    /// (`all_counters_zero`: the object back at its template defaults). Score buckets (`sc_*`) that fell while every
    /// other counter held are penalties, however many fell and even to exactly 0 (a team-kill costs `sc_general` and
    /// `sc_team` at once). The one case left: a reset of an object whose only non-zero counters were score buckets
    /// and that did not reach 0 everywhere is counted as penalties.
    #[must_use]
    pub fn is_object_reset(fallen: &[(&str, f32)], all_counters_zero: bool) -> bool {
        if fallen.is_empty() {
            return false;
        }
        all_counters_zero
            || fallen
                .iter()
                .any(|(name, _)| !name.get(..3).is_some_and(|p| p.eq_ignore_ascii_case("sc_")))
    }

    /// The round's ledger (round ROUND-END-STATS, PERS-SCORE-3): what the local player's stats object counted for
    /// the round, added to the career once.
    ///
    /// DICE zeroes the counters the host fills from `stats.txt` before the object's first hand-over and from then
    /// on counts only the round (live round-end-stats r1 / r2: kills 24 -> 0, time 272.8 -> 130). So the first read
    /// of an object after its fill counts every counter from 0 (review REVIEW-RES2 R1: not inferred from falls,
    /// which a round that beats a small career never shows), and each later read counts a counter's rise since the
    /// previous read. A later fall is a lone score penalty (a negative change) or an object reset (the fallen
    /// counters re-baselined, nothing counted again: R2). A Set / High / Low stat keeps its last / highest / lowest
    /// value. Before ROUND-END-STATS every finalize merged the object into the career by `max` (MV0-11) and lost the
    /// round whenever the object held less than the career (train 8 s02: career kills 24, round 9 kills, saved 24).
    #[derive(Debug, Clone, Default)]
    pub struct RoundLedger {
        seen: std::collections::BTreeMap<usize, std::collections::BTreeMap<String, f32>>,
        /// objects filled and not yet read (their first read counts from 0)
        unread: std::collections::BTreeSet<usize>,
        pending: std::collections::BTreeMap<String, Pending>,
        /// fills so far: one per join of the local player, so one per level (each join makes a new stats object,
        /// 0x85F7B0 at 0x865DA2, and a new scoring record, 0x8634E0 at 0x865DD2)
        fills: u64,
        /// the fill each object was filled by
        filled_by: std::collections::BTreeMap<usize, u64>,
    }

    impl RoundLedger {
        /// `object`'s values right after the fill (the seeded career): its first read counts from 0 and reports
        /// whether the zeroing was seen; later reads count from the read before.
        pub fn baseline(&mut self, object: usize, read: &ObjectRead) {
            self.seen
                .insert(object, read.iter().map(|(k, &(v, _))| (k.clone(), v)).collect());
            self.unread.insert(object);
            self.fills += 1;
            self.filled_by.insert(object, self.fills);
        }

        /// REVIEW-RES3 N1 (review F7's test, keyed on the fill): whether a join that finds `object` (read now:
        /// `read`) is a repeat in the same level, the object already in play. It is when `object` is the latest fill's
        /// object, at least one of its counters was non-zero when last known (a fresh object at a reused address holds
        /// its template defaults, 0), and no counter is below its last known value (the last read, or the fill's
        /// baseline when not read yet). Then the join neither folds, re-seeds nor attaches again. DICE makes a new
        /// stats object on each join (0x85F7B0 at 0x865DA2) and a new scoring record (0x8634E0, its constructor
        /// zeroes the stats pointer +0x24 at 0x862ABF), so a second join of the local player finds a fresh object and
        /// this guard is defensive: it keeps a re-seed from overwriting a counted object.
        #[must_use]
        pub fn is_repeat_fill(&self, object: usize, read: &ObjectRead) -> bool {
            if self.fills == 0 || self.filled_by.get(&object) != Some(&self.fills) {
                return false;
            }
            let Some(seen) = self.seen.get(&object) else {
                return false;
            };
            let counter = |k: ValueKind| matches!(k, ValueKind::Increment | ValueKind::Decrement);
            let held = read.iter().filter(|&(_, &(v, k))| v.is_finite() && counter(k));
            let mut any_known = false;
            for (name, &(value, kind)) in held {
                let last = seen.get(name).copied().unwrap_or(0.0);
                any_known |= last != 0.0;
                let fell = if kind == ValueKind::Increment {
                    value < last
                } else {
                    value > last
                };
                if fell {
                    return false;
                }
            }
            any_known
        }

        /// Fold a read of `object` into the round. An object never read before counts from zero (a counter in a
        /// fresh object starts at its template default, 0), and so does the first read after a fill. Every object
        /// read stays known (review F1: no object is forgotten at a new level's join, so a late hand-over of the
        /// last level's object counts only its gain; a reused address is re-baselined by the fill).
        pub fn observe(&mut self, object: usize, read: &ObjectRead) -> Observed {
            let first = self.unread.remove(&object);
            let seen = self.seen.entry(object).or_default();
            let mut out = Observed {
                first_read: first,
                ..Observed::default()
            };
            let is_counter = |k: ValueKind| matches!(k, ValueKind::Increment | ValueKind::Decrement);
            let all_counters_zero = read
                .values()
                .filter(|(v, k)| v.is_finite() && is_counter(*k))
                .all(|(v, _)| *v == 0.0);
            let fell = |value: f32, prev: f32, kind: ValueKind| match kind {
                ValueKind::Increment => value < prev,
                ValueKind::Decrement => value > prev,
                _ => false,
            };
            let fallen: Vec<(&str, f32)> = read
                .iter()
                .filter(|(_, (v, _))| v.is_finite())
                .filter_map(|(name, &(value, kind))| {
                    fell(value, seen.get(name).copied().unwrap_or(0.0), kind).then_some((name.as_str(), value))
                })
                .collect();
            if first {
                out.zeroed = fallen.len();
                // REVIEW-RES3 N2: no zeroing seen while the fill put a non-zero counter in: this read came before
                // DICE's zeroing, so the object still holds the seeded career and counts from it
                out.from_seed = fallen.is_empty()
                    && read.iter().any(|(name, &(_, kind))| {
                        is_counter(kind) && seen.get(name).is_some_and(|&v| v != 0.0 && v.is_finite())
                    });
            }
            let from_zero = first && !out.from_seed;
            let reset = !first && is_object_reset(&fallen, all_counters_zero);
            if reset {
                out.resets = 1;
            }
            for (name, &(value, kind)) in read {
                if !value.is_finite() {
                    continue;
                }
                let last = seen.get(name).copied().unwrap_or(0.0);
                seen.insert(name.clone(), value);
                let prev = if from_zero && is_counter(kind) { 0.0 } else { last };
                let delta = value - prev;
                if delta == 0.0 {
                    continue;
                }
                let slot = self.pending.get(name).copied();
                let next = match kind {
                    ValueKind::Increment | ValueKind::Decrement => {
                        let wrong_way = if kind == ValueKind::Increment {
                            delta < 0.0
                        } else {
                            delta > 0.0
                        };
                        if wrong_way && (from_zero || reset) {
                            // below the template default on a first read, or a reset's fallen counter: re-baselined
                            continue;
                        }
                        if wrong_way {
                            out.penalties += 1;
                        }
                        match slot {
                            Some(Pending::Add(a)) => Pending::Add(a + delta),
                            _ => Pending::Add(delta),
                        }
                    }
                    ValueKind::Set => Pending::Set(value),
                    ValueKind::High => match slot {
                        Some(Pending::High(h)) => Pending::High(h.max(value)),
                        _ => Pending::High(value),
                    },
                    ValueKind::Low => match slot {
                        Some(Pending::Low(l)) => Pending::Low(l.min(value)),
                        _ => Pending::Low(value),
                    },
                };
                self.pending.insert(name.clone(), next);
                out.changed += 1;
            }
            out
        }

        /// Whether the round changed anything not yet in the career.
        #[must_use]
        pub fn has_pending(&self) -> bool {
            !self.pending.is_empty()
        }

        /// A pending counter's change (0 when none): for the log lines.
        #[must_use]
        pub fn pending_add(&self, name: &str) -> f32 {
            match self.pending.get(name) {
                Some(Pending::Add(a)) => *a,
                _ => 0.0,
            }
        }

        /// Hand the round over (it is empty afterwards).
        pub fn take_pending(&mut self) -> std::collections::BTreeMap<String, Pending> {
            std::mem::take(&mut self.pending)
        }
    }

    /// The career after one round: counters add, Set stats replace, High / Low keep the higher / lower value. The
    /// file holds non-zero values only, so a stat that ends at 0 leaves the map.
    #[must_use]
    pub fn apply_round(
        career: &std::collections::BTreeMap<String, f32>,
        round: &std::collections::BTreeMap<String, Pending>,
    ) -> std::collections::BTreeMap<String, f32> {
        let mut out = career.clone();
        for (name, &p) in round {
            let old = out.get(name).copied();
            let new = match p {
                Pending::Add(d) => old.unwrap_or(0.0) + d,
                Pending::Set(v) => v,
                Pending::High(v) => old.map_or(v, |o| o.max(v)),
                Pending::Low(v) => old.map_or(v, |o| o.min(v)),
            };
            if new.is_finite() && new != 0.0 {
                out.insert(name.clone(), new);
            } else {
                out.remove(name);
            }
        }
        out
    }

    /// Whether a round-end call `ms_since_last` after the previous one is a repeat of it.
    #[must_use]
    pub fn round_over_is_repeat(ms_since_last: Option<u64>) -> bool {
        ms_since_last.is_some_and(|ms| ms < ROUND_OVER_REPEAT_MS)
    }

    /// A start request's type that starts a campaign session (the consumer 0x951E00: cases 3 = `newSP` /
    /// `startSingleplayer` and 4 = `continueSP` set the UI manager's single-player byte +0x82CC0 to 1) or a
    /// multiplayer one (cases 0 / 1 = `hostMultiplayer` / `hostMultiplayerLocal` and 9 set it to 0); `None` for the
    /// types that leave the byte as it is (2 = join, 5 - 8: the in-session level loads).
    #[must_use]
    pub const fn session_of_start(start_type: i32) -> Option<Session> {
        match start_type {
            3 | 4 => Some(Session::Campaign),
            0 | 1 | 9 => Some(Session::Multiplayer),
            _ => None,
        }
    }

    /// `Unlocks::compute` runs on the unlocks manager inside the server object (`lea ecx, [server+0xDC]` at all three
    /// callers: the join handler 0x865F12, 0x8660EC and the stats-arrived handler 0x86C04E).
    pub const SERVER_UNLOCKS_OFF: usize = 0xDC;
    /// The server's scoring object (`mov ecx, [server+0x24]` before the attach at 0x86BF2A; the join adds the
    /// player's scoring record to it at 0x865DD2 - 0x865DD7, before `Unlocks::compute`).
    pub const SERVER_SCORING_OFF: usize = 0x24;
    /// The attach's third argument, stored at record +0x42F: with it set the round's kills and deaths also refresh the
    /// player's `form` and the attach copies `rank` / `form` / `level` from the stats to the player, as a full answer
    /// from EA's stats service does (0x860F40, 0x86C0AC, 0x86D46E).
    pub const ATTACH_REFLECT: u8 = 1;

    /// The server object whose unlocks manager is `mgr` (the `this` of `Unlocks::compute`), and the address that holds
    /// its scoring object's pointer.
    #[must_use]
    pub const fn scoring_slot_of_unlocks_mgr(mgr: usize) -> Option<usize> {
        match mgr.checked_sub(SERVER_UNLOCKS_OFF) {
            Some(server) if server != 0 => Some(server + SERVER_SCORING_OFF),
            _ => None,
        }
    }

    /// `MV0-11`: Read `[unlocks] all_progression` from `opfor.ini` (defaults to `true`).
    #[must_use]
    pub fn read_all_progression(ini_text: &str) -> bool {
        crate::ini::get_bool(ini_text, "unlocks", "all_progression", true)
    }

    /// The session, as the engine tells it: the UI manager's single-player byte (+0x82CC0, read by 0x8FED40), else
    /// the last noted start's type ([`session_of_start`]); `None` when neither is known.
    #[must_use]
    pub fn session(sp_byte: Option<u8>, last_start_type: Option<i32>) -> Option<Session> {
        match sp_byte {
            Some(0) => Some(Session::Multiplayer),
            Some(_) => Some(Session::Campaign),
            None => last_start_type.and_then(session_of_start),
        }
    }

    /// How long a multiplayer level may run with no stats-commit hook before the once-per-session warning (review
    /// EXIT-CRASH-FIX-2b N2): the hook goes in once a stats listener exists (the unlock computation or a UI frame),
    /// normally within seconds of the join; without it the round's stats object is never read into the ledger.
    #[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
    pub const COMMIT_HOOK_WARN_MS: u32 = 120_000;

    /// Whether the missing-commit-hook warning is due: a multiplayer start (by its type) noted at least
    /// [`COMMIT_HOOK_WARN_MS`] ago and still no hook.
    #[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
    #[must_use]
    pub fn commit_hook_warning_due(hooked: bool, last_start_type: Option<i32>, ms_since_start: Option<u32>) -> bool {
        !hooked
            && matches!(last_start_type.and_then(session_of_start), Some(Session::Multiplayer))
            && ms_since_start.is_some_and(|ms| ms >= COMMIT_HOOK_WARN_MS)
    }
}

use rules::Session;

use std::collections::BTreeMap;
use std::ffi::{CString, c_void};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Mutex, OnceLock};

const UNLOCKS_COMPUTE: usize = 0x0086_39D0;
const UNLOCKS_COMPUTE_PROLOGUE: [u8; 6] = [0x81, 0xEC, 0x68, 0x01, 0x00, 0x00];
const APPLY_LICENSES: usize = 0x0085_27D0;
const APPLY_LICENSES_PROLOGUE: [u8; 8] = [0x83, 0xEC, 0x08, 0x83, 0x7C, 0x24, 0x0C, 0x00];

const STATS_SERVICE_GLOBAL: usize = 0x0156_6B64;
const STATS_LISTENER_GLOBAL: usize = 0x0156_6B68;
const LISTENER_COMMIT_SLOT: usize = 0x20 / 4;

const FIND_PLAYER_STATS: usize = 0x0084_8AC0;
/// PERS-SCORE-2 (round CODE-BUGS1): the scoring object's attach (`__thiscall`, `ret 0xC`: player, stats, flag), which
/// stores the stats object in the player's scoring record (+0x24) so the round's kills, deaths, team kills and
/// `sc_*` score reach it. Its only caller is the stats-arrived handler (0x86BF30), which EA's stats service drives.
const SCORING_ATTACH_STATS: usize = 0x0086_6240;
const STATS_SET: usize = 0x007D_26C0;
const TREE_INCREMENT: usize = 0x0042_C300;

const PLAYER_ID_OFF: usize = 0x18;
const STATS_OWNER_ID_OFF: usize = 0x08;
const STATS_MAP_ANCHOR: usize = 0x9C;
const STATS_MAP_FIRST: usize = 0xA0;
/// A value node's template (`PersistentValueTemplateData`; 0x7D25F0 reads its `WritePolicy` at +0x14, 0x7E85A0
/// copies it with the node).
const STATS_NODE_TEMPLATE_OFF: usize = 0x24;
/// The template's `ValueType` (typeinfo: `PersistentValueTemplateData`, ValueType @24).
const TEMPLATE_VALUE_TYPE_OFF: usize = 0x18;

const STATE_BITS_OFF: usize = 0x94;
const STATE_BIT_COUNT_OFF: usize = 0x9C;
const STATE_CHANGED_OFF: usize = 0xA4;

const UI_MANAGER_GLOBAL: usize = 0x019A_4CA8;
/// The UI manager's single-player byte: 0x951E00 sets it to 1 for a campaign start (cases 3, 4) and to 0 for a
/// multiplayer one (cases 0, 1, 9); the getter 0x8FED40 returns it, 0x8FED50 sets it (round SP-2, from
/// `private:pseudo/0095.c:1571-1652` and `private:pseudo/008F.c` at 0x8FED40).
const UI_SINGLEPLAYER_OFF: usize = 0x0008_2CC0;
const SEND_MENU_EVENT: usize = 0x0092_9A70;
const ACQUIRE_MENU_EVENT: usize = 0x0092_0360;
const EVENT_ADD_STRING: usize = 0x0058_8910;
const EVENT_ADD_VALUE: usize = 0x0058_8940;
const QUEUE_MENU_EVENT: usize = 0x0092_99B0;
const MAKE_BOOL: usize = 0x00F7_C600;

struct Promo {
    code: &'static str,
    weapon: &'static str,
    display: &'static str,
    bit: i32,
}

const PROMOS: &[Promo] = &[
    Promo {
        code: "v3teran",
        weapon: "f2000",
        display: "FN F2000",
        bit: 3,
    },
    Promo {
        code: "your3mynextt4rget",
        weapon: "qbu88",
        display: "QBU-88",
        bit: 11,
    },
    Promo {
        code: "try4ndrunf0rcov3r",
        weapon: "m60",
        display: "M60",
        bit: 19,
    },
    Promo {
        code: "cov3r1ngthecorn3r",
        weapon: "uzi",
        display: "Silenced Uzi",
        bit: 15,
    },
    Promo {
        code: "aw3somef1rep0wer",
        weapon: "u12",
        display: "USAS-12",
        bit: 7,
    },
];

pub fn snapshot_stats() -> BTreeMap<String, f32> {
    STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.stats.clone()))
        .unwrap_or_default()
}

pub fn snapshot_campaign_stats() -> BTreeMap<String, f32> {
    STATE
        .lock()
        .ok()
        .and_then(|g| g.as_ref().map(|s| s.campaign.clone()))
        .unwrap_or_default()
}

/// Write the session's stats (the last finalized round's or campaign save's, or what was loaded) to `user/stats.txt`
/// and `user/stats_campaign.txt` now: the host's quit path calls it before it ends the game, so a finalize whose write
/// failed is not lost. Neither map ever holds a checkpoint's snapshot ([`rules::commit`]).
pub fn flush_stats(why: &str) {
    let Ok(mut g) = STATE.lock() else { return };
    let Some(st) = g.as_mut() else { return };
    // a round left unfinished goes into the career once, here (ROUND-END-STATS); the write below saves it
    fold_round(st, why, false);
    for (path, stats, kind) in [
        (&st.stats_path, &st.stats, Session::Multiplayer),
        (&st.campaign_path, &st.campaign, Session::Campaign),
    ] {
        // a campaign file nothing wrote and nothing loaded is not created on quit
        if kind == Session::Campaign && stats.is_empty() && !path.exists() {
            continue;
        }
        // a file that already holds these values is left byte for byte as it is (VR2's V8: a campaign-only session's
        // quit rewrote stats.txt's header comment)
        if unchanged_on_disk(path, stats) {
            crate::log_line(&format!(
                "persist: {} already holds the {} stats on {why}: not rewritten",
                path.display(),
                stats.len()
            ));
            continue;
        }
        match write_stats(path, stats, kind) {
            Ok(()) => crate::log_line(&format!(
                "persist: saved {} stats to {} on {why}",
                stats.len(),
                path.display()
            )),
            Err(e) => crate::log_line(&format!("persist: saving {} on {why} failed ({e})", path.display())),
        }
    }
}

/// Whether `path` exists and its values (comments and blank lines aside) are exactly `stats`.
fn unchanged_on_disk(path: &Path, stats: &BTreeMap<String, f32>) -> bool {
    fs::read(path).is_ok_and(|b| parse_stats_txt(&String::from_utf8_lossy(&b)) == *stats)
}

fn stats_text(stats: &BTreeMap<String, f32>, kind: Session) -> String {
    let mut out = String::from(match kind {
        Session::Multiplayer => {
            "; OPFOR local stats (the multiplayer career, written at a round's end). name=value, non-zero values only.\n"
        }
        Session::Campaign => {
            "; OPFOR campaign stats (written at each campaign save and level end). name=value, non-zero values only.\n"
        }
    });
    for (k, v) in stats {
        out.push_str(&format!("{k}={v}\n"));
    }
    out
}

fn write_stats(path: &Path, stats: &BTreeMap<String, f32>, kind: Session) -> std::io::Result<()> {
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent)?;
    }
    write_atomic(path, stats_text(stats, kind).as_bytes())
}

struct PersistState {
    /// `user/stats.txt`: the multiplayer career
    stats_path: PathBuf,
    stats: BTreeMap<String, f32>,
    /// `user/stats_campaign.txt`: the campaign's stats
    campaign_path: PathBuf,
    campaign: BTreeMap<String, f32>,
    /// the multiplayer round's ledger: what the local stats object gained, not yet in `stats`
    ledger: rules::RoundLedger,
    /// REVIEW-RES3 N4: the session each local stats object was filled in. A hand-over goes by it, not by the
    /// single-player byte at hand-over time, so a late teardown finalize of the last session's object never writes
    /// into the other session's file
    filled: BTreeMap<usize, Session>,
}

/// Add the ledger's round to the career map (round ROUND-END-STATS) and, when `write`, save `stats.txt`; `why` names
/// the moment for the log. Returns whether the career changed (only then is `stats.txt` written).
fn fold_round(st: &mut PersistState, why: &str, write: bool) -> bool {
    if !st.ledger.has_pending() {
        return false;
    }
    let (kills, deaths) = (st.ledger.pending_add("kills"), st.ledger.pending_add("deaths"));
    let round = st.ledger.take_pending();
    let before = st.stats.clone();
    st.stats = rules::apply_round(&before, &round);
    let sc: f32 = round
        .iter()
        .filter(|(k, _)| k.starts_with("sc_"))
        .map(|(_, p)| match p {
            rules::Pending::Add(a) => *a,
            _ => 0.0,
        })
        .sum();
    crate::log_line(&format!(
        "persist: round added to the career on {why}: {} stat(s) changed, kills +{kills}, deaths +{deaths}, sc_* +{sc} (career kills {}, deaths {})",
        round.len(),
        st.stats.get("kills").copied().unwrap_or(0.0),
        st.stats.get("deaths").copied().unwrap_or(0.0),
    ));
    if st.stats == before {
        crate::log_line("persist: the round left the career as it was: stats.txt not rewritten");
        return false;
    }
    if write {
        match write_stats(&st.stats_path, &st.stats, Session::Multiplayer) {
            Ok(()) => crate::log_line(&format!(
                "persist: saved {} stats to {}",
                st.stats.len(),
                st.stats_path.display()
            )),
            // the session keeps them either way (the quit path writes them)
            Err(e) => crate::log_line(&format!(
                "persist: writing {} failed ({e}) - stats NOT saved to disk (kept for this session)",
                st.stats_path.display()
            )),
        }
    }
    true
}

/// The session of a hand-over happening now: the engine's single-player byte, else the start queue's last start.
#[cfg(target_arch = "x86")]
fn current_session() -> Option<Session> {
    let ui = crate::levelfix::seh::read_u32(UI_MANAGER_GLOBAL).filter(|&p| p != 0);
    let sp_byte = ui
        .and_then(|p| crate::levelfix::seh::read_u32(p as usize + UI_SINGLEPLAYER_OFF))
        .map(|w| w as u8);
    rules::session(sp_byte, crate::start_queue::last_start_type())
}

static STATE: Mutex<Option<PersistState>> = Mutex::new(None);
static LOCAL_PLAYER_ID: AtomicU32 = AtomicU32::new(u32::MAX);
/// The local player's 8-byte stats key (player +0x18, the key `FIND_PLAYER_STATS` 0x848AC0 looks up; 0 = none yet):
/// the round end reads the local object through it (review ROUND-END-STATS F2).
static LOCAL_PLAYER_KEY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
/// Multiplayer hand-overs of the local object so far: the round end tells whether its original's finalize ran.
static LOCAL_HANDOVERS: AtomicU32 = AtomicU32::new(0);
static ALL_PROGRESSION: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

#[cfg(target_arch = "x86")]
type UnlocksComputeFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void);
#[cfg(target_arch = "x86")]
type ApplyLicensesFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, *mut c_void);
#[cfg(target_arch = "x86")]
type StatsCommitFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, i32);

#[cfg(target_arch = "x86")]
static ORIG_COMPUTE: OnceLock<UnlocksComputeFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_APPLY_LICENSES: OnceLock<ApplyLicensesFn> = OnceLock::new();
#[cfg(target_arch = "x86")]
static ORIG_COMMIT: OnceLock<StatsCommitFn> = OnceLock::new();
/// The scoring object's round end 0x86FAD0: `__thiscall(winning_team, flag)` called as `__fastcall` (edx unused).
#[cfg(target_arch = "x86")]
type RoundOverFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, i32, u32);
#[cfg(target_arch = "x86")]
static ORIG_ROUND_OVER: OnceLock<RoundOverFn> = OnceLock::new();
/// When the last round end ran (for [`rules::round_over_is_repeat`]).
#[cfg(target_arch = "x86")]
static LAST_ROUND_OVER: Mutex<Option<std::time::Instant>> = Mutex::new(None);

/// One ledger read for the log: its reset reads and penalties, and on the first read after a fill whether DICE's
/// zeroing was seen (a first read with no counter below the seeded career is a finding: it came before the zeroing).
fn observed_text(o: &rules::Observed) -> String {
    let mut t = format!("{} reset read(s), {} score penalt(ies)", o.resets, o.penalties);
    if o.from_seed {
        t.push_str(
            ", first read after the fill: no zeroing seen, counted from the seeded career (the read came before \
             DICE's zeroing, REVIEW-RES3 N2)",
        );
    } else if o.first_read {
        t.push_str(&format!(
            ", first read after the fill: counted from 0, zeroing seen in {} counter(s)",
            o.zeroed
        ));
    }
    t
}

/// Write through `<file>.tmp` and replace the file, so a crash or a locked file never leaves a cut stats.txt
/// (OPFOR's SaveStats: MoveFileEx with replace and write-through). On a failed replace the round's stats stay in
/// the .tmp file.
fn write_atomic(path: &Path, bytes: &[u8]) -> std::io::Result<()> {
    use std::io::Write;
    let tmp = path.with_extension("txt.tmp");
    {
        let mut f = fs::File::create(&tmp)?;
        f.write_all(bytes)?;
        f.sync_all()?;
    }
    fs::rename(&tmp, path)
}

fn parse_stats_txt(txt: &str) -> BTreeMap<String, f32> {
    let mut map = BTreeMap::new();
    for raw in txt.lines() {
        let line = raw.trim();
        if line.is_empty() || line.starts_with(';') || line.starts_with('#') {
            continue;
        }
        if let Some((k, v)) = line.split_once('=')
            && let Ok(val) = v.trim().parse::<f32>()
        {
            map.insert(k.trim().to_string(), val);
        }
    }
    map
}

fn is_local_name(name: &str) -> bool {
    let profile = crate::profile::current_name();
    name.eq_ignore_ascii_case("Human player") || (!profile.is_empty() && name.eq_ignore_ascii_case(&profile))
}

pub unsafe fn install(opfor_root: &Path, initial_era: opfor_vfs::EraId) -> usize {
    let initial_mode = initial_era.mode();
    crate::bots::set_active_era_mode(initial_mode);
    let opfor_ini = crate::ini::read(&opfor_root.join("config").join("opfor.ini"));
    let all_prog = rules::read_all_progression(&opfor_ini);
    ALL_PROGRESSION.store(all_prog, Ordering::Release);
    // each era's own career: BF1943+'s apart from Vanilla's (BF43-ERA-02)
    let (stats_path, campaign_path) = rules::stats_paths_for_era_id(opfor_root, initial_era);
    let stats = parse_stats_txt(&crate::ini::read(&stats_path));
    let campaign = parse_stats_txt(&crate::ini::read(&campaign_path));
    crate::log_line(&format!(
        "persist: loaded {} career stats from {} and {} campaign stats from {} (all_progression={all_prog})",
        stats.len(),
        stats_path.display(),
        campaign.len(),
        campaign_path.display()
    ));
    if let Ok(mut g) = STATE.lock() {
        *g = Some(PersistState {
            stats_path,
            stats,
            campaign_path,
            campaign,
            ledger: rules::RoundLedger::default(),
            filled: BTreeMap::new(),
        });
    }

    let mut installed = 0usize;
    #[cfg(target_arch = "x86")]
    {
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                UNLOCKS_COMPUTE,
                &UNLOCKS_COMPUTE_PROLOGUE,
                detour_unlocks_compute as *const c_void,
            )
        } {
            let _ = ORIG_COMPUTE.set(unsafe { std::mem::transmute::<*const c_void, UnlocksComputeFn>(tramp) });
            installed += 1;
        }
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                APPLY_LICENSES,
                &APPLY_LICENSES_PROLOGUE,
                detour_apply_licenses as *const c_void,
            )
        } {
            let _ = ORIG_APPLY_LICENSES.set(unsafe { std::mem::transmute::<*const c_void, ApplyLicensesFn>(tramp) });
            installed += 1;
        }
        // ROUND-END-STATS: the round's end, where DICE ends it
        if let Some(tramp) = unsafe {
            crate::hooks::install_detour(
                rules::ROUND_OVER,
                &rules::ROUND_OVER_PROLOGUE,
                detour_round_over as *const c_void,
            )
        } {
            let _ = ORIG_ROUND_OVER.set(unsafe { std::mem::transmute::<*const c_void, RoundOverFn>(tramp) });
            installed += 1;
        } else {
            crate::log_line(&format!(
                "persist: WARNING: the round-end hook 0x{:08X} is not in (prologue differs): round ends do not save \
                 stats.txt or bump the bot spawn gate's level generation; a round's stats are saved on quit",
                rules::ROUND_OVER
            ));
        }
    }
    installed
}

/// Hook the stats listener's slot +0x20 once a listener exists. The unlock computation (a multiplayer join) tries
/// first; the UI frame tries too (round SP-2), so a campaign-only session's saves reach `stats_campaign.txt` even when
/// no unlock computation ran.
#[cfg(target_arch = "x86")]
pub unsafe fn ensure_commit_hook() {
    if ORIG_COMMIT.get().is_none() {
        unsafe { hook_stats_commit() };
        if !COMMIT_HOOK_WARNED.load(Ordering::Relaxed)
            && rules::commit_hook_warning_due(
                ORIG_COMMIT.get().is_some(),
                crate::start_queue::last_start_type(),
                crate::start_queue::ms_since_last_start(),
            )
            && !COMMIT_HOOK_WARNED.swap(true, Ordering::Relaxed)
        {
            crate::log_line(&format!(
                "persist: WARNING: no stats commit hook {} s into a multiplayer level: the round's stats are not read \
                 into the career until it is in (the round's end itself is hooked apart: 0x86FAD0)",
                rules::COMMIT_HOOK_WARN_MS / 1000
            ));
        }
    }
}

/// The missing-commit-hook warning was logged (once per session).
#[cfg(target_arch = "x86")]
static COMMIT_HOOK_WARNED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

#[cfg(target_arch = "x86")]
unsafe fn hook_stats_commit() {
    if ORIG_COMMIT.get().is_some() {
        return;
    }
    let Some(listener) = crate::levelfix::seh::read_u32(STATS_LISTENER_GLOBAL).filter(|&p| p != 0) else {
        return;
    };
    let listener = listener as usize as *mut c_void;
    if crate::levelfix::seh::read_u32(listener as usize).is_none_or(|v| v == 0) {
        return;
    }
    let vtable = unsafe { *(listener as *const *mut usize) };
    if vtable.is_null() {
        return;
    }
    let slot_addr = unsafe { vtable.add(LISTENER_COMMIT_SLOT) } as usize;
    let orig_addr = unsafe { *(slot_addr as *const usize) };
    if ORIG_COMMIT
        .set(unsafe { std::mem::transmute::<usize, StatsCommitFn>(orig_addr) })
        .is_ok()
    {
        let detour_bytes = (detour_stats_commit as *const () as usize).to_le_bytes();
        if unsafe { crate::hooks::write_code(slot_addr, &detour_bytes) } {
            crate::log_line(&format!(
                "persist: hooked stats commit vtable slot @ 0x{slot_addr:08X} (every hand-over of the local stats feeds the round's ledger)"
            ));
        } else {
            crate::log_line(&format!(
                "persist: WARNING: the stats commit vtable slot @ 0x{slot_addr:08X} could not be written: the round's stats are not read into the career this session"
            ));
        }
    }
}

/// Every value node of a stats object, by name, with DICE's value kind (round ROUND-END-STATS): the node's value
/// +0x14, its template +0x24 (`PersistentValueTemplateData`; `ValueType` at +0x18), else [`rules::ValueKind::fallback`].
/// The second value counts the nodes whose template could not be read.
#[cfg(target_arch = "x86")]
unsafe fn read_object(stats: *mut c_void) -> (rules::ObjectRead, usize) {
    type TreeNextFn = unsafe extern "cdecl" fn(*mut c_void) -> *mut c_void;
    let next: TreeNextFn = unsafe { std::mem::transmute(TREE_INCREMENT) };
    let end = stats as usize + STATS_MAP_ANCHOR;
    let mut node = unsafe { *((stats as usize + STATS_MAP_FIRST) as *const usize) };
    let mut read = rules::ObjectRead::new();
    let mut untyped = 0usize;
    let mut steps = 0usize;
    while node != 0 && node != end && steps < 20_000 {
        let name_ptr = unsafe { *((node + 0x10) as *const *const u8) };
        let value = unsafe { *((node + 0x14) as *const f32) };
        if let Some(name) = unsafe { crate::win32::from_ansi_ptr(name_ptr) }
            && !name.is_empty()
        {
            let kind = crate::levelfix::seh::read_u32(node + STATS_NODE_TEMPLATE_OFF)
                .filter(|&t| t != 0)
                .and_then(|t| crate::levelfix::seh::read_u32(t as usize + TEMPLATE_VALUE_TYPE_OFF))
                .and_then(rules::ValueKind::from_dice);
            let kind = kind.unwrap_or_else(|| {
                untyped += 1;
                rules::ValueKind::fallback(&name)
            });
            read.insert(name, (value, kind));
        }
        node = unsafe { next(node as *mut c_void) as usize };
        steps += 1;
    }
    (read, untyped)
}

/// The non-zero values of a read (the files hold non-zero values only).
fn nonzero(read: &rules::ObjectRead) -> BTreeMap<String, f32> {
    read.iter()
        .filter(|(_, (v, _))| *v != 0.0 && v.is_finite())
        .map(|(k, &(v, _))| (k.clone(), v))
        .collect()
}

/// A few stats of a read for the log: `name=value(kind)`.
fn read_brief(read: &rules::ObjectRead) -> String {
    ["kills", "deaths", "sc_general", "sc_team", "time", "elo", "form"]
        .iter()
        .filter_map(|n| read.get(*n).map(|(v, k)| format!("{n}={v}({k:?})")))
        .collect::<Vec<_>>()
        .join(" ")
}

/// Keep `snapshot` as the campaign's stats and write `stats_campaign.txt` (a campaign save or a level's end).
fn store_campaign(snapshot: BTreeMap<String, f32>) {
    let Ok(mut g) = STATE.lock() else { return };
    let Some(st) = g.as_mut() else { return };
    match write_stats(&st.campaign_path, &snapshot, Session::Campaign) {
        Ok(()) => crate::log_line(&format!(
            "persist: saved {} stats to {}",
            snapshot.len(),
            st.campaign_path.display()
        )),
        // the session keeps them either way (the next finalize or the quit path writes them)
        Err(e) => crate::log_line(&format!(
            "persist: writing {} failed ({e}) - stats NOT saved to disk (kept for this session)",
            st.campaign_path.display()
        )),
    }
    st.campaign = snapshot;
}

/// The listener's slot +0x20 (PERS-SAVE-2): `handover` is 0 for the 300 s checkpoint, 1 for the finalize. Only the
/// local player's object counts ([`rules::commit`]): in a multiplayer session every hand-over feeds the round's
/// ledger and writes nothing (the round's end is [`detour_round_over`]); in a campaign session a finalize writes
/// `stats_campaign.txt`.
#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_stats_commit(
    listener: *mut c_void,
    edx: *mut c_void,
    stats: *mut c_void,
    handover: i32,
) {
    if !stats.is_null() {
        let owner = unsafe { *((stats as usize + STATS_OWNER_ID_OFF) as *const u32) };
        let name = unsafe { crate::win32::from_ansi_ptr((stats as usize + STATS_OWNER_ID_OFF + 8) as *const u8) }
            .unwrap_or_default();
        if owner == LOCAL_PLAYER_ID.load(Ordering::Relaxed) || is_local_name(&name) {
            // REVIEW-RES3 N4: the session the object was filled in; the engine's byte only for an object never filled
            let now = current_session();
            let filled_in = STATE
                .lock()
                .ok()
                .and_then(|g| g.as_ref().and_then(|st| st.filled.get(&(stats as usize)).copied()));
            let session = filled_in.or(now);
            if let (Some(f), Some(n)) = (filled_in, now)
                && f != n
            {
                crate::log_line(&format!(
                    "persist: a hand-over of the local stats 0x{:08X} filled in a {f:?} session arrives in a {n:?} \
                     session: it goes by its fill (REVIEW-RES3 N4)",
                    stats as usize
                ));
            }
            let c = session.map(|s| rules::commit(s, handover)).unwrap_or_default();
            let what = match handover {
                rules::CHECKPOINT => "checkpoint",
                rules::FINALIZE => "finalize",
                _ => "unknown",
            };
            if c.career_ledger {
                LOCAL_HANDOVERS.fetch_add(1, Ordering::AcqRel);
                let (read, untyped) = unsafe { read_object(stats) };
                if let Ok(mut g) = STATE.lock()
                    && let Some(st) = g.as_mut()
                {
                    let o = st.ledger.observe(stats as usize, &read);
                    crate::log_line(&format!(
                        "persist: stats hand-over {handover} ({what}) in a multiplayer session: object 0x{:08X}, {} \
                         stat(s) changed, {}, {untyped} untyped; round so far kills +{} deaths +{}; stats.txt not \
                         written (the round's end writes it); {}",
                        stats as usize,
                        o.changed,
                        observed_text(&o),
                        st.ledger.pending_add("kills"),
                        st.ledger.pending_add("deaths"),
                        read_brief(&read)
                    ));
                }
            } else {
                crate::log_line(&format!(
                    "persist: stats hand-over {handover} ({what}) in a {} session: {}",
                    match session {
                        Some(Session::Campaign) => "campaign",
                        Some(Session::Multiplayer) => "multiplayer",
                        None => "unknown",
                    },
                    if c.campaign_file {
                        "stats_campaign.txt written"
                    } else {
                        "nothing written"
                    }
                ));
                if c.campaign_file {
                    let (read, _) = unsafe { read_object(stats) };
                    store_campaign(nonzero(&read));
                }
            }
        }
    }
    if let Some(&orig) = ORIG_COMMIT.get() {
        unsafe { orig(listener, edx, stats, handover) };
    }
}

/// The scoring object's round end 0x86FAD0 ([`rules::ROUND_OVER`], round ROUND-END-STATS). The original runs first
/// (its finalize hands the local object over: the ledger takes the round's last changes); then, in a multiplayer
/// session, the round goes into the career and `stats.txt` once, the Onslaught clock ends and the bots are told
/// (their level generation, their roster). A second call within [`rules::ROUND_OVER_REPEAT_MS`] is logged only.
#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_round_over(scoring: *mut c_void, edx: *mut c_void, winning_team: i32, flag: u32) {
    let handovers_before = LOCAL_HANDOVERS.load(Ordering::Acquire);
    if let Some(&orig) = ORIG_ROUND_OVER.get() {
        unsafe { orig(scoring, edx, winning_team, flag) };
    }
    let finalized = LOCAL_HANDOVERS.load(Ordering::Acquire) != handovers_before;
    let now = std::time::Instant::now();
    let since = LAST_ROUND_OVER.lock().ok().and_then(|mut g| {
        let prev = g.replace(now);
        prev.map(|p| now.duration_since(p).as_millis() as u64)
    });
    let session = current_session();
    if rules::round_over_is_repeat(since) {
        crate::log_line(&format!(
            "persist: round over again {} ms after the last (0x{:08X}, winning team {winning_team}): ignored",
            since.unwrap_or(0),
            rules::ROUND_OVER
        ));
        return;
    }
    if session != Some(Session::Multiplayer) {
        crate::log_line(&format!(
            "persist: round over (0x{:08X}, winning team {winning_team}) outside a multiplayer session: nothing saved",
            rules::ROUND_OVER
        ));
        return;
    }
    crate::log_line(&format!(
        "persist: round over (0x{:08X}, winning team {winning_team}, flag {}): the round's end",
        rules::ROUND_OVER,
        flag & 0xFF
    ));
    // review F2: the original's finalize (0x84CB90 at 0x86FCF6) is conditional (the stats manager, the scoring flag
    // +0x2A cleared below 4 counted players, the listener, Server.DisableFinalize), so the local object is read here
    // as well; when the finalize did hand it over this read changes nothing
    let direct = unsafe { read_local_object() };
    if let Ok(mut g) = STATE.lock()
        && let Some(st) = g.as_mut()
    {
        match &direct {
            Some((object, read)) => {
                let o = st.ledger.observe(*object, read);
                crate::log_line(&format!(
                    "persist: round over: the original's finalize {} the local object; read it directly \
                     (0x{object:08X}): {} stat(s) changed, {}",
                    if finalized { "handed over" } else { "did NOT hand over" },
                    o.changed,
                    observed_text(&o)
                ));
            }
            None => crate::log_line(&format!(
                "persist: round over: the original's finalize {} the local object; no local object to read directly",
                if finalized { "handed over" } else { "did NOT hand over" }
            )),
        }
        if !fold_round(st, "the round's end", true) {
            crate::log_line("persist: the round changed no career stat: stats.txt not rewritten");
        }
    }
    crate::onslaught_hud::on_round_ended();
    crate::bots::on_mp_round_finalize();
}

/// The local player's stats object, looked up by its key as the fill does (`FIND_PLAYER_STATS` 0x848AC0, `thiscall`
/// on the stats service with a pointer to the 8-byte key; null when not found), and read.
#[cfg(target_arch = "x86")]
unsafe fn read_local_object() -> Option<(usize, rules::ObjectRead)> {
    type FindStatsFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const c_void) -> *mut c_void;
    let key = LOCAL_PLAYER_KEY.load(Ordering::Acquire);
    let service = crate::levelfix::seh::read_u32(STATS_SERVICE_GLOBAL).filter(|&p| p != 0)? as usize as *mut c_void;
    if key == 0 {
        return None;
    }
    let find_stats: FindStatsFn = unsafe { std::mem::transmute(FIND_PLAYER_STATS) };
    let object = unsafe { find_stats(service, std::ptr::null_mut(), (&raw const key).cast()) };
    if object.is_null() {
        return None;
    }
    let (read, _) = unsafe { read_object(object) };
    Some((object as usize, read))
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_unlocks_compute(
    mgr: *mut c_void,
    edx: *mut c_void,
    player: *mut c_void,
    stats: *mut c_void,
) {
    let Some(&orig) = ORIG_COMPUTE.get() else {
        return;
    };
    let service = unsafe { *(STATS_SERVICE_GLOBAL as *const *mut c_void) };
    if !stats.is_null() || service.is_null() || player.is_null() {
        unsafe { orig(mgr, edx, player, stats) };
        return;
    }

    type FindStatsFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const c_void) -> *mut c_void;
    type StatsSetFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8, f32) -> *mut f32;
    let find_stats: FindStatsFn = unsafe { std::mem::transmute(FIND_PLAYER_STATS) };
    let stats_set: StatsSetFn = unsafe { std::mem::transmute(STATS_SET) };

    let id_ptr = (player as usize + PLAYER_ID_OFF) as *const c_void;
    let player_stats = unsafe { find_stats(service, std::ptr::null_mut(), id_ptr) };
    if player_stats.is_null() {
        unsafe { orig(mgr, edx, player, stats) };
        return;
    }

    let id = unsafe { *(id_ptr as *const u32) };
    let name =
        unsafe { crate::win32::from_ansi_ptr((player as usize + PLAYER_ID_OFF + 8) as *const u8) }.unwrap_or_default();
    let local = is_local_name(&name);
    if local {
        LOCAL_PLAYER_ID.store(id, Ordering::Relaxed);
        LOCAL_PLAYER_KEY.store(
            unsafe { std::ptr::read_unaligned(id_ptr as *const u64) },
            Ordering::Release,
        );
    }
    unsafe { hook_stats_commit() };
    if !local {
        unsafe { orig(mgr, edx, player, stats) };
        return;
    }

    let session = current_session();
    let campaign = session == Some(Session::Campaign);
    let scoring = unsafe { scoring_of(mgr) };
    // REVIEW-RES3 N1 (review R3-2, F7): a repeat join in the same level that finds the object already in play (the
    // latest fill's object, no counter below its last known value). No fold, no re-seed (it would overwrite the
    // round's counts), no second attach (0x866240 registers a stats listener through 0x863950 on each call). DICE
    // makes a new stats object (0x85F7B0 at 0x865DA2) and a new scoring record (0x8634E0 at 0x865DD2) on each join,
    // so a second join normally finds a fresh object and fills it like a new level's join
    let (now_read, _) = unsafe { read_object(player_stats) };
    let repeat = STATE.lock().ok().is_some_and(|g| {
        g.as_ref()
            .is_some_and(|st| st.ledger.is_repeat_fill(player_stats as usize, &now_read))
    });
    if repeat {
        let mut changed = 0;
        if !campaign
            && let Ok(mut g) = STATE.lock()
            && let Some(st) = g.as_mut()
            && st.filled.get(&(player_stats as usize)) == Some(&Session::Multiplayer)
        {
            changed = st.ledger.observe(player_stats as usize, &now_read).changed;
        }
        crate::log_line(&format!(
            "persist: the local stats 0x{:08X} are already in play on this level (the latest fill's object, no \
             counter below its last read): no re-seed, no second attach, no fold; {changed} stat(s) changed since the \
             last read (REVIEW-RES3 N1)",
            player_stats as usize
        ));
        unsafe { orig(mgr, edx, player, player_stats) };
        return;
    }

    // the local player starts from its session's file: the career in multiplayer, the campaign's stats in a campaign
    // session (so a campaign save's finalize never carries the career into stats_campaign.txt)
    let mut veteran = None;
    let (mut set, mut refused) = (0usize, 0usize);
    if let Ok(mut g) = STATE.lock()
        && let Some(st) = g.as_mut()
    {
        if !campaign {
            // a round left unfinished on the last level (quit to the menu, a level change) goes into the career
            // before the fill, once (ROUND-END-STATS). The last level's objects stay known (review F1): a late
            // hand-over of one counts only its gain since its last read
            fold_round(st, "a new level's join (the last round did not end)", true);
        }
        let seed = if campaign { &st.campaign } else { &st.stats };
        veteran = seed.get("veteran").copied();
        for (k, &v) in seed {
            if let Ok(ck) = CString::new(k.as_str()) {
                if unsafe { stats_set(player_stats, std::ptr::null_mut(), ck.as_ptr().cast(), v) }.is_null() {
                    refused += 1;
                } else {
                    set += 1;
                }
            }
        }
    }
    let mut attached = false;
    if let Some(sc) = scoring
        && unsafe { attach_stats_to_scoring(sc, player, player_stats) }
    {
        attached = true;
        // review R3-1: the attach (0x866240, 0x8662BE - 0x86632E) writes the player's own veteran value
        // (player + 0xDC8, 0x532230: EA's answer fills it online, offline it stays 0) into the stats' "veteran" when
        // they differ; the career's value is put back
        if let Some(v) = veteran
            && let Ok(ck) = CString::new("veteran")
        {
            unsafe { stats_set(player_stats, std::ptr::null_mut(), ck.as_ptr().cast(), v) };
        }
    }
    if let Ok(mut g) = STATE.lock()
        && let Some(st) = g.as_mut()
    {
        // the object as filled and attached is the ledger's baseline (read after the attach, which writes into the
        // stats itself); its first read counts the round from 0 once DICE's zeroing is seen, else from the seed.
        // A campaign fill is baselined too (the repeat guard), and every fill records its session (N4)
        let (read, untyped) = unsafe { read_object(player_stats) };
        st.ledger.baseline(player_stats as usize, &read);
        if let Some(s) = session {
            st.filled.insert(player_stats as usize, s);
        }
        crate::log_line(&format!(
            "persist: filled the local stats object 0x{:08X} from {}: {set} set, {refused} refused (no such \
             stat){}; read back {} stat(s), {untyped} untyped: {}",
            player_stats as usize,
            if campaign { "stats_campaign.txt" } else { "stats.txt" },
            if attached { ", attached" } else { ", NOT attached" },
            read.len(),
            read_brief(&read)
        ));
    }
    unsafe { orig(mgr, edx, player, player_stats) };
}

/// PERS-SCORE-2 / C10 (round CODE-BUGS1): hand the filled stats object to the player's scoring record, as the
/// stats-arrived handler does (0x86BF2A - 0x86BF30: the attach on `[server+0x24]`, then `Unlocks::compute`). Offline
/// EA's service never answers, so without this the record's stats pointer stays 0 and the round's scoring (`kills`,
/// `deaths`, `teamkills`, the `sc_*` score) is added to nothing: the career save never saw a kill. With it, DICE's own
/// rules decide what counts: a human's kill of a bot scores, a bot's kill and the bot's death are skipped by the
/// AI-player tests (0x86C12D, 0x865D7F), the human's death to a bot counts (PERS-SCORE-1, BOT-SCO-1 - 3).
///
/// The same call also reads the stats' "score" and sends it to the player's client in a new network message
/// (0x842AD0 finds the player's connection, 0x64ECD0 builds a type-3 message with the value at +0x12C and queues it
/// through 0xC0A390): the career score the client shows, not the round's score base. Returns whether it attached.
#[cfg(target_arch = "x86")]
unsafe fn attach_stats_to_scoring(scoring: usize, player: *mut c_void, player_stats: *mut c_void) -> bool {
    // `__thiscall` called as `__fastcall` with a null edx, as the module's other game calls are (the flag byte goes in
    // a full stack slot)
    type AttachFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void, *mut c_void, u32);
    let scoring = scoring as *mut c_void;
    let attach: AttachFn = unsafe { std::mem::transmute(SCORING_ATTACH_STATS) };
    unsafe {
        attach(
            scoring,
            std::ptr::null_mut(),
            player,
            player_stats,
            u32::from(rules::ATTACH_REFLECT),
        )
    };
    crate::log_line(&format!(
        "persist: attached the local stats 0x{:08X} to the scoring record (scoring 0x{:08X}, PERS-SCORE-2)",
        player_stats as usize, scoring as usize
    ));
    true
}

/// The scoring object of the server whose unlocks manager is `mgr` (`[server + 0x24]`), when there is one.
#[cfg(target_arch = "x86")]
unsafe fn scoring_of(mgr: *mut c_void) -> Option<usize> {
    let slot = rules::scoring_slot_of_unlocks_mgr(mgr as usize)?;
    match crate::levelfix::seh::read_u32(slot) {
        Some(p) if p != 0 => Some(p as usize),
        _ => {
            crate::log_line("persist: no scoring object at the join: the round's kills will not reach the career");
            None
        }
    }
}

#[cfg(target_arch = "x86")]
#[repr(C)]
struct GameArray {
    vtbl: *const usize,
    pad: [u32; 3],
    data: *const *const u8,
}

#[cfg(target_arch = "x86")]
unsafe fn read_bc2_str(ptr: *const u8) -> String {
    let b = unsafe { *(ptr as *const *const u8) };
    let e = unsafe { *(ptr.add(4) as *const *const u8) };
    if b.is_null() || e <= b || (e as usize - b as usize) > 512 {
        return String::new();
    }
    let slice = unsafe { std::slice::from_raw_parts(b, e as usize - b as usize) };
    String::from_utf8_lossy(slice).into_owned()
}

#[cfg(target_arch = "x86")]
fn has_token(list: &str, token: Option<&str>) -> bool {
    match token {
        None => !list.trim().is_empty(),
        Some(t) => list.split_whitespace().any(|w| w.eq_ignore_ascii_case(t)),
    }
}

#[cfg(target_arch = "x86")]
unsafe fn grant_licensed(table: *mut c_void, state: *mut u8, token: Option<&str>, unlock_all: bool) {
    if table.is_null() || state.is_null() {
        return;
    }
    let words = unsafe { *(state.add(STATE_BITS_OFF) as *const *mut u32) };
    let bit_count = unsafe { *(state.add(STATE_BIT_COUNT_OFF) as *const i32) };
    let cats = unsafe { *(table as *const *const u8) };
    if words.is_null() || cats.is_null() || bit_count <= 0 {
        return;
    }
    type CountFn = unsafe extern "fastcall" fn(*const GameArray, *mut c_void) -> u32;
    let ca = unsafe { &*(cats.add(0x18) as *const GameArray) };
    let count_fn: CountFn = unsafe { std::mem::transmute(*ca.vtbl) };
    let nc = unsafe { count_fn(ca, std::ptr::null_mut()) }.min(256);
    let mut granted = 0usize;
    for i in 0..nc {
        let cat = unsafe { *ca.data.add(i as usize) };
        if cat.is_null() {
            continue;
        }
        let ia = unsafe { &*(cat.add(0x18) as *const GameArray) };
        let ic_fn: CountFn = unsafe { std::mem::transmute(*ia.vtbl) };
        let ni = unsafe { ic_fn(ia, std::ptr::null_mut()) }.min(1024);
        for j in 0..ni {
            let item = unsafe { *ia.data.add(j as usize) };
            if item.is_null() {
                continue;
            }
            if !unlock_all {
                let lic1 = unsafe { read_bc2_str(item.add(0x18)) };
                let lic2 = unsafe { read_bc2_str(item.add(0x2C)) };
                if !has_token(&lic1, token) && !has_token(&lic2, token) {
                    continue;
                }
            }
            let bit = unsafe { *(item.add(0x4C) as *const i32) };
            if bit >= 0 && bit < bit_count {
                let w = (bit as usize) >> 5;
                let mask = 1u32 << ((bit as usize) & 31);
                unsafe {
                    if (*words.add(w) & mask) == 0 {
                        *words.add(w) |= mask;
                        granted += 1;
                    }
                }
            }
        }
    }
    if granted > 0 {
        unsafe { *state.add(STATE_CHANGED_OFF) = 1 };
        crate::log_line(&format!(
            "persist: granted {granted} unlock bits (all_unlocked={unlock_all}, filter={:?})",
            token
        ));
    }
}

#[cfg(target_arch = "x86")]
unsafe extern "fastcall" fn detour_apply_licenses(
    table: *mut c_void,
    edx: *mut c_void,
    player: *mut c_void,
    stats: *mut c_void,
    state: *mut c_void,
) {
    if let Some(&orig) = ORIG_APPLY_LICENSES.get() {
        unsafe { orig(table, edx, player, stats, state) };
    }
    // MV0-11: respect `[unlocks] all_progression` (default true). When disabled, grant only
    // era-required licensed tokens (Vietnam `"nam"`, WW2 licensed weapons) so progression items
    // unlock naturally from `user/<era>/stats.txt`.
    let unlock_all = ALL_PROGRESSION.load(Ordering::Acquire);
    unsafe { grant_licensed(table, state.cast(), None, unlock_all) };
    if !state.is_null() {
        let s = state as *mut u8;
        let words = unsafe { *(s.add(STATE_BITS_OFF) as *const *mut u32) };
        let bit_count = unsafe { *(s.add(STATE_BIT_COUNT_OFF) as *const i32) };
        if !words.is_null() && bit_count > 0 {
            let mut changed = false;
            for p in PROMOS {
                if p.bit >= 0 && p.bit < bit_count {
                    let w = (p.bit as usize) >> 5;
                    let mask = 1u32 << ((p.bit as usize) & 31);
                    unsafe {
                        if (*words.add(w) & mask) == 0 {
                            *words.add(w) |= mask;
                            changed = true;
                        }
                    }
                }
            }
            if changed {
                unsafe { *s.add(STATE_CHANGED_OFF) = 1 };
            }
        }
    }
}

fn normalize_promo(raw: &str) -> String {
    raw.chars()
        .filter(|c| c.is_ascii_alphanumeric())
        .map(|c| c.to_ascii_lowercase())
        .collect()
}

#[cfg(target_arch = "x86")]
unsafe fn send_redeem_result(ui: *mut c_void, success: bool, message: &str) {
    type SendEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
    type AcquireFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void) -> *mut c_void;
    type AddStrFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *const u8);
    type AddValFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, u32);
    type QueueEvtFn = unsafe extern "fastcall" fn(*mut c_void, *mut c_void, *mut c_void);
    type MakeBoolFn = unsafe extern "cdecl" fn(i32) -> u32;

    let send: SendEvtFn = unsafe { std::mem::transmute(SEND_MENU_EVENT) };
    let acquire: AcquireFn = unsafe { std::mem::transmute(ACQUIRE_MENU_EVENT) };
    let add_str: AddStrFn = unsafe { std::mem::transmute(EVENT_ADD_STRING) };
    let add_val: AddValFn = unsafe { std::mem::transmute(EVENT_ADD_VALUE) };
    let queue: QueueEvtFn = unsafe { std::mem::transmute(QUEUE_MENU_EVENT) };
    let make_bool: MakeBoolFn = unsafe { std::mem::transmute(MAKE_BOOL) };

    unsafe { send(ui, std::ptr::null_mut(), c"redeemStart".as_ptr().cast()) };
    let evt = unsafe { acquire(ui, std::ptr::null_mut()) };
    if evt.is_null() {
        return;
    }
    let Ok(cmsg) = CString::new(message) else {
        return;
    };
    unsafe {
        add_str(evt, std::ptr::null_mut(), c"redeemStop".as_ptr().cast());
        add_val(evt, std::ptr::null_mut(), make_bool(i32::from(success)));
        add_str(evt, std::ptr::null_mut(), cmsg.as_ptr().cast());
        queue(ui, std::ptr::null_mut(), evt);
    }
}

/// Handle offline `redeemCode` FSCommand from the main menu's Redeem Code dialog.
#[cfg(target_arch = "x86")]
pub unsafe fn handle_menu_command(name: &str, args: &str) -> bool {
    if name != "redeemCode" {
        return false;
    }
    let ui = unsafe { *(UI_MANAGER_GLOBAL as *const *mut c_void) };
    if ui.is_null() {
        return true;
    }
    let code = normalize_promo(args);
    if let Some(p) = PROMOS.iter().find(|p| p.code == code) {
        crate::log_line(&format!(
            "persist: redeemed promo code for {} ({})",
            p.weapon, p.display
        ));
        let msg = format!(
            "{} is unlocked (all promo & SPECACT items unlocked by default).",
            p.display
        );
        unsafe { send_redeem_result(ui, true, &msg) };
    } else {
        crate::log_line(&format!("persist: rejected redeem code ({} chars)", code.len()));
        unsafe { send_redeem_result(ui, false, "DIALOG_REDEEM_FAILED") };
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Review EXIT-CRASH-FIX-2b N2: the missing-commit-hook warning, only on a multiplayer level after the wait.
    #[test]
    fn the_commit_hook_warning_is_due_only_on_a_multiplayer_level_without_the_hook() {
        let late = Some(rules::COMMIT_HOOK_WARN_MS);
        assert!(rules::commit_hook_warning_due(false, Some(1), late));
        assert!(!rules::commit_hook_warning_due(true, Some(1), late), "hooked");
        assert!(
            !rules::commit_hook_warning_due(false, Some(3), late),
            "a campaign level"
        );
        assert!(
            !rules::commit_hook_warning_due(false, Some(1), Some(rules::COMMIT_HOOK_WARN_MS - 1)),
            "too early"
        );
        assert!(!rules::commit_hook_warning_due(false, None, late), "no start noted");
        assert!(!rules::commit_hook_warning_due(false, Some(1), None));
    }

    #[test]
    fn stats_are_written_atomically() {
        let dir = std::env::temp_dir().join(format!("bfo-stats-{}", std::process::id()));
        let _ = fs::create_dir_all(&dir);
        let p = dir.join("stats.txt");
        fs::write(&p, "score=1\n").unwrap();
        write_atomic(&p, b"; x\nscore=250\nsc_assault=3.5\n").unwrap();
        let m = parse_stats_txt(&crate::ini::read(&p));
        assert_eq!(m.get("score"), Some(&250.0));
        assert_eq!(m.get("sc_assault"), Some(&3.5));
        assert!(
            !p.with_extension("txt.tmp").exists(),
            "the temporary file is renamed over stats.txt"
        );
        let _ = fs::remove_dir_all(&dir);
    }

    /// The quit path's save (flush_stats) writes what the round commit writes, and it reads back the same.
    #[test]
    fn the_stats_text_round_trips() {
        let mut m = BTreeMap::new();
        m.insert("score".to_string(), 1250.0);
        m.insert("sc_recon".to_string(), 0.5);
        for kind in [Session::Multiplayer, Session::Campaign] {
            assert_eq!(parse_stats_txt(&stats_text(&m, kind)), m);
        }
        assert!(stats_text(&BTreeMap::new(), Session::Multiplayer).starts_with("; OPFOR local stats"));
        assert!(stats_text(&BTreeMap::new(), Session::Campaign).starts_with("; OPFOR campaign stats"));
    }

    /// PERS-SAVE-2's two hand-overs in each session (the user's rulings of 2026-11-28; ROUND-END-STATS: a
    /// multiplayer hand-over is never the round's end and never writes stats.txt).
    #[test]
    fn a_multiplayer_hand_over_only_feeds_the_ledger_and_a_campaign_finalize_writes_its_file() {
        use rules::*;
        let none = Commit::default();
        let ledger = Commit {
            campaign_file: false,
            career_ledger: true,
        };
        // multiplayer: the checkpoint and the finalize (round end, respawn, teardown alike) feed the ledger only
        assert_eq!(commit(Session::Multiplayer, CHECKPOINT), ledger);
        assert_eq!(commit(Session::Multiplayer, FINALIZE), ledger);
        // campaign: a save's finalize writes the campaign file only, never stats.txt
        assert_eq!(commit(Session::Campaign, CHECKPOINT), none);
        assert_eq!(
            commit(Session::Campaign, FINALIZE),
            Commit {
                campaign_file: true,
                career_ledger: false,
            }
        );
        // a value the engine never passes: nothing
        for odd in [-1, 2, 0x100] {
            assert_eq!(commit(Session::Multiplayer, odd), none);
            assert_eq!(commit(Session::Campaign, odd), none);
        }
    }

    /// The session as the engine tells it: the single-player byte first, the last start's type when it is unread.
    #[test]
    fn the_session_comes_from_the_engine_s_single_player_byte() {
        use rules::*;
        assert_eq!(
            session(Some(0), Some(3)),
            Some(Session::Multiplayer),
            "the byte wins over the start type"
        );
        assert_eq!(session(Some(1), Some(1)), Some(Session::Campaign));
        assert_eq!(
            session(None, Some(3)),
            Some(Session::Campaign),
            "newSP / startSingleplayer"
        );
        assert_eq!(session(None, Some(4)), Some(Session::Campaign), "continueSP");
        assert_eq!(
            session(None, Some(1)),
            Some(Session::Multiplayer),
            "hostMultiplayerLocal"
        );
        assert_eq!(session(None, Some(0)), Some(Session::Multiplayer), "hostMultiplayer");
        assert_eq!(session(None, Some(9)), Some(Session::Multiplayer));
        for keeps in [2, 5, 6, 7, 8] {
            assert_eq!(session_of_start(keeps), None, "type {keeps} leaves the byte as it is");
        }
        assert_eq!(session(None, None), None);
    }

    /// The campaign file sits beside stats.txt, and both are written atomically from their own maps.
    #[test]
    fn the_campaign_file_is_beside_stats_txt() {
        let dir = std::env::temp_dir().join(format!("bfo-stats-sp-{}", std::process::id()));
        let career = dir.join("user").join("stats.txt");
        let campaign = career.with_file_name(rules::CAMPAIGN_FILE);
        assert_eq!(campaign, dir.join("user").join("stats_campaign.txt"));
        let mut mp = BTreeMap::new();
        mp.insert("score".to_string(), 900.0);
        let mut sp = BTreeMap::new();
        sp.insert("c_sp_kills".to_string(), 12.0);
        write_stats(&career, &mp, Session::Multiplayer).unwrap();
        write_stats(&campaign, &sp, Session::Campaign).unwrap();
        assert_eq!(parse_stats_txt(&crate::ini::read(&career)), mp);
        assert_eq!(parse_stats_txt(&crate::ini::read(&campaign)), sp);
        assert!(!campaign.with_extension("txt.tmp").exists());
        let _ = fs::remove_dir_all(&dir);
    }

    /// The quit flush leaves a file that already holds the values byte for byte as it is (VR2's V8), whatever its
    /// header comment; a changed or missing value, or no file, is written.
    #[test]
    fn an_unchanged_stats_file_is_not_rewritten() {
        let dir = std::env::temp_dir().join(format!("bfo-stats-same-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let path = dir.join("stats.txt");
        let mut mp = BTreeMap::new();
        mp.insert("score".to_string(), 900.0);
        mp.insert("time".to_string(), 6.67);
        assert!(!unchanged_on_disk(&path, &mp), "no file yet");
        let old = "; an older header\r\nscore=900\r\n\r\ntime=6.67\r\n";
        fs::write(&path, old).unwrap();
        assert!(unchanged_on_disk(&path, &mp), "the same values under another header");
        let mut more = mp.clone();
        more.insert("time".to_string(), 40.0);
        assert!(!unchanged_on_disk(&path, &more), "a changed value");
        more.remove("time");
        assert!(!unchanged_on_disk(&path, &more), "a value gone");
        write_stats(&path, &mp, Session::Multiplayer).unwrap();
        assert!(unchanged_on_disk(&path, &mp), "our own text round-trips");
        let _ = fs::remove_dir_all(&dir);
    }

    /// BF43-ERA-02: BF1943+ keeps its own career, apart from Vanilla's; every other era keeps its path.
    #[test]
    fn bf1943_plus_has_its_own_career() {
        let root = Path::new("C:\\opfor");
        assert_eq!(
            rules::stats_paths_for_era_id(root, opfor_vfs::EraId::Bf1943Plus),
            (
                root.join("user").join("bf1943plus").join("stats.txt"),
                root.join("user").join("bf1943plus").join("stats_campaign.txt")
            )
        );
        for m in opfor_vfs::ModeId::HUB_ORDER {
            assert_eq!(
                rules::stats_paths_for_era_id(root, opfor_vfs::EraId::of_mode(m)),
                rules::stats_paths_for_era(root, m)
            );
        }
    }

    #[test]
    fn xbm6_stats_per_era_paths_isolate_console_eras() {
        let root = Path::new("C:\\opfor");
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc2),
            (
                root.join("user").join("stats.txt"),
                root.join("user").join("stats_campaign.txt")
            )
        );
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Vietnam),
            (
                root.join("user").join("stats.txt"),
                root.join("user").join("stats_campaign.txt")
            )
        );
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc1),
            (
                root.join("user").join("bfbc1").join("stats.txt"),
                root.join("user").join("bfbc1").join("stats_campaign.txt")
            )
        );
        assert_eq!(
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bf1943),
            (
                root.join("user").join("bf1943").join("stats.txt"),
                root.join("user").join("bf1943").join("stats_campaign.txt")
            )
        );
    }

    #[test]
    fn ep4_era_table_namespace_maps_to_isolated_stats_paths() {
        let table = opfor_vfs::ModeTable::new(0x0F);
        crate::era_table::init_table(&table, true, false);
        let root = Path::new("C:\\opfor");
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 0),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc2)
        );
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 1),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Vietnam)
        );
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 2),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bf1943)
        );
        assert_eq!(
            rules::stats_paths_for_era_idx(root, 3),
            rules::stats_paths_for_era(root, opfor_vfs::ModeId::Bfbc1)
        );
    }

    #[test]
    fn the_scoring_slot_is_the_server_s_plus_0x24() {
        // Unlocks::compute's `this` is server+0xDC; the scoring object pointer is at server+0x24 (CODE-BUGS1)
        assert_eq!(rules::scoring_slot_of_unlocks_mgr(0x1000_00DC), Some(0x1000_0024));
        assert_eq!(rules::scoring_slot_of_unlocks_mgr(0xDC), None);
        assert_eq!(rules::scoring_slot_of_unlocks_mgr(0x10), None);
        assert_eq!(rules::ATTACH_REFLECT, 1);
    }

    /// REVIEW-RES3 N1: a second join of the local player in one level that finds the object already in play (the
    /// latest fill's object, no counter below its last read) neither folds, re-seeds nor recounts: a 7-kill round on
    /// a 24-kill career saves 31, not 60. Wiring order as in the detour: fill (baseline), hand-overs, the second
    /// join's guard, more hand-overs, the round end's fold.
    #[test]
    fn a_second_join_in_a_level_neither_re_seeds_nor_recounts_the_career() {
        use rules::ValueKind::Increment;
        let dir = std::env::temp_dir().join(format!("bfo-stats-rejoin-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let mut st = PersistState {
            stats_path: dir.join("stats.txt"),
            stats: career(&[("kills", 24.0)]),
            campaign_path: dir.join(rules::CAMPAIGN_FILE),
            campaign: BTreeMap::new(),
            ledger: rules::RoundLedger::default(),
            filled: BTreeMap::new(),
        };
        let kills = |k: f32| obj(&[("kills", k, Increment)]);
        let o = 0x2985_BE60;
        // the join: not a repeat (never filled), fold nothing, seed 24, baseline
        assert!(!st.ledger.is_repeat_fill(o, &kills(0.0)));
        st.ledger.baseline(o, &kills(24.0));
        // DICE zeroes, the round counts 5 kills: the first read counts from 0
        st.ledger.observe(o, &kills(5.0));
        assert_eq!(st.ledger.pending_add("kills"), 5.0);
        // the second join in the same level finds the same object at 5: a repeat (no fold, no re-seed)
        assert!(st.ledger.is_repeat_fill(o, &kills(5.0)));
        st.ledger.observe(o, &kills(5.0));
        // two more kills, then the round's end
        st.ledger.observe(o, &kills(7.0));
        assert!(fold_round(&mut st, "the round's end", false));
        assert_eq!(st.stats.get("kills"), Some(&31.0));
        // a fresh object at the same address (template defaults) is a new fill, never a repeat
        assert!(!st.ledger.is_repeat_fill(o, &kills(0.0)));
        // nor is the last level's object once a later fill happened
        st.ledger.baseline(0x3000, &kills(31.0));
        assert!(!st.ledger.is_repeat_fill(o, &kills(7.0)));
        // an object filled and not read yet is in play while it holds the seed
        assert!(st.ledger.is_repeat_fill(0x3000, &kills(31.0)));
        // an empty career's object is never told from a fresh one: filled again
        let mut l = rules::RoundLedger::default();
        l.baseline(1, &kills(0.0));
        assert!(!l.is_repeat_fill(1, &kills(0.0)));
        let _ = fs::remove_dir_all(&dir);
    }

    /// REVIEW-RES3 N2: a first read with no zeroing seen of an object filled with a non-empty career (a round-over
    /// direct read with the finalize skipped, a teardown hand-over after an early quit) counts from the seed: career
    /// kills 24, a direct read of 26 saves 26, not 50.
    #[test]
    fn a_first_read_before_the_zeroing_counts_from_the_seed() {
        use rules::ValueKind::{Increment, Set};
        let base = career(&[("kills", 24.0), ("sc_general", 1230.0), ("elo", 1000.0)]);
        let mut l = rules::RoundLedger::default();
        let o = 0x1000;
        l.baseline(
            o,
            &obj(&[
                ("kills", 24.0, Increment),
                ("sc_general", 1230.0, Increment),
                ("sc_team", 0.0, Increment),
                ("elo", 1000.0, Set),
            ]),
        );
        let first = l.observe(
            o,
            &obj(&[
                ("kills", 26.0, Increment),
                ("sc_general", 1430.0, Increment),
                ("sc_team", 20.0, Increment),
                ("elo", 1000.0, Set),
            ]),
        );
        assert!(first.first_read && first.from_seed);
        assert_eq!(first.zeroed, 0);
        let after = rules::apply_round(&base, &l.take_pending());
        assert_eq!(after.get("kills"), Some(&26.0));
        assert_eq!(after.get("sc_general"), Some(&1430.0));
        assert_eq!(after.get("sc_team"), Some(&20.0));
        // an empty career's first read counts from 0 as before (nothing to tell the zeroing by)
        let mut l = rules::RoundLedger::default();
        l.baseline(2, &obj(&[("kills", 0.0, Increment)]));
        let o2 = l.observe(2, &obj(&[("kills", 3.0, Increment)]));
        assert!(o2.first_read && !o2.from_seed);
        assert_eq!(l.pending_add("kills"), 3.0);
    }

    #[test]
    fn all_progression_defaults_on() {
        assert!(rules::read_all_progression(""));
        assert!(!rules::read_all_progression("[unlocks]\nall_progression = 0\n"));
        assert!(rules::read_all_progression("[unlocks]\nall_progression = true\n"));
    }

    fn obj(items: &[(&str, f32, rules::ValueKind)]) -> rules::ObjectRead {
        items.iter().map(|&(n, v, k)| (n.to_string(), (v, k))).collect()
    }

    fn career(items: &[(&str, f32)]) -> BTreeMap<String, f32> {
        items.iter().map(|&(n, v)| (n.to_string(), v)).collect()
    }

    /// PERS-SCORE-3 (train 8 s02) with DICE's zeroing (live round-end-stats r1): career kills 24 / deaths 3; the
    /// object is zeroed after the fill and counts the round: 9 kills and 2 deaths over two mid-round finalizes and the
    /// round end. The career gains exactly 9 / 2, once.
    #[test]
    fn a_round_s_counters_reach_the_career_once_across_mid_round_finalizes() {
        use rules::ValueKind::{Increment, Set};
        let base = career(&[
            ("kills", 24.0),
            ("deaths", 3.0),
            ("elo", 1000.0),
            ("sc_general", 1230.0),
        ]);
        let mut l = rules::RoundLedger::default();
        let o = 0x2888_7C90;
        l.baseline(
            o,
            &obj(&[
                ("kills", 24.0, Increment),
                ("deaths", 3.0, Increment),
                ("elo", 1000.0, Set),
                ("sc_general", 1230.0, Increment),
                ("sc_team", 0.0, Increment),
            ]),
        );
        // the first respawn's finalize: 1 kill, 1 death, counted from 0
        let r1 = obj(&[
            ("kills", 1.0, Increment),
            ("deaths", 1.0, Increment),
            ("elo", 1000.0, Set),
            ("sc_general", 50.0, Increment),
            ("sc_team", 0.0, Increment),
        ]);
        assert_eq!(
            l.observe(o, &r1),
            rules::Observed {
                changed: 3,
                first_read: true,
                zeroed: 3,
                from_seed: false,
                resets: 0,
                penalties: 0
            }
        );
        // the same values handed over again (a checkpoint with nothing new): nothing counted twice
        assert_eq!(l.observe(o, &r1), rules::Observed::default());
        // the second respawn's finalize: 8 more kills, 1 more death, a team score
        let r2 = obj(&[
            ("kills", 9.0, Increment),
            ("deaths", 2.0, Increment),
            ("elo", 1012.0, Set),
            ("sc_general", 400.0, Increment),
            ("sc_team", 20.0, Increment),
        ]);
        l.observe(o, &r2);
        assert_eq!(l.pending_add("kills"), 9.0);
        assert_eq!(l.pending_add("deaths"), 2.0);
        let after = rules::apply_round(&base, &l.take_pending());
        assert_eq!(after.get("kills"), Some(&33.0));
        assert_eq!(after.get("deaths"), Some(&5.0));
        assert_eq!(after.get("sc_general"), Some(&1630.0));
        assert_eq!(after.get("sc_team"), Some(&20.0));
        assert_eq!(
            after.get("elo"),
            Some(&1012.0),
            "a Set stat takes the round's last value"
        );
        // the round end's finalize after that changes nothing more: the career does not grow again
        l.observe(o, &r2);
        assert!(!l.has_pending());
        assert_eq!(rules::apply_round(&after, &l.take_pending()), after);
    }

    /// REVIEW-RES2 R1: a round that beats a small career shows no fall at its first read; it still counts from 0
    /// (career kills 2 / deaths 1 / time 100 / sc_general 1230; the round 5 / 3 / 250 / 400 -> 7 / 4 / 350 / 1630).
    #[test]
    fn the_first_read_after_the_fill_counts_from_zero_without_a_fall() {
        use rules::ValueKind::Increment;
        let base = career(&[("kills", 2.0), ("deaths", 1.0), ("time", 100.0), ("sc_general", 1230.0)]);
        let mut l = rules::RoundLedger::default();
        let o = 0x1000;
        l.baseline(
            o,
            &obj(&[
                ("kills", 2.0, Increment),
                ("deaths", 1.0, Increment),
                ("time", 100.0, Increment),
                ("sc_general", 1230.0, Increment),
            ]),
        );
        let o1 = l.observe(
            o,
            &obj(&[
                ("kills", 5.0, Increment),
                ("deaths", 3.0, Increment),
                ("time", 250.0, Increment),
                ("sc_general", 400.0, Increment),
            ]),
        );
        assert!(o1.first_read);
        assert_eq!(
            (o1.zeroed, o1.resets, o1.penalties),
            (1, 0, 0),
            "sc_general's fall is the zeroing, not a penalty"
        );
        let after = rules::apply_round(&base, &l.take_pending());
        assert_eq!(after.get("kills"), Some(&7.0));
        assert_eq!(after.get("deaths"), Some(&4.0));
        assert_eq!(after.get("time"), Some(&350.0));
        assert_eq!(after.get("sc_general"), Some(&1630.0));
    }

    /// REVIEW-RES2 R2, REVIEW-RES3 N3: a later read where two score buckets fall (a team-kill penalty on
    /// `sc_general` and `sc_team`) counts both as penalties and never counts the round again: a 6-kill round stays 6
    /// kills, and the score loses the 30 points.
    #[test]
    fn a_later_fall_never_counts_the_round_again() {
        use rules::ValueKind::Increment;
        let mut l = rules::RoundLedger::default();
        let o = 0x1000;
        l.baseline(
            o,
            &obj(&[
                ("kills", 20.0, Increment),
                ("sc_general", 900.0, Increment),
                ("sc_team", 0.0, Increment),
            ]),
        );
        l.observe(
            o,
            &obj(&[
                ("kills", 5.0, Increment),
                ("sc_general", 400.0, Increment),
                ("sc_team", 20.0, Increment),
            ]),
        );
        let later = l.observe(
            o,
            &obj(&[
                ("kills", 6.0, Increment),
                ("sc_general", 380.0, Increment),
                ("sc_team", 10.0, Increment),
            ]),
        );
        assert_eq!(
            (later.first_read, later.resets, later.penalties, later.changed),
            (false, 0, 2, 3)
        );
        assert_eq!(l.pending_add("kills"), 6.0);
        assert_eq!(l.pending_add("sc_general"), 380.0);
        assert_eq!(l.pending_add("sc_team"), 10.0);
        // a kills fall is a reset: the fallen counters re-baselined, nothing counted again
        let reset = l.observe(
            o,
            &obj(&[
                ("kills", 2.0, Increment),
                ("sc_general", 100.0, Increment),
                ("sc_team", 10.0, Increment),
            ]),
        );
        assert_eq!((reset.resets, reset.penalties, reset.changed), (1, 0, 0));
        assert_eq!(l.pending_add("kills"), 6.0);
        assert_eq!(l.pending_add("sc_general"), 380.0);
    }

    /// The fill the engine refused (the object kept its template defaults, 0): the round's counts still add to the
    /// career instead of being lost to a `max` against it (the old merge's train 8 s02 result: delta 0 / 0).
    #[test]
    fn a_refused_fill_still_adds_the_round_to_the_career() {
        use rules::ValueKind::Increment;
        let base = career(&[("kills", 24.0), ("deaths", 3.0)]);
        let mut l = rules::RoundLedger::default();
        let o = 0x1000;
        l.baseline(o, &obj(&[("kills", 0.0, Increment), ("deaths", 0.0, Increment)]));
        l.observe(o, &obj(&[("kills", 9.0, Increment), ("deaths", 2.0, Increment)]));
        let after = rules::apply_round(&base, &l.take_pending());
        assert_eq!(after.get("kills"), Some(&33.0));
        assert_eq!(after.get("deaths"), Some(&5.0));
    }

    /// An object never filled (handed over without a fill) counts from zero; a later read in which a counter fell
    /// (an object reset) re-baselines it, never a negative round and never a second count.
    #[test]
    fn an_unknown_object_counts_from_zero_and_a_falling_counter_is_a_reset() {
        use rules::ValueKind::{Decrement, Increment};
        let mut l = rules::RoundLedger::default();
        let seen = l.observe(7, &obj(&[("kills", 2.0, Increment)]));
        assert_eq!((seen.changed, seen.first_read, seen.resets), (1, false, 0));
        let reset = l.observe(7, &obj(&[("kills", 1.0, Increment)]));
        assert_eq!((reset.changed, reset.resets), (0, 1));
        l.observe(7, &obj(&[("kills", 3.0, Increment)]));
        assert_eq!(
            l.pending_add("kills"),
            4.0,
            "2, then the reset to 1 (re-baselined), then +2"
        );
        // a Decrement counter counts its falls only
        l.observe(8, &obj(&[("lives", 5.0, Decrement)]));
        assert_eq!(l.pending_add("lives"), 0.0, "a rise of a Decrement counter is a reset");
        l.observe(8, &obj(&[("lives", 3.0, Decrement)]));
        assert_eq!(l.pending_add("lives"), -2.0);
        // non-finite values are ignored
        assert_eq!(
            l.observe(7, &obj(&[("kills", f32::NAN, Increment)])),
            rules::Observed::default()
        );
    }

    /// High / Low keep the higher / lower of the career and the round; a stat ending at 0 leaves the file.
    #[test]
    fn high_low_and_set_follow_dice_s_value_kinds() {
        use rules::ValueKind::{High, Low, Set};
        let base = career(&[("best_streak", 7.0), ("fastest", 30.0), ("ul_rept", 1.0), ("form", 2.0)]);
        let mut l = rules::RoundLedger::default();
        l.baseline(
            1,
            &obj(&[("best_streak", 7.0, High), ("fastest", 30.0, Low), ("form", 2.0, Set)]),
        );
        l.observe(
            1,
            &obj(&[("best_streak", 5.0, High), ("fastest", 40.0, Low), ("form", 0.0, Set)]),
        );
        l.observe(
            1,
            &obj(&[("best_streak", 4.0, High), ("fastest", 25.0, Low), ("form", 0.0, Set)]),
        );
        let after = rules::apply_round(&base, &l.take_pending());
        assert_eq!(
            after.get("best_streak"),
            Some(&7.0),
            "the career's 7 beats the round's 5"
        );
        assert_eq!(after.get("fastest"), Some(&25.0));
        assert_eq!(after.get("form"), None, "Set to 0: gone from the non-zero file");
        assert_eq!(after.get("ul_rept"), Some(&1.0), "untouched stats stay");
    }

    /// Live (round-end-stats r1 / r2): DICE zeroes the filled object's counters before the first hand-over and then
    /// counts the round only (kills 24 -> 0, time 272.8 -> 130). The first read counts every counter from 0, so the
    /// round's kills reach the career (PERS-SCORE-3's lost kills); a Set stat keeps its value.
    #[test]
    fn dice_s_reset_after_the_fill_counts_the_round_from_zero() {
        use rules::ValueKind::{Increment, Set};
        let base = career(&[
            ("kills", 24.0),
            ("deaths", 3.0),
            ("sc_general", 1230.0),
            ("time", 272.75),
            ("elo", 1000.0),
        ]);
        let mut l = rules::RoundLedger::default();
        let o = 0x2985_7E50;
        l.baseline(
            o,
            &obj(&[
                ("kills", 24.0, Increment),
                ("deaths", 3.0, Increment),
                ("sc_general", 1230.0, Increment),
                ("sc_team", 0.0, Increment),
                ("time", 272.75, Increment),
                ("elo", 1000.0, Set),
            ]),
        );
        let o1 = l.observe(
            o,
            &obj(&[
                ("kills", 5.0, Increment),
                ("deaths", 2.0, Increment),
                ("sc_general", 400.0, Increment),
                ("sc_team", 20.0, Increment),
                ("time", 130.0, Increment),
                ("elo", 1000.0, Set),
            ]),
        );
        assert!(o1.first_read);
        assert_eq!(
            o1.zeroed, 4,
            "kills, deaths, sc_general and time below the seeded career"
        );
        assert_eq!(l.pending_add("kills"), 5.0);
        assert_eq!(l.pending_add("sc_team"), 20.0);
        // the round end's read: one more kill, counted normally
        l.observe(
            o,
            &obj(&[
                ("kills", 6.0, Increment),
                ("deaths", 2.0, Increment),
                ("sc_general", 450.0, Increment),
                ("sc_team", 20.0, Increment),
                ("time", 250.0, Increment),
                ("elo", 1000.0, Set),
            ]),
        );
        let after = rules::apply_round(&base, &l.take_pending());
        assert_eq!(after.get("kills"), Some(&30.0));
        assert_eq!(after.get("deaths"), Some(&5.0));
        assert_eq!(after.get("sc_general"), Some(&1680.0));
        assert_eq!(after.get("sc_team"), Some(&20.0));
        assert_eq!(after.get("time"), Some(&522.75));
        assert_eq!(after.get("elo"), Some(&1000.0));
    }

    /// Review F1: the last level's object stays known after the next join. A late hand-over of it (the teardown
    /// finalize after the new join) counts only its gain since its last read, never the career it was filled with;
    /// the same address reused by a later level's object is re-baselined by the fill.
    #[test]
    fn a_late_hand_over_of_the_last_level_s_object_never_adds_the_career() {
        use rules::ValueKind::Increment;
        let mut l = rules::RoundLedger::default();
        let (a, b) = (0x1000, 0x2000);
        l.baseline(a, &obj(&[("kills", 24.0, Increment)]));
        l.observe(a, &obj(&[("kills", 6.0, Increment)]));
        assert_eq!(l.pending_add("kills"), 6.0);
        let _ = l.take_pending(); // the join folds the unfinished round
        l.baseline(b, &obj(&[("kills", 30.0, Increment)]));
        // the teardown finalize of A arrives after B's fill, with one more kill made before the level ended
        l.observe(a, &obj(&[("kills", 7.0, Increment)]));
        assert_eq!(l.pending_add("kills"), 1.0, "only A's gain");
        l.observe(b, &obj(&[("kills", 2.0, Increment)]));
        assert_eq!(l.pending_add("kills"), 3.0);
        // the address A reused by a later level's object: the fill re-baselines it, its first read counts from 0
        l.baseline(a, &obj(&[("kills", 32.0, Increment)]));
        l.observe(a, &obj(&[("kills", 1.0, Increment)]));
        assert_eq!(l.pending_add("kills"), 4.0);
    }

    /// Review F3, REVIEW-RES3 N3: score buckets that fall while every other counter holds are penalties (negative
    /// changes), also several at once or down to exactly 0; a fallen `kills` / `deaths`, or a read with every counter
    /// at 0, is an object reset.
    #[test]
    fn a_lone_score_drop_is_a_penalty_and_anything_else_a_reset() {
        use rules::ValueKind::Increment;
        assert!(!rules::is_object_reset(&[], false));
        assert!(!rules::is_object_reset(&[], true));
        assert!(!rules::is_object_reset(&[("sc_team", 10.0)], false));
        assert!(
            !rules::is_object_reset(&[("sc_team", 0.0)], false),
            "a penalty to exactly 0"
        );
        assert!(rules::is_object_reset(&[("sc_team", 0.0)], true), "every counter at 0");
        assert!(rules::is_object_reset(&[("kills", 3.0)], false));
        assert!(!rules::is_object_reset(
            &[("sc_team", 10.0), ("sc_general", 5.0)],
            false
        ));
        assert!(rules::is_object_reset(&[("sc_team", 10.0), ("deaths", 1.0)], false));
        let mut l = rules::RoundLedger::default();
        let o = 1;
        l.baseline(o, &obj(&[("kills", 5.0, Increment), ("sc_team", 100.0, Increment)]));
        l.observe(o, &obj(&[("kills", 1.0, Increment), ("sc_team", 20.0, Increment)]));
        let pen = l.observe(o, &obj(&[("kills", 1.0, Increment), ("sc_team", 15.0, Increment)]));
        assert_eq!((pen.changed, pen.resets, pen.penalties), (1, 0, 1));
        assert_eq!(l.pending_add("sc_team"), 15.0, "+20, then the -5 penalty");
        // an object reset: every counter back to 0, counted nowhere
        let reset = l.observe(o, &obj(&[("kills", 0.0, Increment), ("sc_team", 0.0, Increment)]));
        assert_eq!((reset.changed, reset.resets, reset.penalties), (0, 1, 0));
        assert_eq!(l.pending_add("kills"), 1.0);
        assert_eq!(l.pending_add("sc_team"), 15.0);
    }

    /// Review F10: the wiring folds each change into the career exactly once across the round end, a hand-over
    /// after it, the next level's join (and a late hand-over of the last level's object) and the quit.
    #[test]
    fn fold_round_adds_each_change_exactly_once_from_round_end_to_quit() {
        use rules::ValueKind::Increment;
        let dir = std::env::temp_dir().join(format!("bfo-stats-fold-{}", std::process::id()));
        fs::create_dir_all(&dir).unwrap();
        let stats_path = dir.join("stats.txt");
        let mut st = PersistState {
            stats_path: stats_path.clone(),
            stats: career(&[("kills", 24.0), ("deaths", 3.0)]),
            campaign_path: dir.join(rules::CAMPAIGN_FILE),
            campaign: BTreeMap::new(),
            ledger: rules::RoundLedger::default(),
            filled: BTreeMap::new(),
        };
        let read = |k: f32, d: f32| obj(&[("kills", k, Increment), ("deaths", d, Increment)]);
        let (a, b) = (0xA000, 0xB000);
        // level 1: the fill, a mid-round finalize, the round end's own read (the object counts the round from 0)
        st.ledger.baseline(a, &read(24.0, 3.0));
        st.ledger.observe(a, &read(3.0, 1.0));
        st.ledger.observe(a, &read(6.0, 2.0));
        assert!(fold_round(&mut st, "the round's end", true));
        assert_eq!(
            parse_stats_txt(&fs::read_to_string(&stats_path).unwrap()),
            career(&[("kills", 30.0), ("deaths", 5.0)])
        );
        // a repeated round end with nothing new writes nothing
        assert!(!fold_round(&mut st, "the round's end", true));
        // a hand-over after the round end (a kill on the end screen)
        st.ledger.observe(a, &read(7.0, 2.0));
        // the next level's join folds it, then fills B
        assert!(fold_round(&mut st, "a new level's join", true));
        st.ledger.baseline(b, &read(31.0, 5.0));
        // the last level's teardown finalize arrives late: nothing new on A
        st.ledger.observe(a, &read(7.0, 2.0));
        assert!(!st.ledger.has_pending());
        // level 2 is quit unfinished: the quit's fold adds B's round once
        st.ledger.observe(b, &read(2.0, 1.0));
        assert!(fold_round(&mut st, "quit", false));
        assert!(!fold_round(&mut st, "quit", false));
        assert_eq!(st.stats, career(&[("kills", 33.0), ("deaths", 6.0)]));
        let _ = fs::remove_dir_all(&dir);
    }

    #[test]
    fn dice_value_types_and_the_fallback() {
        use rules::ValueKind;
        assert_eq!(ValueKind::from_dice(0), Some(ValueKind::Set));
        assert_eq!(ValueKind::from_dice(1), Some(ValueKind::High));
        assert_eq!(ValueKind::from_dice(2), Some(ValueKind::Low));
        assert_eq!(ValueKind::from_dice(3), Some(ValueKind::Increment));
        assert_eq!(ValueKind::from_dice(4), Some(ValueKind::Decrement));
        assert_eq!(ValueKind::from_dice(5), None);
        assert_eq!(ValueKind::fallback("kills"), ValueKind::Increment);
        assert_eq!(ValueKind::fallback("sc_team"), ValueKind::Increment);
        assert_eq!(ValueKind::fallback("ELO"), ValueKind::Set);
        assert_eq!(ValueKind::fallback("ul_rept"), ValueKind::High);
        assert_eq!(ValueKind::fallback("ul"), ValueKind::Increment);
        assert_eq!(
            ValueKind::fallback("é"),
            ValueKind::Increment,
            "no panic on a short non-ASCII name"
        );
    }

    /// The round end: the prologue the detour checks is `sub esp, 0xFC`; a repeat within 5 s is one round end.
    #[test]
    fn the_round_end_hook_and_its_repeat_guard() {
        assert_eq!(rules::ROUND_OVER, 0x0086_FAD0);
        assert_eq!(rules::ROUND_OVER_PROLOGUE, [0x81, 0xEC, 0xFC, 0x00, 0x00, 0x00]);
        assert!(!rules::round_over_is_repeat(None));
        assert!(rules::round_over_is_repeat(Some(0)));
        assert!(rules::round_over_is_repeat(Some(rules::ROUND_OVER_REPEAT_MS - 1)));
        assert!(!rules::round_over_is_repeat(Some(rules::ROUND_OVER_REPEAT_MS)));
    }

    /// The parser the career file goes through and the text it is written as round-trip the round's result.
    #[test]
    fn the_career_after_a_round_round_trips_through_stats_txt() {
        use rules::ValueKind::Increment;
        let base = parse_stats_txt("; comment\nkills=24\ndeaths=3\nsc_team=20\n");
        let mut l = rules::RoundLedger::default();
        l.baseline(1, &obj(&[("kills", 24.0, Increment), ("deaths", 3.0, Increment)]));
        l.observe(1, &obj(&[("kills", 1.0, Increment), ("deaths", 0.0, Increment)]));
        let after = rules::apply_round(&base, &l.take_pending());
        assert_eq!(parse_stats_txt(&stats_text(&after, Session::Multiplayer)), after);
        assert_eq!(after.get("kills"), Some(&25.0));
        assert_eq!(after.get("sc_team"), Some(&20.0));
    }
}
