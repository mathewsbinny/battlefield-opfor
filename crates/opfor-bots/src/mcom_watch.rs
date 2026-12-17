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
//! **Finding them (round BOT-RUSH-1).** The entity manager's per-type iterator (0x1026AD0 / 0x101FDA0, used for the
//! capture points and the counters) never lists an interaction: the manager files an entity in its per-type bucket
//! (+0x3064) only when the entity's vtable slot +0x40 answers true, and `ServerInteractionEntity`'s (vtable
//! 0x01423AA8) is 0xFF9B40, which answers false. The owner-ring walk of round BOT-MODES-2 (game context +0x04, ring
//! +0xB4) visited 0-1 nodes in live play and found none, so it is retired. Instead the host registers each
//! interaction as the game creates it: `GameInteractionEntityData`'s entity factory record (0x01427B88) has its
//! create at slot +0x08 (0x01427B90 -> 0x6FDC20: two stack arguments, `ret 8`, the new 0x94-byte entity in eax, the
//! only reference to 0x6FDC20 in the exe), and the entity's scalar deleting destructor is vtable slot 3 (0x01423AB4
//! -> 0x6A83E0: `this` in ecx, one flags argument, `ret 4`). Both pointers are swapped for detours that call the
//! original and add or remove the entity here ([`InteractionRegistry`]). Each entry carries the server level's
//! entity owner (game context +0x04) read at creation, so the reader keeps the current level's interactions even if
//! a level's entities were freed without the destructor.
//!
//! **DICE's use test** (0x6A20E0, with 0x6110B0), which the bots must pass through the game's own input path
//! (0x5727A0 on `EiaInteract`): the soldier's team must be the data's `TeamId` (+0xA0, 0 = anyone); its position
//! must lie within `UseWithinRadius` (data +0x90) of the interaction's position; its flat facing (its transform's
//! forward axis, yaw only) must lie within `UseWithinAngle` (data +0x88, degrees) of the flat direction to the point
//! `UseWithinRadius` ahead of the interaction on the interaction's own forward axis (its transform's row +0x20); with
//! `TestIfOccluded` (data +0x94) a ray to the interaction must pass. The hold is `HoldToInteractTime` (data +0xA4).
//! [`InteractionRead::params`] carries them to the use points.

use std::collections::BTreeMap;

use crate::bot_squads::GameMemory;
use crate::opfor_nemesis::McomSnap;

/// `ServerInteractionEntity`'s vtable (written by `GameInteractionEntityData`'s create, 0x6FDC20; slot 2 is getType
/// 0x68F8C0).
pub const INTERACTION_VTABLE: u32 = 0x0142_3AA8;
/// `GameInteractionEntityData`'s factory record slot holding its create, and that create.
pub const INTERACTION_CREATE_SLOT: usize = 0x0142_7B90;
pub const INTERACTION_CREATE: usize = 0x006F_DC20;
/// `ServerInteractionEntity`'s vtable slot 3 (the scalar deleting destructor) and its function.
pub const INTERACTION_DTOR_SLOT: usize = 0x0142_3AB4;
pub const INTERACTION_DTOR: usize = 0x006A_83E0;
/// The most interactions the registry keeps (a level has a few dozen).
pub const REGISTRY_MAX: usize = 4096;

/// The interaction entities alive, each with the level owner it was created under (0 when unknown).
#[derive(Debug, Default)]
pub struct InteractionRegistry {
    entities: BTreeMap<usize, usize>,
    pub inserts: u64,
    pub removals: u64,
    pub dropped: u64,
}

impl InteractionRegistry {
    #[must_use]
    pub const fn new() -> Self {
        Self {
            entities: BTreeMap::new(),
            inserts: 0,
            removals: 0,
            dropped: 0,
        }
    }

    /// A created interaction. When full, entries of other owners make room first; a registry full of the same
    /// owner's entries drops the new one.
    pub fn insert(&mut self, entity: usize, owner: usize) {
        if entity < 0x1_0000 {
            return;
        }
        if self.entities.len() >= REGISTRY_MAX && !self.entities.contains_key(&entity) {
            self.entities.retain(|_, o| *o == owner);
            if self.entities.len() >= REGISTRY_MAX {
                self.dropped += 1;
                return;
            }
        }
        self.inserts += 1;
        self.entities.insert(entity, owner);
    }

    /// A destroyed interaction.
    pub fn remove(&mut self, entity: usize) {
        if self.entities.remove(&entity).is_some() {
            self.removals += 1;
        }
    }

    /// Forgets an entity the reader found is no longer an interaction (its memory was reused).
    pub fn forget(&mut self, entity: usize) {
        self.entities.remove(&entity);
    }

    pub fn len(&self) -> usize {
        self.entities.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entities.is_empty()
    }

    /// The interactions of the level whose entity owner is `owner`, in address order; every entry when none was
    /// created under it (the owner was not readable at creation).
    #[must_use]
    pub fn level(&self, owner: usize) -> Vec<usize> {
        let mine: Vec<usize> = self
            .entities
            .iter()
            .filter(|(_, o)| **o == owner)
            .map(|(e, _)| *e)
            .collect();
        if mine.is_empty() {
            self.entities.keys().copied().collect()
        } else {
            mine
        }
    }
}

/// DICE's use values of one interaction (from its data and transform). `None`: not readable.
#[derive(Copy, Clone, Debug, Default, PartialEq)]
pub struct UseParams {
    /// `HoldToInteractTime`, seconds.
    pub hold_s: Option<f32>,
    /// `UseWithinRadius`, metres.
    pub radius_m: Option<f32>,
    /// `UseWithinAngle`, degrees.
    pub angle_deg: Option<f32>,
    /// `TestIfOccluded`.
    pub occlusion_test: bool,
    /// The interaction's forward axis (Frostbite, its transform's row +0x20).
    pub facing_fb: Option<[f32; 3]>,
}

/// The data's `UseWithinAngle`, `UseWithinRadius`, `TestIfOccluded` and `HoldToInteractTime`.
pub const DATA_ANGLE_OFFSET: usize = 0x88;
pub const DATA_RADIUS_OFFSET: usize = 0x90;
pub const DATA_OCCLUSION_OFFSET: usize = 0x94;
pub const DATA_HOLD_OFFSET: usize = 0xA4;
/// The entity's data pointer.
pub const ENTITY_DATA_OFFSET: usize = 0x0C;

fn read_f32(mem: &impl GameMemory, addr: usize, lo: f32, hi: f32) -> Option<f32> {
    mem.read_u32(addr)
        .map(f32::from_bits)
        .filter(|v| v.is_finite() && (lo..=hi).contains(v))
}

/// One interaction read from memory: `None` unless `entity` still has the interaction's vtable and readable data.
/// The transform (position and forward axis, Frostbite) comes from the caller (it is a game call).
pub fn read_interaction(
    mem: &impl GameMemory,
    entity: usize,
    transform: Option<([f32; 3], [f32; 3])>,
) -> Option<InteractionRead> {
    if mem.read_u32(entity)? != INTERACTION_VTABLE {
        return None;
    }
    let data = mem.read_u32(entity + ENTITY_DATA_OFFSET)? as usize;
    if data < 0x1_0000 {
        return None;
    }
    let kind = mem.read_u32(data + DATA_TYPE_OFFSET)?;
    let flags = mem.read_u8(entity + ENTITY_FLAGS_OFFSET)?;
    let (pos_fb, fwd) = transform?;
    let facing_fb = {
        let len = (fwd[0] * fwd[0] + fwd[1] * fwd[1] + fwd[2] * fwd[2]).sqrt();
        (len.is_finite() && len > 0.5).then(|| [fwd[0] / len, fwd[1] / len, fwd[2] / len])
    };
    Some(InteractionRead {
        kind,
        team: mem
            .read_u32(data + DATA_TEAM_OFFSET)
            .and_then(|t| u16::try_from(t).ok())
            .filter(|t| (1..=2).contains(t)),
        pos_fb,
        enabled: flags & ENTITY_ENABLED_BIT != 0,
        params: UseParams {
            hold_s: read_f32(mem, data + DATA_HOLD_OFFSET, 0.0, 60.0),
            radius_m: read_f32(mem, data + DATA_RADIUS_OFFSET, 0.1, 50.0),
            angle_deg: read_f32(mem, data + DATA_ANGLE_OFFSET, 0.0, 360.0),
            occlusion_test: mem.read_u8(data + DATA_OCCLUSION_OFFSET).is_some_and(|b| b != 0),
            facing_fb,
        },
    })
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
    /// DICE's use values (round BOT-RUSH-1).
    pub params: UseParams,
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
    /// The arm and defuse interactions' use values (round BOT-RUSH-1).
    arm_use: UseParams,
    defuse_use: UseParams,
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
    /// The level the M-COMs belong to (its entity owner; round BOT-RUSH-1).
    level: usize,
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

    /// Starts over when `level` (the level's entity owner) is not the one the M-COMs were read on. Returns whether
    /// it started over (a new level: the M-COMs known so far were another level's).
    pub fn set_level(&mut self, level: usize) -> bool {
        if self.level == level {
            return false;
        }
        let had = !self.mcoms.is_empty();
        self.level = level;
        self.mcoms.clear();
        self.reads = 0;
        had
    }

    /// One read of the level's interactions. Arm and defuse interactions within [`PAIR_M`] are one M-COM (new ones
    /// get the next zone id); other interaction kinds are ignored. Returns whether the M-COMs or their states
    /// changed.
    pub fn observe(&mut self, reads: &[InteractionRead]) -> bool {
        self.reads += 1;
        let before: Vec<Mcom> = self.mcoms.clone();
        let mut seen: Vec<(bool, bool)> = vec![(false, false); self.mcoms.len()];
        for r in reads.iter().filter(|r| r.kind == IE_ARM_SDK || r.kind == IE_DEFUSE_SDK) {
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
                        arm_use: UseParams::default(),
                        defuse_use: UseParams::default(),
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
                m.arm_use = r.params;
            } else {
                seen[i].1 = true;
                m.defuse_on = r.enabled;
                m.defuse_use = r.params;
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
                arm_use: m.arm_use,
                defuse_use: m.defuse_use,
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
            params: UseParams::default(),
        }
    }

    fn defuse(pos: [f32; 3], on: bool) -> InteractionRead {
        InteractionRead {
            kind: IE_DEFUSE_SDK,
            team: Some(2),
            pos_fb: pos,
            enabled: on,
            params: UseParams::default(),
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

    /// Round BOT-RUSH-1: interactions are registered at creation and leave at destruction; each level's are kept
    /// apart by the entity owner they were created under.
    #[test]
    fn the_registry_keeps_each_levels_interactions_until_they_are_destroyed() {
        let mut r = InteractionRegistry::new();
        let (lvl1, lvl2) = (0x0A00_0000usize, 0x0B00_0000usize);
        r.insert(0x30_0000, lvl1);
        r.insert(0x30_0100, lvl1);
        r.insert(0x10, lvl1);
        assert_eq!(r.len(), 2, "a null-ish create result is not registered");
        assert_eq!(r.level(lvl1), vec![0x30_0000, 0x30_0100]);
        r.remove(0x30_0000);
        r.remove(0x30_0000);
        assert_eq!((r.level(lvl1), r.removals), (vec![0x30_0100], 1));
        // The next level: its interactions only, even when the old level's were never destroyed.
        r.insert(0x40_0000, lvl2);
        assert_eq!(r.level(lvl2), vec![0x40_0000]);
        // Created while the owner was unreadable: no entry matches, so every entry is offered (the reader's vtable
        // check sorts them out).
        assert_eq!(r.level(0), vec![0x30_0100, 0x40_0000]);
        r.forget(0x30_0100);
        assert_eq!(r.len(), 1);
    }

    #[test]
    fn a_full_registry_makes_room_from_other_levels_first() {
        let mut r = InteractionRegistry::new();
        for i in 0..REGISTRY_MAX {
            r.insert(0x100_0000 + i * 0x100, 1);
        }
        r.insert(0x900_0000, 2);
        assert_eq!(r.level(2), vec![0x900_0000]);
        assert_eq!(r.len(), 1, "the other level's entries went");
        for i in 0..REGISTRY_MAX {
            r.insert(0x100_0000 + i * 0x100, 2);
        }
        assert_eq!(r.len(), REGISTRY_MAX);
        r.insert(0x9900_0000, 2);
        assert_eq!((r.len(), r.dropped), (REGISTRY_MAX, 1));
    }

    /// A synthetic interaction: data offsets -> `InteractionRead`, DICE's use values included.
    #[test]
    fn an_interaction_reads_its_kind_team_state_and_use_values() {
        let (e, d) = (0x30_0000usize, 0x50_0000usize);
        let mut m = std::collections::BTreeMap::new();
        m.insert(e, INTERACTION_VTABLE);
        m.insert(e + ENTITY_DATA_OFFSET, d as u32);
        m.insert(e + ENTITY_FLAGS_OFFSET, u32::from(ENTITY_ENABLED_BIT));
        m.insert(d + DATA_TYPE_OFFSET, IE_ARM_SDK);
        m.insert(d + DATA_TEAM_OFFSET, 1);
        m.insert(d + DATA_HOLD_OFFSET, 2.0f32.to_bits());
        m.insert(d + DATA_RADIUS_OFFSET, 2.5f32.to_bits());
        m.insert(d + DATA_ANGLE_OFFSET, 45.0f32.to_bits());
        m.insert(d + DATA_OCCLUSION_OFFSET, 1);
        let mem = Words(m);
        let t = Some(([177.07, 69.3, 467.82], [0.0, 0.0, -2.0]));
        let r = read_interaction(&mem, e, t).expect("read");
        assert_eq!((r.kind, r.team, r.enabled), (IE_ARM_SDK, Some(1), true));
        assert_eq!(r.pos_fb, [177.07, 69.3, 467.82]);
        assert_eq!(
            r.params,
            UseParams {
                hold_s: Some(2.0),
                radius_m: Some(2.5),
                angle_deg: Some(45.0),
                occlusion_test: true,
                facing_fb: Some([0.0, 0.0, -1.0]),
            }
        );
        // Another vtable (the memory was reused), no transform, or unreadable data: nothing.
        let mut other = mem.0.clone();
        other.insert(e, 0x0141_C508);
        assert!(read_interaction(&Words(other), e, t).is_none());
        assert!(read_interaction(&mem, e, None).is_none());
        let mut nodata = mem.0.clone();
        nodata.insert(e + ENTITY_DATA_OFFSET, 0);
        assert!(read_interaction(&Words(nodata), e, t).is_none());
        // Out-of-range values read as unknown.
        let mut odd = mem.0.clone();
        odd.insert(d + DATA_RADIUS_OFFSET, f32::NAN.to_bits());
        odd.insert(d + DATA_HOLD_OFFSET, (-1.0f32).to_bits());
        let r = read_interaction(&Words(odd), e, t).expect("read");
        assert_eq!((r.params.radius_m, r.params.hold_s), (None, None));
    }

    #[test]
    fn a_new_level_starts_the_watch_over() {
        let mut w = McomWatch::new();
        assert!(!w.set_level(7), "the first level: nothing to drop");
        w.observe(&[arm(A, true), defuse(A_DEF, false)]);
        assert!(!w.set_level(7));
        assert!(!w.is_empty());
        assert!(w.set_level(8), "another level: the old M-COMs go");
        assert!(w.is_empty());
        w.observe(&[arm(B, true), defuse(B, false)]);
        assert_eq!(w.snaps()[0].zone_id, MCOM_ZONE_BASE, "zone ids start over");
    }

    #[test]
    fn the_snaps_carry_each_sides_use_values() {
        let mut w = McomWatch::new();
        let mut a = arm(A, true);
        a.params.hold_s = Some(2.0);
        a.params.radius_m = Some(2.5);
        let mut d = defuse(A_DEF, false);
        d.params.hold_s = Some(5.0);
        w.observe(&[a, d]);
        let s = w.snaps();
        assert_eq!(s[0].arm_use.hold_s, Some(2.0));
        assert_eq!(s[0].arm_use.radius_m, Some(2.5));
        assert_eq!(s[0].defuse_use.hold_s, Some(5.0));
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
            params: UseParams::default(),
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
            !w.observe(&[arm(A, true), defuse(A_DEF, false), arm(B, true), defuse(B, false)]),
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
        w.observe(&[arm(A, true), defuse(A_DEF, false), arm(C, false), defuse(C, false)]);
        w.observe(&[arm(A, true), defuse(A_DEF, false), arm(C, false), defuse(C, false)]);
        let s = w.snaps();
        assert!(!s[1].destroyed && !s[1].in_play);
        // A blows up: both off, destroyed on the second read.
        w.observe(&[arm(A, false), defuse(A_DEF, false), arm(C, false), defuse(C, false)]);
        assert!(!w.snaps()[0].destroyed, "one read is not enough");
        w.observe(&[arm(A, false), defuse(A_DEF, false), arm(C, true), defuse(C, false)]);
        let s = w.snaps();
        assert!(s[0].destroyed && !s[0].in_play && !s[0].armed);
        assert!(s[1].in_play, "the next stage's M-COM is in play");
        // A destroyed M-COM stays destroyed (its interactions may be re-enabled by nothing, but never count again).
        w.observe(&[arm(A, true), defuse(A_DEF, false), arm(C, true), defuse(C, false)]);
        assert!(w.snaps()[0].destroyed);
    }

    #[test]
    fn mcoms_come_in_the_order_they_came_into_play() {
        let mut w = McomWatch::new();
        // C is discovered first but comes into play after B.
        w.observe(&[arm(C, false), defuse(C, false), arm(B, false), defuse(B, false)]);
        let first = w.snaps();
        assert_eq!(first[0].pos_fb, C);
        w.observe(&[arm(C, false), defuse(C, false), arm(B, true), defuse(B, false)]);
        w.observe(&[arm(C, true), defuse(C, false), arm(B, true), defuse(B, false)]);
        let s = w.snaps();
        assert_eq!(s[0].pos_fb, B, "B came into play first");
        assert_eq!(s[1].pos_fb, C);
        assert_eq!(s[0].zone_id, MCOM_ZONE_BASE + 1, "zone ids stay with their M-COM");
    }
}
