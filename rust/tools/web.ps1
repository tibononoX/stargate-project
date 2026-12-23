# The game built for a page (tools/web.mjs) and served on this computer (rust/docs/systems/the-page.md). From rust/:  .\tools\web.ps1
# Then open http://localhost:8090/ in Chrome or Edge; ?world=3000&hour=10 as desk's --world=3000 --hour=10. -Port another port; -Build: built, not served.
# -Threads: with its jobs' threads, Workers of the browser: built by a second compiler, for the page alone (the owner, 2026-12-23), found by RUSTUP_HOME.
# What it needs: web.mjs's first lines.
param(
    [int]$Port = 8090,
    [switch]$Build,
    [switch]$Threads
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$out = Join-Path $target $(if ($Threads) { 'web-threads' } else { 'web' })
$told = @("--out=$out")
if ($Threads) { $told += '--threads' }
node (Join-Path $PSScriptRoot 'web.mjs') @told
if ($LASTEXITCODE -ne 0) { throw 'the build failed' }
if (-not $Build) { node (Join-Path $root 'site\page\serve.mjs') $out $Port }
