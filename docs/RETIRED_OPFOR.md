# Legacy `project-opfor-bfbc2` Retirement Record (`XM9`–`XM11`)

- **Status:** Superseded by **`battlefield-opfor`** (pure-Rust `OPFOREngine.exe` host, `opfor-cli`, `opfor-setup`, `opfor-launcher`), **`xenolith`** (Xbox 360 → PC asset/shader porting stack), and **`bfbc2-tool-suite`** (`bc2tools.exe` / `k-navbuild` / `bc2-editor`).
- **`XM9` (Suite decoupling):** `bc2-gamefs` (`find_opfor`) now resolves `battlefield-opfor` (`BFO_ROOT` / sibling `battlefield-opfor` with `engine\` + `modules\`) before falling back to deprecated `OPFOR_ROOT` / `project-opfor-bfbc2`.
- **`XM10` (Ports-only modules & proxy retirement):** `battlefield-opfor` builds all era modules (`bfbc1`, `bf1943`, `onslaught`, `vietnam`, `stockmp`) directly from `xenolith` ports and `bc2tools.exe`; the legacy C++ proxy `opfor-dll` (`dinput8.dll`) was retired in `HK1a-1`.
- **`XM11` (Legacy repo archive):** `project-opfor-bfbc2` is kept strictly read-only as a historical reference checkout; final git tag / archive bundle creation on that repo is reserved for a manual user step so the read-only checkout is never mutated automatically.
