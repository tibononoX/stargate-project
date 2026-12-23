# The game built for a page and served on this computer (rust/docs/systems/the-page.md). From rust/:  .\tools\web.ps1
# Then open http://localhost:8090/ in Chrome or Edge; ?world=3000&hour=10 as desk's --world=3000 --hour=10. -Port another port; -Build: built, not served.
# Needs: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.130 (the version of Cargo.lock's wasm-bindgen); Node.
param(
    [int]$Port = 8090,
    [switch]$Build
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# (In the build folder one is told, as every session's own is: docs/WORKFLOW.md, 4.)
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$out = Join-Path $target 'web'
Push-Location $root
try {
    cargo build --profile live --target wasm32-unknown-unknown -p site
    if ($LASTEXITCODE -ne 0) { throw 'the build failed' }
    New-Item -ItemType Directory -Force $out | Out-Null
    wasm-bindgen --target web --no-typescript --out-dir $out --out-name site (Join-Path $target 'wasm32-unknown-unknown\live\site.wasm')
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed: cargo install wasm-bindgen-cli --version 0.2.130' }
    Copy-Item (Join-Path $root 'site\page\index.html'), (Join-Path $root 'site\page\page.js'), (Join-Path $root 'site\page\page.css') $out -Force
    $fonts = Join-Path $out 'fonts'
    New-Item -ItemType Directory -Force $fonts | Out-Null
    Copy-Item (Join-Path $root 'ui\src\fonts\Michroma-Regular.ttf'), (Join-Path $root 'ui\src\fonts\ChakraPetch-Medium.ttf') $fonts -Force
    # Today's clips, as desk reads them, and their list.
    $from = (Resolve-Path (Join-Path $root '..\web\src\assets\sounds')).Path
    $sounds = Join-Path $out 'sounds'
    if (Test-Path $sounds) { Remove-Item -Recurse -Force $sounds }
    $names = foreach ($f in Get-ChildItem -Path $from -Recurse -File -Filter *.mp3 | Sort-Object FullName) {
        $name = $f.FullName.Substring($from.Length + 1).Replace('\', '/') -replace '\.mp3$', ''
        $to = Join-Path $sounds ($name + '.mp3')
        New-Item -ItemType Directory -Force (Split-Path -Parent $to) | Out-Null
        Copy-Item $f.FullName $to
        $name
    }
    [IO.File]::WriteAllText((Join-Path $sounds 'list.json'), (ConvertTo-Json -InputObject @($names) -Compress))
    $wasm = (Get-Item (Join-Path $out 'site_bg.wasm')).Length / 1MB
    Write-Host ("built in {0}: the game {1:N1} MB" -f $out, $wasm)
    if (-not $Build) { node (Join-Path $root 'site\page\serve.mjs') $out $Port }
} finally {
    Pop-Location
}
