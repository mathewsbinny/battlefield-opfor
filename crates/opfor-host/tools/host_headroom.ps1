# The room left below BFBC2Game.exe's image for OPFOREngine.exe's code and statics (round HOST-11).
#
# The host links at /BASE:0x00010000 /FIXED; its .text/.rdata/.data must end below 0x00400000, where the game is
# mapped into the host's BSS arena (FROSTBITE_ARENA, main.rs). The arena starts right after the host's statics, so
# its address in the link map is where the host image ends. build.rs writes the map next to the exe
# (target\i686-pc-windows-msvc\<profile>\OPFOREngine.map).
#
#   pwsh crates/opfor-host/tools/host_headroom.ps1 [-Map <path>] [-MinBytes 262144]
#
# Prints the arena address and the headroom; exits 1 when the headroom is under -MinBytes (default 256 KB), or when
# the arena would end before the game's image does (0x01D13000). Meant for the release build (the debug host does
# not fit and is never run).
param(
    [string]$Map = 'target/i686-pc-windows-msvc/release/OPFOREngine.map',
    [int]$MinBytes = 262144
)

$GameBase = 0x00400000
$GameEnd = 0x01D13000
$ArenaSize = 0x01C20000   # main.rs ARENA_SIZE

if (-not (Test-Path $Map)) { Write-Error "no link map at $Map (build opfor-host for i686 first)"; exit 1 }
$line = Select-String -Path $Map -Pattern 'FROSTBITE_ARENA' | Select-Object -First 1
if (-not $line) { Write-Error "FROSTBITE_ARENA is not in $Map"; exit 1 }
# " 0003:000021b1       <symbol> 0040f1b1     <object>": the third field is Rva+Base
$fields = $line.Line.Trim() -split '\s+'
$arena = [Convert]::ToInt64($fields[2], 16)
$headroom = $GameBase - $arena
'host image (statics) ends at 0x{0:X8}; headroom below 0x{1:X8}: {2:N0} bytes ({3:N0} KB); minimum {4:N0} bytes' -f `
    $arena, $GameBase, $headroom, [math]::Floor($headroom / 1024), $MinBytes
if ($arena + $ArenaSize -lt $GameEnd) {
    Write-Error ('the arena (0x{0:X8} + 0x{1:X}) ends before the game image end 0x{2:X8}: grow ARENA_SIZE' -f $arena, $ArenaSize, $GameEnd)
    exit 1
}
if ($headroom -lt $MinBytes) {
    Write-Error "the host image has $headroom bytes left below 0x00400000, under the $MinBytes-byte minimum: shrink the host (HOST-11)"
    exit 1
}
exit 0
