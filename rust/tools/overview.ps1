# The owner's overview (docs/systems/the-overview.md) made ready to open by a click: built, copied out of the worktree so that a build made later, or a
# worktree taken away, leaves it as it is, and its shortcut put on the desktop. Run again after a change: the copy open sees it and opens the new one in its place.
#   powershell -NoProfile -ExecutionPolicy Bypass -File rust/tools/overview.ps1            built, copied
#   ... -Shortcut                                                                          and its shortcut on the desktop
#   ... -Open                                                                              and opened
#   ... -Built                                                                             the program built last in target/live, no build: right after a merge's own
# What it builds takes a turn at the computer (docs/WORKFLOW.md) under -Who.
param([switch]$Shortcut, [switch]$Open, [switch]$Built, [string]$Who = 'overview')
$ErrorActionPreference = 'Stop'
$Rust = Split-Path -Parent $PSScriptRoot
$Repo = Split-Path -Parent (& git -C $Rust rev-parse --path-format=absolute --git-common-dir)
$To = Join-Path (Split-Path -Parent $Repo) 'stargate-build\overview'
$Exe = Join-Path $To 'Stargate Galaxy Overview.exe'
$Made = Join-Path $Rust 'target\live\overview.exe'

if ($Built) {
    if (-not (Test-Path $Made)) { Write-Host "Nothing built yet: $Made"; exit 1 }
    Write-Host "The one built $((Get-Item $Made).LastWriteTime.ToString('d MMM HH:mm'))"
} else {
    Push-Location $Rust
    try { & node (Join-Path $Repo 'scripts\turn.mjs') "--who=$Who" '--for=The overview, built to be opened' -- cargo build --profile live -p overview }
    finally { Pop-Location }
    if ($LASTEXITCODE) { exit $LASTEXITCODE }
}
New-Item -ItemType Directory -Force $To | Out-Null
if (Test-Path $Exe) {
    # (One that is open can't be written over, but it can be moved aside.)
    $old = "$Exe.old"
    if (Test-Path $old) { try { Remove-Item $old -Force } catch { $old = "$Exe.$PID.old" } }
    Move-Item $Exe $old
}
Copy-Item $Made $Exe
# (Those moved aside go once nothing runs from them.)
Get-ChildItem $To -Filter '*.old' | ForEach-Object { try { Remove-Item $_.FullName -Force -ErrorAction Stop } catch { } }
Write-Host "Ready: $Exe"
if ($Shortcut) {
    $icon = Join-Path $To 'overview.ico'
    Start-Process -Wait -FilePath $Exe -ArgumentList "`"--icon=$icon`""
    $lnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Stargate Galaxy Overview.lnk'
    $sh = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
    $sh.TargetPath = $Exe
    $sh.WorkingDirectory = $To
    $sh.IconLocation = "$icon,0"
    $sh.Description = 'Stargate Galaxy Overview'
    $sh.Save()
    Write-Host "Made: $lnk"
}
if ($Open) { Start-Process -FilePath $Exe }
