# Regenerate crates/opfor-host/src/patch_sites.rs from the BFBC2 tool suite's patch-site table (round HK1c).
#
#   powershell -File crates\opfor-host\tools\regen_patch_sites.ps1 [-Suite <bfbc2-tool-suite checkout>] [-Bc2tools <exe>]
#
# The suite's `bc2tools patch-sites --rust` (round CODE-BUGS1; it replaced spec/probes/patch_sites.py --rust, deleted
# with the suite's Python) emits every applied exe site with its original bytes; this script writes it here with a
# header naming the suite commit and formats it, so `cargo test -p opfor-host patch_sites` compares the host's
# constants with the table. Run it after every table change, then commit the regenerated file with the change.
# bc2tools is found as -Bc2tools, else `bc2tools` on PATH, else the suite checkout's release build
# (rust\target\release, or C:\Programming\Projects\rust-targets\bfbc2-tool-suite\release).
param(
    [string]$Suite = (Join-Path $PSScriptRoot '..\..\..\..\bfbc2-tool-suite'),
    [string]$Bc2tools = ''
)
$ErrorActionPreference = 'Stop'
$suite = (Resolve-Path $Suite).Path
if (-not (Test-Path (Join-Path $suite 'spec\engine\patch_sites'))) { throw "no patch-site table in $suite (pass -Suite)" }
if (-not $Bc2tools) {
    $onPath = Get-Command bc2tools -ErrorAction SilentlyContinue
    $candidates = @(
        (Join-Path $suite 'rust\target\release\bc2tools.exe'),
        (Join-Path $suite '..\rust-targets\bfbc2-tool-suite\release\bc2tools.exe')
    )
    if ($onPath) { $Bc2tools = $onPath.Source }
    else { $Bc2tools = $candidates | Where-Object { Test-Path $_ } | Select-Object -First 1 }
}
if (-not $Bc2tools -or -not (Test-Path $Bc2tools)) { throw 'no bc2tools.exe found (build the suite, or pass -Bc2tools)' }
$out = Join-Path $PSScriptRoot '..\src\patch_sites.rs'
$tmp = [System.IO.Path]::GetTempFileName()
try {
    & $Bc2tools patch-sites --rust $tmp --suite $suite
    if ($LASTEXITCODE -ne 0) { throw "bc2tools patch-sites failed ($LASTEXITCODE)" }
    $commit = (& git -C $suite rev-parse --short=10 HEAD).Trim()
    $branch = (& git -C $suite rev-parse --abbrev-ref HEAD).Trim()
    $dirty = if ((& git -C $suite status --porcelain -- spec/engine/patch_sites) -ne $null) { ' (with uncommitted table edits)' } else { '' }
    $body = [System.IO.File]::ReadAllText($tmp)
    $header = "//! Vendored from the BFBC2 tool suite at $commit ($branch)$dirty by crates/opfor-host/tools/regen_patch_sites.ps1.`n"
    $tail = @'

/// The table id of the applied site at `address`.
#[must_use]
pub fn id_at(address: usize) -> Option<&'static str> {
    SITES.iter().find(|s| s.address == address).map(|s| s.id)
}
'@
    $text = ($header + $body.TrimEnd() + "`n" + $tail).Replace("`r`n", "`n")
    $target = (Resolve-Path (Split-Path $out)).Path + '\patch_sites.rs'
    [System.IO.File]::WriteAllText($target, $text, (New-Object System.Text.UTF8Encoding $false))
    # the workspace's rustfmt.toml (the generator writes one site per line)
    $repo = (Resolve-Path (Join-Path $PSScriptRoot '..\..\..')).Path
    & rustfmt --edition 2024 --config-path (Join-Path $repo 'rustfmt.toml') $target
    if ($LASTEXITCODE -ne 0) { throw "rustfmt failed ($LASTEXITCODE)" }
    Write-Output "wrote $out from $suite at $commit$dirty"
} finally {
    Remove-Item $tmp -ErrorAction SilentlyContinue
}
