# The release bundle's LGPL notices (round LGPL-NOTICES).
#
# utility/xenolith.exe always, and utility/bfbc2.exe when the release bundles it, statically link xenolith's x360-xma,
# an XMA2 decoder under the GNU Lesser General Public License 2.1 or later. A bundle that holds either program must
# also hold:
#   - the LGPL-2.1 text, THIRD_PARTY_LICENSES/x360-xma-LGPL-2.1.txt;
#   - THIRD-PARTY-NOTICES.txt at the bundle's root, with one section per program ("== utility/<name>.exe"), each
#     naming x360-xma, its licence (LGPL-2.1-or-later), the exact source URL and the 40-hex commit, and the relinking
#     note (the complete source is public at that commit, so the program can be rebuilt with a changed decoder).
#
#   release_notices.ps1 -Stage <bundle folder>   exit 1 and name what is missing, else print one ok line
#   release_notices.ps1 -SelfTest                the check against built-in good and bad bundles (checks.yml)
#
# release.yml runs the first on the staged bundle before it zips it; checks.yml runs the second on every push.
param(
    [string]$Stage,
    [switch]$SelfTest
)
$ErrorActionPreference = 'Stop'

$LicenceFile = 'THIRD_PARTY_LICENSES/x360-xma-LGPL-2.1.txt'
$NoticeFile = 'THIRD-PARTY-NOTICES.txt'
$Programs = @('utility/xenolith.exe', 'utility/bfbc2.exe')

function Get-NoticeProblems([string]$Dir) {
    $problems = New-Object System.Collections.Generic.List[string]
    $bundled = @($Programs | Where-Object { Test-Path -LiteralPath (Join-Path $Dir $_) })
    if ($bundled.Count -eq 0) { return , $problems }

    $lic = Join-Path $Dir $LicenceFile
    if (-not (Test-Path -LiteralPath $lic)) {
        $problems.Add("$LicenceFile is missing ($($bundled -join ', ') link x360-xma, LGPL-2.1-or-later)")
    } else {
        $text = [IO.File]::ReadAllText($lic)
        if ($text -notmatch 'GNU LESSER GENERAL PUBLIC LICENSE' -or $text -notmatch 'Version 2\.1, February 1999') {
            $problems.Add("$LicenceFile is not the LGPL-2.1 text")
        }
    }

    $nf = Join-Path $Dir $NoticeFile
    if (-not (Test-Path -LiteralPath $nf)) {
        $problems.Add("$NoticeFile is missing ($($bundled -join ', ') link x360-xma)")
        return , $problems
    }
    $notice = [IO.File]::ReadAllText($nf) -replace "`r`n", "`n"
    foreach ($p in $bundled) {
        # the program's section: from its "== <path>" line to the next "== " line
        $m = [regex]::Match($notice, '(?ms)^== ' + [regex]::Escape($p) + '[ \t]*$(.*?)(?=^== |\z)')
        if (-not $m.Success) { $problems.Add("$NoticeFile has no '== $p' section"); continue }
        $s = $m.Groups[1].Value
        if ($s -notmatch '\bx360-xma\b') { $problems.Add("$NoticeFile, $p`: does not name x360-xma") }
        if ($s -notmatch 'LGPL-2\.1-or-later') { $problems.Add("$NoticeFile, $p`: does not name the licence LGPL-2.1-or-later") }
        if ($s -notmatch '(?m)^\s*Source:\s+https://\S+') { $problems.Add("$NoticeFile, $p`: no 'Source: https://...' line") }
        if ($s -notmatch '(?m)^\s*Source:.*\bcommit [0-9a-f]{40}\b') { $problems.Add("$NoticeFile, $p`: the Source line names no 40-hex commit") }
        if ($s -notmatch '(?mi)^\s*Relinking:') { $problems.Add("$NoticeFile, $p`: no 'Relinking:' note") }
    }
    return , $problems
}

if ($SelfTest) {
    $root = Join-Path ([IO.Path]::GetTempPath()) ("release-notices-" + [guid]::NewGuid().ToString('N'))
    $lgpl = "                  GNU LESSER GENERAL PUBLIC LICENSE`n                       Version 2.1, February 1999`n"
    $sha = '21e6c9336a75337744303aea0b3c1d932531cf66'
    $section = {
        param($prog)
        "== $prog`n  x360-xma, an XMA2 decoder`n  Licence: LGPL-2.1-or-later`n" +
        "  Source:  https://example.invalid/xenolith (platform/x360-xma), commit $sha`n" +
        "  Relinking: the complete source is public at that commit.`n"
    }
    function New-Bundle([string]$name, [string[]]$progs, [bool]$licence, $notice) {
        $d = Join-Path $root $name
        New-Item -ItemType Directory -Force (Join-Path $d 'utility'), (Join-Path $d 'THIRD_PARTY_LICENSES') | Out-Null
        foreach ($p in $progs) { [IO.File]::WriteAllText((Join-Path $d $p), 'MZ') }
        if ($licence) { [IO.File]::WriteAllText((Join-Path $d $LicenceFile), $lgpl) }
        if ($null -ne $notice) { [IO.File]::WriteAllText((Join-Path $d $NoticeFile), $notice) }
        return $d
    }
    $both = @('utility/xenolith.exe', 'utility/bfbc2.exe')
    $good = "notices`n`n" + (& $section 'utility/xenolith.exe') + "`n" + (& $section 'utility/bfbc2.exe')
    $cases = @(
        @{ n = 'good-both'; p = $both; l = $true; t = $good; ok = $true },
        @{ n = 'good-xenolith-only'; p = @('utility/xenolith.exe'); l = $true; t = (& $section 'utility/xenolith.exe'); ok = $true },
        @{ n = 'no-programs'; p = @(); l = $false; t = $null; ok = $true },
        @{ n = 'bfbc2-without-licence'; p = $both; l = $false; t = $good; ok = $false },
        @{ n = 'bfbc2-without-notice'; p = $both; l = $true; t = $null; ok = $false },
        @{ n = 'bfbc2-without-section'; p = $both; l = $true; t = (& $section 'utility/xenolith.exe'); ok = $false },
        @{ n = 'bfbc2-short-commit'; p = $both; l = $true; t = ($good -replace $sha, '21e6c93'); ok = $false },
        @{ n = 'bfbc2-no-relink'; p = $both; l = $true; t = ($good -replace 'Relinking:', 'Note:'); ok = $false },
        @{ n = 'bfbc2-no-url'; p = $both; l = $true; t = ($good -replace 'https://example.invalid/xenolith', 'xenolith'); ok = $false },
        @{ n = 'bfbc2-wrong-licence'; p = $both; l = $true; t = ($good -replace 'LGPL-2\.1-or-later', 'MIT'); ok = $false }
    )
    $failed = 0
    try {
        foreach ($c in $cases) {
            $d = New-Bundle $c.n $c.p $c.l $c.t
            $problems = Get-NoticeProblems $d
            $got = ($problems.Count -eq 0)
            if ($got -ne $c.ok) {
                $failed++
                Write-Output "FAIL self-test $($c.n): expected $(if ($c.ok) {'pass'} else {'fail'}), got $($problems -join '; ')"
            } else {
                Write-Output "ok   self-test $($c.n)$(if (-not $got) { ': ' + ($problems -join '; ') })"
            }
        }
        # release.yml must run this check on the staged bundle
        $wf = Join-Path $PSScriptRoot '../.github/workflows/release.yml'
        if (-not ([IO.File]::ReadAllText($wf) -match 'tools/release_notices\.ps1 -Stage')) {
            $failed++
            Write-Output 'FAIL release.yml does not run tools/release_notices.ps1 -Stage on the bundle'
        } else {
            Write-Output 'ok   release.yml runs the check on the staged bundle'
        }
    } finally {
        Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
    }
    if ($failed) { exit 1 }
    exit 0
}

if (-not $Stage) { Write-Error 'give -Stage <bundle folder> or -SelfTest'; exit 2 }
if (-not (Test-Path -LiteralPath $Stage)) { Write-Error "no bundle folder $Stage"; exit 2 }
$problems = Get-NoticeProblems $Stage
foreach ($p in $problems) { Write-Output "FAIL $p" }
if ($problems.Count) { exit 1 }
Write-Output "ok   LGPL notices: $LicenceFile and $NoticeFile cover every bundled program that links x360-xma"
exit 0
