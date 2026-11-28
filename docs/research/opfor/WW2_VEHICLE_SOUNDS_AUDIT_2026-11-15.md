# WW2 vehicle sounds audit (2026-11-15)

> Origin: project-opfor-bfbc2 `research/WW2_VEHICLE_SOUNDS_AUDIT_2026-11-15.md`, last changed in commit c5e442c 2026-11-15, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** superseded as a to-do, current as a map of the fields. Every gap it lists was built later on 2026-11-15: horns (driver horn weapons, tanks on H), BF1943's Chi-Ha engine set, the planes' warning, the .30 cal report; the bombers' sounds are on the air-raid branch. None has been heard in game yet ([PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md) A9, G20). Its field map is spec rule SND-VEH-1. Current truth: [audio](../../engine/audio.md).

Question: which vehicle sounds are missing from the Pacific War port, why, and how each could be implemented.

Method: every sound reference (fields named `*Sound*`, horn and radio components, and any `sound/...` reference) in BF1943's vehicle and firing partitions was compared with our built partitions (`work\ww2\bf1943_vehicles\`) and the staged install (`work\ww2\install\level\fbrb.manifest`, staged 2026-11-15 02:17). Each target was then resolved against three places: BFBC2's stock index, the `bf1943_fx` port (`fx.json`) and the install stage. I also checked the death-explosion and damage-smoke effects for the sounds inside them. For the vehicles we install from DICE without porting them (the Chi-Ha, and the `30cal_Firing` that every mounted .30 cal uses), the installed DICE copy was compared with BF1943's. Scratch scripts: `%TEMP%\vehsound_research\` (diff.py, chiha.py, det.py, dmg.py).

"Present" means the data is wired to a sound partition that ships in a loaded bundle, either installed in Wake's level bundle or in `nam_common` / `sp_01`. **Nothing here was heard in game.** The 2026-11-11 audio-connection repair proved the sound graphs are consistent, but not that they are audible (`EFFECTS_WEAPONS_VEHICLES_REVIEW_2026-11-11.md`).

Note: `work\ww2\bf1943_fx\` was cleared at 12:25 today, apparently by a rebuild running in parallel. Its `fx.json` was read before that, and the later checks used the install stage.

## 1. Summary: what is missing

| # | Missing sound | Vehicles | Why | Fix effort |
|---|---|---|---|---|
| M1 | **Horn** | Willys, Kurogane, Sherman, LCVP (and the Chi-Ha) | BF1943's `CarHornComponentData` has no BFBC2 class. dbxport drops the instance (`left out instance ... BFBC2 has no such class` in each `<vehicle>.json`). The sound partitions (`sound/beach_sfx/vehicles/willys_jeep/jeep_carhorn`, `.../kurogane/bsfx_ve_kurogane_horn`) are not ported. BFBC2 makes a horn a weapon (the M151's), which our ports do not have | M (Willys / Kurogane / LCVP), L (tanks) |
| M2 | **Chi-Ha engine, idle, revs and tracks** | Type 97 Chi-Ha | The Chi-Ha is DICE's own campaign copy (`Type97-ChiHa.dbx` from `sp_01`, not ported). Its `EngineComponentData` has `SoundEffect`, `SimpleEngineSoundEffect` and `SurfaceSoundEffect` all **null**. BF1943's `sound/beach_sfx/vehicles/chiha/bsfx_ve_chiha_engine(_simple)` (12 waves) is in neither BFBC2 nor our `bf1943_fx.SOUNDS` | S |
| M3 | **Chi-Ha shell in flight, and its own cannon report** | Chi-Ha cannon | DICE's `Type97-ChiHa_cannon_firing`: `TrailEffect` is null (BF1943: `gen 75 mm/bsfx_we_gen75mm_projectilefx`). `FireSoundEffect` is DICE's `effects/weapons/soundeffects/57mm_cannon_firing_sound` (a stand-in; BF1943: `gen 75 mm/bsfx_we_gen75mm_1pfirefx`). Both BF1943 partitions are already ported and installed, for the Sherman | S |
| M4 | **Chi-Ha hull MG traverse** | Chi-Ha | DICE's copy: the hull MG's `ChildComponentData.SoundEffect` is null (BF1943: `gen 30 cal/bsfx_we_gen30cal_turn`, which BFBC2 ships) | S |
| M5 | **Plane low-health warning** | Zero, Corsair | `VehicleEntityData.LowHealthWarnSoundEffect`: BF1943's `sound/ui/game_vehicle_health_critical` is not in BFBC2 and was never ported. STAND_INS substituted the counterpart's value, DICE's prologue planes' `bsfx_null` (zero.json, corsair.json: `substituted ...`) | S |
| M6 | **.30 cal firing is DICE's sound, not BF1943's** (stand-in) | Every mounted .30 cal: Willys and Kurogane gunners, LCVP ×2, Sherman top MG, tripod, window | All of them reference DICE's stock `stationary_hmg_30cal/30cal_Firing`. DICE wired `FireSoundEffect` = `type97_lmg_fire_sound` and `ReflectionSound` = `reflections_762mm_01`. BF1943 has `gen 30 cal/bsfx_we_gen30cal_smgfirefx` (not in BFBC2, not ported) and `gen30cal_rvbfx` (already ported) | S-M |
| M7 | **Bomber engine drone, damage and engine-failure sounds, bomb reflections** | B-25, Ki-21 | **On main:** the bombers are built but not installed. `EngineComponentData.SoundEffect` was nulled (b25.json: `substituted ... bomberextdrone001: null`), the `HealthStateData` sound items (`bomberextindfx001-003`) were dropped, and `AirRaidEffectsData` has no class. **On the air-raid branch** (`<rounds>/airraid/project-opfor-bfbc2`), all of these are ported. See section 4 | (branch) |

**Present in data** (wired, the partition is installed or loaded). These were missing or wrong on 2026-11-09 and are fixed since:
- Engines: Sherman, Zero, Corsair, Kurogane and LCVP (Higgins). Their BF1943 graphs are ported by `bf1943_fx.SOUNDS`, with tracks, fly-bys, dive, strain, start / stop and bow / hull-slap layers.
- Willys engine: DICE's own conversion of BF1943's, in `nam_common`.
- Radios: Willys (`bmus_radious`) and Kurogane (`bmus_radiojp`), with BF1943's three stations (`bmus_radioamerican / bf / japan_wave`) installed.
- Sherman cannon and coax: BF1943's `gen75mm_1pfirefx` and `coax_1psmgfirefx` replace the Humvee horn.

**Checked against the 2026-11-09 list:**

| 2026-11-09 claim | Status now |
|---|---|
| "The Sherman fires with the Humvee horn" | **Fixed.** Ours = `gen 75 mm/bsfx_we_gen75mm_1pfirefx` (ported) |
| "The Sherman, Zero and Corsair have no engine sounds" | **Fixed in data.** BF1943's engine partitions are ported and installed |
| "The Willys has no horn or radio" | Horn: **still missing** (M1). Radio: **fixed** |
| "Higgins (LCVP) engine ported" | True |
| "Jeep radio missing" | **Fixed** |

`PACIFIC_GAP_ANALYSIS.md` A4, V3 and V5 (and G20) are therefore out of date. Only the horn (A4/V1/V3/V16) still stands, and the Chi-Ha (V4, "PORTED, DICE's copy") is silent.

## 2. Per vehicle: BF1943 features against our port

Status: **P** present, **M** missing, **S** stand-in, **-** BF1943 has none.

| Feature | Willys | Kurogane | Sherman | Chi-Ha | LCVP | Zero | Corsair | Bofors | .30 cal tripod / window |
|---|---|---|---|---|---|---|---|---|---|
| Engine (full graph: idle, rev, load, start / stop) | P (DICE's conversion) | P (ported) | P (ported) | **M** (null) | P (ported) | P (ported) | P (ported) | - | - |
| Simple / distant engine | P | P | P | **M** | P | P | P | - | - |
| Tracks / surface (`SurfaceSoundEffect`) | P (`bsfx_ve_surfaces`) | P | P (+ track layers in the graph) | **M** (null) | - (null in BF1943 too) | - | - | - | - |
| Propeller / fly-by / dive | - | - | - | - | (hull slap, bow wave in the graph) P | P (in the engine graph) | P | - | - |
| Horn | **M** | **M** | **M** | **M** | **M** | - | - | - | - |
| Radio | P | P | - | - | - | - | - | - | - |
| Turret / mount traverse | P (`gen30cal_turn`) | P | P (`gen75mm_turretrotate`, `gen30cal_turn`) | turret P, hull MG **M** | P ×2 | - | - | P | P |
| Weapon fire | S (M6) | S (M6) | cannon P, coax P, top MG S | **S** (DICE's 57 mm, M3) | S (M6) | P (`genplanegun_1pintfirefx`, same name in BFBC2) | P | P (BF1943's, ported) | S (M6) |
| Reflection / tail | (M6) | (M6) | P (`gen30cal_rvbfx` ported) | - | (M6) | P | P | - | S (DICE's 7.62 mm) |
| Projectile in flight / fly-by | P (DICE's `bullet_fly_by`) | P | P (`gen75mm_projectilefx`) | **M** (`TrailEffect` null) | P | P (`bullet_fly_by_for_airplanes`) | P | P (`genboforsaa_projectilefx`) | P |
| Overheat | P | P | P | - | P | P | P | P | P |
| Bombs: release / whistle | - | - | - | - | - | P (DICE's same-named `p40warhawk_launchbombfx`, `bomberbombwhistlefx`) | P | - | - |
| Low-health warning | - (`bsfx_null` in BF1943) | - | - | - | - | **M** (`bsfx_null`, M5) | **M** | - | - |
| Damage smoke / burning | - | - | P (BFBC2's same-named `fx_damagestate_smokexz_m` / `effect_damagesmokexz_m_01` carry `sound/vehicles/damage/damage_smoke_01`) | P (DICE's) | P | - | - | - | - |
| Death explosion | P (`fx_gasexplosion_l`: `explosion_gas_01` + fire tail) | P | P | P | P | P | P | P | - (BF1943 has none) |
| Wreck explosion | P (`effect_gasexplosionground_m_01`, ported) | P | P | P | P (`_l_01`, ported) | P (DICE's wreck) | P | P | - |
| Enter / exit, gear, flaps, reload | - | - | - | - | - | - | - | - | - |
| Boat drop from the carrier | - | - | - | - | P (level sound `bsfx_ve_higgins_boatdrop` + `higgins_drop_001_wave`, installed) | - | - | - | - |

Verified: BF1943's vehicle, firing and wreck partitions contain no enter / exit, landing-gear, flap or reload sound references. Those features have no sound to port.

## 3. Missing sounds: why, and how we could implement them

### M1 Horn (Willys, Kurogane, Sherman, LCVP; Chi-Ha)

**Why (verified):**
- BF1943 wires the horn as `CarHornComponentData { SoundEffect }`. It is listed in the vehicle's component items: the Willys's guid `13B500B2` with `jeep_carhorn`. The Sherman and LCVP also use `jeep_carhorn`; the Kurogane and Chi-Ha use `bsfx_ve_kurogane_horn`.
- BFBC2 has no such class. dbxport `NOT_IN_BFBC2` leaves the instance out (`bf1943_fx.py` docstring: "a horn is a weapon in BFBC2 (the M151's) - not built here").
- BFBC2's way: the M151 has a driver `WeaponComponentData` named `Horn`. Its inline `WeaponFiringData` → `FiringFunctionData.FireSoundEffect` = `sound/vehicles/land/horns/humvee_horn`, and the horn sounds on the driver's fire input.
- Our Willys only takes BF1943's instance list, so it has no horn weapon (verified: its only `WeaponFiring` is the 30cal).

**How:**
- **Willys, Kurogane, LCVP (M):**
  1. Add `jeep_carhorn` and `bsfx_ve_kurogane_horn` to `bf1943_fx.SOUNDS`. They port like the radios and come with 1 wave each.
  2. In `bf1943_vehicles`, rebuild each dropped `CarHornComponentData` as the M151's `Horn` weapon component. Clone it from the donor with its inline firing, and set `FireSoundEffect` to the ported horn.
  3. Put it on the driver's entry, in the slot the horn held in BF1943's component list.

  The jeep drivers have no other weapon, so primary fire = horn, which matches BFBC2. Risks:
  - The horn's dummy projectile and dispersion come from the M151 (harmless there).
  - BF1943's horn is held, not fired. The Humvee horn graph handles a one-shot; BF1943's `jeep_carhorn` graph may expect start / stop. Check it in game.
  - The LCVP's driver may need the PBR's driver input mapping for fire.
- **Sherman, Chi-Ha (L):** The driver's fire input is the cannon, so the horn needs another input. Two options:
  - A second driver weapon on an unused input (BFBC2 seats map only a few weapon slots; inference).
  - Preferred if exactness matters: a DLL class registration for `CarHornComponentData`, as the air-raid branch registers `AirRaidEffectsData` / `ScorePartComponentData`. A key or input-frame hook (`inputframe.cpp`, as `boatrelease.cpp` does) would start / stop the sound entity.

  Risk: an unknown runtime sound-start API, so RE work.

### M2 Chi-Ha engine, tracks, surface

**Why (verified):** The Wake level references `objects/vehicles/beach/type97-chiha/type97-chiha`. BFBC2 ships it (`sp_01`), so the install takes DICE's copy. In that copy all three engine sound fields are null; DICE's campaign Chi-Ha is AI-only, the same pattern as DICE's campaign Kurogane. BF1943's `chiha/bsfx_ve_chiha_engine` and `_simple` (idle, rev ×3, loaded, decel, start, stop, interior, AI, `traxfast` waves) are not in BFBC2 and not in `bf1943_fx.SOUNDS`. DICE's Chi-Ha drives (`RpmMin` 1000), so only the sound is missing.

**How (S):** Two options:
- Add the two partitions to `bf1943_fx.SOUNDS`, with the M48 engine as a donor (already in `SOUND_DONORS`). Then either patch the three `EngineComponentData` references in DICE's Chi-Ha at install, or port BF1943's `type97-chiha` vehicle partition on DICE's as the counterpart (`'only': ['type97-chiha']`, as the Kurogane was done on 2026-11-13). `SurfaceSoundEffect` → `bsfx_ve_surfaces` (`nam_common`).
- Porting the whole partition also brings back M3 / M4 and BF1943's tuning; checking it against DICE's copy would show what else DICE changed. That is the more faithful route, at M effort.

Risk: the shared Chi-Ha name also exists in `sp_01` (only the level bundle overrides it, which is fine for Wake).

### M3 Chi-Ha shell in flight and cannon report

**Why (verified):** DICE's `Type97-ChiHa_cannon_firing` has `TrailEffect` null and `FireSoundEffect` = DICE's `57mm_cannon_firing_sound`. BF1943's Chi-Ha uses the same `gen75mm_1pfirefx` / `gen75mm_projectilefx` as the Sherman.

**How (S):** Both are already ported and installed. Set the two references in the firing partition (patch at install, or port BF1943's `type97-chiha_cannon_firing` on DICE's as the counterpart, as `m4-sherman_cannon_firing` is). Risk: none known; it is the same data the Sherman already uses.

### M4 Chi-Ha hull MG traverse

**Why:** null in DICE's copy. **How (S):** Comes with M2's port of the vehicle partition, or set the field to `gen 30 cal/bsfx_we_gen30cal_turn` (stock in `sp_01`, and installed).

### M5 Plane low-health warning (Zero, Corsair)

**Why (verified):** BF1943 references `sound/ui/game_vehicle_health_critical` (plus `_loop_wave`). BFBC2 has no such partition. The field is in `STAND_INS` (`LowHealthWarnSoundEffect`), so dbxport took the counterpart's value, DICE's prologue planes' `bsfx_null`. The ground vehicles are `bsfx_null` in BF1943 too.

**How (S):**
- Add `sound/ui/game_vehicle_health_critical` to `bf1943_fx.SOUNDS`, with a BFBC2 warning donor such as `sound/vehicles/warnings/helicopter_low_health`, which the Mi-24 uses.
- Add a `VEHICLE_STAND_INS` row, or let `resolve()` find the ported partition.

Risk: BFBC2 may play warnings only for the local driver of certain vehicle classes; check in game. Fallback: DICE's `helicopter_low_health` as a same-role stand-in.

### M6 .30 cal firing: DICE's sound instead of BF1943's (stand-in)

**Why (verified):** All mounts reference DICE's stock `stationary_hmg_30cal/30cal_Firing`. That is a "same name in BFBC2" resolution, so it is never ported. DICE re-wired it to `type97_lmg_fire_sound` (looping) and the 7.62 mm reflection. BF1943's `gen30cal_smgfirefx` is not in BFBC2.

**How (S-M):**
- Port BF1943's `30cal_firing` partition on DICE's as its template (the planes' firing partitions were done this way), and add `gen30cal_smgfirefx` to `bf1943_fx.SOUNDS`. The reflection `gen30cal_rvbfx` is already ported.
- Optional: per `WW2_WEAPON_BALANCE_RULING`, keep DICE's firing numbers and swap only the two sound references.

Risk: `LoopingFireSound` semantics. DICE's is `true`; check BF1943's graph and value so it doesn't stutter or hang. This changes the sound of 7 mounts at once.

### M7 Bombers (main)

**Why:** On main, `bf1943_fx.py` explicitly leaves out "the B-25 / Ki-21 engine (`bomberextdrone001`) and fly-by sounds" because the bombers are not installed without the air raid. So the build nulls `EngineComponentData.SoundEffect` and drops the health-state sound items. **How:** Nothing to do on main until the air-raid branch merges (section 4).

## 4. Air-raid branch (B-25, Ki-21): separate

Verified in `<rounds>/airraid/project-opfor-bfbc2` (head `9b030f4`):
- Its `bf1943_fx.SOUNDS` adds `bomberextdrone001` and `bsfx_ve_bomber_reflections`.
- Its `EFFECTS` adds `bomberextindfx001-003` (the engine-damage sound effects) and `bomberlaunchbombsfx001`. Its `fx.json` lists all ten bomber partitions.
- The built `mitchell_bomber.dbx` and `sally_bomber_plane.dbx` reference the drone and the three `extindfx` partitions.
- `AirRaidEffectsData` is kept and registered by the DLL. The bomb whistle resolves to DICE's same-named `bomberbombwhistlefx`.
- `air_raid_warningsound` is ported, but BF1943's bunker fire sound plays `bsfx_null`; the sirens are level sound entities.

Status: present in data on the branch. It has not been heard and is not on main.

## 5. How BFBC2 expects vehicle sounds (stock reference)

- **Engine:** `EngineComponentData.SoundEffect` (full graph) + `SimpleEngineSoundEffect` (distant / simple) + `SurfaceSoundEffect` + `AudioMaterials`. Examples: the M151 uses DICE's conversion of BF1943's Willys engine; the Mi-24 uses `mi24_hind_engine_1p` / `_3p`. The same fields exist in BF1943, so our ports map one to one.
- **Radio:** `RadioComponentData.SoundEffect` (M151: `sound/radio/vietnam/us_radio_m151a1`). It is the same class in both games, which is why the radios port cleanly.
- **Horn:** a `WeaponComponentData` named `Horn` whose firing's `FireSoundEffect` is the horn sound (M151 → `humvee_horn`). There is no horn component class.
- **Warnings:** `VehicleEntityData.Aim / Missile / LowHealth / Locking / LockedWarnSoundEffect` (Mi-24: `sound/vehicles/warnings/*`).
- **Turret / mount traverse:** `ChildComponentData.SoundEffect` with start / stop RPM.
- **Damage / death:** sounds live inside the effects (`fx_gasexplosion_l`, `fx_damagestate_smokexz_m`), not on the vehicle.

## 6. Suggested order

1. **M2 + M3 + M4: port BF1943's Chi-Ha partition and its cannon firing as counterparts.** S-M effort. It is the only vehicle that is silent while driven, and its cannon partitions are already installed.
2. **M5: plane low-health warning.** S.
3. **M1 (Willys / Kurogane / LCVP): the horn as the M151-style driver weapon.** M.
4. **M6: BF1943's .30 cal sound on the shared firing.** S-M; it touches 7 mounts.
5. **M1 (Sherman / Chi-Ha) horn: DLL `CarHornComponentData`.** L; only if fidelity demands it.
6. **In-game listening pass for everything marked P.** Engines (start, idle, rev, tracks, fly-by, dive), radios, Sherman cannon and coax, Bofors, the LCVP boat drop. Use the unattended-playtest tooling. None of it has been heard yet.
