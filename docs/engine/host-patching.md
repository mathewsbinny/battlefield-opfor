# Host patching: patch points, guards and crashes

**Status:** **written** (round HK0, 2026-11-27); checked 2026-11-28 (KB1). The articles live in
[host-patching/](../dev/reference/host-patches/README.md). HK1 (**issued**) is changing sites they describe (the level-era parser,
the UI frame hook, the TLS write, the list-request shim, the WW2 handler guards) and deletes `crates/opfor-dll`, so
[host-patching/opfor-dll.md](host-patching/opfor-dll.md) becomes history when it merges.

The patch-site table the articles cite as `<suite>/spec/engine/patch_sites/*.toml` (471 records in 16 files, with
`spec/probes/patch_sites.py`) is on the suite's `hk0` branch, not yet on the suite's main (2026-11-28).

- [host-patching/README.md](../dev/reference/host-patches/README.md): how the host patches the engine, the single source of truth (the
  suite's patch-site table), what HK0 found, and every site with a link to its trail section.
- One article per family: [host core](../dev/reference/host-patches/host-core.md), [network guard](../dev/reference/host-patches/network.md),
  [user data](../dev/reference/host-patches/userdata.md), [eras and menus](../dev/reference/host-patches/era-menus.md),
  [Onslaught](../dev/reference/host-patches/onslaught.md), [persistence](../dev/reference/host-patches/persistence.md),
  [input](../dev/reference/host-patches/input.md), [WW2](../dev/reference/host-patches/ww2.md), [probes](../dev/reference/host-patches/probes.md), the
  [level-fix guards](../dev/reference/host-patches/levelfix.md) (with their five site lists), the legacy proxy
  [opfor-dll](host-patching/opfor-dll.md), and [OPFOR's sites the host lacks](../dev/reference/host-patches/sites-to-port.md).

Still to write here: the crash index (fault addresses and what each means, `<suite>/spec/engine/crashes.md`), and the
OPFOREngine.exe crash investigation, **on hold** until the user asks.

## Sources
- `<suite>/spec/engine/module.md` (MOD-*, the patch-site table rules MOD-SITE-1 - MOD-SITE-4),
  `<suite>/spec/engine/patch_sites/*.toml`, `<suite>/spec/engine/crashes.md`, `<suite>/spec/engine/internals.md`
  (ENG-*), `<suite>/spec/engine/typeinfo/`.
- `<suite>/tools/exedb/README.md` (DC0).
- [../research/rounds/HK0_REPORT_2026-11-27.md](../research/rounds/HK0_REPORT_2026-11-27.md),
  [../research/rounds/MV0_REPORT_2026-11-27.md](../research/rounds/MV0_REPORT_2026-11-27.md).
- [OPFOR_REHOSTED_ENGINE_ARCHITECTURE.md](../dev/explanation/architecture.md).
- [CPP_CODE_AUDIT.md](../research/opfor/CPP_CODE_AUDIT.md), `<private>/opfor-research/DEVELOPMENT_NOTES.md` section 2.
- battlefield-opfor commits of 2026-11-26 (the BFBC1 SP guards).
