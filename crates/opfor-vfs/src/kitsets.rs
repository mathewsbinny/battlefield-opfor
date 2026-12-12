//! Per-era kit sets: which kits each team of an era's levels offers, by name, and what each kit carries
//! (BF43-FIX-03, BF43-SETUP-03).
//!
//! An era's kit set is data (`data/kitsets/*.kits`), not code: the deploy screen of a console era reads the level's
//! own team kits (`extern.kits`, one `[SoldierEntityData.Name, index]` pair per kit of the player's team), so the
//! kits the level's `TeamData` lists, their names and their order are what that screen shows. `opfor-cli era-tags`
//! writes a kit set into the installed level bundles; the mode table's `kit_count` is the installed kit set's.
//!
//! Two kit sets ship ([`BF1943_KIT_SETS`]), one per era on BF1943's engine mode (`EraId::kit_set`, BF43-ERA-01 /
//! BF43-ERA-02); there is no switch between them any more:
//! - BF1943 Vanilla's ([`bf1943_vanilla`]), the `bf1943` era's only set: BF1943's original three kits a side
//!   (Infantry, Rifleman, Scout), shown by BF1943's own deploy screen.
//! - the Pacific War's ([`bf1943_pacific`], BF43-SETUP-03), the `bf1943plus` era's: the retired Pacific War's four
//!   BFBC2-style kits a side (`KIT_ASSAULT_NAM`, `KIT_ENGINEER_NAM`, `KIT_MEDIC_NAM`, `KIT_RECON_NAM`) with
//!   BFBC2-donor weapons, shown by the 4-card deploy path.
//!
//! Each era's `modules/<era>/manifest.toml` names its set (`kit_set`).

/// One weapon of a kit: the BFBC2 weapon slot and the `SoldierWeaponAsset` partition.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitWeapon {
    pub slot: u8,
    pub partition: String,
}

/// One weapon unlock of a kit (`SoldierEntityData.WeaponUnlocks`): the weapon, its slot and its two flags.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct KitUnlock {
    pub slot: u8,
    pub partition: String,
    /// `IsSelectable`.
    pub selectable: bool,
    /// `IsBundledWithSelectable`.
    pub bundled: bool,
}

/// One kit: the `SoldierEntityData.Name` the deploy screen matches, the soldier partition written, the source kit
/// it reproduces (when it reproduces one), its weapons and its weapon unlocks (in order; none in BF1943's own kits).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Kit {
    pub name: String,
    pub soldier: String,
    pub source: Option<String>,
    pub weapons: Vec<KitWeapon>,
    pub unlocks: Vec<KitUnlock>,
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

/// BF1943 Vanilla's kit set id (the `bf1943` era's).
pub const BF1943_VANILLA: &str = "bf1943-vanilla";
/// The Pacific War's kit set id (the `bf1943plus` era's).
pub const BF1943_PACIFIC: &str = "bf1943-pacific";
/// The kit sets of the eras on BF1943's engine mode, Vanilla's first.
pub const BF1943_KIT_SETS: [&str; 2] = [BF1943_VANILLA, BF1943_PACIFIC];

const BF1943_VANILLA_TEXT: &str = include_str!("../data/kitsets/bf1943_vanilla.kits");
const BF1943_PACIFIC_TEXT: &str = include_str!("../data/kitsets/bf1943_pacific.kits");

/// BF1943 Vanilla's kit set (BF1943's original three kits a side).
///
/// # Panics
/// Never for the committed file (its parse is tested).
#[must_use]
pub fn bf1943_vanilla() -> KitSet {
    KitSet::parse(BF1943_VANILLA_TEXT).expect("bf1943_vanilla.kits parses")
}

/// The Pacific War's kit set (four BFBC2-style kits a side, BFBC2-donor weapons).
///
/// # Panics
/// Never for the committed file (its parse is tested).
#[must_use]
pub fn bf1943_pacific() -> KitSet {
    KitSet::parse(BF1943_PACIFIC_TEXT).expect("bf1943_pacific.kits parses")
}

/// The shipped kit set `id` (case-insensitive), or `None`.
#[must_use]
pub fn by_id(id: &str) -> Option<KitSet> {
    match id.trim().to_ascii_lowercase().as_str() {
        BF1943_VANILLA => Some(bf1943_vanilla()),
        BF1943_PACIFIC => Some(bf1943_pacific()),
        _ => None,
    }
}

/// The kit set a module manifest's text names: its `kit_set`, else (a manifest written before BF43-SETUP-03) the
/// Pacific War's when it says `kit_count = 4` (the Pacific War's installs), else Vanilla's. Since BF43-ERA-01 the
/// `bf1943` era's set is always Vanilla's, whatever an older manifest says: `era-tags` rewrites such a manifest.
#[must_use]
pub fn manifest_kit_set(text: &str) -> &'static str {
    let mut kit_set = None;
    let mut kit_count = None;
    for line in text.lines() {
        let line = line.split('#').next().unwrap_or("").trim();
        let Some((k, v)) = line.split_once('=') else {
            continue;
        };
        let v = v.trim().trim_matches('"').trim();
        match k.trim() {
            "kit_set" => kit_set = Some(v.to_ascii_lowercase()),
            "kit_count" => kit_count = v.parse::<u8>().ok(),
            _ => {}
        }
    }
    match kit_set.as_deref() {
        Some(BF1943_PACIFIC) => BF1943_PACIFIC,
        Some(_) => BF1943_VANILLA,
        None if kit_count == Some(4) => BF1943_PACIFIC,
        None => BF1943_VANILLA,
    }
}

/// A module manifest's text naming kit set `set` (its `kit_set` and `kit_count` lines set, added when missing;
/// the manifest's line ends kept).
#[must_use]
pub fn with_manifest_kit_set(text: &str, set: &KitSet) -> String {
    let eol = if text.contains("\r\n") { "\r\n" } else { "\n" };
    let mut out = String::with_capacity(text.len() + 64);
    let (mut saw_set, mut saw_count) = (false, false);
    for line in text.lines() {
        let key = line.split('=').next().unwrap_or("").trim();
        match key {
            "kit_set" => {
                out.push_str(&format!("kit_set = \"{}\"", set.id));
                saw_set = true;
            }
            "kit_count" => {
                out.push_str(&format!("kit_count = {}", set.kit_count()));
                saw_count = true;
            }
            _ => out.push_str(line),
        }
        out.push_str(eol);
    }
    if !saw_count {
        out.push_str(&format!("kit_count = {}{eol}", set.kit_count()));
    }
    if !saw_set {
        out.push_str(&format!("kit_set = \"{}\"{eol}", set.id));
    }
    out
}

fn parse_slot(slot: &str, at: usize) -> Result<u8, String> {
    slot.parse()
        .ok()
        .filter(|s| *s < WEAPON_SLOTS)
        .ok_or_else(|| format!("line {at}: slot `{slot}` is not 0-{}", WEAPON_SLOTS - 1))
}

impl KitSet {
    /// Parses a kit set file (`kitset`, `team`, `kit`, `slot`, `unlock` lines; `#` starts a comment).
    ///
    /// # Errors
    /// A line that is not one of those, a `kit` before any `team`, a `slot` or `unlock` before any `kit`, a slot
    /// outside `0..9`, a weapon slot used twice in a kit, an unknown unlock flag, a team without kits, or no
    /// `kitset` line.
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
                ["kit", name, soldier, rest @ ..] if rest.len() <= 1 => {
                    let team = teams
                        .last_mut()
                        .ok_or_else(|| format!("line {at}: kit before any team"))?;
                    team.kits.push(Kit {
                        name: (*name).to_string(),
                        soldier: (*soldier).to_string(),
                        source: rest.first().map(|s| (*s).to_string()),
                        weapons: Vec::new(),
                        unlocks: Vec::new(),
                    });
                }
                ["slot", slot, partition] => {
                    let slot = parse_slot(slot, at)?;
                    let kit = teams
                        .last_mut()
                        .and_then(|t| t.kits.last_mut())
                        .ok_or_else(|| format!("line {at}: slot before any kit"))?;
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
                ["unlock", slot, partition, flags @ ..] => {
                    let slot = parse_slot(slot, at)?;
                    let kit = teams
                        .last_mut()
                        .and_then(|t| t.kits.last_mut())
                        .ok_or_else(|| format!("line {at}: unlock before any kit"))?;
                    let mut u = KitUnlock {
                        slot,
                        partition: (*partition).to_string(),
                        selectable: false,
                        bundled: false,
                    };
                    for f in flags {
                        match *f {
                            "selectable" => u.selectable = true,
                            "bundled" => u.bundled = true,
                            other => {
                                return Err(format!(
                                    "line {at}: unlock flag `{other}` is not selectable or bundled"
                                ));
                            }
                        }
                    }
                    kit.unlocks.push(u);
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

    /// The kit set as a file's lines ([`KitSet::parse`] reads them back), without comments.
    #[must_use]
    pub fn to_text(&self) -> String {
        let mut out = format!("kitset {}\n", self.id);
        for team in &self.teams {
            out.push_str(&format!("\nteam {}\n", team.team));
            for kit in &team.kits {
                out.push_str(&format!("kit {} {}", kit.name, kit.soldier));
                if let Some(s) = &kit.source {
                    out.push_str(&format!(" {s}"));
                }
                out.push('\n');
                for w in &kit.weapons {
                    out.push_str(&format!("slot {} {}\n", w.slot, w.partition));
                }
                for u in &kit.unlocks {
                    out.push_str(&format!("unlock {} {}", u.slot, u.partition));
                    if u.selectable {
                        out.push_str(" selectable");
                    }
                    if u.bundled {
                        out.push_str(" bundled");
                    }
                    out.push('\n');
                }
            }
        }
        out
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

impl Kit {
    /// The kit's `WeaponUnlocks` in the order they are written (BF43-TR2): for each slot the kit has a weapon in,
    /// the selectable unlock of that weapon (with the unlocks bundled after it) goes before the slot's other
    /// selectable unlocks. DICE's kits never offer another weapon ahead of the kit's own: its default
    /// (`Weapons[n]`) is no selectable unlock at all, and the alternatives follow (BFBC2's stock US / RU kits,
    /// mp_common level-00, read with `opfor-cli kitset-capture`). The Pacific War's captured lists start every
    /// kit with the M1 Garand / Type 5; this keeps each kit's own default its first choice. Everything else keeps
    /// its order.
    #[must_use]
    pub fn unlocks_default_first(&self) -> Vec<KitUnlock> {
        // a selectable unlock and the non-selectable unlocks after it are one group
        let mut groups: Vec<Vec<KitUnlock>> = Vec::new();
        for u in &self.unlocks {
            match groups.last_mut() {
                Some(g) if !u.selectable => g.push(u.clone()),
                _ => groups.push(vec![u.clone()]),
            }
        }
        for w in &self.weapons {
            let is_default = |g: &Vec<KitUnlock>| {
                g[0].selectable
                    && g[0].slot == w.slot
                    && g[0].partition.eq_ignore_ascii_case(&w.partition)
            };
            let Some(from) = groups.iter().position(is_default) else {
                continue;
            };
            let Some(to) = groups
                .iter()
                .position(|g| g[0].selectable && g[0].slot == w.slot)
            else {
                continue;
            };
            if to < from {
                let g = groups.remove(from);
                groups.insert(to, g);
            }
        }
        groups.into_iter().flatten().collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bf1943_vanilla_is_bf1943s_three_kits_a_side() {
        let set = bf1943_vanilla();
        assert_eq!(set.id, BF1943_VANILLA);
        assert_eq!(set.kit_count(), 3);
        assert_eq!(set.teams.len(), 2);
        for team in &set.teams {
            // BF1943's own order (Support, Assault, Specialist) and names, which its deploy screen matches
            let names: Vec<&str> = team.kits.iter().map(|k| k.name.as_str()).collect();
            assert_eq!(names, ["Infantry", "Rifleman", "Scout"], "{}", team.team);
            let sources: Vec<&str> = team
                .kits
                .iter()
                .map(|k| {
                    k.source
                        .as_deref()
                        .unwrap_or("")
                        .rsplit('/')
                        .next()
                        .unwrap_or("")
                })
                .collect();
            assert_eq!(sources, ["Support", "Assault", "Specialist"]);
            for kit in &team.kits {
                assert!(
                    kit.weapons.iter().any(|w| w.slot == 0),
                    "{} has a primary",
                    kit.name
                );
                assert!(kit.unlocks.is_empty(), "BF1943's own kits have no unlocks");
            }
        }
        assert!(set.team("objects/teams/ww2_us").is_some());
        assert!(set.team("Objects/Teams/WW2_JP").is_some());
    }

    #[test]
    fn bf1943_pacific_is_the_pacific_wars_four_kits_a_side() {
        let set = bf1943_pacific();
        assert_eq!(set.id, BF1943_PACIFIC);
        assert_eq!(set.kit_count(), 4);
        assert_eq!(set.teams.len(), 2);
        for team in &set.teams {
            let names: Vec<&str> = team.kits.iter().map(|k| k.name.as_str()).collect();
            assert_eq!(
                names,
                [
                    "KIT_ASSAULT_NAM",
                    "KIT_ENGINEER_NAM",
                    "KIT_MEDIC_NAM",
                    "KIT_RECON_NAM"
                ],
                "{}",
                team.team
            );
            for kit in &team.kits {
                assert!(kit.weapons.iter().any(|w| w.slot == 0), "{}", kit.name);
                assert!(!kit.unlocks.is_empty(), "{} keeps its unlocks", kit.name);
            }
        }
        // the same soldier partitions as Vanilla's, so the two sets switch both ways
        let vanilla = bf1943_vanilla();
        for team in &vanilla.teams {
            let pac = set.team(&team.team).expect("same teams");
            for kit in &team.kits {
                assert!(
                    pac.kits
                        .iter()
                        .any(|k| k.soldier.eq_ignore_ascii_case(&kit.soldier)),
                    "{} is a Pacific soldier partition too",
                    kit.soldier
                );
            }
        }
        // the text form reads back as the same set
        assert_eq!(KitSet::parse(&set.to_text()).unwrap(), set);
    }

    #[test]
    fn the_installed_kit_set_is_the_manifests() {
        assert_eq!(
            manifest_kit_set("id = \"bf1943\"\nkit_set = \"bf1943-pacific\"\n"),
            BF1943_PACIFIC
        );
        assert_eq!(
            manifest_kit_set("kit_set = \"bf1943-vanilla\"\nkit_count = 4\n"),
            BF1943_VANILLA
        );
        // a manifest of the Pacific War's installs, before kit sets were named
        assert_eq!(
            manifest_kit_set("id = \"bf1943\"\r\nkit_count = 4\r\n"),
            BF1943_PACIFIC
        );
        assert_eq!(
            manifest_kit_set("id = \"bf1943\"\r\nkit_count = 3\r\n"),
            BF1943_VANILLA
        );
        assert_eq!(manifest_kit_set(""), BF1943_VANILLA);

        let old = "id = \"bf1943\"\r\nkit_count = 4\r\n";
        let v = with_manifest_kit_set(old, &bf1943_vanilla());
        assert_eq!(
            v,
            "id = \"bf1943\"\r\nkit_count = 3\r\nkit_set = \"bf1943-vanilla\"\r\n"
        );
        assert_eq!(manifest_kit_set(&v), BF1943_VANILLA);
        let p = with_manifest_kit_set(&v, &bf1943_pacific());
        assert_eq!(
            p,
            "id = \"bf1943\"\r\nkit_count = 4\r\nkit_set = \"bf1943-pacific\"\r\n"
        );
        assert_eq!(with_manifest_kit_set(&p, &bf1943_pacific()), p);
    }

    #[test]
    fn kit_sets_by_id() {
        assert_eq!(by_id("bf1943-vanilla").unwrap().kit_count(), 3);
        assert_eq!(by_id("BF1943-Pacific").unwrap().kit_count(), 4);
        assert!(by_id("bf1943-plus").is_none());
        assert_eq!(BF1943_KIT_SETS[0], BF1943_VANILLA);
    }

    #[test]
    fn a_kit_set_file_is_checked() {
        let ok = "kitset x\nteam T\nkit A S/A Src/A\nslot 0 W/A # primary\n";
        assert_eq!(KitSet::parse(ok).unwrap().kit_count(), 1);
        let no_source = KitSet::parse(
            "kitset x\nteam T\nkit A S/A\nunlock 2 W/B bundled\nunlock 0 W/A selectable\n",
        )
        .unwrap();
        let k = &no_source.teams[0].kits[0];
        assert_eq!(k.source, None);
        assert_eq!(
            k.unlocks,
            [
                KitUnlock {
                    slot: 2,
                    partition: "W/B".into(),
                    selectable: false,
                    bundled: true
                },
                KitUnlock {
                    slot: 0,
                    partition: "W/A".into(),
                    selectable: true,
                    bundled: false
                }
            ]
        );
        assert_eq!(KitSet::parse(&no_source.to_text()).unwrap(), no_source);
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
            KitSet::parse("kitset x\nteam T\nunlock 0 W\n").is_err(),
            "unlock before kit"
        );
        assert!(
            KitSet::parse("kitset x\nteam T\nkit A S Src\nslot 9 W\n").is_err(),
            "slot 9"
        );
        assert!(
            KitSet::parse("kitset x\nteam T\nkit A S Src\nunlock 1 W odd\n").is_err(),
            "unknown unlock flag"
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

    #[test]
    fn each_pacific_kit_offers_its_own_weapons_first() {
        // train 2: every BF1943+ kit offered the M1 Garand / Type 5 first and spawned with it
        for team in &bf1943_pacific().teams {
            for kit in &team.kits {
                let ordered = kit.unlocks_default_first();
                let mut a: Vec<String> = ordered.iter().map(|u| format!("{u:?}")).collect();
                let mut b: Vec<String> = kit.unlocks.iter().map(|u| format!("{u:?}")).collect();
                a.sort();
                b.sort();
                assert_eq!(a, b, "{} keeps every unlock", kit.name);
                for w in &kit.weapons {
                    let offered = kit
                        .unlocks
                        .iter()
                        .any(|u| u.selectable && u.slot == w.slot && u.partition == w.partition);
                    let first = ordered.iter().find(|u| u.selectable && u.slot == w.slot);
                    if let (true, Some(first)) = (offered, first) {
                        assert_eq!(
                            first.partition, w.partition,
                            "{} {} slot {}",
                            team.team, kit.name, w.slot
                        );
                    }
                }
            }
        }
        // the bundled entries move with their weapon
        let mut kit = bf1943_pacific().teams[0].kits[1].clone();
        assert!(kit.weapons[0].partition.ends_with("Thompson_WW2"));
        let o = kit.unlocks_default_first();
        assert!(o[0].partition.ends_with("Thompson_WW2") && o[0].selectable);
        assert!(o[1].partition.ends_with("us_longknife_knife") && o[1].bundled);
        kit.unlocks.clear();
        assert!(kit.unlocks_default_first().is_empty());
    }
}
