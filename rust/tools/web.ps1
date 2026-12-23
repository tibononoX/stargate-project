# The game built for a page and served on this computer (rust/docs/systems/the-page.md). From rust/:  .\tools\web.ps1
# Then open http://localhost:8090/ in Chrome or Edge; ?world=3000&hour=10 as desk's --world=3000 --hour=10. -Port another port; -Build: built, not served.
# -Threads: with its jobs' threads, Workers of the browser: built by a second compiler, for the page alone (the owner, 2026-12-23), found by RUSTUP_HOME.
# Needs: rustup target add wasm32-unknown-unknown; cargo install wasm-bindgen-cli --version 0.2.130 (the version of Cargo.lock's wasm-bindgen); Node.
param(
    [int]$Port = 8090,
    [switch]$Build,
    [switch]$Threads
)
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
# (In the build folder one is told, as every session's own is: docs/WORKFLOW.md, 4.)
$target = if ($env:CARGO_TARGET_DIR) { $env:CARGO_TARGET_DIR } else { Join-Path $root 'target' }
$out = Join-Path $target $(if ($Threads) { 'web-threads' } else { 'web' })
$second = 'nightly-2026-12-20'
Push-Location $root
try {
    if ($Threads) {
        # (One memory for all of them, asked for by name: left out, it builds all the same and has none, so what is made is looked into below.)
        $target = Join-Path $target 'threads'
        $link = '--shared-memory', '--import-memory', '--max-memory=4294967296', '--export=__wasm_init_tls', '--export=__tls_size', '--export=__tls_align', '--export=__tls_base', '--export=__heap_base'
        $flags = $env:RUSTFLAGS
        $env:RUSTFLAGS = '-Ctarget-feature=+simd128,+atomics,+bulk-memory ' + (($link | ForEach-Object { "-Clink-arg=$_" }) -join ' ')
        try {
            cargo "+$second" build --profile live --target wasm32-unknown-unknown -p site --target-dir $target '-Zbuild-std=std,panic_abort'
        } finally { $env:RUSTFLAGS = $flags }
    } else {
        cargo build --profile live --target wasm32-unknown-unknown -p site
    }
    if ($LASTEXITCODE -ne 0) { throw 'the build failed' }
    New-Item -ItemType Directory -Force $out | Out-Null
    wasm-bindgen --target web --no-typescript --out-dir $out --out-name site (Join-Path $target 'wasm32-unknown-unknown\live\site.wasm')
    if ($LASTEXITCODE -ne 0) { throw 'wasm-bindgen failed: cargo install wasm-bindgen-cli --version 0.2.130' }
    if ($Threads -and -not (Select-String -Quiet -Path (Join-Path $out 'site.js') -Pattern 'shared: *true')) { throw 'it was built without its threads'' memory' }
    Copy-Item (Join-Path $root 'site\page\index.html'), (Join-Path $root 'site\page\page.js'), (Join-Path $root 'site\page\hand.js'), (Join-Path $root 'site\page\kept.js'), (Join-Path $root 'site\page\page.css') $out -Force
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
