# The game rebuilt and opened again as its Rust is saved (rust/docs/recipes/a-change-seen-live.md).
# From rust/:  .\tools\dev.ps1 --world=3000 --hour=10 --walk
# Every option after the script's own goes to the game, at each start. -Fresh: each start as told, not where the last one was.
# -Slow: the debug build (faster to build, slower to play). Shaders and land rules are taken in by the running game itself.
# -WithGame: it ends as the game is closed by the player (its menu's Quit, its window's cross), as the launcher starts it; a game that failed leaves it watching.
# -Program ascended: the Ascended Editor in the game's place (rust/ascended), each start as told (it never keeps where the game is).
# (Its own options by name only: the first of the game's, --world=3000, would else be taken for -Program, which is first, and refused.)
[CmdletBinding(PositionalBinding = $false)]
param(
    [ValidateSet('desk', 'ascended')][string]$Program = 'desk',
    [switch]$Fresh,
    [switch]$Slow,
    [switch]$WithGame,
    [Parameter(ValueFromRemainingArguments = $true)][object[]]$Told = @()
)
# (An option told bare with commas, --at=22.7,40.9, comes as a list: joined again by its commas, not by spaces, as the game reads it.)
$Told = @($Told | ForEach-Object { if ($_ -is [array]) { ($_ | ForEach-Object { [string]$_ }) -join ',' } else { [string]$_ } })
$ErrorActionPreference = 'Stop'
$root = Split-Path -Parent $PSScriptRoot
Push-Location $root
# (The game told nowhere to begin looks for a view of the browser's game, kept out of git: with none here it ended at once, "no view 1km", as the overview
# started it, 2026-12-23. World 3000 then, the launcher's own. What names a place: a world, a report, or a view, told bare.)
$placed = @($Told | Where-Object { $_ -match '^--(world|from-report|from-run|spot)=' -or $_ -notmatch '^--' }).Count -gt 0
if ($Program -eq 'desk' -and -not $placed -and -not (Test-Path (Join-Path $root 'worlds\1km\card\view.txt'))) { $Told = @('--world=3000') + $Told }
$kind = if ($Slow) { 'dev' } else { 'live' }
$built = Join-Path $root ("target\" + $(if ($Slow) { 'debug' } else { 'live' }) + "\$Program.exe")
# (Run from a copy: the running game never holds the file the next build writes.)
$runs = Join-Path $root 'target\dev-run'
$status = Join-Path $root $(if ($Program -eq 'desk') { 'out\dev-build.txt' } else { "out\dev-build-$Program.txt" })
New-Item -ItemType Directory -Force $runs, (Join-Path $root 'out') | Out-Null
# The crates desk is built from; Cargo.toml and build.rs with them. Not tools, today's scripts, nor what is made.
$crates = 'base', 'today', 'rules', 'make', 'forms', 'world', 'packet', 'sim', 'draw', 'ui', 'sound', 'desk'
if ($Program -eq 'ascended') { $crates += 'frames', 'ascended' }

function Get-Newest {
    $files = foreach ($c in $crates) {
        Get-ChildItem -Path (Join-Path $root "$c\src") -Recurse -File -Filter *.rs -ErrorAction SilentlyContinue
        Get-Item -Path (Join-Path $root "$c\Cargo.toml"), (Join-Path $root "$c\build.rs") -ErrorAction SilentlyContinue
    }
    $files += Get-Item (Join-Path $root 'Cargo.toml')
    ($files | Measure-Object -Property LastWriteTimeUtc -Maximum).Maximum
}

function Invoke-Build {
    Set-Content -Path $status -Value 'building'
    $from = Get-Date
    Write-Host "`n[dev] building ($kind)..." -ForegroundColor Cyan
    # (Its own process: its lines on stderr are not taken for PowerShell's errors.)
    $cargo = Start-Process -FilePath cargo -ArgumentList 'build', '--profile', $kind, '-p', $Program -NoNewWindow -Wait -PassThru
    if ($cargo.ExitCode -ne 0) {
        Set-Content -Path $status -Value 'failed'
        Write-Host "[dev] the build failed: the game runs on as it was" -ForegroundColor Red
        return $false
    }
    Remove-Item $status -ErrorAction SilentlyContinue
    Write-Host ("[dev] built in {0:N1} s" -f ((Get-Date) - $from).TotalSeconds) -ForegroundColor Green
    return $true
}

function Stop-Game($game) {
    if ($null -eq $game -or $game.HasExited) { return }
    # (Asked to close, as its window's cross does: it writes where it is first.)
    $null = $game.CloseMainWindow()
    if (-not $game.WaitForExit(8000)) { $game.Kill(); $game.WaitForExit() }
}

$n = 0
function Start-Game($first) {
    $script:n++
    # (Two folders in turn, one name: the graphics driver keeps the shaders it compiled by the program's name, and compiled them all again, some 20 s,
    # each time the name was not the last one's: till 2026-12-23 desk-0.exe and desk-1.exe in turn.)
    $run = Join-Path $runs ([string]($script:n % 2))
    New-Item -ItemType Directory -Force $run | Out-Null
    $exe = Join-Path $run "$Program.exe"
    Copy-Item $built $exe -Force
    $kept = if ($Fresh -or $Program -ne 'desk') { @() } elseif ($first) { @('--resume=new') } else { @('--resume') }
    # (Quoted where it holds a space: Start-Process joins them as they are, and --who="a b" reached the game as --who=a.)
    $all = @(@($Told) + $kept | ForEach-Object { if ($_ -match '\s') { '"' + $_ + '"' } else { $_ } })
    Write-Host "[dev] $Program $($all -join ' ')" -ForegroundColor Cyan
    $p = Start-Process -FilePath $exe -ArgumentList $all -WorkingDirectory $root -NoNewWindow -PassThru
    # (Its handle held from the start: without it PowerShell never knows how it ended.)
    $null = $p.Handle
    return $p
}

# Closed by the player, not by this runner (which waits for it), nor failed.
function Test-Closed($game) {
    return $WithGame -and $null -ne $game -and $game.HasExited -and $game.ExitCode -eq 0
}

$game = $null
try {
    # (What is merged in while it builds makes it fail, or the game an old one: built again before anything opens, three times at most.)
    foreach ($try in 1..3) {
        $seen = Get-Newest
        $good = Invoke-Build
        if ((Get-Newest) -le $seen) { break }
        Write-Host "[dev] its Rust changed meanwhile" -ForegroundColor Cyan
    }
    if ($good) { $game = Start-Game $true }
    Write-Host "[dev] watching the Rust of: $($crates -join ', '). Ctrl+C to stop (the game stays open)." -ForegroundColor Cyan
    while ($true) {
        Start-Sleep -Milliseconds 300
        if (Test-Closed $game) { Write-Host "[dev] the game was closed: the runner ends with it" -ForegroundColor Cyan; break }
        $now = Get-Newest
        if ($now -le $seen) { continue }
        # (Several files saved at once: one build, once nothing has changed for a moment.)
        do { $seen = $now; Start-Sleep -Milliseconds 400; $now = Get-Newest } while ($now -gt $seen)
        if (Invoke-Build) {
            if (Test-Closed $game) { Write-Host "[dev] the game was closed: the runner ends with it" -ForegroundColor Cyan; break }
            Stop-Game $game
            $game = Start-Game ($null -eq $game)
        }
    }
} finally {
    Remove-Item $status -ErrorAction SilentlyContinue
    Pop-Location
}
