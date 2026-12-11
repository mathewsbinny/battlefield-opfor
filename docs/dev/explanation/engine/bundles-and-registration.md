# Bundles and level registration

**Status:** **written**; checked 2026-11-28 (KB1). The rules are verified on DICE's files and proven by the suite's
install code; of the registration defects CA0 listed in battlefield-opfor, all but the `bundleManifest` gaps were
fixed in bfo-fix2 and bfo-fix3.

## Current truth
- **Partitions and bundles.** A partition is one `.dbx`; a bundle (`.fbrb`) is an archive of partitions.
- **Stacks.** A level loads a stack of bundles. The first copy wins; the `Package` copy beats `Dist`. `*deleted*`
  markers hide shared data, so a level made from another must re-provide what its base hides.
- **`package.mft`** (in `Dist\win32\`) lists each source bundle with its target stack (BundleSource blocks: the
  level's own bundles plus its overlay, `mp_common`, `sp_common` or `nam_common`, the VO bundle). Its Signature is not
  checked.
- **`bundleManifest`** is a flat list: one line per bundle.
- **The level description** goes into the startup bundle (`Package\async\startup-00.fbrb`); without it the game
  crashes during load at state 13. Map exports also write the overlay bundle (names) and the on-demand awards bundle
  (pictures).
- **A new level** needs one block and one manifest line per bundle, under new names only, on both the server and the
  client. The server checksums every registered level; a registered bundle that is missing crashes it.
- **Install order:** copy the bundles first, write the registration last; remove the registration first.
- Level folders: `Dist\win32\levels\<lv>`, `Package\levels\<lv>`, `Output\win32\ai\levels\<lv>` (path data).

## battlefield-opfor
- The host's VFS (`opfor-vfs`) routes paths to `modules/<era>/` and merges the registrations into `cache/`. Since
  bfo-fix3 (c85202f) `sync-cache` writes one `cache/package-<era>.mft` per era beside `package.mft` (stock, the
  era's module and the era-neutral ones), and the router serves the active era's, so BF1943's `ww2_common` and
  BFBC1's blocks are no longer registered in other eras.
- What CA0 (2026-11-27) found, and where each went:

  | CA0 | Defect | State (2026-11-28) |
  |---|---|---|
  | #5 | BFBC1's `package.mft` blocks had one target each, so no stacking on `mp_common` / `sp_common` | fixed, bfo-fix2 (4aabbda) |
  | #6 | cross-era router leaks: BFBC1's build overlay, BF1943's awards and `ww2_common` loading in every era | fixed: no cross-era fall-through for Package and Output paths (bfo-fix2, 14739c5); per-era `package-<era>.mft` (bfo-fix3, c85202f) |
  | #13 | a `*deleted*` tombstone in the shared startup bundle hid the stock minimap overlay in every era | fixed: `sync-cache` drops the tombstones from `cache/startup-00.fbrb` (bfo-fix3) |
  | #14 | gaps in `bundleManifest`; 536 LF-only lines and a non-`-00` name in `package.mft` | partly fixed: every line CRLF; `mainmenu-bf1943-x360.fbrb`, served as `mainmenu-00` by the router, no longer registered (bfo-fix3); the `bundleManifest` gaps **open** |
  | #15 | BFBC1 descriptions pointed their minimap texture at a 3D scene name | fixed: they name the level's own `minimapTexture` (bfo-fix3) |

- XBM5 registers each console game's menu bundle under its own name; that needs checksum checks for the new names.

## Sources
- `<suite>/spec/model/bundles.md` (PART-*, BNDL-*, PREC-*), `<suite>/spec/model/registration.md` (REG-*, CSUM-*),
  `<suite>/spec/formats/fbrb.md` (FBRB-*), `<suite>/spec/engine/streaming.md` (STRM-*),
  `<suite>/spec/transforms/install.md` (XINST-*).
- `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 3 (the install model), [ONSLAUGHT_PROCEDURE.md](../../../procedures/ONSLAUGHT_PROCEDURE.md) (registration),
  [PACIFIC_BOUNDARY_AUDIT.md](../../../research/opfor/PACIFIC_BOUNDARY_AUDIT.md).
- The user's note of 2026-11-06 on registering new levels on both sides.
- [CA0 report](../../../research/rounds/CA0_REPORT_2026-11-27.md) #5, #6, #13 to #15 (2026-11-27).
- battlefield-opfor commits 4aabbda, 14739c5 (bfo-fix2) and c85202f (bfo-fix3), merged 2026-11-27.
