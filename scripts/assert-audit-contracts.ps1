Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = Join-Path $PSScriptRoot '..'
$install = Get-Content -Raw (Join-Path $root 'scripts/install.ps1')
$installDocs = Get-Content -Raw (Join-Path $root 'docs/installation.md')
$readme = Get-Content -Raw (Join-Path $root 'README.md')
$readmeZh = Get-Content -Raw (Join-Path $root 'README.zh-CN.md')
$maintenance = Get-Content -Raw (Join-Path $root 'docs/MAINTENANCE.md')
$icons = Get-Content -Raw (Join-Path $root 'docs/settings-icons-svg.md')
$packaging = Get-Content -Raw (Join-Path $root 'packaging/README.md')
$generator = Get-Content -Raw (Join-Path $root 'scripts/generate_icons.py')
$store = Get-Content -Raw (Join-Path $root '.github/workflows/store-msix.yml')
if (-not $install.Contains("Programs\CodexUsageWin") -or
    -not $installDocs.Contains("Programs\CodexUsageWin") -or
    -not $installDocs.Contains("Uninstall\CodexUsageWin") -or
    $installDocs -match 'Programs\\CodexUsage(?!Win)' -or
    $installDocs -match 'Uninstall\\CodexUsage(?!Win)') {
    throw 'Installation documentation must match the actual installer identity.'
}
if ($readme -match 'Adaptive taskbar layouts' -or
    $readmeZh -match '自适应三种' -or
    $readme -notmatch 'Default and Minimal taskbar layouts' -or
    $readmeZh -notmatch '默认和极简两种可选') {
    throw 'READMEs must expose two actual selectable taskbar layouts.'
}
if ($maintenance -match 'feature/vertical-taskbar-support' -or
    $icons -notmatch 'white coverage mask|untinted coverage mask' -and
    $icons -notmatch 'coverage mask') {
    throw 'Maintainer notes or SVG cache documentation are stale.'
}
if ($packaging -notmatch 'cargo build --release --no-default-features --features store' -or
    $store -notmatch "assets/\*\*" -or
    $store -match 'Version="1\.0\.0\.0"' -or
    $store -notmatch 'steps\.package_version\.outputs\.msix_version') {
    throw 'MSIX packaging docs, embedded assets triggers or version handling are inconsistent.'
}
if ($generator -notmatch 'APP_ICON_DIR' -or
    $generator -match 'codex-usage-icon\.png') {
    throw 'Icon generator must output the actual documented icon asset.'
}
$required = @(
    'assets/app-icons/runtime/icon.ico',
    'assets/app-icons/runtime/256x256.png',
    'assets/app-icons/source/icon.png',
    'assets/app-icons/store/store-icon-300.png',
    'assets/app-icons/store/store-icon-150.png',
    'assets/app-icons/store/store-icon-71.png'
)
foreach ($file in $required) {
    if (-not (Test-Path -LiteralPath (Join-Path $root $file) -PathType Leaf)) {
        throw "Missing referenced runtime/documentation icon: $file"
    }
}
# Prevent legacy icon paths from reappearing.
foreach ($legacy in @('docs/assets/icon.png', 'docs/assets/store-icon.png', 'src/icons', 'store-listing/icons')) {
    if (Test-Path -LiteralPath (Join-Path $root $legacy)) {
        throw "Obsolete icon path exists: $legacy"
    }
}
$legacyPattern = 'docs[/\\]+assets[/\\]+(icon\.png|store-icon\.png)|src[/\\]+icons[/\\]+|store-listing[/\\]+icons'
# git grep uses exit 1 for no matches (the expected successful audit).
# Handle that native status explicitly even when PowerShell enables native
# command error propagation, without swallowing genuine git failures.
$previousNativeErrorPreference = $PSNativeCommandUseErrorActionPreference
try {
    $PSNativeCommandUseErrorActionPreference = $false
    $hits = git -C $root grep -n -I -E $legacyPattern -- . ':(exclude)scripts/assert-audit-contracts.ps1'
    $grepExitCode = $LASTEXITCODE
} finally {
    $PSNativeCommandUseErrorActionPreference = $previousNativeErrorPreference
}
if ($grepExitCode -eq 0) {
    throw "Obsolete icon references remain: $($hits -join '; ')"
}
if ($grepExitCode -ne 1) {
    throw "git grep failed during icon path validation (exit $grepExitCode)."
}
# GitHub Actions' pwsh wrapper propagates the last native process exit code.
$global:LASTEXITCODE = 0
Write-Output 'PASS: audited documentation, dynamic Store packaging, and consolidated icon assets are consistent.'
