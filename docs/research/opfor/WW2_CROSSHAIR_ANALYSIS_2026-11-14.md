# WW2 crosshair names: do they resolve in BFBC2? (2026-11-14)

> Origin: project-opfor-bfbc2 `research/WW2_CROSSHAIR_ANALYSIS_2026-11-14.md`, last changed in commit d90d39e 2026-11-14, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** superseded as a to-do, current as an analysis. Its fix (a) was done on 2026-11-14: BF1943's `Sherman_cannon`, `P40_warhawk_us` and `P40_warhawk_jp` were grafted into ww2_common's hud_crosshair (`ww2_crosshairs.py`) and seen in the Corsair ([PACIFIC_GAP_ANALYSIS.md](PACIFIC_GAP_ANALYSIS.md) U2). How BFBC2 resolves a crosshair name still stands. Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md).

Answers PACIFIC_GAP_ANALYSIS U2 / G16 ("whether the crosshair names resolve in BFBC2's HUD"). Read-only analysis;
nothing in game\ or the tools was changed, the game was not run.

## Short answer

- Every hand-held WW2 weapon resolves to a real crosshair, except the five bayonet `_Melee` copies, which use `Knife`.
  DICE's own knives use the same value (Knife.dbx, Knife_Equipable, NAM_Knife_US), so they behave as BFBC2's knife does.
- Three vehicle seats use names that BFBC2's crosshair movie does not define: the Corsair's 1st-person pilot
  (`P40_warhawk_us`), the Zero's 1st-person pilot (`P40_warhawk_jp`) and the Sherman's 1st-person cannon
  (`Sherman_cannon`). These are BF1943's own values, copied through by bf1943_vehicles.py. BF1943's movie defines
  them (frames 73, 74 and 51); BFBC2's does not.
- When a name is unknown nothing reports it. The movie's script fails silently. The crosshair from the previous
  weapon stays on screen but stops responding (frozen): no spread scaling, recoil, zoom hiding or reload behaviour.
  No crosshair suited to the vehicle is drawn.

## How BFBC2 resolves a crosshair name

1. The data field is `CrosshairTypeId`, a string. It sits on each hand-held weapon (WeaponData) and on each vehicle
   camera (StaticCameraData / ChaseCameraData / AlternateCameraViewData). Every other crosshair field is a number or
   a true/false flag. The game modes name the HUD movie with `CrosshairsName = hud_crosshair`.
2. The exe holds none of the crosshair names: `rifle`, `sni_m24`, `HMG KORD` and the others appear 0 times in
   BFBC2Game.exe. It holds only the movie interface strings `chId` and `changeWeapon`. So the engine hands the string
   to the movie unchanged as `extern.chId`. This is inferred from the strings, not traced with a disassembler.
3. Menu/hud_crosshair.res (an APT movie; disassembled with bfbc2-console-readers/apt/apt.py) builds a table
   `crossHairs` in `init()`: `crossHairs["<id>"] = new dice.CrossHair(timeline, "<frame label>", "<clip name>")`.
   `changeWeapon()` then runs `cch.destroy(); trace("weapon=" + id); cch = CrossHair(crossHairs[id]); cch.init(); setAim()`.
   `CrossHair.init()` is what does `timeline.gotoAndStop(frameId)`. `destroy()` only clears its interval and runs
   its destroy actions, so it does not change the frame.
4. On an unknown id, `crossHairs[id]` is undefined, so the cast leaves `cch` empty and `cch.init()` does nothing (an
   AS2 call on undefined). Nothing changes the timeline frame: the previous crosshair's frame stays visible. Every
   `cch.*` call (refresh, setZoom, reload, recoil) does nothing until a known id arrives. There is no default entry,
   no fallback and no error. This is read from the script; it has not been seen in game.
5. One movie for every map: ww2_common's ingame hud_crosshair.res is byte-identical to nam_common's and mp2_common's
   (md5 4491676…). The older Dist mp_common copy lacks only `launcher_v`.

The 66 keys BFBC2 defines (Package copy):
`none knife rifle pistol assault shotgun smg lmg dot rifleOld sniper turret binoculars laserdes laserbomb cruise heal
pwrtool medkit mortar rocket rl_rpg7 rl_cg rl_m136 arty GMG_XM307 "HMG KORD" sni_sv98 sni_m95 sni_gol sni_svu
sni_vss sni_qbu redpoint cross motionsens sni_m24 tow VADS launcher launcher_v grenade BMD3_cannon M3A3_cannon
T90_cannon StalkerT2_cannon BlackEagle_cannon M1A2_cannon us_remote ru_remote 3ptank 02_bmd3_1p 03_bmd3_1p
02_m3a3_1p 03_m3a3_1p 1pbdm 1ptank ah64_pilot debug mi28_pilot extra_pilot mi24_pilot ka52_pilot uav_pilot
us_gunner ru_gunner`.

BF1943's movie (menu/hud_crosshair.res, Xbox 360) has the same table plus `Sherman_cannon`, `Chiha_cannon`,
`P40_warhawk_us` and `P40_warhawk_jp`. It lacks `M3A3_cannon`, `binoculars`, `launcher_v` and `uav_pilot`.

Key matching is exact string lookup on an object. Whether EA's APT runtime ignores case is not established. This
matters only for `Knife` (the table has `knife`, whose clip is null, so it draws no crosshair either way). DICE ships
`Knife` on every BFBC2 knife, so our copies match whatever DICE's knife does.

DICE's own unresolved names: the BFBC2 campaign's Corsair and Zero (sp_01) use `P40_warhawk` for the 1st-person
pilot, which is not in BFBC2's table either. Those set pieces never had a working cockpit crosshair.

## Weapons (staged files in work\ww2\install*\level; all three levels the same)

| Weapon (ours) | Ours | Resolves | DICE BFBC2 equivalent | BF1943 original |
|---|---|---|---|---|
| M1 Garand_WW2, Type5_Rifle | rifle | yes | rifle (Beach M1Garand, Type5; NAM M1Garand) | rifle |
| M1Garand_Scoped, Type5_Scoped, Type38_Scoped | sni_m24 | yes | sni_m24 (US_sni_M24) | n/a (K98 / M1903: sni_m24) |
| K98, Springfield1903 (scoped) | sni_m24 | yes | sni_m24 | sni_m24 |
| K98_Iron, Springfield1903_Iron, Type38 | rifle | yes | rifle | n/a |
| *_Bayonet (K98, M1, Type5, Type38, M1903) | rifle | yes | rifle | dot (m1garand_bayonet, type5_bayonet) |
| *_Bayonet_Melee (the same five) | Knife | as DICE's knife (see above) | Knife (Knife, NAM_Knife_US) | dot |
| Thompson_WW2, Nambu100_WW2 | rifle | yes | rifle (Beach Thompson / Nambu100; NAM SMGs) | smg |
| M1911A1_WW2 | rifle | yes | rifle (Beach M1911A1, NAM_hg_1911) | pistol |
| Nambu_Pistol_WW2 | pistol | yes | pistol | pistol |
| NAM_hg_TT33_WW2, NAM_smg_PPSH_WW2 | rifle | yes | rifle | n/a |
| M1897 / _Frag / _Slug | shotgun / smg / smg | yes | NAM_shg_870: shotgun / smg / smg | n/a (not in BF1943) |
| M1Garand_rgl (+M22, M9A1), Type5_rgl (+Type2, Type94) | launcher | yes | launcher (Beach Type5_rgl) | launcher |
| Mk2_Grenade, Type97_Grenade | dot | yes | dot (Beach grenades, NAM_Handgrenade) | launcher |
| m18 (bazooka), M18_jap_WW2 (Type 4) | dot | yes | dot (Beach M18_jap) | dot |
| us_longknife_knife, Jap_Shingunto_Knife_WW2 | dot | yes | dot (Beach ShinGunto) | dot |
| NAM_Knife_US_WW2 (Ka-Bar; built in work\ww2\weapons, not staged) | Knife | as DICE's knife | Knife | n/a |
| Type100_Flamethrower, NAM_Flamethrower_M1_WW2 | none | yes | none | n/a |
| wrench, wrench_jap, NAM_Gadget_Wrench_WW2 | pwrtool | yes | pwrtool | pwrtool |
| Ammobox / Medkit _WW2 | dot | yes | dot | n/a |
| Defib_WW2 | laserdes | yes | laserdes | n/a |
| Mortar_WW2 | mortar | yes | mortar | n/a |
| TNT_WW2, AT_Mine_WW2 | none | yes | none | none (expack) |

Where ours differs from BF1943 (Thompson / Nambu100 smg, M1911 pistol, grenades launcher, bayonets dot), ours is
DICE's BFBC2 value for the same weapon. That follows the WW2 weapon balance ruling (BFBC2 conventions), and all of
these names exist in the movie.

## Vehicle seats (cameras)

| Vehicle / camera | Ours | Resolves | On unknown | DICE BFBC2 equivalent | BF1943 original |
|---|---|---|---|---|---|
| Corsair 1stP Pilot | P40_warhawk_us | **NO** | previous crosshair stays on screen, frozen | Corsair (sp_01): P40_warhawk (also unresolved); Huey 1p pilot: cross | P40_warhawk_us (frame 73) |
| Corsair 3rdP Pilot | cross | yes | | turret | cross |
| Corsair 1stP alternate view | none | yes | | none | none |
| Zero 1stP Pilot | P40_warhawk_jp | **NO** | as above | Zero (sp_01): P40_warhawk (unresolved) | P40_warhawk_jp (frame 74) |
| Zero 3rdP Pilot / alternate view | cross / none | yes | | turret / none | cross / none |
| Sherman 1stP Driver (cannon) | Sherman_cannon | **NO** | as above | Chi-Ha 1p cannon: cross; M48 1p: cross | Sherman_cannon (frame 51) |
| Sherman 3rd Driver | 3ptank | yes | | 3ptank (M1A2_sp05); Chi-Ha: cross | 3ptank |
| Sherman 1st Gunner (HMG) / 3rd Gunner / look-back | cross / none / none | yes | | Chi-Ha MG: none | cross / none / none |
| Chi-Ha (DICE's BFBC2 partition) cannon 1p / 3p / MG 1p | cross / cross / none | yes | | itself | Sherman_cannon / 3ptank / cross |
| LCVP driver 1p/3p, gunner 1p/3p | none, none, cross, none | yes | | (PBR: cross / none) | same |
| Willys, Kurogane: driver 1p/3p, gunner 1p/3p | none, none, cross, none | yes | | Kurogane: cross | same |
| .30 cal tripod | cross | yes | | n/a | cross |
| .30 cal window (DICE's BFBC2 30cal_window, entity KORD) | none | yes (no crosshair) | | none | 30cal_windowmount: cross |
| Bofors | none | yes | | none | none |

(B-25 / Sally bombers: not staged. In BF1943 they use cross / none, both of which resolve.)

## Recommended fixes

1. Corsair and Zero 1st-person pilot, and Sherman 1st-person cannon. There are two ways to fix these.
   - (a) Faithful port, which the conversion-depth and exact-fidelity rulings call for. Copy BF1943's
     `P40_warhawk_us`, `P40_warhawk_jp` and `Sherman_cannon` crosshairs into the WW2 copy of hud_crosshair, with
     wake_ui.py building `work\ww2\wake_ui\ingame\Menu\hud_crosshair.res` for ww2_common only. The steps are:
     - Convert BF1943's movie to little-endian (`aptgraft convert`).
     - Graft the characters placed on frames 51, 73 and 74, with their texture-atlas images (the Xbox atlas
       converted).
     - Add the frame labels.
     - Add the three `crossHairs[...] = new dice.CrossHair(...)` entries to `init()`.

     `label-alias` is not enough, because lookup goes through the table that the script builds, not the frame
     labels. The last step needs a new aptgraft command, such as a "crosshair-add" modelled on mode-alias. No data
     change is then needed.
   - (b) Quick fix if (a) is put off. In bf1943_vehicles.py, after the port, set `CrosshairTypeId` on those three
     cameras to `cross`. That is DICE's BFBC2 value for the Chi-Ha and M48 1st-person cannon and the Huey
     1st-person pilot. The ported Chi-Ha already shows `cross` on its cannon. This should be recorded as a stand-in
     in the substitution audit.
2. `_Bayonet_Melee` / Ka-Bar `Knife`: no change. It is DICE's own value for every BFBC2 knife. If the user prefers
   BF1943's bayonet look, melee.py could write `dot` (it resolves), but that departs from DICE's BFBC2 convention.
3. .30 cal window: `none` is the value from DICE's BFBC2 set piece. BF1943's MP window mount uses `cross`. To match
   BF1943's gunner, set it to `cross` where the 30cal_window copy is staged (the level install or
   bf1943_vehicles' donor). This is optional, a fidelity choice.
4. Add a check to qa_checks.py: every staged `CrosshairTypeId` must be a key of the `crossHairs` table in the
   hud_crosshair movie that level loads (read with apt.py), listing DICE's `Knife` as an accepted exception. That
   way a new port cannot fall back silently again.
5. G16 in-game check, once the fix is in: hold a rifle, enter the Corsair, Zero and Sherman, and switch to 1st
   person. Before the fix the rifle cross should stay on screen and not respond. After the fix the gunsight should
   appear.

## Method / reproducibility

- Our values: bfbc2core.dbx.to_xml over every .dbx in work\ww2\install, install_guadal_canal and
  install_iwo_jima_s, plus every other work\ww2 folder (no other values found). Each camera was traced to its seat
  by following refs up to the VehicleAsset.
- Stock values: every .dbx in game\ found by meshview.Index (84,737 partitions); there are 34 distinct
  `CrosshairTypeId` values.
- BF1943: `wake_level.bf1943import.Source(default_source())`, every .dbx plus menu/hud_crosshair.res.
- Movie: `apt.py dump` of hud_crosshair.res (ww2_common, nam_common, mp2_common, Dist mp_common, BF1943); keys
  taken from `GetNamedMember "crossHairs"; PushConstant <key>; ...; SetMember`.
