# WW2 kits and vehicles - the user's plan (2026-11-05)

> Origin: project-opfor-bfbc2 `research/WW2_KITS.md`, last changed in commit 5fbba9a 2026-11-14, taken from main f3a70ec. Moved into the knowledge base in round KB0 (2026-11-27): links and absolute paths rewritten (placeholders as in `docs/README.md`), the content otherwise unchanged.

> **KB1 (2026-11-28):** current as the user's kit plan. The "built, not installed" marks of 2026-11-06 are stale: the kits are installed on all four maps with BF1943's soldiers, kit bags and melee rule ([PACIFIC_GAP_ANALYSIS.md](../../research/opfor/PACIFIC_GAP_ANALYSIS.md) sections 1.4 / 1.5, 2026-11-16). Its "IJN Special Landing Forces" is the user's name for the Japanese side; BF1943 calls it IMPERIAL NAVY, OPFOR's texts IMPERIAL JAPANESE NAVY (contradiction K25). Current truth: [the Pacific War era article](../../eras/bf1943-pacific-war.md).

The user's hand-tailored plan for the WW2 DLC's classes and vehicles, with what each item is today. Factions:
**US Marines** (Team 1) and **IJN Special Landing Forces** (Team 2). Kit slots as BFBC2's: primary, secondary,
gadget 1, gadget 2, equipment 1 (melee), equipment 2 (grenade).

The user's marks: `"` a copy of an existing weapon with a new model; `""` a new weapon from the ground up; `^`
existing but needs work. Status: **exists** (in BFBC2's files), **built** / **ported** (our work\ww2 outputs, not
installed), **new** (to make), with the donor / model source.

## Kits

The four classes share most of their weapon lists; differences are in the gadgets.

| Slot | US Marines | IJN SNLF |
|---|---|---|
| Primary, all classes | M1 Garand: plain (exists), M1 bayonet (built), scoped M1C (built) | Type 5 rifle: plain (built), bayonet (built), scoped (built) |
| | M1903 Springfield: plain (built - BF1943's with the scope cut; the free M1903A3 model is the alternative), M1905 bayonet (built: scopes.py, the modelled M1905 on the Springfield's own texture), scoped (ported) | Type 38 Arisaka (built: Snijboer's free model on the ported k98's skeleton, animations and data - type38.py): iron sights, scoped (the k98's scope 2 cm left, clear of the straight bolt handle, as on the Type 97 sniper), Type 30 bayonet fixed; 4 LODs each, the k98's clip and rounds kept; the iron versions need scopes.py's Type38_Iron_AnimTree_1P installed with them |
| Primary, not Recon | M1A1 Thompson (exists) | Nambu Type 100 SMG (exists) |
| | Winchester Model 1897 trench gun (built: buh's free model, CC-BY, on the Vietnam 870's skeleton, animations and firing data - winchester1897.py; WWII M1897 TRENCH GUN) | Type 100 Flamethrower (a duplicate of Vietnam's M2: ruling 10) |
| | M2 flamethrower (exists: Vietnam's nam_flamethrower_m1) | |
| Assault primary extra | M1 Garand + M7 grenade launcher (built, fires the Mk 2 on an M1A2 adapter; the plan calls it the M17 frag), M9 anti-armor `"` and M22 smoke `"` rifle grenades (new firings + projectile models) | Type 5 + Type 2 launcher (built, fires the Type 97), Type 2 anti-armor `"`, Type 91 smoke `"` (new) |
| Secondary | Colt M1911 (exists) | Nambu Type 14 (exists: jap_nambu_pistol) |
| Assault gadget 1 | M7 launcher (frag / M9 AT / M22 smoke), TNT (exists: Vietnam's TNT; BF1943's expack also exists) | Type 2 launcher (frag / AT / smoke), TNT |
| Assault gadget 2 | Ammunition box (exists) | Ammunition box |
| Engineer gadget 1 | Bazooka (ported: BF1943's US M1), M9 anti-armor grenade `"`, AT mine (Vietnam's: ruling 10) | Type 4 70 mm rocket launcher `"` (new model on the bazooka; BFBC2's m18_jap exists), Type 2 anti-armor grenade `"`, AT mine (Vietnam's) |
| Engineer gadget 2 | Blowtorch (exists: Vietnam's repair tool, ruling 12), Wrench (ported: BF1943's) | the same |
| Support gadget 1 / 2 | Syringe (exists: Vietnam's medic gadget is an auto-injector syringe - nam_gadget_defib, parts Cyringe_main / Needle / Glass, texture AutoInjector_D, its own fire sound), Medical kit (exists) | the same |
| Recon gadget 1 / 2 | TNT, Mortar strike (exists: BFBC2's and Vietnam's) | the same |
| Equipment 1 | By the primary (ruling 3, updated 2026-11-13): M1 bayonet (built) with any M1 Garand, M1905 bayonet (built) with any M1903, the Kar98k bayonet with any Kar98k, otherwise the long knife (ported: BF1943's, the M1905 carried as a knife); the Ka-Bar is no longer used | Shin Gunto (exists), Type 30 bayonet (built: on the Type 5 - the long knife's texture areas - and on the Type 38 - its own maps) |
| Equipment 2 | Mk 2 fragmentation grenade (exists: the pineapple) | Type 97 grenade (exists) |

## Vehicles

| Role | US | Japan |
|---|---|---|
| Landing craft | LCVP Higgins boat (ported) | Daihatsu Class Landing Craft (a duplicate of the LCVP: ruling 10) |
| Collapsible boats | LCRS rubber boat (exists) | Type 95 Collapsible Boat (a duplicate of the campaign's river boat: ruling 10) |
| Light transport | Willys MB (ported) | Type 95 Kurogane (exists) |
| Tanks | M4 Sherman (ported) | Type 97 Chi-Ha (exists) |
| Planes | F4U Corsair (exists) | A6M Zero (exists) |
| Bombers | B-25 Mitchell (ported; air raid to be rebuilt) | Ki-21 Sally (ported; air raid) |
| Fixed fire support | 40 mm Bofors (exists), M1919A4 .30 cal (exists; tripod ported, window mount BFBC2's) | Type 92 HMG (shelved: ruling 10) |
| Naval fire support | Destroyers (BFBC2 has destroyer models only as props: a fire-support design is needed) | |

## The user's rulings (2026-11-05)

1. Support machine guns (BAR, Type 99 LMG): highly experimental, if not shelved - complex reloads, the free models
   may not support them, no audio.
2. The rifle grenade launchers are a gadget, fired from the rifle when equipped and switched to.
3. Bayonets belong to their rifle: the M1 Garand takes only the M1 bayonet, the Springfield the M1905, the Type 5 and
   Type 38 the Type 30. A bayoneted rifle has no scope and no launcher. No other gun takes a bayonet. Without a
   bayoneted rifle, the melee slot holds a standalone knife or sword (the knives each side has).
   **Updated 2026-11-13 (the user):** the melee weapon goes with the rifle family, bayonet mounted or not - every M1
   Garand variant the M1 bayonet, every M1903 variant the M1905, every Kar98k variant its bayonet; any other US primary
   the long knife (the M1905 carried as a knife). Japan: every Type 5 / Type 38 variant the Type 30, the Kar98k its
   bayonet, anything else the Shin Gunto. `kits.py` (`MELEE`, `melee()`): the kit's default knife is its default
   primary's, and each selectable primary bundles its own (slot 7).
4. The Type 5 gets the Type 30 bayonet; the M1 bayonet stands in until its model is in.
5. Destroyers: naval fire support like a heavier area-denial mortar strike, called in another way (to be decided).
6. The user is looking for models for the new items.
7. Winchester 1897 trench gun: drafted on Vietnam's Remington 870 (the user's request; winchester.py, commit
   6ad12d6: round-hole heat shield, hammer, bayonet adapter, receiver 3 cm longer with a sloped rear, the 870's
   markings cleaned). The 1897's ejection port and clean receiver sides need real modelling (plates over the 870's
   mesh looked boxy, 2026-11-05): the user chose a free (CC-BY) 1897 model - "Winchester Model 1897" by buh - now
   converted (winchester1897.py, work\ww2\m1897): fitted so the slide and trigger sit where the 870's are, the slide
   and bolt on the pump bone (the bolt comes out of the receiver's rear as the slide is worked), first person
   17,657 triangles, third person decimated to 2,500 / 1,000 / 450, one 2048 x 1024 texture atlas, a shader clone
   list for the install step. The 870-based draft (winchester.py) is retired.

## The user's rulings, second round (2026-11-05)

8. HUD names (names.py): plain names, no WWII prefix - M1 Garand, M1C Garand Sniper, Thompson M1A1, Colt M1911,
   Yokosuka Type 5 (Sniper), Mk. 2 Grenade, Type 97 Grenade, Nambu Type 100, Nambu Type 14, Shin Gunto, TNT, M1 Bazooka,
   M18 Recoilless Rifle, M2 Flamethrower, Mk. 2 Rifle Grenade, Type 97 Rifle Grenade, M1 / Type 30 / M1905 Bayonet,
   M1903 Springfield (Sniper), Karabiner 98K (Sniper), Knife, Wrench, Winchester M1897 Trench Gun; a rifle with its
   bayonet fixed: "<rifle> w/ Bayonet". The Type 38: Arisaka Type 38 (Sniper / w/ Bayonet) - our choice, the user named
   none. The Garand, Thompson and M1911 texts are shared with Vietnam's same guns, which show the new names too.
9. Build the Springfield with the M1905 bayonet, the Type 5 with the Type 30 bayonet (the free model replacing the M1
   stand-in), and the Type 38 Arisaka (free model) in iron-sight, scoped and bayonet versions.
10. New models postponed. Duplicates under new names instead: Vietnam's M2 flamethrower -> Type 100 Flamethrower
    (Japan; its model may be edited toward a Type 100 later), the LCVP -> Daihatsu Class Landing Craft, the campaign's
    river boat (objects\vehicles\sea\rustyboatnew_02, sp_003_b; the user's "sampan", not the LCRS) -> Type 95
    Collapsible Boat. AT mines: Vietnam's (exists, ANTI-TANK MINE). Type 92 HMG shelved.
11. The rifle grenade launchers must be equippable gadgets (ruling 2). How BFBC2 does it (the US Assault kit,
    Objects\Soldiers\US\Assault): the kit's WeaponUnlocks list each primary (WeaponSlot 0, with its Kobra / scoped
    variants) followed by that rifle's own launcher gadgets (WeaponSlot 2, not selectable: the XM320's frag,
    buckshot and smoke, each plain / Kobra / scoped); each launcher is a wcUgl weapon whose meshes are the rifle with
    the launcher on it, switching back to the primary when empty. Our M7 (Mk. 2 Rifle Grenade) and Type 97 Rifle
    Grenade are already such weapons (DICE's Type5_rgl was built that way); what is left is the WW2 kits listing
    them in slot 2 after the Garand and the Type 5 - done with the kits (not built yet). The AT and smoke rounds
    (M9 / M22, Type 2 / Type 91) would be the buckshot / smoke slots' equivalents.
    Built (2026-11-06): the Type 100 Flamethrower (type100.py: the M2 with the Type 100's pack in third person -
    two tall domed tanks, a bulging middle tank hanging lower with the gauge, plain paint without the M2's US
    stencils; the first-person wand unchanged); the Type 95 Collapsible Boat (duplicates.py) is DICE's drivable
    wooden rowboat from Heart of Darkness (sp_03: Sea/LCRS/Rowing_boat, the LCRS's set-up on the rowboat's mesh and
    physics, outboard motor, 4 seats - not Upriver's river boat); its parts are in sp_03's bundle only. Icons
    (2026-11-06): the minimap's are per vehicle kind (VehicleType: Boat, like every boat), so it gets the boat icon;
    the in-vehicle HUD / kill feed icon is a Menu/weaponicon frame keyed by entity name - duplicates.py labels the
    patrol boat's (4 seats) frames "Type95 Boat" too (suite aptgraft label-alias); levels with their own weaponicon
    copy need the same at install. The Type 95's own silhouette (type95_icon.py: the rowboat from the side with its
    outboard motor, DICE's style) was approved by the user (2026-11-06): the install step uses type95_icon.py's
    weaponicon copies (its kill feed / in-vehicle frame), the patrol boat's frames staying aliased for the small
    boat icon and the seat map. The user's Japanese M18 is named Type 4 Rocket Launcher. BF1943's Japanese
    bazooka has no texture of its own (its material uses the US one's), so it looks the same as the M1 Bazooka - not
    ported.
12. The blowtorch exists: Vietnam's repair tool (nam_gadget_wrench) is a blowtorch (HUD "Blowtorch").

## Built 2026-11-06 (third round; not installed)

- Rifle grenades as Assault gadgets: M9A1 Anti-Tank and M22 Smoke on the Garand's M7 (open fin assemblies), Type 2
  Anti-Tank and Type 94 Smoke in a Type 2 cup discharger on the Type 5, the Type 97 frag moved into the cup (user).
  rifle_grenades.py (models, paint), attachments.py (rifle meshes), rg_projectiles.py (flying rounds; firings: the
  40 mm HE round re-materialled MissileGrenade with the Japanese M18's blast for anti-tank, the 40 mm smoke round
  for smoke; all at the rifle grenade's 40 m/s with its reload and sound), weapons.py (weapons), kits.py (bundled
  after the Garand / Type 5 in the Assault kits only). Untested: whether MissileGrenade on a bullet entity damages
  armour, the rounds' flight orientation, the frag / AT / smoke choice for one rifle. The smoke rounds keep the
  40 mm smoke round's 125 direct-hit damage.
- K98 with its S84/98 bayonet (scopes.py, melee.py): Karabiner 98K w/ Bayonet and the S84/98 Bayonet melee, players
  only on both sides.
- Shin Gunto: DICE's diffuse map is 87 % unpainted (why it looked broken); shingunto.py repaints it (steel blade,
  brass habaki and menuki, iron tsuba, bronze fittings, brown cord over rayskin on the handle) on a WW2 mesh copy.
- Loadout pictures (pictures.py) for every new weapon; the grime pass (DICE-style dirt / scratches) is next for the
  free-model weapons and the BF1943 ports (user).

## The kits as built (kits.py, 2026-11-06; not installed)

Objects/Soldiers/WW2_US|WW2_JP/{Assault, Demolition, Support, Recon} on Vietnam's multiplayer kits, wearing the
campaign's WW2 bodies (US: rifleman / SMG / rifleman / scout; Japan: rifleman / RPG man / SMG / rifleman), and the
teams Objects/Teams/WW2_US, WW2_JP. The user's rulings (2026-11-06): the K98 (iron and scoped), the PPSh-41 and the
TT-33 for both teams and every class, players only. Defaults (what bots carry; our choice, for review):

| Class | US | Japan |
|---|---|---|
| Assault | M1 Garand, TNT, ammo box | Yokosuka Type 5, TNT, ammo box |
| Demolition (engineer) | Thompson M1A1, M1 Bazooka, blowtorch | Nambu Type 100, M18 Recoilless Rifle, blowtorch |
| Support (medic) | Winchester M1897, syringe, medic kit | Arisaka Type 38, syringe, medic kit |
| Recon | M1903 Springfield Sniper, TNT, mortar strike | Arisaka Type 38 Sniper, TNT, mortar strike |

Every class also: Colt M1911 / Nambu Type 14 (TT-33 selectable), Ka-Bar / Shin Gunto, Mk. 2 / Type 97 grenade.
Selectable primaries: the rifles in plain, bayonet and sniper versions, the K98s and the PPSh; not Recon: Thompson,
M1897 and M2 flamethrower (US), Nambu Type 100 and Type 100 flamethrower (Japan). Engineer alternatives: AT mine,
wrench. The rifle grenade follows the Garand / Type 5 (gadget slot) and each bayonet its rifle (knife slot) as
bundled entries - untested. Open for the game: the loadout menu (the shared config's unlock tree and its Vietnam
weapon list - Vietnam's weapons have HUD names only in WeaponDataVietnam), the unlock gating of the new weapons, the
Japanese voice's missing multiplayer call-outs, whether the Garand-with-launcher kit can still take TNT.

## Open points (asked 2026-11-05)

- Support has no machine gun in the plan; earlier the BAR (US) and the Type 99 LMG (Japan) were added for it
  (free models).
- The rifle grenade launchers appear both as a primary-weapon variant and as Assault gadget 1.
- Bayonets as equipment: how one shows when the primary is not its rifle.
- New models are needed for the `"` items: Type 100 flamethrower, Type 4 rocket launcher, the two AT mines, the AT /
  smoke rifle grenades, blowtorch, Daihatsu, Type 95 boat, Type 92 HMG. (The Winchester 1897 is built from a free
  model: ruling 7.)
