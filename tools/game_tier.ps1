# The game-data test tier (README, "Game-data tests (the BFO_ROOT tier)"; round CI-32BIT1).
#
# Runs the workspace's #[ignore = "game: ..."] tests against a real install: BFO_ROOT must name a battlefield-opfor
# checkout with its install (engine\, modules\). Tests whose own input variable is unset are skipped by name and
# listed as SKIPPED; the rest fail loudly when their data is missing (opfor_vfs::game_tier). CI never runs this.
#
#   $env:BFO_ROOT = 'C:\path\to\battlefield-opfor'; pwsh tools/game_tier.ps1
param([switch]$List)

$ErrorActionPreference = 'Stop'
if (-not $env:BFO_ROOT -or -not (Test-Path -LiteralPath $env:BFO_ROOT -PathType Container)) {
    Write-Error 'set BFO_ROOT to a battlefield-opfor checkout with its install'
    exit 2
}

# full test path -> the variables it reads (any one set = runs). Tests that read only BFO_ROOT are not listed.
$inputs = [ordered]@{
    'bigf::tests::corpus_writes_back_byte_for_byte' = @('OPFOR_BIGF_CORPUS')
    'fn2_fix::tests::real_bundles' = @('OPFOR_FN2_BUNDLE')
    'refs_case::tests::real_bundle' = @('OPFOR_REFS_BUNDLE')
    'games::bf1943::bf1943_menu::tests::applies_to_the_installed_menu' = @('OPFOR_BF1943_MENU')
    'games::bfbc2::bfbc2_menus::tests::applies_to_the_stock_bundle' = @('OPFOR_BFBC2_MENU')
    'games::bf1943::icons1943::tests::real_data_matches_dice' = @('OPFOR_ICONS_STOCK')
    'console_menus::tests::the_pristine_bundles_pass_the_gate' = @('OPFOR_CONSOLE_MENU_BFBC1', 'OPFOR_CONSOLE_MENU_BF1943')
    'era_parity::tests::suite_aptcheck_passes_injected_movie' = @('OPFOR_APTCHECK')
    'menu_mouse::live_fixtures::replay_live_fixtures' = @('MENU06_FIXTURES')
    'hpd_world::tests::real_level_spawn_to_flag_plans' = @('OPFOR_HPD_INFANTRY')
    'hpd_world::tests::real_level_sight_holes' = @('OPFOR_HPD_INFANTRY')
    'hpd_world::tests::real_level_components' = @('OPFOR_HPD_INFANTRY')
}

$skip = @()
foreach ($test in $inputs.Keys) {
    $set = @($inputs[$test] | Where-Object { [Environment]::GetEnvironmentVariable($_) })
    if ($set.Count -eq 0) {
        Write-Host "SKIPPED $test (set $($inputs[$test] -join ' or '))"
        $skip += @('--skip', $test)
    }
}
if ($List) { exit 0 }

# --exact: a skip names one full test path, not every test whose name contains it (real_bundle / real_bundles)
cargo test --locked --workspace -- --ignored --exact @skip
exit $LASTEXITCODE
