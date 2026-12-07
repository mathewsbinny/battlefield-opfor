//! Rush M-COMs read live from their arm and defuse interactions (round BOT-37).
//!
//! Every M-COM of a DICE Rush level is a placed objective model with two `GameInteractionEntityData` next to it (the
//! same position to a centimetre): `Arm` (`InteractionEntityType` `IEArmSDK`, the attackers' `TeamId`) and `Defuse`
//! (`IEDefuseSDK`, the defenders'). The level's event graph switches them (MP_005GR, every M-COM alike):
//!
//! - `Arm.OnInteraction` enables `Defuse`; `Defuse.OnEnabled` disables `Arm` (the charge is planted);
//! - `Defuse.OnInteraction` enables `Arm`; `Arm.OnEnabled` disables `Defuse` (defused); the charge timer's
//!   `OnDisabled` enables `Arm` too;
//! - the M-COM's `onDestroyed` disables both; a stage's capture point `OnEnabled` enables `Arm` (the stage starts).
//!
//! So the armed state lives in the two interactions' enabled bits: armed = `Defuse` enabled and `Arm` not; in play =
//! either enabled; destroyed = was in play and now neither is. The server interaction (`ServerInteractionEntity`,
//! run-time type object 0x01BF2668, its getType 0x68F8C0) keeps its data at +0xC (`InteractionEntityType` data +0xAC,
//! `TeamId` data +0xA0) and the enabled bit in the entity's flags (+0x26 bit 3: `Enable` 0x61AD20 acts only while it
//! is clear, `Disable` 0x610F10 only while it is set; the interaction sends the same bit to the clients, 0x68F940).
//!
//! Everything read here is on every player's HUD: the M-COMs in play are marked for both teams, a planted charge
//! blinks its marker and plays the "charge planted" voice-over to both teams, a destroyed M-COM leaves the HUD.
//!
//! **Finding them (round BOT-MODES-2).** The entity manager's per-type iterator (0x1026AD0 / 0x101FDA0, used for the
//! capture points and the counters) never lists an interaction: the manager files an entity in its per-type bucket
//! (+0x3064) only when the entity's vtable slot +0x40 answers true (0x1037FC0, from 0x1038210), and
//! `ServerInteractionEntity`'s (vtable 0x01423AA8) is 0xFF9B40 (`xor al, al`); the capture point's (0x007119A0) and
//! the ticket counter's (0x0066A1D0) answer 1. DICE's own code finds interactions by a spatial query around the
//! soldier (0x6C6930). So the level's whole entity list is walked instead: the server level's entity owner (the game
//! context 0x547BF0 +0x04; 0x567DF0 stores it at the level +0x84 and in the context +0x04) holds every entity in the
//! ring at +0xB4 (node: next +0, previous +4, entity +8; the level unload walks it in 0x6763C0 / 0x627CA0), and an
//! interaction is the entity whose vtable is `ServerInteractionEntity`'s. Live-train-2 read "armed 0 of 0" on
//! MP_004, MP_012GR and MP_005SR from the iterator.

use crate::bot_squads::GameMemory;
use crate::opfor_nemesis::McomSnap;

/// `ServerInteractionEntity`'s run-time type object (getType 0x68F8C0 returns it). Not read since round BOT-MODES-2
/// (the type iterator never lists this type); kept as the reference for the ring walk's vtable.
#[allow(dead_code)]
pub const INTERACTION_TYPEINFO: usize = 0x01BF_2668;
/// `ServerInteractionEntity`'s vtable (written by `GameInteractionEntityData`'s create, 0x6FDC20; slot 2 is getType
/// 0x68F8C0).
pub const INTERACTION_VTABLE: u32 = 0x0142_3AA8;
/// The entity owner's ring of every entity of the level (0x6763C0 / 0x627CA0).
pub const ENTITY_RING_OFFSET: usize = 0xB4;
/// A node's entity.
pub const RING_NODE_ENTITY: usize = 0x08;
/// The most ring nodes walked in one pass (a level has a few thousand entities; a broken ring stops here).
pub const RING_MAX_NODES: usize = 65_536;

/// The interactions on the entity owner's ring: (nodes walked, the interaction entities, in ring order). A node
/// that cannot be read, or a ring longer than [`RING_MAX_NODES`], ends the walk.
pub fn ring_interactions(mem: &impl GameMemory, owner: usize) -> (usize, Vec<usize>) {
    let head = owner.wrapping_add(ENTITY_RING_OFFSET);
    let mut out = Vec::new();
    let mut walked = 0usize;
    let Some(mut node) = mem.read_u32(head).map(|v| v as usize) else {
        return (0, out);
    };
    while node != head && node >= 0x1_0000 && walked < RING_MAX_NODES {
        walked += 1;
        if let Some(e) = mem.read_u32(node + RING_NODE_ENTITY).map(|v| v as usize)
            && e >= 0x1_0000
            && mem.read_u32(e) == Some(INTERACTION_VTABLE)
        {
            out.push(e);
        }
        match mem.read_u32(node) {
            Some(n) => node = n as usize,
            None => break,
        }
    }
    (walked, out)
}
/// `InteractionEntityType::IEArmSDK`.
pub const IE_ARM_SDK: u32 = 2;
/// `InteractionEntityType::IEDefuseSDK`.
pub const IE_DEFUSE_SDK: u32 = 3;
/// The entity's flags byte (+0x26) and its enabled bit.
pub const ENTITY_FLAGS_OFFSET: usize = 0x26;
pub const ENTITY_ENABLED_BIT: u8 = 0x08;
/// `GameInteractionEntityData`: `TeamId` and `InteractionEntityType` (data at entity +0xC).
pub const DATA_TEAM_OFFSET: usize = 0xA0;
pub const DATA_TYPE_OFFSET: usize = 0xAC;
/// How far apart an M-COM's arm and defuse interactions may stand, metres (DICE's: about 0.02 m).
pub const PAIR_M: f32 = 3.0;
/// The bridge's zone id of the first live M-COM (capture points use 1 ..= 32).
pub const MCOM_ZONE_BASE: u32 = 101;
/// Reads in a row with both interactions off before an M-COM that was in play counts as destroyed (one read
/// could fall between an `Enable` and the other side's `Disable`).
pub const DESTROYED_READS: u8 = 2;

/// One interaction as the game holds it.
#[derive(Copy, Clone, Debug, PartialEq)]
pub struct InteractionRead {
    pub kind: u32,
    pub team: Option<u16>,
    pub pos_fb: [f32; 3],
    pub enabled: bool,
}

/// One M-COM's live state.
#[derive(Copy, Clone, Debug, PartialEq)]
struct Mcom {
    zone_id: u32,
    pos_fb: [f32; 3],
    /// The defuse interaction's team (the defenders); the arm's other side when only the arm was read.
    defender_team: u16,
    arm_on: bool,
    defuse_on: bool,
    /// The read it was first seen in play (stage order).
    in_play_since: Option<u64>,
    off_reads: u8,
    destroyed: bool,
}

/// The level's M-COMs, kept across reads.
#[derive(Debug, Default)]
pub struct McomWatch {
    mcoms: Vec<Mcom>,
    reads: u64,
}

fn dist2(a: [f32; 3], b: [f32; 3]) -> f32 {
    (a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)
}

fn other_side(team: Option<u16>) -> u16 {
    match team {
        Some(1) => 2,
        _ => 1,
    }
}

impl McomWatch {
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// Whether any M-COM is known.
    pub fn is_empty(&self) -> bool {
        self.mcoms.is_empty()
    }

    /// One read of the level's interactions. Arm and defuse interactions within [`PAIR_M`] are one M-COM (new ones
    /// get the next zone id); other interaction kinds are ignored. Returns whether the M-COMs or their states
    /// changed.
    pub fn observe(&mut self, reads: &[InteractionRead]) -> bool {
        self.reads += 1;
        let before: Vec<Mcom> = self.mcoms.clone();
        let mut seen: Vec<(bool, bool)> = vec![(false, false); self.mcoms.len()];
        for r in reads
            .iter()
            .filter(|r| r.kind == IE_ARM_SDK || r.kind == IE_DEFUSE_SDK)
        {
            let i = match self
                .mcoms
                .iter()
                .position(|m| dist2(m.pos_fb, r.pos_fb) <= PAIR_M * PAIR_M)
            {
                Some(i) => i,
                None => {
                    self.mcoms.push(Mcom {
                        zone_id: MCOM_ZONE_BASE + u32::try_from(self.mcoms.len()).unwrap_or(0),
                        pos_fb: r.pos_fb,
                        defender_team: if r.kind == IE_DEFUSE_SDK {
                            r.team.unwrap_or(2)
                        } else {
                            other_side(r.team)
                        },
                        arm_on: false,
                        defuse_on: false,
                        in_play_since: None,
                        off_reads: 0,
                        destroyed: false,
                    });
                    seen.push((false, false));
                    self.mcoms.len() - 1
                }
            };
            let m = &mut self.mcoms[i];
            if r.kind == IE_ARM_SDK {
                seen[i].0 = true;
                m.arm_on = r.enabled;
            } else {
                seen[i].1 = true;
                m.defuse_on = r.enabled;
                if let Some(t) = r.team {
                    m.defender_team = t;
                }
            }
        }
        let read = self.reads;
        for (m, (arm_seen, defuse_seen)) in self.mcoms.iter_mut().zip(seen) {
            // An interaction gone from the level counts as off.
            if !arm_seen {
                m.arm_on = false;
            }
            if !defuse_seen {
                m.defuse_on = false;
            }
            if m.destroyed {
                m.arm_on = false;
                m.defuse_on = false;
                continue;
            }
            if m.arm_on || m.defuse_on {
                m.off_reads = 0;
                m.in_play_since.get_or_insert(read);
            } else if m.in_play_since.is_some() {
                m.off_reads = m.off_reads.saturating_add(1);
                if m.off_reads >= DESTROYED_READS {
                    m.destroyed = true;
                }
            }
        }
        // Stage order: in play first (earliest first), then the ones never in play, each in discovery order.
        self.mcoms
            .sort_by_key(|m| (m.in_play_since.unwrap_or(u64::MAX), m.zone_id));
        before.len() != self.mcoms.len()
            || before.iter().zip(&self.mcoms).any(|(a, b)| {
                a.zone_id != b.zone_id
                    || a.destroyed != b.destroyed
                    || (a.in_play_since.is_some(), a.defuse_on && !a.arm_on)
                        != (b.in_play_since.is_some(), b.defuse_on && !b.arm_on)
                    || (a.arm_on || a.defuse_on) != (b.arm_on || b.defuse_on)
            })
    }

    /// The M-COMs as the bridge takes them, in stage order.
    #[must_use]
    pub fn snaps(&self) -> Vec<McomSnap> {
        self.mcoms
            .iter()
            .map(|m| McomSnap {
                zone_id: m.zone_id,
                pos_fb: m.pos_fb,
                defender_team: m.defender_team,
                armed: !m.destroyed && m.defuse_on && !m.arm_on,
                destroyed: m.destroyed,
                in_play: !m.destroyed && (m.arm_on || m.defuse_on),
            })
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn arm(pos: [f32; 3], on: bool) -> InteractionRead {
        InteractionRead {
            kind: IE_ARM_SDK,
            team: Some(1),
            pos_fb: pos,
            enabled: on,
        }
    }

    fn defuse(pos: [f32; 3], on: bool) -> InteractionRead {
        InteractionRead {
            kind: IE_DEFUSE_SDK,
            team: Some(2),
            pos_fb: pos,
            enabled: on,
        }
    }

    /// A sparse memory of u32 words.
    struct Words(std::collections::BTreeMap<usize, u32>);

    impl GameMemory for Words {
        fn read_u32(&self, addr: usize) -> Option<u32> {
            self.0.get(&addr).copied()
        }
        fn read_u8(&self, addr: usize) -> Option<u8> {
            self.0.get(&addr).map(|v| *v as u8)
        }
    }

    /// Round BOT-MODES-2: the interactions come from the owner's entity ring, not the per-type iterator.
    #[test]
    fn interactions_are_found_on_the_owners_entity_ring() {
        let owner = 0x10_0000usize;
        let head = owner + ENTITY_RING_OFFSET;
        let nodes = [0x20_0000usize, 0x20_0100, 0x20_0200, 0x20_0300];
        let ents = [0x30_0000usize, 0x30_0100, 0x30_0200, 0x30_0300];
        let vtables = [
            0x0141_C508u32,
            INTERACTION_VTABLE,
            0x0142_4850,
            INTERACTION_VTABLE,
        ];
        let mut m = std::collections::BTreeMap::new();
        m.insert(head, nodes[0] as u32);
        for i in 0..nodes.len() {
            let next = if i + 1 < nodes.len() {
                nodes[i + 1]
            } else {
                head
            };
            m.insert(nodes[i], next as u32);
            m.insert(nodes[i] + RING_NODE_ENTITY, ents[i] as u32);
            m.insert(ents[i], vtables[i]);
        }
        let mem = Words(m);
        assert_eq!(ring_interactions(&mem, owner), (4, vec![ents[1], ents[3]]));
        // An empty ring (the head points at itself) and an unreadable owner give nothing.
        let empty = Words([(head, head as u32)].into_iter().collect());
        assert_eq!(ring_interactions(&empty, owner), (0, vec![]));
        assert_eq!(
            ring_interactions(&Words(Default::default()), owner),
            (0, vec![])
        );
        // A ring that never closes stops at the cap.
        let mut lp = std::collections::BTreeMap::new();
        lp.insert(head, nodes[0] as u32);
        lp.insert(nodes[0], nodes[0] as u32);
        assert_eq!(ring_interactions(&Words(lp), owner).0, RING_MAX_NODES);
    }

    const A: [f32; 3] = [177.07, 69.30, 467.82];
    const A_DEF: [f32; 3] = [177.08, 69.30, 467.82];
    const B: [f32; 3] = [180.27, 69.86, 406.22];
    const C: [f32; 3] = [-50.0, 70.0, 100.0];

    #[test]
    fn arm_and_defuse_pairs_are_one_mcom_and_the_defuse_side_names_the_defenders() {
        let mut w = McomWatch::new();
        let other = InteractionRead {
            kind: 0,
            team: None,
            pos_fb: [0.0; 3],
            enabled: true,
        };
        assert!(w.observe(&[
            arm(A, true),
            defuse(A_DEF, false),
            arm(B, true),
            defuse(B, false),
            other
        ]));
        let s = w.snaps();
        assert_eq!(s.len(), 2, "two M-COMs, the other interaction ignored");
        assert_eq!(s[0].zone_id, MCOM_ZONE_BASE);
        assert_eq!(s[0].defender_team, 2);
        assert!(s.iter().all(|m| m.in_play && !m.armed && !m.destroyed));
        assert!(
            !w.observe(&[
                arm(A, true),
                defuse(A_DEF, false),
                arm(B, true),
                defuse(B, false)
            ]),
            "no change"
        );
    }

    #[test]
    fn a_planted_charge_reads_armed_until_defused() {
        let mut w = McomWatch::new();
        w.observe(&[arm(A, true), defuse(A_DEF, false)]);
        // Arm.OnInteraction enables Defuse, Defuse.OnEnabled disables Arm.
        assert!(w.observe(&[arm(A, false), defuse(A_DEF, true)]));
        assert!(w.snaps()[0].armed && w.snaps()[0].in_play);
        // Defused: Arm enabled again, Defuse disabled.
        assert!(w.observe(&[arm(A, true), defuse(A_DEF, false)]));
        assert!(!w.snaps()[0].armed);
        // One read between the two switches (both on) is not armed either.
        w.observe(&[arm(A, true), defuse(A_DEF, true)]);
        assert!(!w.snaps()[0].armed);
    }

    #[test]
    fn destroyed_after_two_reads_with_both_off_and_never_before_play() {
        let mut w = McomWatch::new();
        // Stage 2's M-COM (C) is not in play yet: both off, and it is not destroyed.
        w.observe(&[
            arm(A, true),
            defuse(A_DEF, false),
            arm(C, false),
            defuse(C, false),
        ]);
        w.observe(&[
            arm(A, true),
            defuse(A_DEF, false),
            arm(C, false),
            defuse(C, false),
        ]);
        let s = w.snaps();
        assert!(!s[1].destroyed && !s[1].in_play);
        // A blows up: both off, destroyed on the second read.
        w.observe(&[
            arm(A, false),
            defuse(A_DEF, false),
            arm(C, false),
            defuse(C, false),
        ]);
        assert!(!w.snaps()[0].destroyed, "one read is not enough");
        w.observe(&[
            arm(A, false),
            defuse(A_DEF, false),
            arm(C, true),
            defuse(C, false),
        ]);
        let s = w.snaps();
        assert!(s[0].destroyed && !s[0].in_play && !s[0].armed);
        assert!(s[1].in_play, "the next stage's M-COM is in play");
        // A destroyed M-COM stays destroyed (its interactions may be re-enabled by nothing, but never count again).
        w.observe(&[
            arm(A, true),
            defuse(A_DEF, false),
            arm(C, true),
            defuse(C, false),
        ]);
        assert!(w.snaps()[0].destroyed);
    }

    #[test]
    fn mcoms_come_in_the_order_they_came_into_play() {
        let mut w = McomWatch::new();
        // C is discovered first but comes into play after B.
        w.observe(&[
            arm(C, false),
            defuse(C, false),
            arm(B, false),
            defuse(B, false),
        ]);
        let first = w.snaps();
        assert_eq!(first[0].pos_fb, C);
        w.observe(&[
            arm(C, false),
            defuse(C, false),
            arm(B, true),
            defuse(B, false),
        ]);
        w.observe(&[
            arm(C, true),
            defuse(C, false),
            arm(B, true),
            defuse(B, false),
        ]);
        let s = w.snaps();
        assert_eq!(s[0].pos_fb, B, "B came into play first");
        assert_eq!(s[1].pos_fb, C);
        assert_eq!(
            s[0].zone_id,
            MCOM_ZONE_BASE + 1,
            "zone ids stay with their M-COM"
        );
    }
}
