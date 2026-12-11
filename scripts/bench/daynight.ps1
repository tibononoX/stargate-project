# The day/night bench (web/src/bench/DayNight.tsx): builds the bench page, serves it, opens it in a browser of
# its own (a throwaway profile), reads the graphics card's load meanwhile, and writes the summary.
#   .\scripts\bench\daynight.ps1                       every biome at its fullest, a day in 60 s each, in Floorp
#   .\scripts\bench\daynight.ps1 -Query 'biomes=beach,ice&seconds=30'
#   .\scripts\bench\daynight.ps1 -Browser 'C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe'
#   .\scripts\bench\daynight.ps1 -Kiosk -Query 'biomes=ice&ablate=0'   full screen; ice held at midnight, part by part
#   .\scripts\bench\daynight.ps1 -Uncapped -Query 'biomes=forest&fps=0'  no vsync, no limit: how fast it can go
# It closes only the browser it opened (the processes holding its profile's path). Keep its window in front and
# the machine otherwise idle: a hidden window draws less, and a game takes the card.
param(
  [string]$Query = '',
  [string]$Browser = 'C:\Program Files\Ablaze Floorp\floorp.exe',
  [string]$ProfileDir = (Join-Path $env:TEMP 'stargate-bench-profile'),
  [string]$Out = (Join-Path (Get-Location) 'bench-results'),
  [string]$Tag = (Get-Date -Format 'yyyyMMdd-HHmm'),
  [int]$TimeoutMinutes = 45,
  [switch]$NoBuild,
  [switch]$Kiosk,
  # The window maximized (the screen's size, as players have it), no browser chrome with -Kiosk.
  [switch]$Maximize,
  # No window at all (Firefox only): the page runs and draws off screen, for checking behaviour without taking the
  # screen; its timings and the graphics card's load are not a player's.
  [switch]$Headless,
  # Frames as fast as the browser can make them (Firefox's ASAP mode; Chromium without vsync or its frame rate
  # limit), with the page's own limit off (fps=0 in the query): what a frame costs, beyond the screen's rate.
  [switch]$Uncapped
)
$ErrorActionPreference = 'Stop'
$root = Resolve-Path (Join-Path $PSScriptRoot '..\..')
$here = $PSScriptRoot
# The throwaway browser profiles other scripts left over two days ago, taken away (browser.mjs); its own is kept between its runs, two days after the last.
& node "$here\browser.mjs" sweep
New-Item -ItemType Directory -Force $Out | Out-Null
New-Item -ItemType Directory -Force $ProfileDir | Out-Null
$results = Join-Path $Out "$Tag-results.jsonl"
$gpu = Join-Path $Out "$Tag-gpu.tsv"
"" | Out-File -Encoding ascii $results

if (-not $NoBuild) {
  Push-Location (Join-Path $root 'web')
  & npx.cmd vite build --config vite.bench.config.ts --logLevel warn
  Pop-Location
}
$serve = Start-Process -PassThru -WindowStyle Hidden -WorkingDirectory (Join-Path $root 'web') npx.cmd -ArgumentList 'vite', 'preview', '--config', 'vite.bench.config.ts'
$collect = Start-Process -PassThru -WindowStyle Hidden node -ArgumentList "`"$here\collect.mjs`"", "`"$results`""
$sampler = Start-Process -PassThru -WindowStyle Hidden powershell -ArgumentList '-NoProfile', '-File', "`"$here\gpu.ps1`"", "`"$ProfileDir`"", ($TimeoutMinutes * 60), "`"$gpu`""
Start-Sleep -Seconds 4

# Stops what this bench started, found by command line (npx and node start children of their own): the browser
# (its executable, holding the profile's path), then the given helpers.
function Stop-Matching([string]$Pattern, [string]$Name = '') {
  Get-CimInstance Win32_Process | Where-Object { $_.CommandLine -and $_.CommandLine.Contains($Pattern) -and (-not $Name -or $_.Name -eq $Name) } |
    ForEach-Object { Stop-Process -Id $_.ProcessId -Force -ErrorAction SilentlyContinue }
}
$browserName = Split-Path -Leaf $Browser
function Stop-Bench { Stop-Matching $ProfileDir $browserName }
$url = "http://localhost:5181/daynight.html?$Query"
$full = if ($Kiosk) { @('--kiosk') } else { @() }
if ($Headless) { $full += @('--headless', '--window-size=1920,1080') }
if ($Browser -match 'floorp|firefox') {
  # A browser closed by force would bring its last page back next time: no session restore, nothing but the bench.
  @(
    'user_pref("browser.sessionstore.resume_from_crash", false);',
    'user_pref("browser.sessionstore.max_resumed_crashes", 0);',
    'user_pref("toolkit.startup.max_resumed_crashes", -1);',
    'user_pref("browser.startup.page", 0);',
    'user_pref("browser.shell.checkDefaultBrowser", false);',
    'user_pref("browser.aboutwelcome.enabled", false);',
    'user_pref("browser.startup.homepage_override.mstone", "ignore");',
    'user_pref("datareporting.policy.dataSubmissionEnabled", false);',
    'user_pref("toolkit.telemetry.reportingpolicy.firstRun", false);',
    'user_pref("app.update.enabled", false);',
    $(if ($Uncapped) { 'user_pref("layout.frame_rate", 0);' } else { 'user_pref("layout.frame_rate", -1);' })
  ) | Out-File -Encoding ascii (Join-Path $ProfileDir 'user.js')
  Remove-Item -Force -ErrorAction SilentlyContinue (Join-Path $ProfileDir 'sessionstore.jsonlz4'), (Join-Path $ProfileDir 'sessionstore-backups\*')
  if ($Maximize) {
    '{"chrome://browser/content/browser.xhtml":{"main-window":{"sizemode":"maximized","screenX":"0","screenY":"0"}}}' | Out-File -Encoding ascii (Join-Path $ProfileDir 'xulstore.json')
  }
} else {
  if ($Maximize) { $full += '--start-maximized' }
  if ($Uncapped) { $full += @('--disable-gpu-vsync', '--disable-frame-rate-limit') }
}
if ($Browser -match 'floorp|firefox') { $browserArgs = @('-no-remote', '-profile', "`"$ProfileDir`"") + $full + @($url) }
else { $browserArgs = @("--user-data-dir=`"$ProfileDir`"", '--no-first-run', '--no-default-browser-check', '--new-window') + $full + @($url) }
Start-Process $Browser -ArgumentList $browserArgs
$deadline = (Get-Date).AddMinutes($TimeoutMinutes)
while ((Get-Date) -lt $deadline -and -not ((Get-Content $results | Where-Object { $_ }).Count)) { Start-Sleep -Seconds 5 }
Stop-Bench
Stop-Matching "$here\gpu.ps1"
Stop-Matching "$here\collect.mjs"
Stop-Matching 'vite.bench.config.ts'
& node "$here\summarize.mjs" $results $gpu | Tee-Object -FilePath (Join-Path $Out "$Tag-summary.txt")
