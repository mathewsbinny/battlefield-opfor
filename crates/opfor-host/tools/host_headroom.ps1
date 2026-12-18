# The room left below BFBC2Game.exe's image for OPFOREngine.exe's code and statics (round HOST-11).
#
# The host links at HOST_IMAGE_BASE /FIXED (src/image_layout.rs, the one source build.rs also takes /BASE from; round
# CODE-BUGS1); its .text/.rdata/.data must end below GAME_IMAGE_BASE, where the game is mapped into the host's BSS
# arena (FROSTBITE_ARENA, main.rs). The arena starts right after the host's statics, so its address in the link map
# is where the host image ends. build.rs writes the map next to the exe
# (target\i686-pc-windows-msvc\<profile>\OPFOREngine.map).
#
#   pwsh crates/opfor-host/tools/host_headroom.ps1 [-Map <path>] [-MinBytes 262144]
#
# Prints the arena address and the headroom; exits 1 when the map's preferred load address is not HOST_IMAGE_BASE,
# when the headroom is under -MinBytes (default 256 KB), or when the arena would end before the game's image does
# (GAME_IMAGE_END). Meant for the release build (the debug host does not fit and is never run).
param(
    [string]$Map = 'target/i686-pc-windows-msvc/release/OPFOREngine.map',
    [int]$MinBytes = 262144
)

# `pub const NAME: usize = 0xHEX;` lines of src/image_layout.rs
$layoutFile = Join-Path $PSScriptRoot '..\src\image_layout.rs'
$layout = @{}
foreach ($m in (Select-String -Path $layoutFile -Pattern '^pub const (\w+): usize = 0x([0-9A-Fa-f_]+);')) {
    $layout[$m.Matches[0].Groups[1].Value] = [Convert]::ToInt64($m.Matches[0].Groups[2].Value.Replace('_', ''), 16)
}
foreach ($name in 'HOST_IMAGE_BASE', 'GAME_IMAGE_BASE', 'GAME_IMAGE_END', 'ARENA_SIZE') {
    if (-not $layout.ContainsKey($name)) { Write-Error "$name is not in $layoutFile"; exit 1 }
}
$HostBase = $layout['HOST_IMAGE_BASE']
$GameBase = $layout['GAME_IMAGE_BASE']
$GameEnd = $layout['GAME_IMAGE_END']
$ArenaSize = $layout['ARENA_SIZE']

if (-not (Test-Path $Map)) { Write-Error "no link map at $Map (build opfor-host for i686 first)"; exit 1 }
# " Preferred load address is 00100000": the /BASE the linker was given
$pref = Select-String -Path $Map -Pattern 'Preferred load address is ([0-9A-Fa-f]+)' | Select-Object -First 1
if (-not $pref) { Write-Error "the preferred load address is not in $Map"; exit 1 }
$linked = [Convert]::ToInt64($pref.Matches[0].Groups[1].Value, 16)
if ($linked -ne $HostBase) {
    Write-Error ('the host linked at 0x{0:X8}, but image_layout.rs says HOST_IMAGE_BASE 0x{1:X8}' -f $linked, $HostBase)
    exit 1
}
$line = Select-String -Path $Map -Pattern 'FROSTBITE_ARENA' | Select-Object -First 1
if (-not $line) { Write-Error "FROSTBITE_ARENA is not in $Map"; exit 1 }
# " 0003:000021b1       <symbol> 0040f1b1     <object>": the third field is Rva+Base
$fields = $line.Line.Trim() -split '\s+'
$arena = [Convert]::ToInt64($fields[2], 16)
$headroom = $GameBase - $arena
'host linked at 0x{0:X8}; image (statics) ends at 0x{1:X8}; headroom below 0x{2:X8}: {3:N0} bytes ({4:N0} KB); minimum {5:N0} bytes' -f `
    $linked, $arena, $GameBase, $headroom, [math]::Floor($headroom / 1024), $MinBytes
if ($arena + $ArenaSize -lt $GameEnd) {
    Write-Error ('the arena (0x{0:X8} + 0x{1:X}) ends before the game image end 0x{2:X8}: grow ARENA_SIZE' -f $arena, $ArenaSize, $GameEnd)
    exit 1
}
if ($headroom -lt $MinBytes) {
    Write-Error ('the host image has {0} bytes left below 0x{1:X8}, under the {2}-byte minimum: shrink the host (HOST-11)' -f $headroom, $GameBase, $MinBytes)
    exit 1
}
exit 0
