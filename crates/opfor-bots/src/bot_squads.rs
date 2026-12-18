//! The MP bots' game squads (round BOT-SQ1, tasks BOT-11 / BOT-12): the game's own squad fields read per player,
//! handed to nemesis as squads under one commander per team, and nemesis's squad actions carried out in the game.
//!
//! The game's squads are the truth (design `_rounds/bot-11-12/design.md` 0.2 / 0.3, proven static). Server player
//! fields:
//!
//! | Field | Meaning |
//! |---|---|
//! | `+0xA8` | team (1..4; Squad Deathmatch uses all four) |
//! | `+0xAC` | squad id, 0..23; 24 = no squad |
//! | `+0xBC8` | squad flags: bit 0 leader, bit 3 private |
//! | `+0xB8C` | the squad order's target (a weak reference) |
//! | `+0xB90` | the order's sequence number: the member with the largest is the squad's order |
//! | `+0xD78` | 1 = attack, 0 = defend |
//!
//! Calls: 0x54F430 (cdecl: player, squad, 1, 0) is the capped squad join; 0x548E60 (thiscall on the player:
//! leader, private) makes the player its squad's leader and demotes the old one. 0x54F2A0 is the raw squad setter
//! (not the team: the spec's BOT-CTL-1 said "team" until this round).
//!
//! Every game-memory access goes through [`GameMemory`] and every game call through [`SquadCalls`], so the logic
//! here runs in unit tests on synthetic memory. The live implementations sit in `opfor_nemesis`'s x86 hook module.
//!
//! Orders, spots and requests (round BOT-11-14; BOT-RE2's R1 / R4, re-read from the code this round):
//! - A bot leader's order is placed the way a human's is: the server handler 0x659400 (callee pops 0x6C bytes:
//!   sender player, two by-value 0x30-byte fixed vectors of spot targets, the request type, the order target
//!   object), with empty vectors. It sets the order on the sender (player vtable +0x28), then attack / defend
//!   (0x716D90), Rush's attacker flag (0x67A600) and the order event (0x669720). The server does not check the
//!   sender leads the squad, so the host does (B3).
//! - The order target a member holds: `+0xB8C` points at a weak-reference cell whose word is the target object
//!   plus 4 (0x659400 compares `*(*(+0xB8C)) - 4` with the target).
//! - A spot is 0x6B6A10 (thiscall on the spotted player's controllables, player vtable +0x2C and +0x30; args
//!   spotter player and kind 2 = active), as 0x659400 does for each enemy in its spot vector. The spot state lives
//!   on the controllable: `+0x44` kind (0 none, 1 passive, 2 active, 3 never), `+0xAC` the spotter (weak
//!   reference), `+0xB0` seconds left (writer 0x6B2710, clear 0x6B27D0).
//!
//! What is shown is [`CommandProfile`]'s choice, from the era and the player's [`CommandDisplay`] (task BOT-14,
//! `user/commands.ini`); nemesis behaves the same either way.

use std::collections::BTreeMap;
use std::sync::atomic::Ordering::SeqCst;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64};

use nemesis_ai::{CommsEvent, MemberId, MemberObservation, OrderKind, RequestKind, SquadAction};
use nemesis_proto::{AgentId, FactionId, ZoneId};
pub use opfor_vfs::CommandDisplay;

pub const PLAYER_TEAM_OFFSET: usize = 0xA8;
pub const PLAYER_SQUAD_OFFSET: usize = 0xAC;
pub const PLAYER_SQUAD_FLAGS_OFFSET: usize = 0xBC8;
pub const PLAYER_ORDER_TARGET_OFFSET: usize = 0xB8C;
pub const PLAYER_ORDER_SEQ_OFFSET: usize = 0xB90;
pub const PLAYER_ORDER_ATTACK_OFFSET: usize = 0xD78;
/// The squad id meaning "in no squad".
pub const NO_SQUAD: u32 = 24;
pub const SQUAD_FLAG_LEADER: u32 = 1 << 0;
pub const SQUAD_FLAG_PRIVATE: u32 = 1 << 3;
/// The capped squad join (cdecl: player, squad, 1, 0).
pub const SQUAD_JOIN_FN: usize = 0x0054_F430;
/// Make leader / private (thiscall on the player: leader, private).
pub const SQUAD_SET_LEADER_FN: usize = 0x0054_8E60;
/// Teams 1..=4 (Conquest / Rush / Squad Rush use 1 and 2; Squad Deathmatch all four).
pub const MAX_TEAMS: u16 = 4;
/// The spot / order / request server handler (callee pops 0x6C: sender, vector, vector, type, target).
pub const ORDER_HANDLER_FN: usize = 0x0065_9400;
/// Spots a controllable (thiscall on the spotted controllable: spotter player, kind; ret 8).
pub const SPOT_FN: usize = 0x006B_6A10;
/// The player's controllables (soldier and vehicle; thiscall, no args), whose spot state shows the spot.
pub const PLAYER_CONTROLLABLE_VSLOTS: [usize; 2] = [0x2C, 0x30];
/// Spot kind active (a player's spot).
pub const SPOT_KIND_ACTIVE: u32 = 2;
pub const CONTROLLABLE_SPOT_KIND_OFFSET: usize = 0x44;
pub const CONTROLLABLE_SPOTTER_OFFSET: usize = 0xAC;
pub const CONTROLLABLE_SPOT_SECONDS_OFFSET: usize = 0xB0;
/// Offsets from a player at which a weak reference's word may point (the object itself, its weak-reference base
/// at +4 as the order target's, and the +0xC18 sub-object the spot vector's references hold).
pub const PLAYER_REF_OFFSETS: [usize; 3] = [0, 4, 0xC18];

/// Reads game memory (live: SEH-guarded reads; tests: a synthetic blob).
pub trait GameMemory {
    fn read_u32(&self, addr: usize) -> Option<u32>;
    fn read_u8(&self, addr: usize) -> Option<u8>;
}

/// The game's squad calls (live: 0x54F430 / 0x548E60 / 0x659400 / 0x6B6A10; tests: a recorder).
pub trait SquadCalls {
    /// Puts `player` into `squad` of its team. True when the call ran.
    fn join_squad(&mut self, player: usize, squad: u8) -> bool;
    /// Makes `player` its squad's leader. True when the call ran.
    fn make_leader(&mut self, player: usize) -> bool;
    /// Places `leader`'s squad order on the `target` object (a capture point or M-COM entity). True when it ran.
    fn place_order(&mut self, leader: usize, target: usize) -> bool;
    /// `spotter` spots the enemy player `enemy`. True when at least one of its controllables was spotted.
    fn spot(&mut self, spotter: usize, enemy: usize) -> bool;
}

/// A raw `+0xA8` value as a team: 1..=4, else none (never made up from the player id).
pub fn team_from_raw(raw: u32) -> Option<u16> {
    u16::try_from(raw).ok().filter(|t| (1..=MAX_TEAMS).contains(t))
}

/// Whether `team` is a playing team (1..=4).
pub fn is_playing_team(team: u16) -> bool {
    (1..=MAX_TEAMS).contains(&team)
}

/// The mode's teams and players a team (round BOT-12): DICE's sizes per mode and era; since round BOT-JOIN-1 the
/// team caps used when the level's cap table (0x01505054) is not readable (`crate::team_balance`).
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct ModeRoster {
    pub teams: u16,
    /// Players a team may have (humans included).
    pub per_team: u32,
}

/// The roster of a mode (`crate::mode_state::ModeKind`) in an era (`bc2`, `vietnam`, `bc1`, `pacific`): Squad
/// Deathmatch 4 squads of 4 (`kill_teams` counters: the teams that exist), Squad Rush 4 v 4, the rest 16 a side in
/// BFBC2 and Vietnam (32 players), 12 in BFBC1 and BF1943 (24: GAME-SDM-1, GAME-RUSH-3, the eras' server sizes).
pub fn mode_roster(kind: Option<crate::mode_state::ModeKind>, era: &str, kill_teams: usize) -> ModeRoster {
    use crate::mode_state::ModeKind;
    let big = if matches!(era, "bc1" | "pacific") { 12 } else { 16 };
    match kind {
        Some(ModeKind::SquadDeathmatch) => ModeRoster {
            teams: u16::try_from(kill_teams.clamp(2, usize::from(MAX_TEAMS))).unwrap_or(4),
            per_team: 4,
        },
        Some(ModeKind::SquadRush) => ModeRoster { teams: 2, per_team: 4 },
        _ => ModeRoster {
            teams: 2,
            per_team: big,
        },
    }
}

/// One player's squad fields.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct PlayerSquadFields {
    pub team: Option<u16>,
    pub squad: Option<u8>,
    pub leader: bool,
    pub private: bool,
}

/// Reads a player's team, squad and squad flags.
pub fn read_squad_fields(mem: &dyn GameMemory, player: usize) -> Option<PlayerSquadFields> {
    let team = team_from_raw(mem.read_u32(player + PLAYER_TEAM_OFFSET)?);
    let raw_squad = mem.read_u32(player + PLAYER_SQUAD_OFFSET)?;
    let squad = (raw_squad < NO_SQUAD).then_some(raw_squad as u8);
    let flags = mem.read_u32(player + PLAYER_SQUAD_FLAGS_OFFSET).unwrap_or(0);
    Some(PlayerSquadFields {
        team,
        squad,
        leader: squad.is_some() && flags & SQUAD_FLAG_LEADER != 0,
        private: flags & SQUAD_FLAG_PRIVATE != 0,
    })
}

/// One member's copy of its squad's order.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct MemberOrder {
    /// The raw target reference (0 = none).
    pub target: u32,
    pub seq: u32,
    pub attack: bool,
}

/// Reads a player's squad order fields.
pub fn read_member_order(mem: &dyn GameMemory, player: usize) -> Option<MemberOrder> {
    Some(MemberOrder {
        target: mem.read_u32(player + PLAYER_ORDER_TARGET_OFFSET)?,
        seq: mem.read_u32(player + PLAYER_ORDER_SEQ_OFFSET)?,
        attack: mem.read_u8(player + PLAYER_ORDER_ATTACK_OFFSET)? != 0,
    })
}

/// The squad's order: the member order with the largest sequence number and a target.
pub fn squad_order(members: &[MemberOrder]) -> Option<MemberOrder> {
    members.iter().copied().filter(|o| o.target != 0).max_by_key(|o| o.seq)
}

/// The most kits a team of any era offers: BFBC1's 5 (ERA-BOTS-RE); BFBC2 and Vietnam have 4, BF1943 Vanilla 3.
pub const MAX_KITS: usize = 5;

/// Clamps a bot's kit choice to the era's kit set (BOT-10): eras with 3 kits (BF1943 Vanilla) never get index 3,
/// and BFBC1's fifth kit (index 4) is reachable. An index past the set wraps (so a Support bot in a 3-kit era takes
/// kit 0, not a missing kit); a kit count of 0 (unknown) means BFBC2's 4; never more than [`MAX_KITS`].
pub fn clamp_kit_index(preferred: u32, kit_count: u8) -> u32 {
    let n = if kit_count == 0 {
        4
    } else {
        kit_count.min(MAX_KITS as u8)
    };
    preferred % u32::from(n)
}

/// The kit index a bot asks the team kit table for (BOTSPAWN-ERAS): [`clamp_kit_index`] over the era's kit count,
/// then within the kits the team's live `TeamData` lists (`Kits` count at `TeamData + 0x2C`; 0x6DC280 reads
/// `Kits[index]` with no bounds check, so an index past the list reads past the array). `live_count`: `None` when
/// it cannot be read (the era clamp alone, as before), `Some(0)` gives `None` (the team has no kit to spawn with).
pub fn team_kit_index(preferred: u32, era_kit_count: u8, live_count: Option<u32>) -> Option<u32> {
    let k = clamp_kit_index(preferred, era_kit_count);
    match live_count {
        None => Some(k),
        Some(0) => None,
        Some(n) => Some(if k < n { k } else { k % n }),
    }
}

/// Why a virtual bot's spawn attempt stopped before or at the game's spawn call (BOTSPAWN-ERAS). Each is logged once
/// per bot when it changes, so a live log names the step that fails.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum SpawnSkip {
    /// `ServerGameContext + 0x30 -> + 0x78` (the spawn and kit holder) unreadable.
    NoHolder,
    /// The bot's team is not 1..=4.
    NotPlayingTeam,
    /// `holder + 0x08` (the `ServerSpawnManager`) unreadable.
    NoSpawnManager,
    /// `holder + 0x04` (the team kit table) or the team's entry / `TeamData` unreadable.
    NoTeamKitTable,
    /// The team's `TeamData` lists no kit.
    NoTeamKits,
    /// 0x6DC280 / 0x5DEB30 gave no kit (or faulted).
    KitLookupFailed,
    /// The team's spawn list (0x6FFE90) is unreadable or empty.
    NoTeamSpawns,
    /// Every spawn entity tried refused the bot (0x72D910 returned 0).
    SpawnRefused,
    /// 0x72D910 faulted (the host's SEH guard unwound it): the soldier it was building stays half-built in the
    /// level's entity ring, and its destructor faults at level teardown (0x006C4802, round EXIT-CRASH-RE). Logged
    /// every time, and it stops the level's bot spawns ([`SpawnGate`]).
    SpawnFaulted,
}

/// Whether a skip reason is worth a log line: the first one of a bot, and each change after that.
pub fn should_log_skip(previous: Option<SpawnSkip>, now: SpawnSkip) -> bool {
    previous != Some(now)
}

/// How long the bots wait for the human's team join before they spawn anyway, only while NO human ServerPlayer has
/// been seen on the level (EXIT-CRASH-FIX; EXIT-CRASH-FIX-2). Live, the local human joins within about 7 s of the
/// first bot update (train 7: `nemesis_identity` at t 6.7 s); a session with no human ServerPlayer (a future
/// dedicated mode) needs its own readiness signal, so this is a fallback, not the plan. A human that is seen but not
/// on a team (the post-load "press to continue" screen, alt-tab, a slow menu) keeps the gate closed indefinitely:
/// spawning then is the known faulting path.
pub const SPAWN_GATE_TIMEOUT_S: f32 = 60.0;

/// While the gate waits, a reminder line every this many seconds (EXIT-CRASH-FIX-2).
pub const SPAWN_GATE_REMIND_S: f32 = 30.0;

/// The level identity the gate is keyed by (EXIT-CRASH-FIX-2): a generation bumped by the bots' detour on the server's
/// level load `0x00574FB0`, by each multiplayer round end (a restart may not reload the level), and, only when that
/// detour is missing, by each change of the non-zero spawn holder ([`HolderFallback`]). Never a heap pointer by
/// itself.
pub type LevelGen = u32;

/// The human's engine team as kept between the server player update and the gate (EXIT-CRASH-FIX-2): the level
/// generation it was read on (high 32 bits) and the raw `ServerPlayer + 0xA8` (low 32 bits; `u32::MAX` = no human
/// ServerPlayer seen on that level).
#[must_use]
pub const fn pack_human_team(level: LevelGen, raw: u32) -> u64 {
    ((level as u64) << 32) | raw as u64
}

/// The human's raw engine team on `level` from a [`pack_human_team`] value: `None` when it was read on another level
/// (a previous level's team never opens this level's gate) or no human was seen.
#[must_use]
pub const fn human_team_on(packed: u64, level: LevelGen) -> Option<u32> {
    let raw = packed as u32;
    if (packed >> 32) as u32 != level || raw == u32::MAX {
        None
    } else {
        Some(raw)
    }
}

/// Per-level human flags ([`observe_human`]): the team read 0 on this level.
pub const HUMAN_SAW_NO_TEAM: u32 = 1;
/// The human's soldier read not alive on this level.
pub const HUMAN_SAW_DEAD: u32 = 2;
/// A fresh join on this level: the team went 0 -> non-zero, the soldier not alive -> alive with a team, or a new
/// soldier alive with a team ([`observe_soldier`]), all seen on this level (review EXIT-CRASH-FIX-2 SF1:
/// `ServerPlayer + 0xA8` itself may keep the last level's team).
pub const HUMAN_FRESH_JOIN: u32 = 4;
/// The human's LAST read on this level was alive with a team (not sticky: each read sets or clears it).
pub const HUMAN_ALIVE_WITH_TEAM: u32 = 8;

/// How long the human must be read alive with a team, without a break, on one level before the gate opens with no
/// join edge seen (review EXIT-CRASH-FIX-2b S1): a level whose every read is "alive with a team" (a soldier swapped
/// within one update on a restart, a finalize that is not a round end, a finalize after the next deploy) would
/// otherwise keep the bots off the map for the whole level. The clock runs only while [`alive_clock_ready`] shows
/// the generation live (review EXIT-CRASH-FIX-2c F1: "alive" alone may be the end-of-round screen or the last
/// level's soldier during a load); it is sampled at the gate's decisions.
pub const SPAWN_GATE_ALIVE_S: f32 = 25.0;

/// A closed gate with a human seen logs one WARNING per level after this long (review EXIT-CRASH-FIX-2c F1: the gate
/// prefers waiting to opening early, so a live run must be able to see a stuck gate).
pub const SPAWN_GATE_STUCK_S: f32 = 120.0;

/// What was known at a generation's bump (review EXIT-CRASH-FIX-2c F1), each word tagged with its generation
/// (`(generation << 32) | value`) like [`pack_human_team`]: the spawn holder read at the bump (0 for the holder
/// fallback, whose bump is itself a holder change, or when unreadable), the human's last non-zero soldier, and whether
/// the bump was the server level load itself (1) rather than a round end or the fallback (0).
#[derive(Copy, Clone, Eq, PartialEq, Debug, Default)]
pub struct GenStart {
    /// `(generation << 32) | holder at the bump`.
    pub holder: u64,
    /// `(generation << 32) | the human's last non-zero soldier at the bump`.
    pub soldier: u64,
    /// `(generation << 32) | 1 for the server level load, 0 otherwise`.
    pub load: u64,
}

impl GenStart {
    /// The record for a bump to `level`.
    #[must_use]
    pub const fn new(level: LevelGen, holder: u32, soldier: u32, level_load: bool) -> Self {
        let tag = (level as u64) << 32;
        Self {
            holder: tag | holder as u64,
            soldier: tag | soldier as u64,
            load: tag | level_load as u64,
        }
    }
}

/// Whether the alive clock may run on `level` (review EXIT-CRASH-FIX-2c F1): the generation is shown live, ALL of
/// - the bump's record is this generation's (a torn or older record never counts);
/// - the spawn holder is non-zero and differs from the one read at the bump (a level-ready signal: a round end
///   restarted in place, an end-of-round screen or a load still on the old level's holder never runs the clock);
/// - the human's soldier (`soldier` as kept by [`observe_soldier`]) is non-zero on this generation and differs from
///   the one at the bump, or the bump was the server level load and the human was read not alive on this
///   generation since (`flags`, [`observe_human`]).
#[must_use]
pub const fn alive_clock_ready(level: LevelGen, start: GenStart, holder: u32, soldier: u64, flags: u64) -> bool {
    let tag = level as u64;
    if start.holder >> 32 != tag || start.soldier >> 32 != tag || start.load >> 32 != tag {
        return false;
    }
    if holder == 0 || holder == start.holder as u32 {
        return false;
    }
    let new_soldier = soldier >> 32 == tag && soldier as u32 != 0 && soldier as u32 != start.soldier as u32;
    let load_and_seen_dead = start.load as u32 == 1 && flags >> 32 == tag && (flags as u32) & HUMAN_SAW_DEAD != 0;
    new_soldier || load_and_seen_dead
}

/// Fold one read of the human (`raw` = `+ 0xA8`, `alive` = its soldier alive, `new_soldier` = [`observe_soldier`]
/// saw a different soldier than before on this level) on `level` into the per-level flags `prev`
/// (`(generation << 32) | flags`). A newer level starts with no flags; a read for an older level than `prev`'s
/// changes nothing (a late update racing a level-load bump).
#[must_use]
pub const fn observe_human(prev: u64, level: LevelGen, raw: u32, alive: bool, new_soldier: bool) -> u64 {
    let prev_level = (prev >> 32) as u32;
    if prev_level > level {
        return prev;
    }
    let mut flags = if prev_level == level { prev as u32 } else { 0 };
    if raw == 0 {
        flags |= HUMAN_SAW_NO_TEAM;
    } else if flags & HUMAN_SAW_NO_TEAM != 0 {
        flags |= HUMAN_FRESH_JOIN;
    }
    if !alive {
        flags |= HUMAN_SAW_DEAD;
    } else if raw != 0 && (flags & HUMAN_SAW_DEAD != 0 || new_soldier) {
        flags |= HUMAN_FRESH_JOIN;
    }
    if alive && raw != 0 {
        flags |= HUMAN_ALIVE_WITH_TEAM;
    } else {
        flags &= !HUMAN_ALIVE_WITH_TEAM;
    }
    ((level as u64) << 32) | flags as u64
}

/// Fold one read of the human's soldier pointer (`ServerPlayer` vtable + 0x30; 0 while it has none) on `level` into
/// `prev` (`(generation << 32) | last non-zero soldier`): the new value, and whether it is a different non-zero
/// soldier than the last one seen on this level (a new soldier: a fresh join, review EXIT-CRASH-FIX-2b S1). The
/// first soldier seen on a level is not new (it may be the last level's); a read for an older level changes
/// nothing.
#[must_use]
pub const fn observe_soldier(prev: u64, level: LevelGen, soldier: u32) -> (u64, bool) {
    let prev_level = (prev >> 32) as u32;
    if prev_level > level {
        return (prev, false);
    }
    let last = if prev_level == level { prev as u32 } else { 0 };
    let kept = if soldier != 0 { soldier } else { last };
    (
        ((level as u64) << 32) | kept as u64,
        soldier != 0 && last != 0 && soldier != last,
    )
}

/// Whether the per-level flags show a fresh join on `level`.
#[must_use]
pub const fn human_fresh_on(flags: u64, level: LevelGen) -> bool {
    (flags >> 32) as u32 == level && (flags as u32) & HUMAN_FRESH_JOIN != 0
}

/// The fallback level key when the level-load detour is missing (review EXIT-CRASH-FIX-2 SF3): a change of the
/// non-zero spawn holder is a new level (what EXIT-CRASH-FIX keyed on); a 0 read is ignored.
#[derive(Clone, Copy, Debug, Default)]
pub struct HolderFallback {
    last: usize,
}

impl HolderFallback {
    /// None seen yet (usable in a `static`).
    pub const fn new() -> Self {
        Self { last: 0 }
    }

    /// Record a holder read: `true` when it is a new level (the first non-zero holder, or a different one).
    pub fn changed(&mut self, holder: usize) -> bool {
        if holder == 0 || holder == self.last {
            return false;
        }
        self.last = holder;
        true
    }
}

/// The human as the gate sees it on one level.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct HumanRead {
    /// `ServerPlayer + 0xA8` read on this level.
    pub team: u32,
    /// A fresh join was seen on this level ([`human_fresh_on`]).
    pub fresh: bool,
    /// The last read on this level was alive with a team ([`HUMAN_ALIVE_WITH_TEAM`]) AND the generation is shown
    /// live ([`alive_clock_ready`]): what runs the alive clock.
    pub alive: bool,
}

/// The human on `level` for the gate, from the stored team ([`pack_human_team`]) and flags ([`observe_human`]);
/// `ready` is [`alive_clock_ready`] for this level.
#[must_use]
pub const fn human_read(team: u64, flags: u64, level: LevelGen, ready: bool) -> Option<HumanRead> {
    match human_team_on(team, level) {
        Some(t) => Some(HumanRead {
            team: t,
            fresh: human_fresh_on(flags, level),
            alive: ready && (flags >> 32) as u32 == level && (flags as u32) & HUMAN_ALIVE_WITH_TEAM != 0,
        }),
        None => None,
    }
}

/// Why the spawn gate opened.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum GateOpen {
    /// The human joined a team on this level (a fresh join: `ServerPlayer + 0xA8` went non-zero, or its soldier
    /// spawned with a team, after this level began).
    HumanJoined(u32),
    /// The human was read alive on this team for [`SPAWN_GATE_ALIVE_S`] on this level with no join edge seen
    /// (review EXIT-CRASH-FIX-2b S1).
    HumanAlive(u32),
    /// [`SPAWN_GATE_TIMEOUT_S`] passed with no human ServerPlayer seen on the level.
    Timeout,
}

/// The spawn gate's answer for one spawn attempt.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum GateDecision {
    /// Not yet: `first` on the level's first wait (log one line), `remind` every [`SPAWN_GATE_REMIND_S`] after it.
    Wait { first: bool, remind: bool },
    /// Spawn; `opened` is `Some` on the attempt that opened the gate (log one line).
    Go { opened: Option<GateOpen> },
    /// A spawn faulted on this level: no more bot spawns here.
    Halted,
}

/// The level's bot spawn gate (round EXIT-CRASH-FIX, from EXIT-CRASH-RE's root cause): a bot spawned before the
/// local human has joined a team faults inside the soldier constructor and leaks a half-built
/// `ServerSoldierEntity` that crashes the level teardown at 0x006C4802. The bots wait for the human's engine team
/// (`ServerPlayer + 0xA8`, not the requested team at `+ 0x140`), at most [`SPAWN_GATE_TIMEOUT_S`]; after a
/// [`SpawnSkip::SpawnFaulted`] nothing more spawns on that level.
///
/// The level key is a [`LevelGen`] (EXIT-CRASH-FIX-2; was the spawn holder pointer, which a 0 read or an address
/// reuse could confuse): a newer generation starts a fresh gate, an older one changes nothing. The spawn holder is
/// still passed: while it reads 0 (level load or teardown) the gate answers Wait and touches no state. A team the
/// engine kept from the last level does not open it: only a fresh join seen on this level does ([`HumanRead`]).
#[derive(Clone, Debug, Default)]
pub struct SpawnGate {
    level: LevelGen,
    first_wait_s: Option<f32>,
    last_log_s: f32,
    /// A human ServerPlayer was seen on this level (team or not): no timeout from then on.
    human_seen: bool,
    /// The human was seen with a team but no fresh join on this level yet (a team carried over).
    carried: bool,
    /// Since when the human has been read alive with a team without a break on this level (review
    /// EXIT-CRASH-FIX-2b S1).
    alive_since_s: Option<f32>,
    /// The level's stuck-gate WARNING was logged.
    stuck_warned: bool,
    open: Option<GateOpen>,
    halted_at: Option<usize>,
}

impl SpawnGate {
    /// An empty gate (usable in a `static`).
    pub const fn new() -> Self {
        Self {
            level: 0,
            first_wait_s: None,
            last_log_s: 0.0,
            human_seen: false,
            carried: false,
            alive_since_s: None,
            stuck_warned: false,
            open: None,
            halted_at: None,
        }
    }

    /// Move to `level` when it is newer (a fresh gate); `false` for an older level (a late call: ignore it).
    fn enter_level(&mut self, level: LevelGen) -> bool {
        if level > self.level {
            *self = Self { level, ..Self::new() };
        }
        level == self.level
    }

    /// The level the gate is on (tests).
    #[cfg(test)]
    pub fn level(&self) -> LevelGen {
        self.level
    }

    /// May a bot spawn now on `level`? `holder` is the level's spawn and kit holder (0 while unreadable); `human` the
    /// human as read on this level (`None` while no human ServerPlayer has been seen on it); `now_s` a monotonic
    /// clock in seconds.
    pub fn decide(&mut self, level: LevelGen, holder: usize, now_s: f32, human: Option<HumanRead>) -> GateDecision {
        const QUIET: GateDecision = GateDecision::Wait {
            first: false,
            remind: false,
        };
        if !self.enter_level(level) {
            return QUIET;
        }
        if self.halted_at.is_some() {
            return GateDecision::Halted;
        }
        if holder == 0 {
            // review EXIT-CRASH-FIX-2c F1: a holder gap (load, teardown) breaks the alive clock
            self.alive_since_s = None;
            return QUIET;
        }
        if self.open.is_some() {
            return GateDecision::Go { opened: None };
        }
        match human {
            Some(h) => {
                self.human_seen = true;
                if h.team != 0 && h.fresh {
                    self.open = Some(GateOpen::HumanJoined(h.team));
                    return GateDecision::Go { opened: self.open };
                }
                self.carried = h.team != 0;
                if h.team != 0 && h.alive {
                    let since = *self.alive_since_s.get_or_insert(now_s);
                    if now_s - since >= SPAWN_GATE_ALIVE_S {
                        self.open = Some(GateOpen::HumanAlive(h.team));
                        return GateDecision::Go { opened: self.open };
                    }
                } else {
                    self.alive_since_s = None;
                }
            }
            None => self.alive_since_s = None,
        }
        let Some(t0) = self.first_wait_s else {
            self.first_wait_s = Some(now_s);
            self.last_log_s = now_s;
            return GateDecision::Wait {
                first: true,
                remind: false,
            };
        };
        if !self.human_seen && now_s - t0 >= SPAWN_GATE_TIMEOUT_S {
            self.open = Some(GateOpen::Timeout);
            return GateDecision::Go { opened: self.open };
        }
        let remind = now_s - self.last_log_s >= SPAWN_GATE_REMIND_S;
        if remind {
            self.last_log_s = now_s;
        }
        GateDecision::Wait { first: false, remind }
    }

    /// Once per level: the gate is still closed [`SPAWN_GATE_STUCK_S`] after its first wait with a human seen (log a
    /// WARNING; review EXIT-CRASH-FIX-2c F1).
    pub fn stuck_warning_due(&mut self, now_s: f32) -> bool {
        let due = !self.stuck_warned
            && self.open.is_none()
            && self.halted_at.is_none()
            && self.human_seen
            && self.first_wait_s.is_some_and(|t0| now_s - t0 >= SPAWN_GATE_STUCK_S);
        self.stuck_warned |= due;
        due
    }

    /// Whether a human ServerPlayer was seen on the gate's level.
    #[cfg_attr(not(target_arch = "x86"), allow(dead_code))]
    pub fn human_seen(&self) -> bool {
        self.human_seen
    }

    /// Whether the human's last read had a team but no fresh join on this level (a team kept from the last level).
    #[cfg(test)]
    pub fn team_carried(&self) -> bool {
        self.carried
    }

    /// Seconds the gate waited before it opened (0 when it never waited or is still closed).
    pub fn waited_s(&self, now_s: f32) -> f32 {
        self.first_wait_s.map_or(0.0, |t0| (now_s - t0).max(0.0))
    }

    /// A spawn on `level` faulted at `fault_addr`: stop the level's spawns (all of them: the fault means the level
    /// is not ready for any bot spawn, and a half-built soldier is already in it). `true` the first time (log the
    /// halt); `false` for an older level.
    pub fn on_fault(&mut self, level: LevelGen, fault_addr: usize) -> bool {
        if !self.enter_level(level) || self.halted_at.is_some() {
            return false;
        }
        self.halted_at = Some(fault_addr);
        true
    }

    /// The first fault's address when the level's spawns are stopped.
    pub fn halted_at(&self) -> Option<usize> {
        self.halted_at
    }

    /// Whether the gate opened on `level`: the level was shown live (a halted gate does not count: a spawn fault on
    /// a dying level must not lift a hold; review REVIEW-SP2 N2).
    pub fn open_on(&self, level: LevelGen) -> bool {
        self.level == level && self.open.is_some() && self.halted_at.is_none()
    }
}

/// What holds the level ([`LevelHold`]; the `cause` of a `level_hold` line).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum HoldCause {
    /// No server level load has completed since the hooks went in (the menu before the first level).
    Boot,
    /// The server level destructor 0x570CF0 was entered: the level's members are freed from here on.
    Teardown,
    /// The scoring object's RoundOver handler 0x86FAD0 (the round's end; the level may be torn down after it).
    RoundOver,
}

impl HoldCause {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Boot => "boot",
            Self::Teardown => "teardown",
            Self::RoundOver => "round_over",
        }
    }
}

/// A held level's reminder period.
pub const HOLD_REMIND_S: f32 = 30.0;
/// The most 1 ms sleeps a teardown waits for squad game calls under way on another thread ([`LevelHold::drain`];
/// with the system timer's ~16 ms granularity, about one second at worst).
pub const HOLD_DRAIN_STEPS: u32 = 64;

/// "None" in the hold's packed words.
const HOLD_NONE: u64 = u64::MAX;

/// A load's level in one word (review REVIEW-SP5 SF2): its generation (high half), its level object (low half,
/// bit 0 clear: a C++ object with a vtable is at least 4-aligned) and bit 0 set once that object was torn down. One
/// word, so a load's store and a teardown's mark (a compare-exchange) can never interleave half-way.
const fn level_pack(level: LevelGen, obj: usize) -> u64 {
    ((level as u64) << 32) | (obj as u32 & !1) as u64
}

/// The packed level's object (bit 0 clear).
const fn packed_obj(w: u64) -> u32 {
    w as u32 & !1
}

/// Whether the packed level's object was torn down.
const fn level_torn(w: u64) -> bool {
    w & 1 != 0
}

/// A generation and a count in one word.
const fn hold_pack(level: LevelGen, n: u32) -> u64 {
    ((level as u64) << 32) | n as u64
}

/// The packed word's generation and count.
const fn hold_unpack(w: u64) -> (LevelGen, u32) {
    ((w >> 32) as u32, w as u32)
}

/// Round STALE-PTR-2 (MERGE-RES F1, reviews REVIEW-SP3/SP4): squad orders, target scans, bot spawns, joins and leaves
/// held from a level's teardown until a new level has loaded, is the server's live level and is shown live.
/// Lock-free: the destructor's detour runs on whatever thread frees the level, so every field is an atomic (no lock
/// that could wait on one the server thread holds).
///
/// - Teardown (exact): the server level destructor 0x570CF0 is the one choke point of every teardown (its only
///   caller is the scalar-deleting destructor 0x574F90, reached only through the server level's vtable 0x01418700);
///   its detour counts the entry ([`Self::on_teardown`], with the level object) before any member is freed, then
///   waits (bounded) for game calls under way on another thread ([`Self::drain`]).
/// - Keyed by the level object, not by ordering (review REVIEW-SP4 SF1): the level load 0x574FB0 runs on the level
///   object it loads ([`Self::on_load_entry`], [`Self::on_load_done`]). With threaded loading the next level's load
///   may enter before the old level's destructor; a teardown of another object does not spoil it. Only a teardown of
///   the loaded level itself does (a cancelled load, a quit), and then the next load is waited for.
/// - Lift: the last returned load's level was not torn down, it is the server's live level (the caller reads the
///   server's +0x9C; review REVIEW-SP4 N3), and its generation (or a later one) is shown live.
/// - RoundOver: taken before the round-end generation bump, bound to that bump's generation; a live read on the
///   dying generation never lifts it. A teardown after it holds on its own terms.
/// - Boot: armed with both hooks in, the first level is held like a reloaded one. Without both hooks no teardown or
///   boot hold is taken (it could never lift).
/// - A load that fails while the server keeps the old level never lifts the hold (no returned load is the live level);
///   it lasts until the next load, with the reminder (review REVIEW-SP5 NIT6; BFBC2 drops to the menu on a failed
///   load).
#[derive(Debug)]
pub struct LevelHold {
    armed: AtomicBool,
    boot: AtomicBool,
    /// Destructor entries, and the count the last lift covered.
    teardowns: AtomicU32,
    lifted: AtomicU32,
    /// The RoundOver bound (`hold_pack(generation, 0)`), or `HOLD_NONE`.
    round_over: AtomicU64,
    /// The level load under way ([`level_pack`]: generation, level object, torn down since), or `HOLD_NONE`.
    entered: AtomicU64,
    /// The last load returned ([`level_pack`]), or `HOLD_NONE`.
    done: AtomicU64,
    lifts: AtomicU32,
    /// The generation the level-live marker was given for, or `HOLD_NONE`.
    marked: AtomicU64,
    /// The bots' game-call section: `hold_pack(entry sequence, thread)` (thread 0: none). Each outermost entry takes
    /// a new sequence number, so a teardown waits only for the section under way when it began (review
    /// REVIEW-SP5 SF3), not for later ones (they see the hold).
    calls: AtomicU64,
    /// The section's nesting depth (its own thread only; review REVIEW-SP5 NIT5).
    depth: AtomicU32,
    /// Server-thread reminder clock (`f32` bits; `NaN` while not held).
    held_since: AtomicU32,
    reminded: AtomicU32,
}

impl Default for LevelHold {
    fn default() -> Self {
        Self::new()
    }
}

impl LevelHold {
    /// Nothing held, not armed (usable in a `static`).
    pub const fn new() -> Self {
        Self {
            armed: AtomicBool::new(false),
            boot: AtomicBool::new(false),
            teardowns: AtomicU32::new(0),
            lifted: AtomicU32::new(0),
            round_over: AtomicU64::new(HOLD_NONE),
            entered: AtomicU64::new(HOLD_NONE),
            done: AtomicU64::new(HOLD_NONE),
            lifts: AtomicU32::new(0),
            marked: AtomicU64::new(HOLD_NONE),
            calls: AtomicU64::new(0),
            depth: AtomicU32::new(0),
            held_since: AtomicU32::new(f32::NAN.to_bits()),
            reminded: AtomicU32::new(0),
        }
    }

    /// Both detours are in (the destructor's and the level load's): teardowns hold from now on, and the level
    /// before the first completed load is held (boot).
    pub fn arm(&self) {
        if !self.armed.swap(true, SeqCst) && self.done.load(SeqCst) == HOLD_NONE {
            self.boot.store(true, SeqCst);
        }
    }

    /// The destructor's entry on `level_obj` (any thread). `true` when this started a hold.
    pub fn on_teardown(&self, level_obj: usize) -> bool {
        if !self.armed.load(SeqCst) {
            return false;
        }
        let was = self.held();
        self.teardowns.fetch_add(1, SeqCst);
        let obj = level_obj as u32 & !1;
        // the entered load first: a load's return copies it to `done` and then looks at it again
        for slot in [&self.entered, &self.done] {
            let _ = slot.try_update(SeqCst, SeqCst, |w| {
                (w != HOLD_NONE && packed_obj(w) == obj && !level_torn(w)).then_some(w | 1)
            });
        }
        !was
    }

    /// After [`Self::on_teardown`] on thread `tid`: wait (`wait` once per step, at most `max_steps` steps) until the
    /// bots' game-call section under way on another thread when this began has ended (a section that began after
    /// [`Self::on_teardown`] sees the hold, so it is not waited for). The steps waited, or `None` when the wait ran
    /// out (the calls under way are let finish: never a hang). A section on `tid` itself is not waited for.
    pub fn drain(&self, tid: u32, max_steps: u32, mut wait: impl FnMut()) -> Option<u32> {
        let first = self.calls.load(SeqCst);
        let owner = hold_unpack(first).1;
        if owner == 0 || owner == tid {
            return Some(0);
        }
        for step in 1..=max_steps {
            wait();
            if self.calls.load(SeqCst) != first {
                return Some(step);
            }
        }
        None
    }

    /// The RoundOver handler, before the round-end bump to `until`. `true` when this started a hold. An earlier
    /// bound still pending gives way to the later one.
    pub fn on_round_over(&self, until: LevelGen) -> bool {
        let was = self.held();
        let _ = self.round_over.try_update(SeqCst, SeqCst, |w| {
            if w != HOLD_NONE && level_newer(hold_unpack(w).0, until) {
                None
            } else {
                Some(hold_pack(until, 0))
            }
        });
        !was
    }

    /// The server level load's entry on `level_obj`, after its generation bump to `level`.
    /// One write: a teardown of the old object racing it marks the old word or nothing, never the new one.
    pub fn on_load_entry(&self, level: LevelGen, level_obj: usize) {
        self.entered.store(level_pack(level, level_obj), SeqCst);
    }

    /// The server level load returned: its generation (`None` without an entry seen).
    pub fn on_load_done(&self) -> Option<LevelGen> {
        self.load_done_with(|| {})
    }

    /// [`Self::on_load_done`] with `between` run after its read of the entered load and before its store (a test's
    /// interleaving).
    fn load_done_with(&self, between: impl FnOnce()) -> Option<LevelGen> {
        let e = self.entered.load(SeqCst);
        if e == HOLD_NONE {
            return None;
        }
        between();
        self.done.store(e, SeqCst);
        // a teardown of this object that marked `entered` after the read above but looked at `done` before the
        // store is carried over (the teardown marks `entered` then reads `done`; this stores `done` then reads
        // `entered`: one of the two sees the other)
        if !level_torn(e) && self.entered.load(SeqCst) == e | 1 {
            let _ = self.done.compare_exchange(e, e | 1, SeqCst, SeqCst);
        }
        Some(hold_unpack(e).0)
    }

    /// The level object of the last returned load (0 before any).
    pub fn loaded_level(&self) -> usize {
        let d = self.done.load(SeqCst);
        if d == HOLD_NONE { 0 } else { packed_obj(d) as usize }
    }

    /// The level load under way (the last entered): its generation and level object, `None` before any.
    pub fn entered_level(&self) -> Option<(LevelGen, usize)> {
        let e = self.entered.load(SeqCst);
        (e != HOLD_NONE).then(|| (hold_unpack(e).0, packed_obj(e) as usize))
    }

    /// Whether anything is held.
    pub fn held(&self) -> bool {
        self.boot.load(SeqCst)
            || self.teardowns.load(SeqCst) != self.lifted.load(SeqCst)
            || self.round_over.load(SeqCst) != HOLD_NONE
    }

    /// What is held now (the teardown before the others), for the log.
    pub fn cause(&self) -> Option<HoldCause> {
        if self.teardowns.load(SeqCst) != self.lifted.load(SeqCst) {
            Some(HoldCause::Teardown)
        } else if self.boot.load(SeqCst) {
            Some(HoldCause::Boot)
        } else if self.round_over.load(SeqCst) != HOLD_NONE {
            Some(HoldCause::RoundOver)
        } else {
            None
        }
    }

    /// Whether the level of `level` exists and is the server's: no teardown or boot pending, or the last returned
    /// load's level object was not torn down, `server_live` (the server's live level, its +0x9C) is that object, and
    /// `level` is its generation or a later one. The caller asks the spawn gate only then.
    pub fn loaded_for(&self, level: LevelGen, server_live: usize) -> bool {
        if self.teardowns.load(SeqCst) == self.lifted.load(SeqCst) && !self.boot.load(SeqCst) {
            return true;
        }
        let d = self.done.load(SeqCst);
        d != HOLD_NONE
            && !level_torn(d)
            && server_live != 0
            && server_live as u32 == packed_obj(d)
            && !level_newer(hold_unpack(d).0, level)
    }

    /// `level` was read live (the human's join or alive clock, or the spawn gate opened, on that generation), with
    /// `server_live` the server's live level object: clear what that ends. `true` when the hold lifted.
    pub fn release(&self, level: LevelGen, live: bool, server_live: usize) -> bool {
        if !live || !self.held() {
            return false;
        }
        let mut clear = true;
        let t = self.teardowns.load(SeqCst);
        let l = self.lifted.load(SeqCst);
        if t != l || self.boot.load(SeqCst) {
            if self.loaded_for(level, server_live) {
                // a teardown since the reads above stays held (the count moved past `t`)
                clear &= self.lifted.compare_exchange(l, t, SeqCst, SeqCst).is_ok();
                self.boot.store(false, SeqCst);
            } else {
                clear = false;
            }
        }
        let ro = self.round_over.load(SeqCst);
        if ro != HOLD_NONE {
            if level_newer(hold_unpack(ro).0, level) {
                clear = false;
            } else {
                clear &= self.round_over.compare_exchange(ro, HOLD_NONE, SeqCst, SeqCst).is_ok();
            }
        }
        if clear && !self.held() {
            self.lifts.fetch_add(1, SeqCst);
            return true;
        }
        false
    }

    /// Lifts so far (the squad poller drops what it read before a lift).
    pub fn lifts(&self) -> u32 {
        self.lifts.load(SeqCst)
    }

    /// Destructor entries so far (the caches go at each one).
    pub fn teardowns(&self) -> u32 {
        self.teardowns.load(SeqCst)
    }

    /// The bots' game-call section starts on thread `tid` (nonzero), whatever is held: every game call inside it
    /// checks [`Self::held`] after this, so the teardown's [`Self::drain`] sees the section or the call sees the hold
    /// (both sides `SeqCst`). One thread enters it (the server player update's); a nested entry on that thread (a
    /// game call re-entering the update) only deepens it, the outermost one keeps the section (review
    /// REVIEW-SP5 NIT5).
    pub fn enter_calls(&self, tid: u32) {
        if self.depth.fetch_add(1, SeqCst) == 0 {
            let seq = hold_unpack(self.calls.load(SeqCst)).0.wrapping_add(1);
            self.calls.store(hold_pack(seq, tid), SeqCst);
        }
    }

    /// The bots' game-call section (one level of it) ended.
    pub fn leave_calls(&self) {
        let before = self.depth.try_update(SeqCst, SeqCst, |d| d.checked_sub(1));
        if before == Ok(1) {
            let seq = hold_unpack(self.calls.load(SeqCst)).0;
            self.calls.store(hold_pack(seq, 0), SeqCst);
        }
    }

    /// Server thread: the seconds held when a reminder is due ([`HOLD_REMIND_S`]); the clock restarts each hold.
    pub fn remind_due(&self, now: f32) -> Option<f32> {
        if !self.held() {
            self.held_since.store(f32::NAN.to_bits(), SeqCst);
            return None;
        }
        let since = f32::from_bits(self.held_since.load(SeqCst));
        if since.is_nan() {
            self.held_since.store(now.to_bits(), SeqCst);
            self.reminded.store(now.to_bits(), SeqCst);
            return None;
        }
        if now - f32::from_bits(self.reminded.load(SeqCst)) >= HOLD_REMIND_S {
            self.reminded.store(now.to_bits(), SeqCst);
            return Some(now - since);
        }
        None
    }

    /// The level-live marker for `level` (once per generation, `live` and nothing held): `true` to log it.
    pub fn mark_live(&self, level: LevelGen, live: bool) -> bool {
        live && !self.held() && self.marked.swap(level as u64, SeqCst) != level as u64
    }

    /// Whether the marker was given for `level`.
    pub fn marked_on(&self, level: LevelGen) -> bool {
        self.marked.load(SeqCst) == level as u64
    }
}

/// "The body is inside the engine's spawn call" for the SEH-guarded spawn (EXIT-CRASH-FIX-2): a static atomic depth,
/// so the stores before and after the call are observable writes the optimiser cannot merge or drop (a plain local
/// the callee cannot see could lose its store), and the mark survives the non-local exit of a fault. Each guarded
/// body reads the depth before it ([`Self::depth`]) and compares after it ([`Self::ended_inside`], which puts the
/// depth back), so a nested spawn (none is known: the spawn path runs on the server thread from the player update)
/// neither clears nor fakes the outer call's mark (review EXIT-CRASH-FIX-2b N1).
#[derive(Debug, Default)]
pub struct SpawnCallMark(std::sync::atomic::AtomicU32);

impl SpawnCallMark {
    /// A clear mark (usable in a `static`).
    pub const fn new() -> Self {
        Self(std::sync::atomic::AtomicU32::new(0))
    }

    /// The depth before a guarded body.
    pub fn depth(&self) -> u32 {
        self.0.load(std::sync::atomic::Ordering::SeqCst)
    }

    /// Just before the engine call.
    pub fn enter(&self) {
        self.0.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
    }

    /// Just after the engine call returned normally.
    pub fn leave(&self) {
        let _ = self.0.try_update(
            std::sync::atomic::Ordering::SeqCst,
            std::sync::atomic::Ordering::SeqCst,
            |d| Some(d.saturating_sub(1)),
        );
    }

    /// After the guarded body that began at depth `before`: whether it ended inside the call (a fault there left
    /// the depth above `before`); the depth is put back to `before`.
    pub fn ended_inside(&self, before: u32) -> bool {
        self.0.swap(before, std::sync::atomic::Ordering::SeqCst) > before
    }

    /// Clear the mark (a new session).
    pub fn reset(&self) {
        self.0.store(0, std::sync::atomic::Ordering::SeqCst);
    }
}

/// What the host shows of the bots' squad commands in the active era (task BOT-14, the user's decision B1 and the
/// coordinator's note on BF1943): the era and the player's [`CommandDisplay`] decide. The bots behave the same
/// whatever this says; a hidden order, spot or request still happens inside nemesis.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct CommandProfile {
    /// A bot leader's order is placed in the game (the squad's HUD shows it, the game's order scoring applies).
    pub game_orders: bool,
    /// A bot's spot is placed in the game (a spot marker for its team).
    pub spots: bool,
    /// A bot's requests and answers are voiced to the players (the commo rose's requests).
    pub requests: bool,
}

impl CommandProfile {
    /// Everything shown: BFBC2 and Vietnam (their original), or the BFBC2-style choice.
    pub const ALL: Self = Self {
        game_orders: true,
        spots: true,
        requests: true,
    };
    /// Nothing shown: BFBC1 and BF1943 Faithful (the bots still order, spot and request inside nemesis).
    pub const NONE: Self = Self {
        game_orders: false,
        spots: false,
        requests: false,
    };

    /// The profile of `mode` (None: no era known, BFBC2's) under `display`. Faithful shows nothing in BFBC1 and in
    /// BF1943 Vanilla (the user's ruling of 2026-12-07: orders, spots and requests still work, unseen; before, BF1943
    /// Faithful placed orders and spots in the game).
    pub fn for_era(mode: Option<opfor_vfs::ModeId>, display: CommandDisplay) -> Self {
        use opfor_vfs::ModeId;
        match (mode, display) {
            (None | Some(ModeId::Bfbc2 | ModeId::Vietnam), _) | (_, CommandDisplay::Bfbc2Style) => Self::ALL,
            (Some(ModeId::Bfbc1 | ModeId::Bf1943), CommandDisplay::Faithful) => Self::NONE,
        }
    }

    /// The profile of `mode` under the player's saved choices.
    pub fn for_settings(mode: Option<opfor_vfs::ModeId>, settings: &opfor_vfs::CommandSettings) -> Self {
        let display = mode.map_or(CommandDisplay::Bfbc2Style, |m| settings.display_for(m));
        Self::for_era(mode, display)
    }
}

/// One controllable's spot state (BOT-RE2 R4).
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct SpotState {
    pub kind: u32,
    /// The spotter's weak-reference word (resolved against the polled players).
    pub spotter_ref: u32,
    pub seconds_left: f32,
}

impl SpotState {
    /// Shown to the spotter's team now: a passive or active spot with time left.
    pub fn shown(&self) -> bool {
        matches!(self.kind, 1 | 2) && self.seconds_left > 0.0
    }
}

/// Reads a controllable's spot state.
pub fn read_spot_state(mem: &dyn GameMemory, controllable: usize) -> Option<SpotState> {
    let kind = mem.read_u32(controllable + CONTROLLABLE_SPOT_KIND_OFFSET)?;
    let cell = mem.read_u32(controllable + CONTROLLABLE_SPOTTER_OFFSET).unwrap_or(0);
    let spotter_ref = if cell == 0 {
        0
    } else {
        mem.read_u32(cell as usize).unwrap_or(0)
    };
    let seconds_left = f32::from_bits(mem.read_u32(controllable + CONTROLLABLE_SPOT_SECONDS_OFFSET)?);
    Some(SpotState {
        kind,
        spotter_ref,
        seconds_left,
    })
}

/// One polled player.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub struct PolledPlayer {
    pub player: usize,
    pub fields: PlayerSquadFields,
    pub order: Option<MemberOrder>,
    pub human: bool,
}

/// A squad order the game shows, resolved to a zone.
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct ObservedOrder {
    pub team: u16,
    pub squad: u8,
    /// The squad's leader (only a leader orders a squad; the game enforces it, nemesis checks it again).
    pub leader: u32,
    pub zone: u32,
    pub pos_fb: [f32; 3],
    pub kind: OrderKind,
    pub seq: u32,
}

/// What [`SquadPoller::execute`] did with one action.
#[derive(Copy, Clone, PartialEq, Debug)]
pub enum Executed {
    Joined {
        pid: u32,
        squad: u8,
        ok: bool,
    },
    MadeLeader {
        pid: u32,
        squad: u8,
        ok: bool,
    },
    /// A bot leader's order: `shown` is the profile's choice; `placed` whether the game took it; `why` the
    /// reason it was not (`display`, `not_leader`, `human`, `no_target`, `call_failed`) or `placed`.
    Order {
        pid: u32,
        squad: u8,
        zone: u32,
        attack: bool,
        shown: bool,
        placed: bool,
        why: &'static str,
    },
    /// A bot's spot of an enemy player: `shown` is the profile's choice, `ok` whether the game marked it.
    Spot {
        pid: u32,
        target: u32,
        shown: bool,
        ok: bool,
    },
    /// A bot's request (`ack` false) or its claim of one (`ack` true; `pid` the responder, `other` the requester).
    /// Requests are not voiced yet (no game path: BOT-RE2 R2's request message is client-side), so `shown` stays
    /// false until it is.
    Request {
        pid: u32,
        other: u32,
        kind: RequestKind,
        ack: bool,
        shown: bool,
    },
    /// The player is not known (left, or not polled yet).
    UnknownPlayer {
        pid: u32,
    },
}

/// An order target registered by the capture point scan: its zone, position and the level generation it was read
/// on (round STALE-PTR-1).
#[derive(Copy, Clone, PartialEq, Debug)]
pub struct OrderTarget {
    pub zone: u32,
    pub pos_fb: [f32; 3],
    pub level: LevelGen,
}

/// Whether a listed bot is gone (round STALE-PTR-1): its address is no longer in the manager's players, or it is
/// there as another player (the freed bot's memory reused by a new level's player: the pid read there now, `pid_now`,
/// is not the bot's; an unreadable one counts as gone too).
#[must_use]
pub fn bot_gone(listed_by_manager: bool, bot_pid: u32, pid_now: Option<u32>) -> bool {
    !listed_by_manager || pid_now != Some(bot_pid)
}

/// Whether generation `a` is newer than `b` (wrapping: a u32 generation never runs 2^31 levels ahead).
#[must_use]
pub const fn level_newer(a: LevelGen, b: LevelGen) -> bool {
    (a.wrapping_sub(b) as i32) > 0
}

/// Keeps each player's squad fields between polls, turns them into nemesis observations, finds new squad orders,
/// and carries out nemesis's squad actions.
///
/// Round STALE-PTR-1: everything it keeps (players, order targets, order sequences) belongs to ONE level generation
/// ([`SquadPoller::on_level`]). A new generation drops it all before any use, because the engine frees a level's
/// entities and players with the level: a capture point kept from level 1 was handed to the order handler 0x659400
/// on level 2 (HANG-REPRO-1: first-chance AV at 0x00FFE857, then a fatal call through 0x00561140 or a spin at
/// 0x0054C312 on the server thread). A target is used only when it was registered on the poller's generation, and
/// one failed order call stops orders for the rest of that level load (the faulted handler has already half-written
/// game state; SEH hides the fault, it does not undo it). The stop and the order sequences follow the level load, not
/// the generation, which also moves at round ends and stats finalizes (round REVIEW-SP1 SF1).
#[derive(Clone, Default, Debug)]
pub struct SquadPoller {
    /// The level generation `players` and `targets` belong to.
    level: LevelGen,
    /// The level load `seen_seq` and the order stop belong to (round REVIEW-SP1 SF1: the generation also moves at
    /// every round end and stats finalize, a human respawn included, without a new level; those must neither lift
    /// an order stop nor re-report the squads' orders).
    load: u32,
    players: BTreeMap<u32, PolledPlayer>,
    /// Order target references -> zone, position and the generation they were read on.
    targets: BTreeMap<u32, OrderTarget>,
    /// The newest order sequence handed on per (team, squad).
    seen_seq: BTreeMap<(u16, u8), u32>,
    /// Players observed since the last [`SquadPoller::end_poll`].
    fresh: std::collections::BTreeSet<u32>,
    /// A call to the order handler failed on this level load: no more orders until the next one.
    orders_stopped: bool,
    /// The stop is still to be logged (once, [`SquadPoller::take_orders_stopped`]).
    stop_unlogged: bool,
    /// Target scans run on this generation ([`SquadPoller::wants_target_scan`]).
    target_scans: u32,
    /// A whole poll period ran since the last reset: `players` is the full roster again (round REVIEW-SP1 N3).
    roster_complete: bool,
}

/// Target scans a generation gets while it has no targets (one per squad sync, about 1 s each; 2 min covers a slow
/// level load): Squad Deathmatch and modes without capture points stop asking after these.
pub const MAX_TARGET_SCANS: u32 = 120;

impl SquadPoller {
    pub fn new() -> Self {
        Self::default()
    }

    /// Moves the poller to level generation `level` of level load `load` (round STALE-PTR-1; `load` is the server's
    /// level load count, or the generation itself where the load hook is missing). A different generation drops every
    /// player and order target of the old one (`true` when it did); a different load also drops the order sequences
    /// and lifts an order stop. A generation bump within one load (round end, stats finalize, a human respawn) keeps
    /// them (round REVIEW-SP1 SF1). Call it with the current values before any observe / execute / scan of a server
    /// frame.
    pub fn on_level(&mut self, level: LevelGen, load: u32) -> bool {
        if load != self.load {
            *self = Self {
                level,
                load,
                ..Self::default()
            };
            return true;
        }
        if level == self.level {
            return false;
        }
        self.level = level;
        self.players.clear();
        self.fresh.clear();
        self.targets.clear();
        self.target_scans = 0;
        self.roster_complete = false;
        true
    }

    /// Whether `players` holds the full roster: a whole poll period ([`SquadPoller::end_poll`]) ran since the last
    /// reset. Right after one it holds only the players observed since, and a squad sync on that would read the
    /// missing ones as gone (round REVIEW-SP1 N3).
    pub fn roster_complete(&self) -> bool {
        self.roster_complete
    }

    /// The level generation the poller holds.
    pub fn level(&self) -> LevelGen {
        self.level
    }

    /// Drops every order target and restarts the target scans (round STALE-PTR-2: at each lift of the level hold,
    /// so no target read before or during a hold is used after it).
    pub fn drop_targets(&mut self) {
        self.targets.clear();
        self.target_scans = 0;
    }

    /// Whether a capture point scan should register targets now: no target on this generation yet and fewer than
    /// [`MAX_TARGET_SCANS`] scans run on it. Counts the scan.
    pub fn wants_target_scan(&mut self) -> bool {
        if !self.targets.is_empty() || self.target_scans >= MAX_TARGET_SCANS {
            return false;
        }
        self.target_scans += 1;
        true
    }

    /// Whether orders are stopped on this level load (a failed order call).
    pub fn orders_stopped(&self) -> bool {
        self.orders_stopped
    }

    /// `true` once after orders were stopped on this generation (the caller logs it once).
    pub fn take_orders_stopped(&mut self) -> bool {
        std::mem::take(&mut self.stop_unlogged)
    }

    /// Reads one player's fields (once per server frame per player is plenty; it is cheap).
    pub fn observe(&mut self, mem: &dyn GameMemory, player: usize, pid: u32, human: bool) {
        let Some(fields) = read_squad_fields(mem, player) else {
            return;
        };
        let order = read_member_order(mem, player);
        self.players.insert(
            pid,
            PolledPlayer {
                player,
                fields,
                order,
                human,
            },
        );
        self.fresh.insert(pid);
    }

    /// Ends a poll period: players not observed since the last call left the server and are dropped.
    pub fn end_poll(&mut self) {
        let fresh = std::mem::take(&mut self.fresh);
        self.players.retain(|pid, _| fresh.contains(pid));
        self.roster_complete = true;
    }

    /// Forgets a player that left the server at once (round BOT-JOIN-1; its pid may be reused before the next poll).
    pub fn forget(&mut self, pid: u32) {
        self.players.remove(&pid);
        self.fresh.remove(&pid);
    }

    /// Registers an order target: a capture point (or M-COM) entity and its zone, read on generation `level`. A newer
    /// generation moves the poller to it first ([`SquadPoller::on_level`]); an older one is refused (`false`): the
    /// entity may already be freed.
    pub fn set_target(&mut self, entity: u32, zone: u32, pos_fb: [f32; 3], level: LevelGen) -> bool {
        if level_newer(level, self.level) {
            self.on_level(level, self.load);
        } else if level != self.level {
            return false;
        }
        self.targets.insert(entity, OrderTarget { zone, pos_fb, level });
        true
    }

    /// A registered target of this generation.
    fn target(&self, entity: u32) -> Option<(u32, [f32; 3])> {
        self.targets
            .get(&entity)
            .filter(|t| t.level == self.level)
            .map(|t| (t.zone, t.pos_fb))
    }

    /// The zone an order target names. `+0xB8C` points at a weak-reference cell whose word is the target object
    /// plus 4 (0x659400 compares `*(*(+0xB8C)) - 4` with the order target, round BOT-11-14); the reference itself
    /// and the cell's word unchanged are accepted too.
    pub fn resolve_target(&self, mem: &dyn GameMemory, target: u32) -> Option<(u32, [f32; 3])> {
        if target == 0 {
            return None;
        }
        self.target(target).or_else(|| {
            let inner = mem.read_u32(target as usize)?;
            self.target(inner.wrapping_sub(4)).or_else(|| self.target(inner))
        })
    }

    /// The order target object of `zone` (the lowest entity of that zone registered on this generation).
    pub fn zone_target(&self, zone: u32) -> Option<u32> {
        self.targets
            .iter()
            .find(|(_, t)| t.zone == zone && t.level == self.level)
            .map(|(&e, _)| e)
    }

    /// The polled player a weak-reference word points into ([`PLAYER_REF_OFFSETS`]).
    pub fn player_by_ref(&self, word: u32) -> Option<u32> {
        if word == 0 {
            return None;
        }
        let w = word as usize;
        self.players.iter().find_map(|(&pid, p)| {
            PLAYER_REF_OFFSETS
                .iter()
                .any(|&o| p.player.wrapping_add(o) == w)
                .then_some(pid)
        })
    }

    /// The spots the game shows now, as (the team that sees it, the spotted player's id): every polled player's
    /// controllables (`controllables_of`, live: player vtable +0x2C / +0x30) are read for a shown spot; the team is
    /// the spotter's, else (an unresolved spotter) the other team when only two teams play.
    pub fn spots_shown(&self, mem: &dyn GameMemory, controllables_of: impl Fn(usize) -> [usize; 2]) -> Vec<(u16, u32)> {
        let teams: std::collections::BTreeSet<u16> = self.players.values().filter_map(|p| p.fields.team).collect();
        let mut out = Vec::new();
        for (&pid, p) in &self.players {
            let Some(my_team) = p.fields.team else {
                continue;
            };
            let mut seen = None;
            for c in controllables_of(p.player) {
                if c == 0 {
                    continue;
                }
                let Some(st) = read_spot_state(mem, c).filter(SpotState::shown) else {
                    continue;
                };
                let by_spotter = self
                    .player_by_ref(st.spotter_ref)
                    .and_then(|s| self.players.get(&s))
                    .and_then(|s| s.fields.team)
                    .filter(|&t| t != my_team);
                let team = by_spotter.or_else(|| {
                    (teams.len() == 2)
                        .then(|| teams.iter().copied().find(|&t| t != my_team))
                        .flatten()
                });
                if let Some(t) = team {
                    seen = Some(t);
                    break;
                }
            }
            if let Some(t) = seen {
                out.push((t, pid));
            }
        }
        out
    }

    /// Every polled player in a team as a nemesis observation; `agent_of` maps a bot's player id to its agent.
    pub fn observations(&self, agent_of: impl Fn(u32) -> Option<u32>) -> Vec<MemberObservation> {
        self.players
            .iter()
            .filter_map(|(&pid, p)| {
                let team = p.fields.team?;
                Some(MemberObservation {
                    member: MemberId(pid),
                    team: FactionId(team),
                    squad: p.fields.squad,
                    is_leader: p.fields.leader,
                    human: p.human,
                    agent: if p.human {
                        None
                    } else {
                        agent_of(pid).map(|a| AgentId::new(a, 0))
                    },
                })
            })
            .collect()
    }

    /// The squad orders newer than the last poll, resolved to zones (unresolved targets are skipped).
    pub fn new_orders(&mut self, mem: &dyn GameMemory) -> Vec<ObservedOrder> {
        let mut by_squad: BTreeMap<(u16, u8), (Vec<MemberOrder>, Option<u32>)> = BTreeMap::new();
        for (&pid, p) in &self.players {
            let (Some(team), Some(squad)) = (p.fields.team, p.fields.squad) else {
                continue;
            };
            let e = by_squad.entry((team, squad)).or_default();
            if let Some(o) = p.order {
                e.0.push(o);
            }
            if p.fields.leader {
                e.1 = Some(pid);
            }
        }
        let mut out = Vec::new();
        for ((team, squad), (orders, leader)) in by_squad {
            let (Some(o), Some(leader)) = (squad_order(&orders), leader) else {
                continue;
            };
            if self.seen_seq.get(&(team, squad)).is_some_and(|&s| s >= o.seq) {
                continue;
            }
            let Some((zone, pos_fb)) = self.resolve_target(mem, o.target) else {
                continue;
            };
            self.seen_seq.insert((team, squad), o.seq);
            out.push(ObservedOrder {
                team,
                squad,
                leader,
                zone,
                pos_fb,
                kind: if o.attack { OrderKind::Attack } else { OrderKind::Defend },
                seq: o.seq,
            });
        }
        out
    }

    /// Carries out nemesis's squad actions. Joins and leaders go to the game through `calls`; a bot leader's order
    /// is placed in the game when `profile` shows orders, the leader is a polled bot and the game shows it leading
    /// that squad (B3), and its zone has a target object registered on this generation.
    ///
    /// Round STALE-PTR-1: `level` is the generation now; when the poller does not hold it (a level change since its
    /// last [`SquadPoller::on_level`]) nothing goes to the game (`stale_level`). The first failed order call stops
    /// orders for the rest of the generation (`orders_stopped`).
    pub fn execute(
        &mut self,
        actions: &[SquadAction],
        calls: &mut dyn SquadCalls,
        profile: CommandProfile,
        level: LevelGen,
    ) -> Vec<Executed> {
        let mut out = Vec::new();
        let stale = level != self.level;
        for a in actions {
            match *a {
                SquadAction::Join { member, .. } | SquadAction::MakeLeader { member, .. } if stale => {
                    out.push(Executed::UnknownPlayer { pid: member.0 });
                }
                SquadAction::Join { member, squad, .. } => match self.players.get(&member.0) {
                    Some(p) if !p.human => out.push(Executed::Joined {
                        pid: member.0,
                        squad,
                        ok: calls.join_squad(p.player, squad),
                    }),
                    _ => out.push(Executed::UnknownPlayer { pid: member.0 }),
                },
                SquadAction::MakeLeader { member, squad, .. } => match self.players.get(&member.0) {
                    Some(p) => out.push(Executed::MadeLeader {
                        pid: member.0,
                        squad,
                        ok: calls.make_leader(p.player),
                    }),
                    None => out.push(Executed::UnknownPlayer { pid: member.0 }),
                },
                SquadAction::PlaceOrder {
                    leader,
                    squad,
                    zone: ZoneId(zone),
                    kind,
                    ..
                } => {
                    let shown = profile.game_orders;
                    let (placed, why) = if !shown {
                        (false, "display")
                    } else if stale {
                        (false, "stale_level")
                    } else if self.orders_stopped {
                        (false, "orders_stopped")
                    } else {
                        match self.players.get(&leader.0) {
                            None => (false, "unknown_player"),
                            Some(p) if p.human => (false, "human"),
                            Some(p) if !(p.fields.leader && p.fields.squad == Some(squad)) => (false, "not_leader"),
                            Some(p) => match self.zone_target(zone) {
                                None => (false, "no_target"),
                                Some(t) if calls.place_order(p.player, t as usize) => (true, "placed"),
                                Some(_) => (false, "call_failed"),
                            },
                        }
                    };
                    if why == "call_failed" {
                        self.orders_stopped = true;
                        self.stop_unlogged = true;
                    }
                    out.push(Executed::Order {
                        pid: leader.0,
                        squad,
                        zone,
                        attack: kind == OrderKind::Attack,
                        shown,
                        placed,
                        why,
                    });
                }
            }
        }
        out
    }

    /// Carries out nemesis's communications: a spot is placed in the game when `profile` shows spots and both the
    /// spotter and the enemy are polled players of different teams; requests and claims are only logged (no game
    /// path yet). `pid_of` maps a nemesis agent to its player id.
    pub fn execute_comms(
        &self,
        events: &[CommsEvent],
        calls: &mut dyn SquadCalls,
        profile: CommandProfile,
        pid_of: impl Fn(AgentId) -> Option<u32>,
    ) -> Vec<Executed> {
        let mut out = Vec::new();
        for e in events {
            match *e {
                CommsEvent::Spot { agent, target, .. } => {
                    let Some(pid) = pid_of(agent) else { continue };
                    let target_pid = target.index();
                    let ok = profile.spots
                        && match (self.players.get(&pid), self.players.get(&target_pid)) {
                            (Some(me), Some(them))
                                if !me.human && me.fields.team.is_some() && me.fields.team != them.fields.team =>
                            {
                                calls.spot(me.player, them.player)
                            }
                            _ => false,
                        };
                    out.push(Executed::Spot {
                        pid,
                        target: target_pid,
                        shown: profile.spots,
                        ok,
                    });
                }
                CommsEvent::Request { requester, kind, .. } => out.push(Executed::Request {
                    pid: requester.0,
                    other: requester.0,
                    kind,
                    ack: false,
                    shown: false,
                }),
                CommsEvent::Ack {
                    responder,
                    requester,
                    kind,
                    ..
                } => out.push(Executed::Request {
                    pid: responder.0,
                    other: requester.0,
                    kind,
                    ack: true,
                    shown: false,
                }),
            }
        }
        out
    }
}

/// One `bot_cmd` JSON line for BOT-13's runner (`{"ev":"bot_cmd",...}`).
pub fn bot_cmd_json(e: &Executed, now_s: f32) -> String {
    match *e {
        Executed::Joined { pid, squad, ok } => {
            format!(r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"join","pid":{pid},"squad":{squad},"ok":{ok}}}"#)
        }
        Executed::MadeLeader { pid, squad, ok } => {
            format!(r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"leader","pid":{pid},"squad":{squad},"ok":{ok}}}"#)
        }
        Executed::Order {
            pid,
            squad,
            zone,
            attack,
            shown,
            placed,
            why,
        } => format!(
            r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"order","pid":{pid},"squad":{squad},"zone":{zone},"attack":{attack},"shown":{shown},"placed":{placed},"why":"{why}"}}"#
        ),
        Executed::Spot { pid, target, shown, ok } => format!(
            r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"spot","pid":{pid},"target":{target},"shown":{shown},"ok":{ok}}}"#
        ),
        Executed::Request {
            pid,
            other,
            kind,
            ack,
            shown,
        } => {
            let what = match kind {
                RequestKind::Medic => "medic",
                RequestKind::Ammo => "ammo",
                RequestKind::Repair => "repair",
                RequestKind::Ride => "ride",
                RequestKind::Revive => "revive",
            };
            let ev = if ack { "ack" } else { "request" };
            format!(
                r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"{ev}","pid":{pid},"other":{other},"what":"{what}","shown":{shown}}}"#
            )
        }
        Executed::UnknownPlayer { pid } => {
            format!(r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"unknown_player","pid":{pid}}}"#)
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Synthetic game memory: little-endian bytes by address.
    #[derive(Default)]
    struct Blob {
        bytes: BTreeMap<usize, u8>,
    }

    impl Blob {
        fn put_u32(&mut self, addr: usize, v: u32) {
            for (i, b) in v.to_le_bytes().into_iter().enumerate() {
                self.bytes.insert(addr + i, b);
            }
        }

        fn put_u8(&mut self, addr: usize, v: u8) {
            self.bytes.insert(addr, v);
        }

        /// A server player record at `base`.
        fn player(&mut self, base: usize, team: u32, squad: u32, flags: u32, order: (u32, u32, u8)) {
            self.put_u32(base + PLAYER_TEAM_OFFSET, team);
            self.put_u32(base + PLAYER_SQUAD_OFFSET, squad);
            self.put_u32(base + PLAYER_SQUAD_FLAGS_OFFSET, flags);
            self.put_u32(base + PLAYER_ORDER_TARGET_OFFSET, order.0);
            self.put_u32(base + PLAYER_ORDER_SEQ_OFFSET, order.1);
            self.put_u8(base + PLAYER_ORDER_ATTACK_OFFSET, order.2);
        }
    }

    impl GameMemory for Blob {
        fn read_u32(&self, addr: usize) -> Option<u32> {
            let mut b = [0u8; 4];
            for (i, x) in b.iter_mut().enumerate() {
                *x = *self.bytes.get(&(addr + i))?;
            }
            Some(u32::from_le_bytes(b))
        }

        fn read_u8(&self, addr: usize) -> Option<u8> {
            self.bytes.get(&addr).copied()
        }
    }

    #[derive(Default)]
    struct Recorder {
        joins: Vec<(usize, u8)>,
        leaders: Vec<usize>,
        orders: Vec<(usize, usize)>,
        spots: Vec<(usize, usize)>,
    }

    impl SquadCalls for Recorder {
        fn join_squad(&mut self, player: usize, squad: u8) -> bool {
            self.joins.push((player, squad));
            true
        }

        fn make_leader(&mut self, player: usize) -> bool {
            self.leaders.push(player);
            true
        }

        fn place_order(&mut self, leader: usize, target: usize) -> bool {
            self.orders.push((leader, target));
            true
        }

        fn spot(&mut self, spotter: usize, enemy: usize) -> bool {
            self.spots.push((spotter, enemy));
            true
        }
    }

    const P1: usize = 0x1000_0000;
    const P2: usize = 0x1000_2000;
    const P3: usize = 0x1000_4000;

    #[test]
    fn reads_team_squad_and_leader_flags() {
        let mut m = Blob::default();
        m.player(P1, 2, 5, SQUAD_FLAG_LEADER | SQUAD_FLAG_PRIVATE, (0, 0, 0));
        m.player(P2, 4, NO_SQUAD, SQUAD_FLAG_LEADER, (0, 0, 0));
        m.player(P3, 7, 3, 0, (0, 0, 0));
        assert_eq!(
            read_squad_fields(&m, P1),
            Some(PlayerSquadFields {
                team: Some(2),
                squad: Some(5),
                leader: true,
                private: true
            })
        );
        // Team 4 is a team (Squad Deathmatch); 24 is no squad, so no leader either.
        let f = read_squad_fields(&m, P2).expect("fields");
        assert_eq!((f.team, f.squad, f.leader), (Some(4), None, false));
        // Team 7 is none.
        assert_eq!(read_squad_fields(&m, P3).and_then(|f| f.team), None);
        assert_eq!(read_squad_fields(&m, 0x2000_0000), None);
    }

    #[test]
    fn teams_one_to_four() {
        assert_eq!(
            (0..=5).map(team_from_raw).collect::<Vec<_>>(),
            [None, Some(1), Some(2), Some(3), Some(4), None]
        );
        assert!(is_playing_team(4) && !is_playing_team(5) && !is_playing_team(0));
    }

    #[test]
    fn the_modes_roster_gives_dices_team_sizes() {
        use crate::mode_state::ModeKind;
        assert_eq!(
            mode_roster(Some(ModeKind::SquadDeathmatch), "bc2", 4),
            ModeRoster { teams: 4, per_team: 4 }
        );
        assert_eq!(
            mode_roster(Some(ModeKind::SquadRush), "vietnam", 0),
            ModeRoster { teams: 2, per_team: 4 }
        );
        assert_eq!(
            mode_roster(Some(ModeKind::Rush), "bc1", 0),
            ModeRoster { teams: 2, per_team: 12 }
        );
        assert_eq!(mode_roster(None, "bc2", 0), ModeRoster { teams: 2, per_team: 16 });
    }

    #[test]
    fn the_squad_order_is_the_newest_member_order() {
        let orders = [
            MemberOrder {
                target: 0xAAAA,
                seq: 3,
                attack: true,
            },
            MemberOrder {
                target: 0xBBBB,
                seq: 7,
                attack: false,
            },
            MemberOrder {
                target: 0,
                seq: 9,
                attack: true,
            },
        ];
        assert_eq!(squad_order(&orders).map(|o| o.target), Some(0xBBBB));
        assert_eq!(squad_order(&[]), None);
    }

    #[test]
    fn polls_players_into_nemesis_observations() {
        let mut m = Blob::default();
        m.player(P1, 1, 0, SQUAD_FLAG_LEADER, (0, 0, 0));
        m.player(P2, 1, NO_SQUAD, 0, (0, 0, 0));
        m.player(P3, 3, 2, 0, (0, 0, 0));
        let mut p = SquadPoller::new();
        p.observe(&m, P1, 0, true);
        p.observe(&m, P2, 4, false);
        p.observe(&m, P3, 9, false);
        let obs = p.observations(|pid| (pid == 4).then_some(17));
        assert_eq!(obs.len(), 3);
        // A player not seen again by the end of the next poll period has left.
        p.end_poll();
        p.observe(&m, P1, 0, true);
        p.end_poll();
        assert_eq!(p.observations(|_| None).len(), 1);
        assert_eq!(obs[0].member, MemberId(0));
        assert!(obs[0].human && obs[0].is_leader && obs[0].agent.is_none());
        assert_eq!(obs[1].squad, None);
        assert_eq!(obs[1].agent, Some(AgentId::new(17, 0)));
        assert_eq!(obs[2].team, FactionId(3));
        assert_eq!(obs[2].agent, None, "not registered yet");
    }

    #[test]
    fn finds_new_squad_orders_once_and_resolves_their_targets() {
        let mut m = Blob::default();
        // A weak reference cell at 0x3000_0000 whose word is the capture point entity 0x2000_0000 plus 4 (the
        // game's layout, 0x659400).
        m.put_u32(0x3000_0000, 0x2000_0004);
        m.player(P1, 1, 0, SQUAD_FLAG_LEADER, (0x3000_0000, 5, 1));
        m.player(P2, 1, 0, 0, (0x3000_0000, 5, 1));
        m.player(P3, 2, 1, SQUAD_FLAG_LEADER, (0x2000_0100, 2, 0));
        let mut p = SquadPoller::new();
        p.set_target(0x2000_0000, 3, [1.0, 2.0, 3.0], 0);
        p.set_target(0x2000_0100, 4, [4.0, 5.0, 6.0], 0);
        for (ptr, pid) in [(P1, 1), (P2, 2), (P3, 3)] {
            p.observe(&m, ptr, pid, pid == 1);
        }
        let orders = p.new_orders(&m);
        assert_eq!(orders.len(), 2);
        assert_eq!(
            (
                orders[0].team,
                orders[0].squad,
                orders[0].leader,
                orders[0].zone,
                orders[0].kind,
                orders[0].seq
            ),
            (1, 0, 1, 3, OrderKind::Attack, 5)
        );
        assert_eq!((orders[1].zone, orders[1].kind), (4, OrderKind::Defend));
        assert!(p.new_orders(&m).is_empty(), "handed on once");
        // A newer order on squad 0.
        m.player(P1, 1, 0, SQUAD_FLAG_LEADER, (0x2000_0100, 6, 0));
        p.observe(&m, P1, 1, true);
        let orders = p.new_orders(&m);
        assert_eq!(orders.len(), 1);
        assert_eq!((orders[0].zone, orders[0].seq), (4, 6));
        // An unknown target is skipped.
        m.player(P3, 2, 1, SQUAD_FLAG_LEADER, (0x5000_0000, 9, 1));
        p.observe(&m, P3, 3, false);
        assert!(p.new_orders(&m).is_empty());
    }

    #[test]
    fn carries_out_joins_and_leaders_and_logs_orders_per_display() {
        let mut m = Blob::default();
        m.player(P1, 1, NO_SQUAD, 0, (0, 0, 0));
        m.player(P2, 1, 0, 0, (0, 0, 0));
        let mut p = SquadPoller::new();
        p.observe(&m, P1, 10, false);
        p.observe(&m, P2, 11, true);
        let actions = [
            SquadAction::Join {
                member: MemberId(10),
                team: FactionId(1),
                squad: 0,
            },
            SquadAction::Join {
                member: MemberId(11),
                team: FactionId(1),
                squad: 1,
            },
            SquadAction::MakeLeader {
                member: MemberId(11),
                team: FactionId(1),
                squad: 0,
            },
            SquadAction::PlaceOrder {
                leader: MemberId(10),
                team: FactionId(1),
                squad: 0,
                zone: ZoneId(2),
                position: nemesis_proto::Vec3::ZERO,
                kind: OrderKind::Attack,
            },
            SquadAction::MakeLeader {
                member: MemberId(99),
                team: FactionId(1),
                squad: 0,
            },
        ];
        let mut rec = Recorder::default();
        let done = p.execute(&actions, &mut rec, CommandProfile::NONE, 0);
        assert_eq!(rec.joins, vec![(P1, 0)], "a human is never moved");
        assert_eq!(rec.leaders, vec![P2]);
        assert_eq!(
            done[3],
            Executed::Order {
                pid: 10,
                squad: 0,
                zone: 2,
                attack: true,
                shown: false,
                placed: false,
                why: "display",
            }
        );
        assert!(rec.orders.is_empty(), "Faithful BFBC1: no game order");
        assert_eq!(done[4], Executed::UnknownPlayer { pid: 99 });
        // Shown, but pid 10 does not lead squad 0 in the game (B3: the host checks; the server would not).
        let shown = p.execute(&actions[3..4], &mut Recorder::default(), CommandProfile::ALL, 0);
        assert!(matches!(
            shown[0],
            Executed::Order {
                shown: true,
                placed: false,
                why: "not_leader",
                ..
            }
        ));
        assert_eq!(
            bot_cmd_json(&done[0], 12.0),
            r#"{"ev":"bot_cmd","t":12.0,"kind":"join","pid":10,"squad":0,"ok":true}"#
        );
    }

    #[test]
    fn the_profile_follows_b1_per_era_and_display() {
        use opfor_vfs::ModeId;
        for m in [None, Some(ModeId::Bfbc2), Some(ModeId::Vietnam)] {
            for d in CommandDisplay::ALL {
                assert_eq!(CommandProfile::for_era(m, d), CommandProfile::ALL, "{m:?} {d:?}");
            }
        }
        assert_eq!(
            CommandProfile::for_era(Some(ModeId::Bfbc1), CommandDisplay::Faithful),
            CommandProfile::NONE,
            "BFBC1 Faithful: internal only"
        );
        let bf43 = CommandProfile::for_era(Some(ModeId::Bf1943), CommandDisplay::Faithful);
        assert_eq!(
            bf43,
            CommandProfile::NONE,
            "BF1943 Faithful: internal only (ruling 2026-12-07)"
        );
        for m in [ModeId::Bfbc1, ModeId::Bf1943] {
            assert_eq!(
                CommandProfile::for_era(Some(m), CommandDisplay::Bfbc2Style),
                CommandProfile::ALL
            );
        }
        // The saved choices: the default file shows nothing in BFBC1 or BF1943.
        let s = opfor_vfs::CommandSettings::default();
        assert_eq!(
            CommandProfile::for_settings(Some(ModeId::Bfbc1), &s),
            CommandProfile::NONE
        );
        assert_eq!(CommandProfile::for_settings(Some(ModeId::Bf1943), &s), bf43);
        assert_eq!(CommandProfile::for_settings(None, &s), CommandProfile::ALL);
    }

    #[test]
    fn a_bot_leaders_order_is_placed_on_its_zones_target_when_shown() {
        let mut m = Blob::default();
        m.player(P1, 1, 0, SQUAD_FLAG_LEADER, (0, 0, 0));
        m.player(P2, 1, 1, SQUAD_FLAG_LEADER, (0, 0, 0));
        let mut p = SquadPoller::new();
        p.set_target(0x2000_0000, 2, [0.0; 3], 0);
        p.observe(&m, P1, 10, false);
        p.observe(&m, P2, 11, true);
        let order = |leader: u32, squad: u8, zone: u32| SquadAction::PlaceOrder {
            leader: MemberId(leader),
            team: FactionId(1),
            squad,
            zone: ZoneId(zone),
            position: nemesis_proto::Vec3::ZERO,
            kind: OrderKind::Defend,
        };
        let mut rec = Recorder::default();
        let done = p.execute(
            &[order(10, 0, 2), order(10, 0, 7), order(11, 1, 2), order(10, 1, 2)],
            &mut rec,
            CommandProfile::ALL,
            0,
        );
        let whys: Vec<&str> = done
            .iter()
            .map(|e| match e {
                Executed::Order { why, .. } => *why,
                _ => "?",
            })
            .collect();
        assert_eq!(whys, ["placed", "no_target", "human", "not_leader"]);
        assert_eq!(rec.orders, vec![(P1, 0x2000_0000)]);
        assert_eq!(
            bot_cmd_json(&done[0], 3.0),
            r#"{"ev":"bot_cmd","t":3.0,"kind":"order","pid":10,"squad":0,"zone":2,"attack":false,"shown":true,"placed":true,"why":"placed"}"#
        );
    }

    /// Round STALE-PTR-1 (HANG-REPRO-1): a squad leader's order on level 2 must never reach the order handler with a
    /// level-1 capture point. One leader, a zone-2 order.
    fn stale_ptr_setup(level: LevelGen) -> (Blob, SquadPoller) {
        let mut m = Blob::default();
        m.player(P1, 1, 0, SQUAD_FLAG_LEADER, (0, 0, 0));
        let mut p = SquadPoller::new();
        p.on_level(level, level);
        p.observe(&m, P1, 10, false);
        m.put_u32(0x3000_0000, 0x2000_0004);
        (m, p)
    }

    fn order_zone(zone: u32) -> SquadAction {
        SquadAction::PlaceOrder {
            leader: MemberId(10),
            team: FactionId(1),
            squad: 0,
            zone: ZoneId(zone),
            position: nemesis_proto::Vec3::ZERO,
            kind: OrderKind::Attack,
        }
    }

    fn whys(done: &[Executed]) -> Vec<&'static str> {
        done.iter()
            .map(|e| match e {
                Executed::Order { why, .. } => *why,
                Executed::UnknownPlayer { .. } => "unknown_player",
                _ => "?",
            })
            .collect()
    }

    #[test]
    fn a_new_level_generation_drops_the_old_levels_targets_players_and_sequences() {
        let (m, mut p) = stale_ptr_setup(1);
        assert!(p.set_target(0x2000_0000, 2, [0.0; 3], 1));
        assert_eq!(p.zone_target(2), Some(0x2000_0000));
        assert!(!p.on_level(1, 1), "the same generation keeps everything");
        assert_eq!(p.zone_target(2), Some(0x2000_0000));
        // quit to the menu and host level 2 (Squad Deathmatch: no capture point registers)
        assert!(p.on_level(2, 2));
        assert_eq!(p.level(), 2);
        assert_eq!(
            p.zone_target(2),
            None,
            "a level-1 capture point never names a level-2 zone"
        );
        assert!(p.resolve_target(&m, 0x2000_0000).is_none());
        assert!(
            p.resolve_target(&m, 0x3000_0000).is_none(),
            "nor through a weak-reference cell"
        );
        assert!(p.observations(|_| None).is_empty(), "the level-1 players are gone too");
    }

    #[test]
    fn a_level_2_order_never_reaches_the_handler_with_a_level_1_target() {
        // the HANG-REPRO-1 sequence: Conquest level 1 registers zone 2, level 2 registers none
        let (m, mut p) = stale_ptr_setup(1);
        p.set_target(0x2000_0000, 2, [0.0; 3], 1);
        let mut rec = Recorder::default();
        let done = p.execute(&[order_zone(2)], &mut rec, CommandProfile::ALL, 1);
        assert_eq!(whys(&done), ["placed"]);
        p.on_level(2, 2);
        p.observe(&m, P1, 10, false);
        let mut rec = Recorder::default();
        let done = p.execute(&[order_zone(2)], &mut rec, CommandProfile::ALL, 2);
        assert_eq!(whys(&done), ["no_target"]);
        assert!(rec.orders.is_empty());
        // a Conquest level 2: only its own points are used, never the lowest (stale) entity of the zone
        p.set_target(0x2100_0000, 2, [0.0; 3], 2);
        let done = p.execute(&[order_zone(2)], &mut rec, CommandProfile::ALL, 2);
        assert_eq!(whys(&done), ["placed"]);
        assert_eq!(rec.orders, vec![(P1, 0x2100_0000)]);
    }

    #[test]
    fn a_poller_behind_the_current_generation_sends_nothing_to_the_game() {
        let (_, mut p) = stale_ptr_setup(4);
        p.set_target(0x2000_0000, 2, [0.0; 3], 4);
        let mut rec = Recorder::default();
        let actions = [
            order_zone(2),
            SquadAction::Join {
                member: MemberId(10),
                team: FactionId(1),
                squad: 3,
            },
            SquadAction::MakeLeader {
                member: MemberId(10),
                team: FactionId(1),
                squad: 0,
            },
        ];
        let done = p.execute(&actions, &mut rec, CommandProfile::ALL, 5);
        assert_eq!(whys(&done), ["stale_level", "unknown_player", "unknown_player"]);
        assert!(rec.orders.is_empty() && rec.joins.is_empty() && rec.leaders.is_empty());
    }

    #[test]
    fn targets_read_on_an_older_generation_are_refused_and_newer_ones_move_the_poller() {
        let (_, mut p) = stale_ptr_setup(7);
        assert!(
            !p.set_target(0x2000_0000, 1, [0.0; 3], 6),
            "an older generation's entity may be freed"
        );
        assert_eq!(p.zone_target(1), None);
        assert!(p.set_target(0x2000_0100, 1, [0.0; 3], 8));
        assert_eq!(p.level(), 8);
        assert_eq!(p.zone_target(1), Some(0x2000_0100));
        // the generation wraps without a false "older"
        let mut q = SquadPoller::new();
        q.on_level(u32::MAX, u32::MAX);
        assert!(q.set_target(0x2000_0000, 1, [0.0; 3], 0));
        assert_eq!(q.level(), 0);
        assert!(level_newer(1, u32::MAX) && !level_newer(u32::MAX, 1));
    }

    struct FailingOrders(usize);

    impl SquadCalls for FailingOrders {
        fn join_squad(&mut self, _: usize, _: u8) -> bool {
            true
        }
        fn make_leader(&mut self, _: usize) -> bool {
            true
        }
        fn place_order(&mut self, _: usize, _: usize) -> bool {
            self.0 += 1;
            false
        }
        fn spot(&mut self, _: usize, _: usize) -> bool {
            true
        }
    }

    #[test]
    fn a_failed_order_call_stops_orders_for_the_rest_of_the_generation_and_is_logged_once() {
        let (m, mut p) = stale_ptr_setup(3);
        p.set_target(0x2000_0000, 2, [0.0; 3], 3);
        let mut calls = FailingOrders(0);
        let done = p.execute(&[order_zone(2), order_zone(2)], &mut calls, CommandProfile::ALL, 3);
        assert_eq!(whys(&done), ["call_failed", "orders_stopped"]);
        assert_eq!(calls.0, 1, "the faulted handler is never called again on this level");
        assert!(p.orders_stopped());
        assert!(p.take_orders_stopped());
        assert!(!p.take_orders_stopped(), "logged once");
        let done = p.execute(&[order_zone(2)], &mut calls, CommandProfile::ALL, 3);
        assert_eq!(whys(&done), ["orders_stopped"]);
        assert_eq!(calls.0, 1);
        // the next level starts with orders on
        p.on_level(4, 4);
        p.observe(&m, P1, 10, false);
        p.set_target(0x2100_0000, 2, [0.0; 3], 4);
        let mut rec = Recorder::default();
        assert_eq!(
            whys(&p.execute(&[order_zone(2)], &mut rec, CommandProfile::ALL, 4)),
            ["placed"]
        );
    }

    #[test]
    fn a_generation_bump_without_a_level_load_keeps_the_order_stop_and_the_sequences() {
        // REVIEW-SP1 SF1: a human's respawn (stats finalize) or a round end bumps the generation on the same level
        let (m, mut p) = stale_ptr_setup(3);
        p.set_target(0x2000_0000, 2, [0.0; 3], 3);
        let mut calls = FailingOrders(0);
        assert_eq!(
            whys(&p.execute(&[order_zone(2)], &mut calls, CommandProfile::ALL, 3)),
            ["call_failed"]
        );
        p.seen_seq.insert((1, 0), 9);
        assert!(p.on_level(4, 3), "the respawn bump drops the pointers");
        assert_eq!(p.zone_target(2), None);
        assert!(p.observations(|_| None).is_empty());
        assert!(
            p.orders_stopped(),
            "the faulted handler stays off for the rest of the level"
        );
        assert_eq!(
            p.seen_seq.get(&(1, 0)),
            Some(&9),
            "orders already seen are not reported again"
        );
        p.observe(&m, P1, 10, false);
        p.set_target(0x2000_0000, 2, [0.0; 3], 4);
        assert_eq!(
            whys(&p.execute(&[order_zone(2)], &mut calls, CommandProfile::ALL, 4)),
            ["orders_stopped"]
        );
        assert_eq!(calls.0, 1);
        // the next level load lifts the stop and forgets the sequences
        assert!(p.on_level(5, 4));
        assert!(!p.orders_stopped());
        assert!(p.seen_seq.is_empty());
        // a load with the same generation (the holder fallback's key is the generation itself) resets too
        p.seen_seq.insert((1, 0), 2);
        assert!(p.on_level(5, 5));
        assert!(p.seen_seq.is_empty());
    }

    #[test]
    fn targets_stamped_with_the_generation_read_before_a_scan_are_refused_after_a_bump_during_it() {
        // REVIEW-SP1 SF3: discovery reads the generation once, before walking the points. A bump (round end) during
        // the walk moves the poller on; the walk's points keep the older stamp and are refused, never taken as new.
        let (_, mut p) = stale_ptr_setup(5);
        let read_gen = p.level();
        assert!(p.set_target(0x2000_0000, 1, [0.0; 3], read_gen));
        p.on_level(6, 5); // the bump lands mid-walk
        assert!(!p.set_target(0x2000_0100, 2, [0.0; 3], read_gen));
        assert_eq!(p.zone_target(1), None);
        assert_eq!(p.zone_target(2), None);
        assert!(p.wants_target_scan(), "the new generation scans again");
    }

    #[test]
    fn the_roster_is_complete_only_after_a_whole_poll_period_since_a_reset() {
        // REVIEW-SP1 N3: the squad sync skips the period a reset fell in
        let (m, mut p) = stale_ptr_setup(1);
        assert!(!p.roster_complete());
        p.end_poll();
        assert!(p.roster_complete());
        p.on_level(2, 1);
        assert!(!p.roster_complete());
        p.observe(&m, P1, 10, false);
        p.end_poll();
        assert!(p.roster_complete());
        assert!(!p.on_level(2, 1));
        assert!(p.roster_complete(), "no reset, no wait");
    }

    #[test]
    fn a_bot_is_gone_when_its_address_left_or_holds_another_player() {
        assert!(!bot_gone(true, 7, Some(7)), "still the bot");
        assert!(bot_gone(false, 7, Some(7)), "freed with the level");
        assert!(bot_gone(true, 7, Some(12)), "the address is a new level's player now");
        assert!(bot_gone(true, 7, None), "unreadable");
    }

    #[test]
    fn target_scans_stop_once_a_generation_has_targets_or_after_the_cap() {
        let (_, mut p) = stale_ptr_setup(1);
        for _ in 0..MAX_TARGET_SCANS {
            assert!(p.wants_target_scan());
        }
        assert!(!p.wants_target_scan(), "Squad Deathmatch: no endless scans");
        p.on_level(2, 2);
        assert!(p.wants_target_scan(), "a new generation scans again");
        p.set_target(0x2000_0000, 1, [0.0; 3], 2);
        assert!(!p.wants_target_scan());
    }

    #[test]
    fn spots_are_placed_on_enemies_only_when_shown_and_requests_are_logged() {
        use nemesis_proto::EntityId;
        let mut m = Blob::default();
        m.player(P1, 1, 0, 0, (0, 0, 0));
        m.player(P2, 2, 0, 0, (0, 0, 0));
        m.player(P3, 1, 0, 0, (0, 0, 0));
        let mut p = SquadPoller::new();
        for (ptr, pid) in [(P1, 1), (P2, 2), (P3, 3)] {
            p.observe(&m, ptr, pid, false);
        }
        let spot = |agent: u32, target: u32| CommsEvent::Spot {
            agent: AgentId::new(agent, 0),
            faction: FactionId(1),
            target: EntityId::new(target, 0),
        };
        let events = [
            spot(1, 2),
            spot(1, 3),
            CommsEvent::Ack {
                faction: FactionId(1),
                id: nemesis_ai::RequestId(4),
                responder: MemberId(3),
                requester: MemberId(1),
                kind: RequestKind::Medic,
            },
        ];
        let pid_of = |a: AgentId| Some(a.index());
        let mut rec = Recorder::default();
        let done = p.execute_comms(&events, &mut rec, CommandProfile::ALL, pid_of);
        assert_eq!(rec.spots, vec![(P1, P2)], "a teammate is never spotted");
        assert!(matches!(done[0], Executed::Spot { ok: true, .. }));
        assert!(matches!(done[1], Executed::Spot { ok: false, .. }));
        assert_eq!(
            bot_cmd_json(&done[2], 1.0),
            r#"{"ev":"bot_cmd","t":1.0,"kind":"ack","pid":3,"other":1,"what":"medic","shown":false}"#
        );
        let mut hidden = Recorder::default();
        let done = p.execute_comms(&events[..1], &mut hidden, CommandProfile::NONE, pid_of);
        assert!(hidden.spots.is_empty(), "Faithful BFBC1: no spot marker");
        assert_eq!(
            done[0],
            Executed::Spot {
                pid: 1,
                target: 2,
                shown: false,
                ok: false
            }
        );
    }

    #[test]
    fn spots_the_game_shows_are_read_with_the_spotters_team() {
        let mut m = Blob::default();
        m.player(P1, 1, 0, 0, (0, 0, 0));
        m.player(P2, 2, 0, 0, (0, 0, 0));
        m.player(P3, 3, 0, 0, (0, 0, 0));
        // P2's soldier is actively spotted by P3 (the reference word points at P3 + 0xC18), 4.5 s left; P1's
        // soldier has an expired spot; P3 has no controllable.
        let soldier = |p: usize| p + 0x10_0000;
        m.put_u32(soldier(P2) + CONTROLLABLE_SPOT_KIND_OFFSET, SPOT_KIND_ACTIVE);
        m.put_u32(soldier(P2) + CONTROLLABLE_SPOTTER_OFFSET, 0x4000_0000);
        m.put_u32(0x4000_0000, (P3 + 0xC18) as u32);
        m.put_u32(soldier(P2) + CONTROLLABLE_SPOT_SECONDS_OFFSET, 4.5f32.to_bits());
        m.put_u32(soldier(P1) + CONTROLLABLE_SPOT_KIND_OFFSET, SPOT_KIND_ACTIVE);
        m.put_u32(soldier(P1) + CONTROLLABLE_SPOTTER_OFFSET, 0);
        m.put_u32(soldier(P1) + CONTROLLABLE_SPOT_SECONDS_OFFSET, 0f32.to_bits());
        let mut p = SquadPoller::new();
        for (ptr, pid) in [(P1, 1), (P2, 2), (P3, 3)] {
            p.observe(&m, ptr, pid, false);
        }
        let ctrl = |player: usize| {
            if player == P3 { [0, 0] } else { [soldier(player), 0] }
        };
        assert_eq!(p.spots_shown(&m, ctrl), vec![(3, 2)]);
        // Two teams only, and an unresolved spotter: the other team sees it.
        let mut two = SquadPoller::new();
        for (ptr, pid) in [(P1, 1), (P2, 2)] {
            two.observe(&m, ptr, pid, false);
        }
        m.put_u32(0x4000_0000, 0x7777_0000);
        assert_eq!(two.spots_shown(&m, ctrl), vec![(1, 2)]);
    }

    #[test]
    fn bot_kits_stay_inside_the_eras_kit_set() {
        // BOT-10: BF1943 Vanilla has 3 kits a side; index 3 never comes out.
        for preferred in 0..16 {
            assert!(clamp_kit_index(preferred, 3) < 3);
            assert!(clamp_kit_index(preferred, 4) < 4);
        }
        assert_eq!(clamp_kit_index(3, 3), 0);
        assert_eq!(clamp_kit_index(2, 3), 2);
        assert_eq!(clamp_kit_index(3, 4), 3);
        assert_eq!(clamp_kit_index(3, 0), 3, "unknown count: BFBC2's 4");
        assert_eq!(clamp_kit_index(9, 9), 4, "never more than MAX_KITS (5) kits");
    }

    #[test]
    fn team_kit_index_stays_inside_the_live_kit_list() {
        // BFBC2: 4 kits in the era and in the team's TeamData: the same index as the era clamp alone.
        for preferred in 0..16 {
            assert_eq!(
                team_kit_index(preferred, 4, Some(4)),
                Some(clamp_kit_index(preferred, 4))
            );
            assert_eq!(
                team_kit_index(preferred, 4, None),
                Some(clamp_kit_index(preferred, 4)),
                "unreadable count: the era clamp, as before"
            );
        }
        // A team listing fewer kits than the era's set never gets an index past its list.
        for preferred in 0..16 {
            for live in 1..=5u32 {
                let k = team_kit_index(preferred, 5, Some(live)).expect("a kit");
                assert!(k < live, "preferred {preferred} live {live} -> {k}");
            }
        }
        assert_eq!(team_kit_index(2, 3, Some(3)), Some(2));
        assert_eq!(team_kit_index(1, 5, Some(1)), Some(0));
        assert_eq!(team_kit_index(0, 3, Some(0)), None, "a team with no kits");
    }

    #[test]
    fn spawn_skips_are_logged_once_per_change() {
        assert!(should_log_skip(None, SpawnSkip::NoHolder));
        assert!(!should_log_skip(Some(SpawnSkip::NoHolder), SpawnSkip::NoHolder));
        assert!(should_log_skip(Some(SpawnSkip::NoHolder), SpawnSkip::SpawnRefused));
    }

    /// Level generations and a spawn holder for the gate tests; the holder is the same on every level (an address
    /// reuse) on purpose.
    const G1: LevelGen = 1;
    const G2: LevelGen = 2;
    const G3: LevelGen = 3;
    const H: usize = 0x2B00_0040;
    const WAIT: GateDecision = GateDecision::Wait {
        first: false,
        remind: false,
    };
    const FIRST: GateDecision = GateDecision::Wait {
        first: true,
        remind: false,
    };
    const fn joined(team: u32) -> GateDecision {
        GateDecision::Go {
            opened: Some(GateOpen::HumanJoined(team)),
        }
    }
    const GO: GateDecision = GateDecision::Go { opened: None };
    /// A human read with a fresh join on the level (team 0 is never "joined").
    fn joined_read(team: u32) -> Option<HumanRead> {
        Some(HumanRead {
            team,
            fresh: team != 0,
            alive: false,
        })
    }
    /// A human read whose team was kept from an earlier level (no fresh join here).
    fn carried_read(team: u32) -> Option<HumanRead> {
        Some(HumanRead {
            team,
            fresh: false,
            alive: false,
        })
    }
    /// The runtime's two stores for the human, as the server player update and the level bump write them.
    #[derive(Clone, Copy)]
    struct Human {
        team: u64,
        flags: u64,
        soldier: u64,
        /// The bump's record ([`GenStart`]).
        start: GenStart,
        /// The spawn holder as the gate reads it (the tests pass the same value to `decide`).
        holder: usize,
    }
    impl Human {
        fn new() -> Self {
            Self {
                team: pack_human_team(0, u32::MAX),
                flags: 0,
                soldier: 0,
                start: GenStart::default(),
                holder: H,
            }
        }
        /// The server level load's bump (0x00574FB0).
        fn bump(&mut self, level: LevelGen) {
            self.bump_as(level, true);
        }
        /// A round end's bump (no level load).
        fn bump_round_end(&mut self, level: LevelGen) {
            self.bump_as(level, false);
        }
        fn bump_as(&mut self, level: LevelGen, level_load: bool) {
            self.start = GenStart::new(level, self.holder as u32, self.soldier as u32, level_load);
            self.team = pack_human_team(level, u32::MAX);
        }
        /// A read with no soldier pointer (never a new soldier).
        fn update(&mut self, level: LevelGen, raw: u32, alive: bool) {
            self.team = pack_human_team(level, raw);
            self.flags = observe_human(self.flags, level, raw, alive, false);
        }
        /// A read as the server player update makes it: the soldier pointer (0 = none, not alive) as well.
        fn update_soldier(&mut self, level: LevelGen, raw: u32, soldier: u32) {
            let (s, new_soldier) = observe_soldier(self.soldier, level, soldier);
            self.soldier = s;
            self.team = pack_human_team(level, raw);
            self.flags = observe_human(self.flags, level, raw, soldier != 0, new_soldier);
        }
        fn read(&self, level: LevelGen) -> Option<HumanRead> {
            let ready = alive_clock_ready(level, self.start, self.holder as u32, self.soldier, self.flags);
            human_read(self.team, self.flags, level, ready)
        }
    }
    fn waits(d: GateDecision) -> bool {
        matches!(d, GateDecision::Wait { .. })
    }

    #[test]
    fn spawn_gate_waits_for_the_humans_engine_team() {
        let mut g = SpawnGate::new();
        // no human ServerPlayer yet, then one on team 0: wait, one first-wait line
        assert_eq!(g.decide(G1, H, 1.0, None), FIRST);
        assert_eq!(g.decide(G1, H, 2.0, joined_read(0)), WAIT);
        assert!(g.human_seen());
        // the join opens it once, with the team
        assert_eq!(g.decide(G1, H, 6.7, joined_read(2)), joined(2));
        assert_eq!(g.decide(G1, H, 7.0, joined_read(2)), GO);
        // open stays open (a team switch back to 0 does not close it again)
        assert_eq!(g.decide(G1, H, 9.0, joined_read(0)), GO);
        assert!((g.waited_s(6.7) - 5.7).abs() < 1e-4);
    }

    #[test]
    fn spawn_gate_opens_at_once_when_the_human_is_placed() {
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 0.5, joined_read(1)), joined(1));
        assert_eq!(g.waited_s(0.5), 0.0);
    }

    #[test]
    fn spawn_gate_times_out_only_when_no_human_was_seen() {
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 10.0, None), FIRST);
        assert_eq!(g.decide(G1, H, 10.0 + SPAWN_GATE_TIMEOUT_S - 0.1, None), {
            // the reminder falls due at 30 s
            GateDecision::Wait {
                first: false,
                remind: true,
            }
        });
        assert_eq!(
            g.decide(G1, H, 10.0 + SPAWN_GATE_TIMEOUT_S, None),
            GateDecision::Go {
                opened: Some(GateOpen::Timeout)
            }
        );
        assert_eq!(g.decide(G1, H, 80.0, None), GO);
    }

    /// Review finding 3: a human on the "press to continue" screen or alt-tabbed (seen, team 0) for over 60 s keeps
    /// the gate closed, with a reminder every 30 s, until the join.
    #[test]
    fn an_unjoined_human_keeps_the_gate_closed_past_the_timeout() {
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 0.0, joined_read(0)), FIRST);
        let mut reminders = 0;
        let mut t = 3.0;
        while t < 600.0 {
            match g.decide(G1, H, t, joined_read(0)) {
                GateDecision::Wait { first: false, remind } => reminders += usize::from(remind),
                other => panic!("t {t}: {other:?}"),
            }
            t += 3.0;
        }
        assert_eq!(reminders, 19, "one every 30 s over 600 s");
        // a tick where the human's update did not run (None) is still not "no human"
        assert!(waits(g.decide(G1, H, 700.0, None)));
        assert_eq!(g.decide(G1, H, 701.0, joined_read(1)), joined(1));
    }

    #[test]
    fn a_human_seen_late_still_stops_the_timeout() {
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 0.0, None), FIRST);
        assert!(waits(g.decide(G1, H, 59.0, joined_read(0))));
        assert!(waits(g.decide(G1, H, 61.0, None)));
        assert!(waits(g.decide(G1, H, 200.0, None)));
    }

    #[test]
    fn a_faulted_spawn_stops_the_levels_spawns() {
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 1.0, joined_read(1)), joined(1));
        assert!(g.on_fault(G1, 0x006C_44B7));
        // the second fault is not a new halt; the first address is kept
        assert!(!g.on_fault(G1, 0x0072_D910));
        assert_eq!(g.halted_at(), Some(0x006C_44B7));
        assert_eq!(g.decide(G1, H, 2.0, joined_read(1)), GateDecision::Halted);
        assert_eq!(g.decide(G1, H, 500.0, joined_read(1)), GateDecision::Halted);
    }

    /// Review finding 1 (a): the holder reading 0 for a tick neither reopens a halted level nor resets the gate.
    #[test]
    fn a_holder_read_of_0_changes_nothing() {
        let mut g = SpawnGate::new();
        // closed: a 0 holder does not start the wait clock
        assert_eq!(g.decide(G1, 0, 1.0, None), WAIT);
        assert_eq!(g.decide(G1, H, 2.0, None), FIRST);
        assert_eq!(g.decide(G1, 0, 100.0, None), WAIT, "no timeout on a 0 read");
        // open: a 0 holder pauses spawning but keeps the gate open
        assert_eq!(g.decide(G1, H, 3.0, joined_read(2)), joined(2));
        assert_eq!(g.decide(G1, 0, 4.0, joined_read(2)), WAIT);
        assert_eq!(g.decide(G1, H, 5.0, joined_read(2)), GO);
        // halted: stays halted through 0 reads
        assert!(g.on_fault(G1, 0x006C_4435));
        assert_eq!(g.decide(G1, 0, 6.0, joined_read(2)), GateDecision::Halted);
        assert_eq!(g.decide(G1, H, 7.0, joined_read(2)), GateDecision::Halted);
        assert_eq!(g.halted_at(), Some(0x006C_4435));
    }

    /// Review finding 1 (b): the next level's holder at the same address still gets a fresh gate (the key is the
    /// level generation), and a halted level does not keep later levels botless.
    #[test]
    fn a_new_level_starts_a_fresh_gate_even_at_the_same_holder() {
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 1.0, joined_read(1)), joined(1));
        // level 2: same holder address; closed again until the human's join on level 2
        assert_eq!(g.decide(G2, H, 2.0, None), FIRST);
        assert_eq!(g.level(), G2);
        assert_eq!(g.decide(G2, H, 3.0, joined_read(0)), WAIT);
        assert!(g.on_fault(G2, 0x006C_4435));
        assert_eq!(g.decide(G2, H, 4.0, joined_read(1)), GateDecision::Halted);
        // level 3 after the halted level 2
        assert_eq!(g.decide(G3, H, 5.0, None), FIRST);
        assert_eq!(g.halted_at(), None);
        assert_eq!(g.decide(G3, H, 6.0, joined_read(2)), joined(2));
    }

    /// Review findings 1 and 2 (and EXIT-CRASH-FIX-2 SF1): the order of a level change. The level load bumps the
    /// generation and the human's level-1 team no longer counts; a late call for level 1 changes nothing on level 2;
    /// the engine keeping the human's team over the change does not open level 2 without a fresh join.
    #[test]
    fn level_change_ordering() {
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G1);
        assert_eq!(g.decide(G1, H, 0.0, human.read(G1)), FIRST);
        human.update(G1, 0, false); // on the deploy screen, no team yet
        human.update(G1, 2, false); // the engine's join
        assert_eq!(g.decide(G1, H, 5.0, human.read(G1)), joined(2));
        // the level load (0x00574FB0): generation 2; the human's value is still level 1's until its next update
        human.bump(G2);
        assert_eq!(human.read(G2), None, "level 1's team never opens level 2");
        assert_eq!(g.decide(G2, H, 10.0, human.read(G2)), FIRST);
        // a late fault or decision for level 1 changes nothing on level 2
        assert!(!g.on_fault(G1, 0x006C_44B7));
        assert_eq!(g.decide(G1, H, 10.5, joined_read(2)), WAIT);
        assert_eq!(g.level(), G2);
        assert_eq!(g.halted_at(), None);
        // SF1: the engine kept +0xA8 = 2 over the change and the soldier is gone: a carried team, still closed
        human.update(G2, 2, false);
        assert_eq!(human.read(G2), carried_read(2));
        assert!(waits(g.decide(G2, H, 11.0, human.read(G2))));
        assert!(g.team_carried());
        // the human deploys on level 2 (not alive -> alive with a team, seen on level 2): fresh, open
        human.update(G2, 2, true);
        assert_eq!(g.decide(G2, H, 14.0, human.read(G2)), joined(2));
    }

    /// SF1, the other fresh-join path: the team goes 0 -> non-zero on the level.
    #[test]
    fn a_team_set_on_this_level_is_a_fresh_join() {
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G2);
        human.update(G2, 1, true); // alive with a team from the start: nothing fresh seen on this level
        assert_eq!(g.decide(G2, H, 0.0, human.read(G2)), FIRST);
        assert!(
            waits(g.decide(G2, H, 10.0, human.read(G2))),
            "no timeout: a human is seen"
        );
        human.update(G2, 0, true);
        assert!(
            waits(g.decide(G2, H, 11.0, human.read(G2))),
            "team 0 breaks the alive clock"
        );
        human.update(G2, 1, true);
        assert_eq!(g.decide(G2, H, 12.0, human.read(G2)), joined(1));
    }

    /// SF2: a round end bumps the generation even when the level is not reloaded; the human is alive on the
    /// end-of-round screen, which is not a fresh join, so the new round waits for a death and respawn or a team change.
    #[test]
    fn a_round_end_without_a_level_load_closes_the_gate_until_a_fresh_join() {
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G1);
        human.update(G1, 0, false);
        human.update(G1, 1, true);
        assert_eq!(g.decide(G1, H, 1.0, human.read(G1)), joined(1));
        human.bump(G2); // on_mp_round_finalize, same holder H
        human.update(G2, 1, true);
        assert_eq!(g.decide(G2, H, 2.0, human.read(G2)), FIRST);
        human.update(G2, 1, false); // the restart kills / resets the soldier
        assert!(waits(g.decide(G2, H, 3.0, human.read(G2))));
        human.update(G2, 1, true);
        assert_eq!(g.decide(G2, H, 4.0, human.read(G2)), joined(1));
        // and if the level does reload after the round end: one more generation, the same rule
        human.bump(G3);
        human.update(G3, 1, true);
        assert_eq!(g.decide(G3, H, 5.0, human.read(G3)), FIRST);
    }

    #[test]
    fn observe_human_keeps_flags_per_level() {
        let f = observe_human(0, 2, 0, false, false);
        assert_eq!(f >> 32, 2);
        assert!(!human_fresh_on(f, 2));
        let f = observe_human(f, 2, 3, false, false);
        assert!(human_fresh_on(f, 2), "0 -> 3 on level 2");
        assert!(!human_fresh_on(f, 3), "another level");
        // a newer level starts clean; a late older read changes nothing
        let g = observe_human(f, 3, 3, true, false);
        assert!(!human_fresh_on(g, 3));
        assert_ne!(g as u32 & HUMAN_ALIVE_WITH_TEAM, 0, "alive with a team now");
        assert_eq!(observe_human(g, 2, 0, false, false), g);
        // dead -> alive needs a team, and so does a new soldier
        let h = observe_human(observe_human(0, 4, 0, false, false), 4, 0, true, false);
        assert!(!human_fresh_on(h, 4));
        assert_eq!(h as u32 & HUMAN_ALIVE_WITH_TEAM, 0, "no team: not alive with a team");
        assert!(!human_fresh_on(observe_human(0, 5, 0, true, true), 5));
        assert!(human_fresh_on(observe_human(0, 5, 2, true, true), 5));
        // the alive bit follows the last read
        let k = observe_human(g, 3, 3, false, false);
        assert_eq!(k as u32 & HUMAN_ALIVE_WITH_TEAM, 0);
    }

    /// SF3: without the level-load hook, a change of the non-zero holder is a new level; 0 reads are ignored.
    #[test]
    fn the_holder_fallback_keys_levels_when_the_hook_is_missing() {
        let mut f = HolderFallback::new();
        assert!(!f.changed(0));
        assert!(f.changed(0x2B00_0040), "the first level");
        assert!(!f.changed(0x2B00_0040));
        assert!(!f.changed(0), "a 0 read is no level change");
        assert!(!f.changed(0x2B00_0040));
        assert!(f.changed(0x2C00_0080), "a new holder is a new level");
        // the gate on the fallback generations: level 2 is fresh
        let mut g = SpawnGate::new();
        assert!(g.on_fault(1, 0x006C_4435));
        assert_eq!(g.decide(2, 0x2C00_0080, 1.0, None), FIRST);
        assert_eq!(g.halted_at(), None);
    }

    #[test]
    fn the_human_team_is_kept_per_level() {
        assert_eq!(human_team_on(pack_human_team(3, 2), 3), Some(2));
        assert_eq!(human_team_on(pack_human_team(3, 0), 3), Some(0));
        assert_eq!(human_team_on(pack_human_team(3, u32::MAX), 3), None);
        assert_eq!(human_team_on(pack_human_team(3, 2), 4), None);
        assert_eq!(human_team_on(pack_human_team(0, 1), 0), Some(1));
        assert_eq!(human_team_on(u64::MAX, 0), None);
    }

    /// The mark's API (review finding 4; review EXIT-CRASH-FIX-2b N1), in the spawn body's real order: the depth
    /// read before the guarded body, enter / leave around each engine call inside it, `ended_inside` after it. A
    /// fault (a Rust panic stands in for the SEH exit; the optimiser property that motivated the static cannot be
    /// shown by a unit test) leaves the depth raised; a nested guarded spawn inside an outer engine call neither
    /// clears nor fakes the outer call's mark.
    #[test]
    fn the_spawn_call_mark_api() {
        static MARK: SpawnCallMark = SpawnCallMark::new();
        // a fault inside the call
        let d0 = MARK.depth();
        let r = std::panic::catch_unwind(|| {
            MARK.enter();
            std::hint::black_box(());
            panic!("a fault inside the engine call");
        });
        assert!(r.is_err());
        assert!(MARK.ended_inside(d0), "the fault happened inside the call");
        assert_eq!(MARK.depth(), 0, "put back");
        // a call that returned (two tries in one body)
        let d0 = MARK.depth();
        MARK.enter();
        MARK.leave();
        MARK.enter();
        MARK.leave();
        assert!(!MARK.ended_inside(d0), "a call that returned is not a fault inside it");
        // a fault before the call (outside it)
        let d0 = MARK.depth();
        assert!(std::panic::catch_unwind(|| panic!("a fault before the engine call")).is_err());
        assert!(!MARK.ended_inside(d0));
        // nested: an outer body is inside its engine call when a whole inner guarded body runs and returns
        let outer = MARK.depth();
        MARK.enter();
        let inner = MARK.depth();
        MARK.enter();
        MARK.leave();
        assert!(!MARK.ended_inside(inner), "the inner call returned");
        assert_eq!(MARK.depth(), 1, "the outer mark is kept");
        // ... then the outer call faults
        assert!(MARK.ended_inside(outer), "the outer fault is still seen");
        assert_eq!(MARK.depth(), 0);
        // nested, the inner one faults and the outer one then returns
        let outer = MARK.depth();
        MARK.enter();
        let inner = MARK.depth();
        MARK.enter(); // the inner fault leaves this raised
        assert!(MARK.ended_inside(inner));
        MARK.leave();
        assert!(!MARK.ended_inside(outer), "the outer call returned");
        MARK.leave();
        assert_eq!(MARK.depth(), 0, "leave never goes below 0");
        MARK.enter();
        MARK.reset();
        assert_eq!(MARK.depth(), 0);
    }

    /// Review EXIT-CRASH-FIX-2b S1 (a): a different soldier alive with a team on the same level is a fresh join
    /// (a restart that swaps the soldier within one update); the level's first soldier is not, and a dead read in
    /// between keeps the last soldier.
    #[test]
    fn a_new_soldier_on_this_level_is_a_fresh_join() {
        const A: u32 = 0x3100_0010;
        const B: u32 = 0x3200_0020;
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G2);
        human.update_soldier(G2, 1, A); // the last level's soldier, still alive: carried
        assert_eq!(g.decide(G2, H, 0.0, human.read(G2)), FIRST);
        human.update_soldier(G2, 1, A);
        assert!(waits(g.decide(G2, H, 1.0, human.read(G2))));
        assert!(g.team_carried());
        human.update_soldier(G2, 1, B); // swapped within one update: never read dead
        assert_eq!(g.decide(G2, H, 2.0, human.read(G2)), joined(1));
        // observe_soldier itself
        let (s, new) = observe_soldier(0, 3, A);
        assert!(!new, "the level's first soldier");
        let (s, new) = observe_soldier(s, 3, 0);
        assert!(!new);
        assert_eq!(s as u32, A, "a 0 read keeps the last soldier");
        let (s, new) = observe_soldier(s, 3, A);
        assert!(!new, "the same soldier");
        let (s, new) = observe_soldier(s, 3, B);
        assert!(new);
        let (t, new) = observe_soldier(s, 4, A);
        assert!(!new, "a newer level starts clean");
        assert_eq!(
            observe_soldier(t, 3, B),
            (t, false),
            "a late older read changes nothing"
        );
        // a new soldier with no team is no join
        let mut human = Human::new();
        human.bump(G3);
        human.update_soldier(G3, 0, A);
        human.update_soldier(G3, 0, B);
        assert!(!human.read(G3).is_some_and(|h| h.fresh));
    }

    /// Review EXIT-CRASH-FIX-2b S1 (b) with review EXIT-CRASH-FIX-2c F1: a level whose every read is "alive with a
    /// team" (no join edge at all) opens after SPAWN_GATE_ALIVE_S of unbroken ready reads, with its own reason, once
    /// the generation is shown live (a new holder and a soldier that is not the one at the bump); a break (a read not
    /// alive with a team, or no read) starts the clock again; a dead human never opens it this way.
    #[test]
    fn an_alive_human_with_no_join_edge_opens_after_the_alive_time() {
        const A: u32 = 0x3100_0010;
        const H2: usize = 0x2C00_0080;
        let alive = GateDecision::Go {
            opened: Some(GateOpen::HumanAlive(2)),
        };
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G2); // no soldier known at the bump, holder H
        human.holder = H2; // the new level's holder
        human.update_soldier(G2, 2, A);
        assert!(human.read(G2).is_some_and(|h| h.alive), "shown live");
        assert_eq!(g.decide(G2, H2, 100.0, human.read(G2)), FIRST);
        assert!(waits(g.decide(G2, H2, 110.0, human.read(G2))));
        assert!(waits(g.decide(G2, H2, 115.0, None)), "no read: the clock restarts");
        assert!(waits(g.decide(G2, H2, 116.0, human.read(G2))));
        assert!(waits(g.decide(
            G2,
            H2,
            116.0 + SPAWN_GATE_ALIVE_S - 0.1,
            human.read(G2)
        )));
        assert_eq!(g.decide(G2, H2, 116.0 + SPAWN_GATE_ALIVE_S, human.read(G2)), alive);
        assert_eq!(g.decide(G2, H2, 150.0, human.read(G2)), GO);
        // the next level: dead with a team (the deploy screen) for a long time never opens by the alive clock
        let mut g = SpawnGate::new();
        human.bump(G3);
        human.holder = H;
        human.update_soldier(G3, 2, 0);
        assert_eq!(g.decide(G3, H, 0.0, human.read(G3)), FIRST);
        assert!(waits(g.decide(G3, H, 300.0, human.read(G3))));
        // the human deploys: the dead -> alive edge opens it as a join, not by the alive clock
        human.update_soldier(G3, 2, A);
        assert_eq!(
            g.decide(G3, H, 301.0, human.read(G3)),
            joined(2),
            "dead -> alive with a team"
        );
    }

    /// Review EXIT-CRASH-FIX-2c F1 (a): a round end bumps while the human is alive on the end-of-round screen with
    /// the same soldier and the same holder: however long that lasts, the alive clock never opens the gate (not even
    /// when the holder changes, as long as the soldier is the one at the bump).
    #[test]
    fn a_round_end_generation_read_alive_stays_closed() {
        const A: u32 = 0x3100_0010;
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G1);
        human.update_soldier(G1, 0, 0);
        human.update_soldier(G1, 1, A);
        assert_eq!(g.decide(G1, H, 1.0, human.read(G1)), joined(1));
        human.bump_round_end(G2);
        let mut t = 2.0;
        while t < 400.0 {
            human.update_soldier(G2, 1, A);
            assert!(waits(g.decide(G2, H, t, human.read(G2))), "t {t}");
            t += 5.0;
        }
        human.holder = 0x2C00_0080; // a level-ready signal, but the soldier is still the end-of-round one
        human.update_soldier(G2, 1, A);
        assert!(waits(g.decide(G2, human.holder, 500.0, human.read(G2))));
        assert!(waits(g.decide(G2, human.holder, 600.0, human.read(G2))));
        assert!(g.team_carried(), "the round's team is carried, never a join");
    }

    /// Review EXIT-CRASH-FIX-2c F1 (b): a level load bumps while the server still updates the human's old soldier
    /// (alive, team kept) for a long load, even with a new holder: no alive-clock open; the human dying or being
    /// absent once on the new generation lets the clock run (and the respawn is a join anyway).
    #[test]
    fn a_level_load_with_the_old_soldier_still_alive_stays_closed() {
        const A: u32 = 0x3100_0010;
        const H2: usize = 0x2C00_0080;
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G1);
        human.update_soldier(G1, 0, 0);
        human.update_soldier(G1, 2, A);
        assert_eq!(g.decide(G1, H, 1.0, human.read(G1)), joined(2));
        human.bump(G2);
        human.holder = H2;
        let mut t = 2.0;
        while t < 400.0 {
            human.update_soldier(G2, 2, A);
            assert!(waits(g.decide(G2, H2, t, human.read(G2))), "t {t}");
            t += 5.0;
        }
        // ready only after a not-alive read on this load generation
        assert!(!alive_clock_ready(
            G2,
            human.start,
            H2 as u32,
            human.soldier,
            human.flags
        ));
        human.update_soldier(G2, 2, 0);
        assert!(alive_clock_ready(
            G2,
            human.start,
            H2 as u32,
            human.soldier,
            human.flags
        ));
        // a round-end generation never takes the dead read as enough
        let start = GenStart::new(G2, H as u32, A, false);
        assert!(!alive_clock_ready(G2, start, H2 as u32, human.soldier, human.flags));
        // a record from another generation never counts
        let old = GenStart::new(G1, 0, 0, true);
        assert!(!alive_clock_ready(
            G2,
            old,
            H2 as u32,
            pack_human_team(G2, 0x3300_0030),
            human.flags
        ));
    }

    /// Review EXIT-CRASH-FIX-2c F1 (c): a holder gap (0 reads) resets the alive clock, and the clock is not ready
    /// on the holder read at the bump.
    #[test]
    fn a_holder_gap_resets_the_alive_clock() {
        const A: u32 = 0x3100_0010;
        const H2: usize = 0x2C00_0080;
        let mut g = SpawnGate::new();
        let mut human = Human::new();
        human.bump(G2);
        human.holder = H2;
        human.update_soldier(G2, 1, A);
        assert_eq!(g.decide(G2, H2, 0.0, human.read(G2)), FIRST);
        assert!(waits(g.decide(G2, H2, 20.0, human.read(G2))));
        assert_eq!(g.decide(G2, 0, 21.0, human.read(G2)), WAIT, "a holder gap");
        assert!(waits(g.decide(G2, H2, 22.0, human.read(G2))), "the clock restarts here");
        assert!(waits(g.decide(G2, H2, 22.0 + SPAWN_GATE_ALIVE_S - 0.1, human.read(G2))));
        assert_eq!(
            g.decide(G2, H2, 22.0 + SPAWN_GATE_ALIVE_S, human.read(G2)),
            GateDecision::Go {
                opened: Some(GateOpen::HumanAlive(1))
            }
        );
        // the bump's own holder is no level-ready signal
        human.holder = H;
        assert!(!human.read(G2).is_some_and(|h| h.alive));
    }

    /// Review EXIT-CRASH-FIX-2c F1: a closed gate with a human seen warns once per level after SPAWN_GATE_STUCK_S;
    /// never with no human, never once open, and again on the next level.
    #[test]
    fn a_stuck_gate_warns_once_per_level() {
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 0.0, None), FIRST);
        assert!(!g.stuck_warning_due(SPAWN_GATE_STUCK_S + 1.0), "no human seen");
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 0.0, carried_read(1)), FIRST);
        assert!(!g.stuck_warning_due(SPAWN_GATE_STUCK_S - 0.1));
        assert!(g.stuck_warning_due(SPAWN_GATE_STUCK_S));
        assert!(!g.stuck_warning_due(SPAWN_GATE_STUCK_S + 60.0), "once per level");
        assert_eq!(g.decide(G2, H, 200.0, carried_read(1)), FIRST);
        assert!(
            g.stuck_warning_due(200.0 + SPAWN_GATE_STUCK_S),
            "the next level warns again"
        );
        let mut g = SpawnGate::new();
        assert_eq!(g.decide(G1, H, 0.0, joined_read(1)), joined(1));
        assert!(!g.stuck_warning_due(500.0), "open");
    }

    #[test]
    fn spawn_faulted_is_its_own_skip() {
        assert!(should_log_skip(Some(SpawnSkip::SpawnRefused), SpawnSkip::SpawnFaulted));
        assert_ne!(SpawnSkip::SpawnFaulted, SpawnSkip::SpawnRefused);
    }

    /// The kit counts come from the mode table: each era's whole kit set is reachable, nothing past it.
    fn era_kits(id: opfor_vfs::ModeId) -> Vec<u32> {
        let n = opfor_vfs::ModeTable::new(0x0F).spec(id).kit_count;
        let mut kits: Vec<u32> = (0..32).map(|p| clamp_kit_index(p, n)).collect();
        kits.sort_unstable();
        kits.dedup();
        kits
    }

    #[test]
    fn bfbc1_bots_reach_all_five_kits() {
        // ERA-BOTS-RE: BFBC1 has 5 kits a side; the fifth (index 4, Support) was capped away.
        assert_eq!(era_kits(opfor_vfs::ModeId::Bfbc1), [0, 1, 2, 3, 4]);
        assert_eq!(clamp_kit_index(4, 5), 4);
    }

    #[test]
    fn bfbc2_bots_reach_four_kits() {
        assert_eq!(era_kits(opfor_vfs::ModeId::Bfbc2), [0, 1, 2, 3]);
        assert_eq!(era_kits(opfor_vfs::ModeId::Vietnam), [0, 1, 2, 3]);
        assert_eq!(clamp_kit_index(4, 4), 0);
    }

    #[test]
    fn bf1943_vanilla_bots_reach_three_kits() {
        assert_eq!(era_kits(opfor_vfs::ModeId::Bf1943), [0, 1, 2]);
        assert_eq!(clamp_kit_index(3, 3), 0);
    }

    /// The level object of generation `g` in the tests.
    const fn obj(g: LevelGen) -> usize {
        // wrapping: the same distinct, aligned objects on a 32-bit target (u32::MAX -> 0x0FFF_F000)
        0x1000_0000usize.wrapping_add((g as usize).wrapping_mul(0x1000))
    }

    /// A load of generation `g` on its own object, entered and returned.
    fn load(h: &LevelHold, g: LevelGen) {
        h.on_load_entry(g, obj(g));
        assert_eq!(h.on_load_done(), Some(g));
    }

    /// A hold armed and live on `level` after its first load (the boot hold lifted).
    fn live_hold(level: LevelGen) -> LevelHold {
        let h = LevelHold::new();
        h.arm();
        assert_eq!(h.cause(), Some(HoldCause::Boot));
        h.on_load_entry(level, obj(level));
        assert!(!h.release(level, true, obj(level)), "the load has not returned yet");
        assert_eq!(h.on_load_done(), Some(level));
        assert!(
            !h.release(level, true, 0),
            "not the server's live level yet (review REVIEW-SP4 N3)"
        );
        assert!(h.release(level, true, obj(level)));
        assert!(h.mark_live(level, true));
        assert!(!h.held());
        h
    }

    /// STALE-PTR-2 / REVIEW-SP3: the destructor holds at once, on any generation; neither the dying generation's
    /// live reads nor a load still under way lift it; the new level's load returning, its level the server's live one
    /// and its generation live do.
    #[test]
    fn a_teardown_holds_until_a_new_load_has_returned_and_its_level_is_live() {
        let h = live_hold(1);
        assert!(h.on_teardown(obj(1)));
        assert_eq!(h.cause(), Some(HoldCause::Teardown));
        for _ in 0..1000 {
            assert!(
                !h.release(1, true, obj(1)),
                "the dying generation's gate or human never lifts it"
            );
        }
        h.on_load_entry(2, obj(2));
        assert!(!h.loaded_for(2, obj(2)));
        assert!(!h.release(2, true, obj(2)), "a load under way does not lift it");
        assert_eq!(h.on_load_done(), Some(2));
        assert!(!h.loaded_for(2, obj(1)), "the server still names the old level");
        assert!(h.loaded_for(2, obj(2)));
        assert!(
            !h.release(1, true, obj(2)),
            "a live read of the older generation does not lift it"
        );
        assert!(!h.release(2, false, obj(2)));
        assert!(h.release(2, true, obj(2)));
        assert!(!h.held());
        assert_eq!(h.lifts(), 2);
        assert!(h.mark_live(2, true));
        assert!(!h.mark_live(2, true), "one marker per generation");
    }

    /// REVIEW-SP3 NEW-SF1: a quit to the menu, a long menu wait, then the same map hosted again (the new level may
    /// even reuse the old object's address: the entry resets what was torn). Nothing times out.
    #[test]
    fn quit_then_a_long_menu_wait_then_the_same_map_holds_until_the_new_load() {
        let h = live_hold(4);
        assert!(h.on_teardown(obj(4)));
        for _ in 0..600 {
            assert!(!h.release(4, true, obj(4)));
        }
        h.on_load_entry(5, obj(4));
        h.on_load_done();
        assert!(h.release(5, true, obj(4)));
    }

    /// REVIEW-SP4 SF1: with threaded loading the next level's load may enter before the old level's destructor runs;
    /// the old object's teardown holds only until the new level is live.
    #[test]
    fn an_older_level_torn_down_after_the_new_load_entered_does_not_spoil_it() {
        let h = live_hold(1);
        h.on_load_entry(2, obj(2));
        assert!(h.on_teardown(obj(1)), "nothing was held: the teardown holds now");
        assert!(!h.release(2, true, obj(2)), "the new load has not returned");
        h.on_load_done();
        assert!(h.release(2, true, obj(2)));
        // and the older object torn down after the new load returned
        let h = live_hold(1);
        load(&h, 2);
        assert!(h.on_teardown(obj(1)));
        assert!(h.release(2, true, obj(2)));
    }

    /// REVIEW-SP5 SF2: the old level's teardown on another thread, on either side of the new load's entry, never
    /// counts the new level as torn (the entry is one write of generation, object and flag).
    #[test]
    fn the_old_levels_teardown_around_the_new_entry_never_marks_the_new_level() {
        for before_entry in [true, false] {
            let h = live_hold(1);
            if before_entry {
                h.on_teardown(obj(1));
            }
            h.on_load_entry(2, obj(2));
            if !before_entry {
                h.on_teardown(obj(1));
            }
            assert_eq!(h.entered_level(), Some((2, obj(2))));
            assert_eq!(
                h.load_done_with(|| assert!(!h.on_teardown(obj(1)), "already held")),
                Some(2)
            );
            assert!(h.loaded_for(2, obj(2)), "before_entry {before_entry}");
            assert!(h.release(2, true, obj(2)), "before_entry {before_entry}");
        }
    }

    /// REVIEW-SP5 SF2: the new level's own teardown between the load's return reading the entry and storing it is
    /// carried over (the teardown found the old level in `done`).
    #[test]
    fn the_new_levels_teardown_during_the_loads_return_is_kept() {
        let h = live_hold(1);
        h.on_load_entry(2, obj(2));
        assert_eq!(h.load_done_with(|| assert!(h.on_teardown(obj(2)))), Some(2));
        assert_eq!(h.loaded_level(), obj(2));
        assert!(!h.loaded_for(2, obj(2)));
        assert!(!h.release(2, true, obj(2)), "torn down during its return");
        load(&h, 3);
        assert!(h.release(3, true, obj(3)));
    }

    /// The loaded level itself torn down (a cancelled load, a quit) holds until another load.
    #[test]
    fn the_loaded_level_torn_down_waits_for_the_next_load() {
        let h = live_hold(1);
        h.on_load_entry(2, obj(2));
        h.on_teardown(obj(2));
        h.on_load_done();
        assert!(!h.loaded_for(2, obj(2)));
        assert!(!h.release(2, true, obj(2)), "torn down during its load");
        let h = live_hold(1);
        load(&h, 2);
        h.on_teardown(obj(1));
        h.on_teardown(obj(2));
        assert!(!h.release(2, true, obj(2)), "torn down after its load");
        load(&h, 3);
        assert!(h.release(3, true, obj(3)));
    }

    /// REVIEW-SP3 NEW-SF2: the hold does not depend on any read during the teardown: a generation change alone (no
    /// load returned) keeps it.
    #[test]
    fn a_generation_change_without_a_returned_load_keeps_the_hold() {
        let h = live_hold(1);
        assert!(h.on_teardown(obj(1)));
        for g in 2..6 {
            assert!(!h.release(g, true, obj(1)));
        }
        assert!(h.held());
    }

    /// REVIEW-SP3 NEW-SF1 (b): RoundOver is taken before the bump; live reads of the round's own generation never lift
    /// it; the round-end generation's lifts it when no teardown came (a restart without a reload); with a teardown,
    /// only the reload does.
    #[test]
    fn round_over_before_the_bump_never_lifts_on_the_dying_generation() {
        let h = live_hold(7);
        assert!(h.on_round_over(8));
        assert_eq!(h.cause(), Some(HoldCause::RoundOver));
        for _ in 0..1000 {
            assert!(!h.release(7, true, obj(7)));
        }
        assert!(
            h.release(8, true, obj(7)),
            "a restart without a reload: the next generation live"
        );

        let h = live_hold(7);
        assert!(h.on_round_over(8));
        assert!(!h.on_teardown(obj(7)), "already held");
        assert_eq!(h.cause(), Some(HoldCause::Teardown));
        assert!(
            !h.release(8, true, obj(7)),
            "the round-end generation is not the reload"
        );
        load(&h, 9);
        assert!(h.release(9, true, obj(9)));
        assert!(!h.held());
    }

    /// A RoundOver bound already pending keeps the later of the two.
    #[test]
    fn round_over_keeps_the_later_bound() {
        let h = live_hold(1);
        h.on_round_over(5);
        h.on_round_over(3);
        assert!(!h.release(4, true, obj(1)));
        assert!(h.release(5, true, obj(1)));
    }

    /// A wrapping generation.
    #[test]
    fn the_hold_follows_a_wrapping_generation() {
        let h = live_hold(u32::MAX);
        assert!(h.on_round_over(0));
        assert!(!h.release(u32::MAX, true, obj(u32::MAX)));
        assert!(!h.on_teardown(obj(u32::MAX)), "already held by RoundOver");
        load(&h, 1);
        assert!(!h.release(u32::MAX, true, obj(1)));
        assert!(h.release(1, true, obj(1)));
    }

    /// Without both detours nothing but RoundOver holds (a teardown hold could never lift).
    #[test]
    fn unarmed_the_teardown_does_not_hold() {
        let h = LevelHold::new();
        assert!(!h.held());
        assert!(!h.on_teardown(obj(1)));
        assert!(!h.held());
        assert!(h.loaded_for(3, 0));
        assert!(h.mark_live(3, true));
    }

    /// The teardown waits a bounded time for a game-call section on another thread, never for one on its own.
    #[test]
    fn the_teardown_waits_for_a_section_under_way_on_another_thread() {
        let h = live_hold(1);
        h.enter_calls(11);
        let mut waits = 0;
        assert_eq!(
            h.drain(22, 3, || waits += 1),
            None,
            "still inside after the bound: not a hang"
        );
        assert_eq!(waits, 3);
        assert_eq!(h.drain(11, 3, || panic!("its own thread")), Some(0));
        h.leave_calls();
        assert_eq!(h.drain(22, 3, || panic!("nothing under way")), Some(0));
    }

    /// REVIEW-SP5 SF3: the bounded path. A section that ends and a new one that begins (the next player's update)
    /// ends the wait: the new one began after the teardown and sees the hold. Only the same section running on
    /// runs the wait out.
    #[test]
    fn the_teardown_waits_only_for_the_section_under_way_when_it_began() {
        let h = live_hold(1);
        h.enter_calls(11);
        h.on_teardown(obj(1));
        let mut waits = 0;
        let got = h.drain(22, 64, || {
            waits += 1;
            if waits == 2 {
                h.leave_calls();
                h.enter_calls(11);
                assert!(h.held(), "the new section sees the hold");
            }
        });
        assert_eq!(got, Some(2), "not until the thread is out of sections");
        assert_eq!(waits, 2);
        // the section now under way began after the teardown: a second teardown waits for it, bounded
        let mut waits = 0;
        assert_eq!(h.drain(22, 5, || waits += 1), None);
        assert_eq!(waits, 5);
        h.leave_calls();
    }

    /// REVIEW-SP5 NIT5: a nested section (a game call re-entering the player update) neither ends nor restarts the
    /// outer one.
    #[test]
    fn a_nested_section_keeps_the_outer_one() {
        let h = live_hold(1);
        h.enter_calls(11);
        h.enter_calls(11);
        h.leave_calls();
        let mut waits = 0;
        assert_eq!(
            h.drain(22, 3, || waits += 1),
            None,
            "the outer section is still under way"
        );
        h.leave_calls();
        assert_eq!(h.drain(22, 3, || panic!("none under way")), Some(0));
        h.leave_calls();
        assert_eq!(h.drain(22, 3, || panic!("an unmatched leave changes nothing")), Some(0));
        h.enter_calls(11);
        assert_eq!(h.drain(22, 1, || {}), None, "the depth did not go below zero");
    }

    /// REVIEW-SP4 SF2: two threads. The game-call side marks its section, then checks the hold; the teardown side
    /// counts the teardown, drains, then "frees". No call may run after the free.
    #[test]
    fn a_game_call_never_runs_on_a_freed_level_across_threads() {
        use std::sync::Arc;
        for _ in 0..50 {
            let h = Arc::new(live_hold(1));
            let freed = Arc::new(AtomicBool::new(false));
            let stop = Arc::new(AtomicBool::new(false));
            let caller = {
                let (h, freed, stop) = (Arc::clone(&h), Arc::clone(&freed), Arc::clone(&stop));
                std::thread::spawn(move || {
                    let mut calls = 0u32;
                    while !stop.load(SeqCst) {
                        h.enter_calls(7);
                        if !h.held() {
                            assert!(!freed.load(SeqCst), "a call started on a freed level");
                            calls += 1;
                            std::hint::spin_loop();
                            assert!(!freed.load(SeqCst), "the level was freed under a call");
                        }
                        h.leave_calls();
                    }
                    calls
                })
            };
            std::thread::yield_now();
            h.on_teardown(obj(1));
            assert!(h.drain(9, u32::MAX, std::thread::yield_now).is_some());
            freed.store(true, SeqCst);
            std::thread::sleep(std::time::Duration::from_millis(2));
            stop.store(true, SeqCst);
            caller.join().expect("no call on a freed level");
        }
    }

    /// The reminder: due every HOLD_REMIND_S while held, its clock restarted by each hold.
    #[test]
    fn the_reminder_runs_only_while_held() {
        let h = live_hold(1);
        assert_eq!(h.remind_due(0.0), None);
        h.on_teardown(obj(1));
        assert_eq!(h.remind_due(10.0), None);
        assert_eq!(h.remind_due(39.0), None);
        assert_eq!(h.remind_due(40.0), Some(30.0));
        assert_eq!(h.remind_due(60.0), None);
        load(&h, 2);
        assert!(h.release(2, true, obj(2)));
        assert_eq!(h.remind_due(100.0), None);
        h.on_teardown(obj(2));
        assert_eq!(h.remind_due(200.0), None);
        assert_eq!(h.remind_due(230.0), Some(30.0));
    }

    #[test]
    fn the_spawn_gate_is_open_only_on_its_own_generation_and_not_when_halted() {
        let mut g = SpawnGate::new();
        let human = HumanRead {
            team: 1,
            fresh: true,
            alive: true,
        };
        assert!(!g.open_on(3));
        assert!(matches!(g.decide(3, 0x1000, 1.0, Some(human)), GateDecision::Go { .. }));
        assert!(g.open_on(3));
        assert!(!g.open_on(4), "a newer generation's gate is not open yet");
        assert!(g.on_fault(3, 0x0072_D910));
        assert!(!g.open_on(3), "a halted gate is not shown live");
    }

    #[test]
    fn a_lift_drops_the_pollers_targets_and_restarts_the_scans() {
        let mut p = SquadPoller::new();
        p.on_level(1, 1);
        assert!(p.set_target(0x2000_0000, 1, [0.0; 3], 1));
        assert!(!p.wants_target_scan());
        p.drop_targets();
        assert_eq!(p.zone_target(1), None);
        assert!(p.wants_target_scan());
    }
}
