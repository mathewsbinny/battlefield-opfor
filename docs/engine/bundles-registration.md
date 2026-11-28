# Bundles and level registration

**Status:** **written**. The rules are verified on DICE's files and proven by the suite's install code; battlefield-opfor's
registration has the defects CA0 listed, some fixed in bfo-fix2.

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
- The host's VFS (`opfor-vfs`) routes paths to `modules/<era>/` and merges `package.mft` into `cache/`.
- CA0 (2026-11-27) found: BFBC1's `package.mft` blocks had one target each, so no stacking on `mp_common` /
  `sp_common` although its level bundles were de-duplicated against them (fixed in bfo-fix2, 4aabbda); cross-era
  router leaks (BFBC1's build overlay, BF1943's awards and `ww2_common` loading in every era; fixed for Package and
  Output paths in 14739c5, **to confirm** the rest); a tombstone in the shared startup bundle that hides the stock
  minimap overlay in every era; gaps in `bundleManifest`, 536 LF-only lines and a non-`-00` name in `package.mft`;
  BFBC1 descriptions pointing their minimap texture at a 3D scene name.
- XBM5 registers each console game's menu bundle under its own name; that needs checksum checks for the new names.

## Sources
- `<suite>/spec/model/bundles.md` (PART-*, BNDL-*, PREC-*), `<suite>/spec/model/registration.md` (REG-*, CSUM-*),
  `<suite>/spec/formats/fbrb.md` (FBRB-*), `<suite>/spec/engine/streaming.md` (STRM-*),
  `<suite>/spec/transforms/install.md` (XINST-*).
- `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 3 (the install model), [ONSLAUGHT_PROCEDURE.md](../procedures/ONSLAUGHT_PROCEDURE.md) (registration),
  [PACIFIC_BOUNDARY_AUDIT.md](../research/opfor/PACIFIC_BOUNDARY_AUDIT.md).
- The user's note of 2026-11-06 on registering new levels on both sides.
- [CA0 report](../research/rounds/CA0_REPORT_2026-11-27.md) #5, #6, #13 to #15.
