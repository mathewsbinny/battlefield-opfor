// OPFOREngine.exe's address-space layout: the one source for the host's link base and the game image's range
// (round CODE-BUGS1). `build.rs` includes this file for `/BASE`, `tools/host_headroom.ps1` reads the constants from
// it, and `main.rs` uses them; the test below fails when a comment or script states another base. Plain `//`
// comments only: `build.rs` pulls the file in with `include!`, where inner doc comments are not allowed.

/// The host's fixed link base (`/BASE`, `/FIXED`): low enough that the host's `.text/.rdata/.data` end below
/// [`GAME_IMAGE_BASE`], so the zero-disk-size BSS arena that follows them (`main.rs` `FROSTBITE_ARENA`) covers the
/// game's whole image before any heap or stack exists (CW13-live).
pub const HOST_IMAGE_BASE: usize = 0x0010_0000;

/// Where `BFBC2Game.exe` (build 795745) is mapped: its own un-relocated image base.
pub const GAME_IMAGE_BASE: usize = 0x0040_0000;

/// The end of the game's image (`GAME_IMAGE_BASE` + its `SizeOfImage`).
pub const GAME_IMAGE_END: usize = 0x01D1_3000;

/// The BSS arena's size (HOST-11, was 0x01B00000): from any start past the host's first page it covers the game's
/// whole image, however small the host gets now that the bot code is in `opfor_bots.dll`.
pub const ARENA_SIZE: usize = 0x01C2_0000;

// The layout holds together, checked at compile time: the host below the game, and from the host's first page past its
// headers the arena still reaches the game's image end.
const _: () = assert!(HOST_IMAGE_BASE < GAME_IMAGE_BASE && GAME_IMAGE_BASE < GAME_IMAGE_END);
const _: () = assert!(HOST_IMAGE_BASE + 0x1000 + ARENA_SIZE >= GAME_IMAGE_END);

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    fn read(rel: &str) -> String {
        std::fs::read_to_string(Path::new(env!("CARGO_MANIFEST_DIR")).join(rel)).unwrap()
    }

    /// Every `/BASE:0x...` literal written in `text` (a format string's `/BASE:0x{:08X}` is not one).
    fn stated_bases(text: &str) -> Vec<usize> {
        text.match_indices("/BASE:0x")
            .filter_map(|(i, m)| {
                let hex: String = text[i + m.len()..]
                    .chars()
                    .take_while(|c| c.is_ascii_hexdigit() || *c == '_')
                    .collect();
                usize::from_str_radix(&hex.replace('_', ""), 16).ok()
            })
            .collect()
    }

    #[test]
    fn stated_bases_reads_literals_only() {
        assert_eq!(
            stated_bases("a /BASE:0x00100000 b /BASE:0x1000_0000 c /BASE:0x{:08X}"),
            [0x0010_0000, 0x1000_0000]
        );
    }

    #[test]
    fn every_statement_of_the_host_base_agrees() {
        // CODE-BUGS1: build.rs linked at 0x00100000 while host_headroom.ps1 said 0x00010000 and pe_loader.rs
        // 0x10000000; build.rs now takes the base from this file, the others must not state a different one
        for rel in ["build.rs", "tools/host_headroom.ps1", "src/main.rs", "src/pe_loader.rs"] {
            let text = read(rel);
            for base in stated_bases(&text) {
                assert_eq!(
                    base, HOST_IMAGE_BASE,
                    "{rel} states /BASE:0x{base:08X}, the host links at 0x{HOST_IMAGE_BASE:08X}"
                );
            }
        }
        // build.rs passes this file's constant to the linker instead of a literal of its own
        let build = read("build.rs");
        assert!(
            build.contains("include!(\"src/image_layout.rs\")"),
            "build.rs does not include src/image_layout.rs"
        );
        let link_base = build
            .find("OPFOREngine=/BASE:0x{:08X}\"")
            .expect("build.rs passes /BASE as a format string");
        let arg = build[link_base..].split(')').next().unwrap_or("");
        assert!(
            arg.contains("image_layout::HOST_IMAGE_BASE"),
            "build.rs formats /BASE from {arg}"
        );
        // the headroom script reads its constants from this file
        let ps1 = read("tools/host_headroom.ps1");
        assert!(
            ps1.contains("image_layout.rs"),
            "host_headroom.ps1 does not read src/image_layout.rs"
        );
        for name in ["HOST_IMAGE_BASE", "GAME_IMAGE_BASE", "GAME_IMAGE_END", "ARENA_SIZE"] {
            assert!(ps1.contains(name), "host_headroom.ps1 does not read {name}");
        }
    }

    #[test]
    fn the_headroom_script_can_parse_this_file() {
        // the script's pattern: `pub const NAME: usize = 0xHEX;` with `_` separators
        let text = read("src/image_layout.rs");
        let parsed: Vec<&str> = text
            .lines()
            .filter(|l| l.starts_with("pub const ") && l.contains(": usize = 0x") && l.ends_with(';'))
            .collect();
        assert_eq!(parsed.len(), 4, "{parsed:?}");
    }
}
