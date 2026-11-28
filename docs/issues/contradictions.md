# Contradictions between sources

Where two sources disagree. Each row says which one this KB follows and why. Resolve a row by fixing the stale source
(or noting it as superseded) and moving the row to "Settled".

## Open
| # | Topic | Source A | Source B | KB follows | Notes |
|---|---|---|---|---|---|
| K1 | BF1943 shader state | memory notes (2026-11-12 / 13): Dx9 keeps donors; WW2 weapons and soldiers are untranslated | CA0 (2026-11-27): battlefield-opfor's installed BF1943 levels contain Dx9 translations (Wake 5,966 shaders) and translated soldiers on Dx10 / 11 | CA0 for battlefield-opfor's install; the memory notes for OPFOR's pipeline | provenance **to confirm** (SC1); hand-held weapons are still mostly donors in both |
| K2 | battlefield-opfor README's claims | README: per-era save isolation, BF1943 native APT menu, network isolation, the Gunrack staged | MV0, XBM0 K2, CA0 | the research | see [../architecture/battlefield-opfor.md](../architecture/battlefield-opfor.md) |
| K3 | BFBC1 guard count | the rehosted engine spec: 187 / 187 | README and commits: 272 / 272 | 272 (newer) | the spec text predates the last guards |
| K4 | BFBC1 HPD navmeshes | porting spec 1.1 / 1.2, the rehosted spec: lossless v1 to v2 conversion implemented; v1 natively supported | porting spec 3.5: v1 rejected, do not write a converter, regenerate with NavKit; the unified doc: incompatible header | the converter exists (xenolith `upgrade-hpd`); live loading **to confirm** | v2.1 layered new results over v1-era text |
| K5 | BFBC1 256 x 256 terrain tiles | porting spec 1.2, xenolith README: implemented | porting spec 5.3, 6; unified doc 2, 6: to do | implemented | stale to-do lists |
| K6 | BFBC1 height-field header | xenolith ECOSYSTEM_ROADMAP, API_REFERENCE: `0x29` | BF1943 gap spec 3, unified doc 1, porting spec 3.4: `0x2D`; porting spec 1.2: `0x29` / `0x2D` to `0x31` | both values occur (**to confirm**) | |
| K7 | which BFBC1 map is "Oasis" | the behaviour spec 9.3: Oasis = MP_Ignition_Day1, Harvest Day = MP_Beachhead_Day1 | the porting spec, the unified doc, Setup's "Oasis" mode: mp_beachhead_day1 | the behaviour spec (the shipped names); Setup's mode name is a label **to confirm** | |
| K8 | BFBC2's Havok version | the rehosted spec: "Havok 6.5" | every other source: 5.5.0 | 5.5.0 | |
| K9 | battlefield-opfor's mode count | the rehosted spec milestone 1: "all 4 eras" | it lists three | four | |
| K10 | the target client | BF1943 gap spec and unified doc: project-opfor-bfbc2 with `dinput8.dll` | the rehosted spec and porting spec header: battlefield-opfor's `OPFOREngine.exe`; the ecosystem roadmap still ships `dinput8.dll` | battlefield-opfor (the three-repo plan) | the proxy is a pass-through to retire |
| K11 | BF1943's platforms | xenolith's bf1943 profile: Xbox 360 / PS3 / PC | xenolith's engine research: console exclusive | console exclusive (Xbox 360 and PS3) | |
| K12 | a stale crate name | xenolith's XMA crate README calls it `bc2-xma` | it is `x360-xma` | `x360-xma` | |
| K13 | approach of the retired BF1943 client | its PLAN: full static recompilation, no emulation | its research roadmap: selective reconstruction by a correspondence map | (retired) | historical |
| K14 | BF1943 with bots | the archive README: battlefield-opfor runs BF1943 "with bots" | the BF1943 gap spec: bots and path data are the critical open gap G1 | no BF1943 bots yet | |
| K15 | Vietnam scope | OPFOR README: all base maps and modes, Vietnam included | the stock-MP AI plan: Vietnam out of scope for bots | maps in scope; bots for Vietnam not planned | **to confirm** with the user |
| K16 | the ROADMAP's freshness | "Last updated 2026-11-22" | rows dated to 2026-11-27; "In progress" empty while OR13 / OR15 run | the rows | |
| K17 | Pacific War on-hold list | ROADMAP "On hold": air raid, then repair stations, then Air Superiority / Coral Sea | repair stations and Coral Sea done 2026-11-14 | only the air raid is on hold | |
| K18 | the WW2 rebuild oracle size | OPFOR README: 7,945 files (since WW2-ORC1) | OPFOR notes and the OR0 text: 10,852 | 7,945 | the relics were archived |
| K19 | the install oracle size | OPFOR README, OR14: 21,149 | OPFOR notes (OR1): 21,197 | 21,149 (newer) | |
| K20 | Nelson Bay's objective A | the Onslaught procedure and notes section 7: a fault (cannot be captured) | notes section 4 (2026-10-29): console Onslaught uses capture points | capture points | |
| K21 | backup markers | OPFOR notes section 4: `*.opfor-orig` backups | notes section 3, README: the ledger replaced them (DF2) | the ledger | |
| K22 | the WW2 map choice | OPFOR notes and README: Aurora as the WW2 candidate | the gap analysis (2026-11-05): not until a full editor exists; Wake was used | Wake; Aurora is the editor's canary export | |
| K23 | physics materials | PHYSICS_MATERIALS: the face material drives effects and sounds | MATERIAL_SLOTS_RE: on plain objects probably the part material | MATERIAL_SLOTS_RE (newer, static RE) | one row still open |
| K24 | the VO enumeration | the loading-screen research: "none" is 123 | the VO events research: 124 | 124 | |
| K25 | the Japanese faction's name | the BF1943 gap spec: Imperial Navy | the retired PLAN: Imperial Japan | **to confirm** | the WW2 kits plan uses the IJN SNLF |

## Settled
| # | Topic | Was | Settled as | By |
|---|---|---|---|---|
| S1 | BF1943's rank count | XBM0 and an earlier coordinator note: 25 ranks | 50 ranks, 50 to 160,000 points (spec PERS-WW2-2, verified; the awards ruling of 2026-11-15) | EP0 (2026-11-27); MC0 finding 9 flagged it. BFBC1 has 25 named ranks, a likely source of the mix-up |
| S2 | the era follows a profile setting | an old rule (GAME-MODE-6) | the era follows the loaded level's `MatchmakingModID` | GM0 |
| S3 | the "new item" tracker pages | GM1's ERA-SITE-5 | era k >= 2 uses page k + 2; page 3 is the Store | GM4 (ERA-N-2) |
| S4 | XBM4's size | XBM0: L | M (the list protocol is synchronous) | MC0 |

## Sources
The documents named in each row; see [../research/README.md](../research/README.md).
