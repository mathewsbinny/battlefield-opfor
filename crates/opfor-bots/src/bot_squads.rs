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
//! Placing a bot leader's order in the game (the server handler 0x659400) waits for RE item R1 (its signature and
//! message); until then a [`SquadAction::PlaceOrder`] is logged, and the squad follows it inside nemesis. Whether
//! orders are shown at all is [`CommandDisplay`]'s choice (BOT-14's seam); nemesis behaves the same either way.

use std::collections::BTreeMap;

use nemesis_ai::{MemberId, MemberObservation, OrderKind, SquadAction};
use nemesis_proto::{AgentId, FactionId, ZoneId};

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

/// Reads game memory (live: SEH-guarded reads; tests: a synthetic blob).
pub trait GameMemory {
    fn read_u32(&self, addr: usize) -> Option<u32>;
    fn read_u8(&self, addr: usize) -> Option<u8>;
}

/// The game's squad calls (live: 0x54F430 / 0x548E60; tests: a recorder).
pub trait SquadCalls {
    /// Puts `player` into `squad` of its team. True when the call ran.
    fn join_squad(&mut self, player: usize, squad: u8) -> bool;
    /// Makes `player` its squad's leader. True when the call ran.
    fn make_leader(&mut self, player: usize) -> bool;
}

/// A raw `+0xA8` value as a team: 1..=4, else none (never made up from the player id).
pub fn team_from_raw(raw: u32) -> Option<u16> {
    u16::try_from(raw).ok().filter(|t| (1..=MAX_TEAMS).contains(t))
}

/// Whether `team` is a playing team (1..=4).
pub fn is_playing_team(team: u16) -> bool {
    (1..=MAX_TEAMS).contains(&team)
}

/// The team of the `index`-th bot the host creates, dealt round-robin over `team_count` teams (2 for Conquest,
/// Rush and Squad Rush; 4 for Squad Deathmatch). Out-of-range counts are clamped to 1..=4.
pub fn team_for_bot(index: u32, team_count: u16) -> u16 {
    let n = u32::from(team_count.clamp(1, MAX_TEAMS));
    (index % n) as u16 + 1
}

/// The mode's teams and players a team (round BOT-12), for dealing the bots: DICE's sizes per mode and era.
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

/// The team of each of `count` bots: round-robin over the roster's teams, skipping a team once it is full (its
/// humans count), so a human's team gets one bot fewer; bots that fit nowhere are not created.
///
/// `unplaced_humans` are humans on no team yet (round BOT-MODES-2: the bots are dealt before the human has picked
/// a side, live-train-2's Squad Rush dealt 8 bots for 4 v 4 with `human_team` 0). Each still takes a place: the
/// team with the most room left (the last such team on a tie, as round-robin fills the first ones first) keeps one
/// free for them, which is where the game's auto-balance puts a joining player.
pub fn deal_teams(count: u32, roster: ModeRoster, human_teams: &[u16], unplaced_humans: u32) -> Vec<u16> {
    let teams = roster.teams.clamp(1, MAX_TEAMS);
    let mut room: Vec<u32> = (1..=teams)
        .map(|t| {
            let humans = human_teams.iter().filter(|&&h| h == t).count() as u32;
            roster.per_team.saturating_sub(humans)
        })
        .collect();
    for _ in 0..unplaced_humans {
        let most = room.iter().copied().max().unwrap_or(0);
        if most == 0 {
            break;
        }
        if let Some(t) = room.iter().rposition(|&r| r == most) {
            room[t] -= 1;
        }
    }
    let mut out = Vec::new();
    let mut next = 0usize;
    while out.len() < count as usize && room.iter().any(|r| *r > 0) {
        let t = next % room.len();
        next += 1;
        if room[t] > 0 {
            room[t] -= 1;
            out.push(t as u16 + 1);
        }
    }
    out
}

/// [`team_for_bot`] with the human counted on `human_team`'s side (`[dev] human_team`, BF43-TR2): the deal starts
/// with the other teams and ends with the human's, so an odd bot goes to another side and the human's team has one
/// bot fewer. The server's auto team join (0x573FC0) puts a joining player on the smaller team even over a
/// requested one: with 31 bots dealt 16 / 15 the human asking for team 1 landed on team 2 (train 2, t1c).
/// `human_team` 0 or outside 1..=`team_count` deals as [`team_for_bot`].
pub fn team_for_bot_beside_human(index: u32, team_count: u16, human_team: u16) -> u16 {
    let n = team_count.clamp(1, MAX_TEAMS);
    if !(1..=n).contains(&human_team) {
        return team_for_bot(index, n);
    }
    // the deal order without the human's team, then the human's team last
    let k = (index % u32::from(n)) as u16;
    if k + 1 == n {
        human_team
    } else if k + 1 < human_team {
        k + 1
    } else {
        k + 2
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
}

/// Whether a skip reason is worth a log line: the first one of a bot, and each change after that.
pub fn should_log_skip(previous: Option<SpawnSkip>, now: SpawnSkip) -> bool {
    previous != Some(now)
}

/// How squad commands are shown (BOT-14's seam; the setting itself is BOT-14's). nemesis's behaviour never
/// depends on it: only whether the host shows a bot leader's order in the game.
#[derive(Copy, Clone, Eq, PartialEq, Debug)]
pub enum CommandDisplay {
    /// The original's own UI only: bots coordinate internally (BFBC1, BF1943 Vanilla by default; B1).
    Faithful,
    /// BFBC2's orders, request wheel and spot markers.
    Bfbc2Style,
}

impl CommandDisplay {
    /// The default per era (B1): BFBC2 and Vietnam show BFBC2's commands; BFBC1 and BF1943 are faithful.
    pub fn default_for(mode: opfor_vfs::ModeId) -> Self {
        match mode {
            opfor_vfs::ModeId::Bfbc2 | opfor_vfs::ModeId::Vietnam => Self::Bfbc2Style,
            opfor_vfs::ModeId::Bfbc1 | opfor_vfs::ModeId::Bf1943 => Self::Faithful,
        }
    }

    /// A bot leader's order is placed visibly in the game.
    pub fn shows_game_orders(self) -> bool {
        self == Self::Bfbc2Style
    }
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
    /// A bot leader's order: logged (the game call waits for R1); `shown` is the display's choice.
    Order {
        pid: u32,
        squad: u8,
        zone: u32,
        attack: bool,
        shown: bool,
    },
    /// The player is not known (left, or not polled yet).
    UnknownPlayer {
        pid: u32,
    },
}

/// Keeps each player's squad fields between polls, turns them into nemesis observations, finds new squad orders,
/// and carries out nemesis's squad actions.
#[derive(Clone, Default, Debug)]
pub struct SquadPoller {
    players: BTreeMap<u32, PolledPlayer>,
    /// Order target references -> (zone, position), from the capture point scan.
    targets: BTreeMap<u32, (u32, [f32; 3])>,
    /// The newest order sequence handed on per (team, squad).
    seen_seq: BTreeMap<(u16, u8), u32>,
    /// Players observed since the last [`SquadPoller::end_poll`].
    fresh: std::collections::BTreeSet<u32>,
}

impl SquadPoller {
    pub fn new() -> Self {
        Self::default()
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
    }

    /// Registers an order target: a capture point (or M-COM) entity and its zone.
    pub fn set_target(&mut self, entity: u32, zone: u32, pos_fb: [f32; 3]) {
        self.targets.insert(entity, (zone, pos_fb));
    }

    /// The zone an order target names: the reference itself, or the object it points at (weak reference layout:
    /// RE item R1 confirms which).
    pub fn resolve_target(&self, mem: &dyn GameMemory, target: u32) -> Option<(u32, [f32; 3])> {
        if target == 0 {
            return None;
        }
        self.targets.get(&target).copied().or_else(|| {
            let inner = mem.read_u32(target as usize)?;
            self.targets.get(&inner).copied()
        })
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

    /// Carries out nemesis's squad actions. Joins and leaders go to the game through `calls`; orders are logged
    /// (shown or not by `display`).
    pub fn execute(
        &self,
        actions: &[SquadAction],
        calls: &mut dyn SquadCalls,
        display: CommandDisplay,
    ) -> Vec<Executed> {
        let mut out = Vec::new();
        for a in actions {
            match *a {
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
                } => out.push(Executed::Order {
                    pid: leader.0,
                    squad,
                    zone,
                    attack: kind == OrderKind::Attack,
                    shown: display.shows_game_orders(),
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
        } => format!(
            r#"{{"ev":"bot_cmd","t":{now_s:.1},"kind":"order","pid":{pid},"squad":{squad},"zone":{zone},"attack":{attack},"shown":{shown}}}"#
        ),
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
    fn teams_one_to_four_and_round_robin_bot_teams() {
        assert_eq!(
            (0..=5).map(team_from_raw).collect::<Vec<_>>(),
            [None, Some(1), Some(2), Some(3), Some(4), None]
        );
        assert_eq!(
            (0..8).map(|i| team_for_bot(i, 2)).collect::<Vec<_>>(),
            [1, 2, 1, 2, 1, 2, 1, 2]
        );
        assert_eq!(
            (0..8).map(|i| team_for_bot(i, 4)).collect::<Vec<_>>(),
            [1, 2, 3, 4, 1, 2, 3, 4]
        );
        assert_eq!(team_for_bot(5, 9), 2, "clamped to four teams");
        assert_eq!(team_for_bot(5, 0), 1);
        // the human's side is dealt last, so with an odd count it has one bot fewer (train 2, t1c)
        let deal = |bots: u32, teams: u16, human: u16| {
            let mut n = [0u32; 5];
            for i in 0..bots {
                n[usize::from(team_for_bot_beside_human(i, teams, human))] += 1;
            }
            n
        };
        assert_eq!(deal(31, 2, 1), [0, 15, 16, 0, 0]);
        assert_eq!(deal(31, 2, 2), [0, 16, 15, 0, 0]);
        assert_eq!(deal(16, 2, 1), [0, 8, 8, 0, 0]);
        assert_eq!(deal(16, 2, 2), [0, 8, 8, 0, 0]);
        assert_eq!(deal(31, 2, 0), [0, 16, 15, 0, 0], "no human_team: as before");
        assert_eq!(deal(31, 2, 3), [0, 16, 15, 0, 0], "out of range: as before");
        assert_eq!(deal(7, 4, 2), [0, 2, 1, 2, 2]);
        assert_eq!(
            (0..4).map(|i| team_for_bot_beside_human(i, 4, 2)).collect::<Vec<_>>(),
            [1, 3, 4, 2]
        );
        assert!(is_playing_team(4) && !is_playing_team(5) && !is_playing_team(0));
    }

    #[test]
    fn bots_are_dealt_by_the_modes_roster() {
        use crate::mode_state::ModeKind;
        let sdm = mode_roster(Some(ModeKind::SquadDeathmatch), "bc2", 4);
        assert_eq!(sdm, ModeRoster { teams: 4, per_team: 4 });
        // 16 asked, a human on team 2: 15 bots, team 2 gets 3.
        let d = deal_teams(16, sdm, &[2], 0);
        assert_eq!(d.len(), 15);
        assert_eq!(d.iter().filter(|&&t| t == 2).count(), 3);
        assert!(
            (1..=4u16)
                .filter(|t| *t != 2)
                .all(|t| d.iter().filter(|&&x| x == t).count() == 4)
        );
        // Squad Rush: 4 v 4 with the human.
        let sqr = deal_teams(16, mode_roster(Some(ModeKind::SquadRush), "vietnam", 0), &[1], 0);
        assert_eq!(sqr, vec![1, 2, 1, 2, 1, 2, 2]);
        // The human on no team yet still takes a place (live-train-2 m4: 8 bots for 4 v 4): 7 bots, 4 v 3, and the
        // game puts the human on the short team.
        let sqr_unplaced = deal_teams(16, mode_roster(Some(ModeKind::SquadRush), "bc2", 0), &[], 1);
        assert_eq!(sqr_unplaced, vec![1, 2, 1, 2, 1, 2, 1]);
        // Conquest 16 a side: 31 bots, team 2 one short; SDM 4 x 4: 15 bots, the last squad one short.
        let cq = deal_teams(32, mode_roster(Some(ModeKind::Conquest), "bc2", 0), &[], 1);
        assert_eq!((cq.len(), cq.iter().filter(|&&t| t == 2).count()), (31, 15));
        let sd = deal_teams(16, sdm, &[], 1);
        assert_eq!((sd.len(), sd.iter().filter(|&&t| t == 4).count()), (15, 3));
        // Conquest in BFBC2 deals as before; BFBC1 caps at 12 a side.
        assert_eq!(
            deal_teams(4, mode_roster(Some(ModeKind::Conquest), "bc2", 0), &[], 0),
            vec![1, 2, 1, 2]
        );
        assert_eq!(
            deal_teams(31, mode_roster(Some(ModeKind::Rush), "bc1", 0), &[1], 0).len(),
            23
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
        // A weak reference cell at 0x3000_0000 pointing at the capture point entity 0x2000_0000.
        m.put_u32(0x3000_0000, 0x2000_0000);
        m.player(P1, 1, 0, SQUAD_FLAG_LEADER, (0x3000_0000, 5, 1));
        m.player(P2, 1, 0, 0, (0x3000_0000, 5, 1));
        m.player(P3, 2, 1, SQUAD_FLAG_LEADER, (0x2000_0100, 2, 0));
        let mut p = SquadPoller::new();
        p.set_target(0x2000_0000, 3, [1.0, 2.0, 3.0]);
        p.set_target(0x2000_0100, 4, [4.0, 5.0, 6.0]);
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
        let done = p.execute(&actions, &mut rec, CommandDisplay::Faithful);
        assert_eq!(rec.joins, vec![(P1, 0)], "a human is never moved");
        assert_eq!(rec.leaders, vec![P2]);
        assert_eq!(
            done[3],
            Executed::Order {
                pid: 10,
                squad: 0,
                zone: 2,
                attack: true,
                shown: false
            }
        );
        assert_eq!(done[4], Executed::UnknownPlayer { pid: 99 });
        let shown = p.execute(&actions[3..4], &mut Recorder::default(), CommandDisplay::Bfbc2Style);
        assert!(matches!(shown[0], Executed::Order { shown: true, .. }));
        assert_eq!(
            bot_cmd_json(&done[0], 12.0),
            r#"{"ev":"bot_cmd","t":12.0,"kind":"join","pid":10,"squad":0,"ok":true}"#
        );
    }

    #[test]
    fn display_defaults_follow_b1() {
        assert!(CommandDisplay::default_for(opfor_vfs::ModeId::Bfbc2).shows_game_orders());
        assert!(CommandDisplay::default_for(opfor_vfs::ModeId::Vietnam).shows_game_orders());
        assert!(!CommandDisplay::default_for(opfor_vfs::ModeId::Bfbc1).shows_game_orders());
        assert!(!CommandDisplay::default_for(opfor_vfs::ModeId::Bf1943).shows_game_orders());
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
}
