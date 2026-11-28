# Regenerate crates/opfor-host/src/patch_sites.rs from the BFBC2 tool suite's patch-site table (round HK1c).
#
#   powershell -File crates\opfor-host\tools\regen_patch_sites.ps1 [-Suite <bfbc2-tool-suite checkout>]
#
# The suite's probe (spec/probes/patch_sites.py --rust) emits every applied exe site with its original bytes; this
# script writes it here with a header naming the suite commit, so `cargo test -p opfor-host patch_sites` compares the
# host's constants with the table the probe checked against the executable. Run it after every table change, then
# commit the regenerated file with the change.
param(
    [string]$Suite = (Join-Path $PSScriptRoot '..\..\..\..\bfbc2-tool-suite')
)
$ErrorActionPreference = 'Stop'
$suite = (Resolve-Path $Suite).Path
$probe = Join-Path $suite 'spec\probes\patch_sites.py'
if (-not (Test-Path $probe)) { throw "no patch-site probe at $probe (pass -Suite)" }
$out = Join-Path $PSScriptRoot '..\src\patch_sites.rs'
$tmp = [System.IO.Path]::GetTempFileName()
try {
    & python $probe --rust $tmp
    if ($LASTEXITCODE -ne 0) { throw "the probe failed ($LASTEXITCODE)" }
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
    [System.IO.File]::WriteAllText((Resolve-Path (Split-Path $out)).Path + '\patch_sites.rs', $text, (New-Object System.Text.UTF8Encoding $false))
    Write-Output "wrote $out from $suite at $commit$dirty"
} finally {
    Remove-Item $tmp -ErrorAction SilentlyContinue
}
