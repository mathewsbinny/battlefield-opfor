# The game-data test tier (docs/dev/how-to/run-the-game-data-tests.md).
#
# Runs the workspace's #[ignore = "game: ..."] tests against real data. Every input has a default
# (opfor_vfs::game_tier): the install is BFO_ROOT, else this checkout when it holds one (engine\, modules\); the
# stock game is OPFOR_BFBC2_DIR, else the installer's default folder; a test's own variable, else its default file.
# A test whose data is nowhere prints "game tier: SKIPPED: <why>" and passes; -Strict makes it fail instead
# (BFO_GAME_TIER_STRICT=1). CI never runs this.
#
#   pwsh tools/game_tier.ps1 [-List] [-Strict]
param([switch]$List, [switch]$Strict)

$ErrorActionPreference = 'Stop'
if ($env:BFO_ROOT -and -not (Test-Path -LiteralPath $env:BFO_ROOT -PathType Container)) {
    Write-Error "BFO_ROOT=$($env:BFO_ROOT) is not a folder"
    exit 2
}
if (-not $env:BFO_ROOT) {
    $here = Split-Path -Parent $PSScriptRoot
    if ((Test-Path -LiteralPath (Join-Path $here 'engine')) -and (Test-Path -LiteralPath (Join-Path $here 'modules'))) {
        Write-Host "BFO_ROOT unset: the tests read this checkout's install ($here)"
    } else {
        Write-Host "BFO_ROOT unset and this checkout holds no install: tests that need one skip"
    }
}

if ($List) {
    cargo test --locked --workspace -- --ignored --list
    exit $LASTEXITCODE
}
if ($Strict) { $env:BFO_GAME_TIER_STRICT = '1' }

# --show-output: each test's "reading <file>" / "SKIPPED: <why>" lines are printed for passing tests too
cargo test --locked --workspace -- --ignored --show-output
exit $LASTEXITCODE
