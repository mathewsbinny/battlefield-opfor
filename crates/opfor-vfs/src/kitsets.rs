//! Per-era kit sets: which kits each team of an era's levels offers, by name, and what each kit carries
//! (BF43-FIX-03).
//!
//! An era's kit set is data (`data/kitsets/*.kits`), not code: the deploy screen of a console era reads the level's
//! own team kits (`extern.kits`, one `[SoldierEntityData.Name, index]` pair per kit of the player's team), so the
//! kits the level's `TeamData` lists, their names and their order are what that screen shows. `opfor-cli era-tags`
//! writes a kit set into the installed level bundles; the mode table's `kit_count` is the kit set's.
//!
//! BF1943 Vanilla ([`bf1943_vanilla`]) is BF1943's own three kits a side (Infantry, Rifleman, Scout). A BF1943+ kit
//! set (four kits, BF43-SETUP-01) is a second file of the same form.

/// One weapon of a kit: the BFBC2 weapon slot and the `SoldierWeaponAsset` partition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitWeapon {
    pub slot: u8,
    pub partition: String,
}

/// One kit: the `SoldierEntityData.Name` the deploy screen matches, the soldier partition written, the source kit
/// it reproduces and its weapons.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kit {
    pub name: String,
    pub soldier: String,
    pub source: String,
    pub weapons: Vec<KitWeapon>,
}

/// One team: its `TeamData` partition and its kits, in the order the team lists them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitTeam {
    pub team: String,
    pub kits: Vec<Kit>,
}

/// A kit set: its id and its teams.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitSet {
    pub id: String,
    pub teams: Vec<KitTeam>,
}

/// The number of weapon slots a BFBC2 soldier's `Weapons` array has.
pub const WEAPON_SLOTS: u8 = 9;

const BF1943_VANILLA: &str = include_str!("../data/kitsets/bf1943_vanilla.kits");

/// BF1943 Vanilla's kit set (BF1943's own three kits a side).
///
/// # Panics
/// Never for the committed file (its parse is tested).
#[must_use]
pub fn bf1943_vanilla() -> KitSet {
    KitSet::parse(BF1943_VANILLA).expect("bf1943_vanilla.kits parses")
}

impl KitSet {
    /// Parses a kit set file (`kitset`, `team`, `kit`, `slot` lines; `#` starts a comment).
    ///
    /// # Errors
    /// A line that is not one of those, a `kit` before any `team`, a `slot` before any `kit`, a slot outside
    /// `0..9` or used twice in a kit, a team without kits, or no `kitset` line.
    pub fn parse(text: &str) -> Result<Self, String> {
        let mut id: Option<String> = None;
        let mut teams: Vec<KitTeam> = Vec::new();
        for (n, raw) in text.lines().enumerate() {
            let line = raw.split('#').next().unwrap_or("").trim();
            if line.is_empty() {
                continue;
            }
            let at = n + 1;
            let words: Vec<&str> = line.split_whitespace().collect();
            match words.as_slice() {
                ["kitset", name] => id = Some((*name).to_string()),
                ["team", partition] => teams.push(KitTeam {
                    team: (*partition).to_string(),
                    kits: Vec::new(),
                }),
                ["kit", name, soldier, source] => {
                    let team = teams
                        .last_mut()
                        .ok_or_else(|| format!("line {at}: kit before any team"))?;
                    team.kits.push(Kit {
                        name: (*name).to_string(),
                        soldier: (*soldier).to_string(),
                        source: (*source).to_string(),
                        weapons: Vec::new(),
                    });
                }
                ["slot", slot, partition] => {
                    let kit = teams
                        .last_mut()
                        .and_then(|t| t.kits.last_mut())
                        .ok_or_else(|| format!("line {at}: slot before any kit"))?;
                    let slot: u8 =
                        slot.parse()
                            .ok()
                            .filter(|s| *s < WEAPON_SLOTS)
                            .ok_or_else(|| {
                                format!("line {at}: slot `{slot}` is not 0-{}", WEAPON_SLOTS - 1)
                            })?;
                    if kit.weapons.iter().any(|w| w.slot == slot) {
                        return Err(format!(
                            "line {at}: slot {slot} given twice for kit {}",
                            kit.name
                        ));
                    }
                    kit.weapons.push(KitWeapon {
                        slot,
                        partition: (*partition).to_string(),
                    });
                }
                _ => return Err(format!("line {at}: not a kit set line: `{line}`")),
            }
        }
        let id = id.ok_or("no `kitset` line")?;
        if let Some(t) = teams.iter().find(|t| t.kits.is_empty()) {
            return Err(format!("team {} has no kits", t.team));
        }
        Ok(Self { id, teams })
    }

    /// The kits a team offers: the largest team's count (every team of the shipped sets has the same).
    #[must_use]
    pub fn kit_count(&self) -> u8 {
        let n = self.teams.iter().map(|t| t.kits.len()).max().unwrap_or(0);
        u8::try_from(n).unwrap_or(u8::MAX)
    }

    /// The team whose `TeamData` partition is `partition` (case-insensitive).
    #[must_use]
    pub fn team(&self, partition: &str) -> Option<&KitTeam> {
        self.teams
            .iter()
            .find(|t| t.team.eq_ignore_ascii_case(partition))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bf1943_vanilla_is_bf1943s_three_kits_a_side() {
        let set = bf1943_vanilla();
        assert_eq!(set.id, "bf1943-vanilla");
        assert_eq!(set.kit_count(), 3);
        assert_eq!(set.teams.len(), 2);
        for team in &set.teams {
            // BF1943's own order (Support, Assault, Specialist) and names, which its deploy screen matches
            let names: Vec<&str> = team.kits.iter().map(|k| k.name.as_str()).collect();
            assert_eq!(names, ["Infantry", "Rifleman", "Scout"], "{}", team.team);
            let sources: Vec<&str> = team
                .kits
                .iter()
                .map(|k| k.source.rsplit('/').next().unwrap_or(""))
                .collect();
            assert_eq!(sources, ["Support", "Assault", "Specialist"]);
            for kit in &team.kits {
                assert!(
                    kit.weapons.iter().any(|w| w.slot == 0),
                    "{} has a primary",
                    kit.name
                );
            }
        }
        assert!(set.team("objects/teams/ww2_us").is_some());
        assert!(set.team("Objects/Teams/WW2_JP").is_some());
    }

    #[test]
    fn a_kit_set_file_is_checked() {
        let ok = "kitset x\nteam T\nkit A S/A Src/A\nslot 0 W/A # primary\n";
        assert_eq!(KitSet::parse(ok).unwrap().kit_count(), 1);
        assert!(
            KitSet::parse("team T\nkit A S/A Src/A\n").is_err(),
            "no kitset line"
        );
        assert!(
            KitSet::parse("kitset x\nkit A S/A Src/A\n").is_err(),
            "kit before team"
        );
        assert!(
            KitSet::parse("kitset x\nteam T\nslot 0 W\n").is_err(),
            "slot before kit"
        );
        assert!(
            KitSet::parse("kitset x\nteam T\nkit A S Src\nslot 9 W\n").is_err(),
            "slot 9"
        );
        assert!(
            KitSet::parse("kitset x\nteam T\nkit A S Src\nslot 1 W\nslot 1 V\n").is_err(),
            "slot twice"
        );
        assert!(
            KitSet::parse("kitset x\nteam T\n").is_err(),
            "team without kits"
        );
        assert!(KitSet::parse("kitset x\nbogus\n").is_err());
    }
}
