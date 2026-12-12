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

use crate::opfor_nemesis::McomSnap;

/// `ServerInteractionEntity`'s run-time type object (getType 0x68F8C0 returns it).
pub const INTERACTION_TYPEINFO: usize = 0x01BF_2668;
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
