# Stargate Galaxy Launcher (dev): every build of the Rust game on this machine, to play any one (rust/docs/recipes/every-build-tried.md): the Rust counterpart of
# "Stargate 3D Dev" (desktop/dev.js), which switches between the sessions' dev servers. Here there is no server: each worktree of the
# repository that holds the Rust game is a build of its own, played through its own dev runner (tools/dev.ps1: it builds into that
# worktree's target, opens the game, rebuilds it on save and opens it again where it was).
#
# It only reads the other worktrees (git with --no-optional-locks, their files' times, the processes running) and starts their own
# dev.ps1, which builds into their own target; it never switches a branch nor writes in their folders. What it deletes there is asked first, and
# only their caches (tools/caches.ps1: rust/cache, rust/target).
#
# From rust/:  .\tools\launcher.ps1            the window
#              .\tools\launcher.ps1 -List      the same, printed
#              .\tools\launcher.ps1 -Shortcut  its shortcut on the desktop
param(
    [switch]$List,
    [switch]$Shortcut
)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2

$Here = Split-Path -Parent $PSScriptRoot            # rust/ of this worktree
$Repo = (Split-Path -Parent (git -C $Here rev-parse --path-format=absolute --git-common-dir)) -replace '/', '\'
$Trees = Join-Path $Repo '.claude\worktrees'
# The branch the others start from: how far each has gone past it is told.
$Trunk = 'rust-conversion'
# A first build of the game in a worktree that never built it (measured on this machine, 2026-12-21: see the recipe).
$FirstBuild = 'about 2.5 min'
$Title = 'Stargate Galaxy Launcher (dev)'

# (What is read of git and the files: also run apart, so the window never waits on it: Start-Looking.)
$Data = {
$ErrorActionPreference = 'Stop'
function Get-Git([string]$dir, [string[]]$a) {
    $out = & git -C $dir --no-optional-locks @a 2>$null
    if ($LASTEXITCODE -ne 0) { return $null }
    return $out
}

function Get-Ago([DateTime]$t) {
    $s = ((Get-Date) - $t).TotalSeconds
    if ($s -lt 90) { return 'just now' }
    if ($s -lt 5400) { return '{0:N0} min ago' -f ($s / 60) }
    if ($s -lt 129600) { return '{0:N0} h ago' -f ($s / 3600) }
    return '{0:N0} days ago' -f ($s / 86400)
}

# ---- What is there: the worktrees, their sessions, their builds ----

# The sessions of the Claude app, by the worktree they work in: their titles (read only; none found, the branch names the row).
function Get-Sessions {
    $by = @{}
    $files = Get-ChildItem -Path (Join-Path $env:LOCALAPPDATA 'Claude-Data\*\claude-code-sessions\*\*\local_*.json') -ErrorAction SilentlyContinue
    foreach ($f in $files) {
        $t = [IO.File]::ReadAllText($f.FullName)
        if ($t -notmatch '"worktreePath"\s*:\s*"((?:[^"\\]|\\.)*)"') { continue }
        $tree = ($Matches[1] -replace '\\\\', '\').TrimEnd('\')
        if ($t -notmatch '"title"\s*:\s*"((?:[^"\\]|\\.)*)"') { continue }
        $name = $Matches[1] -replace '\\"', '"' -replace '\\\\', '\'
        $archived = $t -match '"isArchived"\s*:\s*true'
        $last = 0.0
        if ($t -match '"lastActivityAt"\s*:\s*(\d+)') { $last = [double]$Matches[1] }
        # (The live one before the archived; of those, the last active.)
        $rank = $last + $(if ($archived) { 0 } else { 1e15 })
        $key = $tree.ToLowerInvariant()
        if (-not $by.ContainsKey($key) -or $by[$key].Rank -lt $rank) {
            $by[$key] = [pscustomobject]@{ Title = $name; Archived = $archived; Rank = $rank }
        }
    }
    return $by
}

# The newest of what dev.ps1 builds the game from, as it reckons it (its own list of crates, read from it).
function Get-Newest([string]$rust) {
    $crates = 'base', 'today', 'rules', 'make', 'forms', 'world', 'packet', 'sim', 'draw', 'ui', 'sound', 'desk'
    $dev = Join-Path $rust 'tools\dev.ps1'
    if ((Test-Path $dev) -and ([IO.File]::ReadAllText($dev) -match "\`$crates = ([^\r\n]+)")) {
        $crates = [regex]::Matches($Matches[1], "'([^']+)'") | ForEach-Object { $_.Groups[1].Value }
    }
    $newest = [IO.File]::GetLastWriteTimeUtc((Join-Path $rust 'Cargo.toml'))
    foreach ($c in $crates) {
        $src = Join-Path $rust "$c\src"
        if (Test-Path $src) {
            foreach ($f in [IO.Directory]::EnumerateFiles($src, '*.rs', 'AllDirectories')) {
                $t = [IO.File]::GetLastWriteTimeUtc($f)
                if ($t -gt $newest) { $newest = $t }
            }
        }
        foreach ($f in (Join-Path $rust "$c\Cargo.toml"), (Join-Path $rust "$c\build.rs")) {
            if ([IO.File]::Exists($f)) {
                $t = [IO.File]::GetLastWriteTimeUtc($f)
                if ($t -gt $newest) { $newest = $t }
            }
        }
    }
    return $newest
}

function Get-Builds {
    $sessions = Get-Sessions
    # (Every branch's last commit at once.)
    $heads = @{}
    foreach ($l in @(Get-Git $Repo @('for-each-ref', '--format=%(refname:short)%09%(objectname:short)%09%(committerdate:unix)%09%(subject)', 'refs/heads'))) {
        $p = ([string]$l).Split("`t", 2)
        $heads[$p[0]] = $p[1]
    }
    $worked = New-Object System.Collections.Generic.List[object]
    $held = @{}
    $tree = $null
    foreach ($line in @(Get-Git $Repo @('worktree', 'list', '--porcelain')) + '') {
        if ($line -like 'worktree *') { $tree = @{ Dir = $line.Substring(9) -replace '/', '\'; Branch = ''; Head = '' } }
        elseif ($line -like 'HEAD *') { $tree.Head = $line.Substring(5) }
        elseif ($line -like 'branch refs/heads/*') { $tree.Branch = $line.Substring(18) }
        elseif ($line -eq '' -and $tree) {
            if ($tree.Branch) { $held[$tree.Branch] = $true }
            $t = $tree
            $tree = $null
            # (Those the sessions work in, as the Electron app lists: the main folder and .claude/worktrees; not throwaway ones elsewhere.)
            if (-not ($t.Dir -eq $Repo -or $t.Dir.StartsWith("$Trees\", 'OrdinalIgnoreCase'))) { continue }
            if (-not (Test-Path (Join-Path $t.Dir 'rust\desk\Cargo.toml'))) { continue }
            $commit = if ($t.Branch -and $heads.ContainsKey($t.Branch)) { $heads[$t.Branch] } else { Get-Git $t.Dir @('log', '-1', '--format=%h%x09%ct%x09%s') }
            $worked.Add((Get-Tree $t.Dir $t.Branch $commit $sessions))
        }
    }
    # The trunk first, then the newest; those with no dev runner last.
    $rows = New-Object System.Collections.Generic.List[object]
    $worked | Sort-Object @{ e = { $_.Branch -ne $Trunk } }, @{ e = { -not $_.Playable } }, @{ e = { $_.When }; Descending = $true } | ForEach-Object { $rows.Add($_) }
    # The branches that hold the game but are checked out nowhere, with work of their own (not all in the trunk already): listed, not built
    # (each would need a worktree of its own and a first build).
    $loose = @($heads.Keys | Where-Object { -not $held.ContainsKey($_) })
    if ($loose.Count) {
        $asked = ($loose | ForEach-Object { "${_}:rust/desk/Cargo.toml" }) -join "`n"
        $seen = @($asked | & git -C $Repo cat-file --batch-check 2>$null)
        $more = New-Object System.Collections.Generic.List[object]
        for ($i = 0; $i -lt $loose.Count; $i++) {
            if ($seen[$i] -match 'missing$') { continue }
            $b = $loose[$i]
            $past = Get-Past $Repo $b
            if ($past -eq '0') { continue }
            $more.Add((New-Row -Branch $b -Commit $heads[$b] -Past $past -Build 'not checked out: no worktree to build it in' -State 'none'))
        }
        $more | Sort-Object When -Descending | ForEach-Object { $rows.Add($_) }
    }
    return $rows
}

function Get-Changed($r) {
    if ($r.Changed -eq 1) { return '1 file not committed' }
    if ($r.Changed) { return "$($r.Changed) files not committed" }
    return ''
}

function Get-Past([string]$dir, [string]$rev) {
    if ($rev -eq $Trunk) { return '' }
    $n = Get-Git $dir @('rev-list', '--count', "$Trunk..$rev")
    if ($null -eq $n) { return '' }
    return [string]$n
}

function New-Row {
    param($Dir = '', $Branch = '', $Session = '', $Commit = $null, $Past = '', $Changed = 0, $Build = '', $State = 'none', $Playable = $false, $Who = $false)
    $when = $null; $sha = ''; $subject = ''
    if ($Commit) {
        $p = ([string]$Commit).Split("`t", 3)
        $sha = $p[0]; $when = [DateTimeOffset]::FromUnixTimeSeconds([long]$p[1]).LocalDateTime; $subject = $p[2]
    }
    $name = $Branch -replace '^claude/', ''
    if (-not $name) { $name = Split-Path -Leaf $Dir }
    [pscustomobject]@{
        Key = $(if ($Dir) { $Dir } else { "branch:$Branch" }); Dir = $Dir; Branch = $Branch; Name = $name; Session = $Session
        Sha = $sha; When = $when; Subject = $subject; Past = $Past; Changed = $Changed
        Build = $Build; State = $State; Playable = $Playable; KnowsWho = $Who; KnowsEnd = $false; Said = ''; Tools = @()
    }
}

# The tools a worktree holds: the members of its workspace with a program of their own (src/main.rs) that draw with egui themselves, the game
# aside (the command line's `tools` has no egui). A tool added later shows by itself: its name here, else its crate's. Run by dev.ps1 where it
# knows the program (its -Program), rebuilt on save; else by cargo, once.
$ToolNames = @{ frames = 'Frame tiles'; ascended = 'Ascended Editor'; overview = 'Overview' }
function Get-Tools([string]$rust) {
    $ws = Join-Path $rust 'Cargo.toml'
    if (-not (Test-Path $ws)) { return @() }
    $m = [regex]::Match([IO.File]::ReadAllText($ws), '(?s)members\s*=\s*\[(.*?)\]')
    if (-not $m.Success) { return @() }
    $set = ''
    $dev = Join-Path $rust 'tools\dev.ps1'
    if (Test-Path $dev) {
        $v = [regex]::Match([IO.File]::ReadAllText($dev), 'ValidateSet\(([^)]*)\)\]\[string\]\$Program')
        if ($v.Success) { $set = $v.Groups[1].Value }
    }
    foreach ($crate in @([regex]::Matches($m.Groups[1].Value, '"([^"]+)"') | ForEach-Object { $_.Groups[1].Value })) {
        if ($crate -eq 'desk') { continue }
        $toml = Join-Path $rust "$crate\Cargo.toml"
        if (-not (Test-Path (Join-Path $rust "$crate\src\main.rs")) -or -not (Test-Path $toml)) { continue }
        if ([IO.File]::ReadAllText($toml) -notmatch '(?m)^egui\s*=') { continue }
        $title = if ($ToolNames.ContainsKey($crate)) { $ToolNames[$crate] } else { $crate }
        [pscustomobject]@{ Crate = $crate; Title = $title; ByDev = $set -match "'$crate'" }
    }
}

function Get-Tree([string]$dir, [string]$branch, $commit, $sessions) {
    $rust = Join-Path $dir 'rust'
    $changed = @(Get-Git $dir @('status', '--porcelain', '--untracked-files=no', '--', 'rust')).Count
    $s = $sessions[$dir.ToLowerInvariant()]
    $session = ''
    if ($s) { $session = $s.Title + $(if ($s.Archived) { ' (archived)' } else { '' }) }
    $dev = Join-Path $rust 'tools\dev.ps1'
    $told = Join-Path $rust 'desk\src\told.rs'
    $who = (Test-Path $told) -and ([IO.File]::ReadAllText($told).Contains('"--who"'))
    $exe = Join-Path $rust 'target\live\desk.exe'
    if (-not (Test-Path $dev)) { $build = 'no dev runner on this branch'; $state = 'none' }
    elseif (-not (Test-Path $exe)) { $build = "never built: a first build, $FirstBuild"; $state = 'never' }
    else {
        $built = [IO.File]::GetLastWriteTimeUtc($exe)
        $newest = Get-Newest $rust
        if ($built -ge $newest) { $build = 'up to date, built ' + (Get-Ago $built.ToLocalTime()); $state = 'good' }
        else { $build = 'behind its Rust saved ' + (Get-Ago $newest.ToLocalTime()) + ': rebuilt as it starts'; $state = 'behind' }
    }
    # (Its runner's word, believed while a runner of its is open: Get-Open.)
    $said = Join-Path $rust 'out\dev-build.txt'
    $word = ''
    if (Test-Path $said) { $word = ([IO.File]::ReadAllText($said)).Trim() }
    $row = New-Row -Dir $dir -Branch $branch -Session $session -Commit $commit -Past (Get-Past $dir 'HEAD') -Changed $changed `
        -Build $build -State $state -Playable (Test-Path $dev) -Who $who
    $row.Said = $word
    # (A runner that ends with its game by itself: its -WithGame. An older one is ended by this window: Test-Ended.)
    $row.KnowsEnd = (Test-Path $dev) -and ([IO.File]::ReadAllText($dev).Contains('$WithGame'))
    $row.Tools = @(Get-Tools $rust)
    return $row
}

}
. $Data
$Rules = Join-Path $PSScriptRoot 'caches.ps1'
. $Rules
# The folder of builds beside the repository, one folder a session (CARGO_TARGET_DIR).
$BuildRoot = Join-Path (Split-Path -Parent $Repo) 'stargate-build'
# Where the graphics driver keeps every program's shaders.
$LocalData = Get-LocalData

# ---- What is open: the game's copies, the dev runners, Stargate 3D Dev ----

function Get-WhoOf([string]$line) {
    # (Given as "--who=a b", --who="a b" or --who=a.)
    if ($line -match '"--who=([^"]*)"') { return $Matches[1].Trim() }
    if ($line -match '--who=(?:"([^"]*)"|''([^'']*)''|(\S+))') { return ($Matches[1] + $Matches[2] + $Matches[3]).Trim() }
    return ''
}

# The tools' crates looked for among the programs running: those named, and those found since (Show-All).
$ToolCrates = New-Object 'System.Collections.Generic.HashSet[string]'
foreach ($k in $ToolNames.Keys) { $null = $ToolCrates.Add($k) }

function Get-Open {
    $named = @($ToolCrates | ForEach-Object { "Name LIKE '$_%.exe'" }) -join ' OR '
    $f = "Name LIKE 'desk%.exe' OR $named OR Name = 'Stargate 3D Dev.exe' OR ((Name = 'powershell.exe' OR Name = 'pwsh.exe') AND CommandLine LIKE '%dev.ps1%')"
    $all = @(Get-CimInstance Win32_Process -Filter $f -ErrorAction SilentlyContinue)
    $copies = New-Object System.Collections.Generic.List[object]
    $runners = New-Object System.Collections.Generic.List[object]
    $tools = New-Object System.Collections.Generic.List[object]
    $toolRunners = New-Object System.Collections.Generic.List[object]
    foreach ($p in $all) {
        $line = [string]$p.CommandLine
        $crate = @($ToolCrates | Where-Object { $p.Name -like "$_*.exe" }) | Select-Object -First 1
        if ($crate) {
            # (A tool's own program; not a test of its crate, nor what builds it.)
            $exe = [string]$p.ExecutablePath
            if ($exe -match '\\(deps|build)\\') { continue }
            $tools.Add([pscustomobject]@{ Id = [int]$p.ProcessId; Parent = [int]$p.ParentProcessId; Kind = 'Tool'; Crate = $crate; Path = $exe; Who = (Get-WhoOf $line) })
        } elseif ($p.Name -like 'desk*.exe') {
            $exe = [string]$p.ExecutablePath
            if ($exe -match '\\deps\\') { continue } # (A test of the desk crate, not the game.)
            $copies.Add([pscustomobject]@{ Id = [int]$p.ProcessId; Parent = [int]$p.ParentProcessId; Kind = 'Rust'; Path = $exe; Who = (Get-WhoOf $line) })
        } elseif ($p.Name -eq 'Stargate 3D Dev.exe') {
            if ($line -match '--type=') { continue } # (Electron's own helpers.)
            $copies.Add([pscustomobject]@{ Id = [int]$p.ProcessId; Parent = [int]$p.ParentProcessId; Kind = 'WebGL'; Path = [string]$p.ExecutablePath; Who = (Get-WhoOf $line) })
        } elseif ($line -match '-Program\s+[''"]?(\w+)' -and $Matches[1] -ne 'desk') {
            # (A dev runner of a tool's, dev.ps1 -Program ascended: not the game's.)
            $toolRunners.Add([pscustomobject]@{ Id = [int]$p.ProcessId; Crate = $Matches[1]; Line = $line })
        } else {
            $runners.Add([pscustomobject]@{ Id = [int]$p.ProcessId; Line = $line })
        }
    }
    return [pscustomobject]@{ Copies = $copies; Runners = $runners; Tools = $tools; ToolRunners = $toolRunners }
}

# A worktree's own: the copies built in its target, the runners started on its dev.ps1 (or the parents of its copies).
function Get-OpenOf($row, $open) {
    if (-not $row.Dir) { return [pscustomobject]@{ Copies = @(); Runners = @() } }
    $target = (Join-Path $row.Dir 'rust\target') + '\'
    $dev = Join-Path $row.Dir 'rust\tools\dev.ps1'
    $copies = @($open.Copies | Where-Object { $_.Kind -eq 'Rust' -and $_.Path -and $_.Path.StartsWith($target, 'OrdinalIgnoreCase') })
    $parents = @($copies | ForEach-Object { $_.Parent })
    $runners = @($open.Runners | Where-Object { $_.Line.IndexOf($dev, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or $parents -contains $_.Id })
    return [pscustomobject]@{ Copies = $copies; Runners = $runners }
}

# Whether a runner waits for its turn (scripts/turn.mjs, --play): its ticket, not begun.
function Test-Waits($runners) {
    $turns = Join-Path (Split-Path -Parent $Repo) 'stargate-build\turns'
    foreach ($f in @(Get-ChildItem $turns -Filter *.ticket -ErrorAction SilentlyContinue)) {
        try { $t = [IO.File]::ReadAllText($f.FullName) | ConvertFrom-Json } catch { continue }
        if ($t.play -and -not $t.started -and @($runners | Where-Object { $t.kept -contains $_.Id }).Count) { return $true }
    }
    return $false
}

function Get-OpenText($row, $mine) {
    if ($mine.Copies.Count) {
        $whos = @($mine.Copies | ForEach-Object { if ($_.Who) { $_.Who } else { 'nobody named' } }) -join ', '
        return "playing ($whos)"
    }
    if ($mine.Runners.Count) {
        if ($row.Said -eq 'building') { return 'building...' }
        if ($row.Said -eq 'failed') { return 'build failed: see its runner' }
        if (Test-Waits $mine.Runners) { return 'waits for the sessions'' turns' }
        return 'runner open, no game'
    }
    return ''
}

# Every copy open: the game's and the tools'.
function Get-Every($open) {
    $all = New-Object System.Collections.Generic.List[object]
    foreach ($c2 in $open.Copies) { $all.Add($c2) }
    foreach ($c2 in $open.Tools) { $all.Add($c2) }
    return $all
}

function Get-CopiesText($open) {
    if (-not $open.Copies.Count -and -not $open.Tools.Count) { return 'No copy of the game open.' }
    # (The tools too: the Ascended Editor draws the game's world on the same card.)
    $each = Get-Every $open | ForEach-Object {
        $w = if ($_.Who) { $_.Who } else { 'nobody named' }
        if ($_.Kind -eq 'Tool') { $w = $(if ($ToolNames.ContainsKey($_.Crate)) { $ToolNames[$_.Crate] } else { $_.Crate }) + $(if ($_.Who) { ", $($_.Who)" } else { '' }) }
        $where = if ($_.Kind -eq 'WebGL') { 'Stargate 3D Dev' }
        elseif ($_.Path -match '\\worktrees\\([^\\]+)\\rust\\target\\') { $Matches[1] }
        else { ($_.Path -split '\\' | Select-Object -Last 4) -join '\' }
        "$w ($where)"
    }
    $t = "Open now: " + ($each -join ';  ')
    if (@(Get-Every $open | Where-Object { $_.Who -match ', timing$' }).Count) { $t += '.  One is timing: open no other until it is closed.' }
    return $t
}

# ---- Playing one, closing one ----

$Started = @{}   # the runners this window started: worktree -> its process

function Start-Build($row, $open, [string]$options, [bool]$fresh) {
    $rust = Join-Path $row.Dir 'rust'
    $dev = Join-Path $rust 'tools\dev.ps1'
    $who = $row.Name + $(if ($row.Session) { ', ' + ($row.Session -replace ' \(archived\)$', '') } else { '' })
    # (No-break spaces: a runner older than its quoting passes the game --who="a b" as --who=a.)
    $whoTold = $who.Replace(' ', [string][char]0xA0)
    $q = { param($s) "'" + ($s -replace "'", "''") + "'" }
    $parts = @()
    if ($fresh) { $parts += '-Fresh' }
    if ($row.KnowsEnd) { $parts += '-WithGame' }
    foreach ($o in ($options -split '\s+' | Where-Object { $_ })) { $parts += (& $q $o) }
    if ($row.KnowsWho) { $parts += (& $q "--who=$whoTold") }
    # (Its own window, titled; a build dir another shell set is not this worktree's: dev.ps1 runs what is in its own target.)
    # (First its turn: what the sessions run is waited for, then nothing of theirs starts until this window is closed. docs/WORKFLOW.md, 1.)
    $turn = 'try { & node ' + (& $q (Join-Path (Split-Path -Parent $Here) 'scripts\turn.mjs')) + ' --who=owner --play ' + (& $q "--for=The game, $who") + ' (''--until='' + $PID) } catch {}; '
    $cmd = '$Host.UI.RawUI.WindowTitle = ' + (& $q "Dev runner: $who") + '; Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue; ' + $turn +
        'try { & ' + (& $q $dev) + ' ' + ($parts -join ' ') + ' } catch { Write-Host $_ -ForegroundColor Red; Read-Host ''Enter to close'' }'
    $p = Start-Process -FilePath 'powershell.exe' -ArgumentList @('-NoProfile', '-Command', $cmd) -WorkingDirectory $rust -PassThru
    # (Whether it ends with its game, as it was started: its dev.ps1 may learn -WithGame while it runs.)
    $p | Add-Member -NotePropertyName Ends -NotePropertyValue ([bool]$row.KnowsEnd)
    $Started[$row.Dir] = $p
    return $p
}

function Stop-Build($row, $open) {
    $mine = Get-OpenOf $row $open
    foreach ($copy in $mine.Copies) {
        # (Asked to close, as its window's cross does: it writes where it is first, for --resume.)
        $p = Get-Process -Id $copy.Id -ErrorAction SilentlyContinue
        if ($p) {
            $null = $p.CloseMainWindow()
            if (-not $p.WaitForExit(8000)) { $p.Kill() }
        }
    }
    foreach ($r in $mine.Runners) { & taskkill.exe /PID $r.Id /T /F 2>&1 | Out-Null }
    $Started.Remove($row.Dir)
    $Watched.Remove($row.Dir)
}

# ---- The tools: a worktree's own, started from its folder ----

$ToolsStarted = @{}   # "<worktree>|<crate>" -> the runner this window started, and whether the tool's window was brought to the front

# A tool of a worktree as it is now: its window open, or being built (its runner open without it).
function Get-ToolOpen($row, $tool, $open) {
    $copy = $null; $runner = $null
    if ($open) {
        $target = (Join-Path $row.Dir 'rust\target') + '\'
        $dev = Join-Path $row.Dir 'rust\tools\dev.ps1'
        $copy = @($open.Tools | Where-Object { $_.Crate -eq $tool.Crate -and $_.Path -and $_.Path.StartsWith($target, 'OrdinalIgnoreCase') }) | Select-Object -First 1
        $runner = @($open.ToolRunners | Where-Object { $_.Crate -eq $tool.Crate -and $_.Line.IndexOf($dev, [StringComparison]::OrdinalIgnoreCase) -ge 0 }) | Select-Object -First 1
    }
    $mine = $ToolsStarted["$($row.Dir)|$($tool.Crate)"]
    $building = ($runner -or ($mine -and -not $mine.Runner.HasExited)) -and -not $copy
    return [pscustomobject]@{ Copy = $copy; Building = [bool]$building }
}

function Start-Tool($row, $tool) {
    $rust = Join-Path $row.Dir 'rust'
    $q = { param($s) "'" + ($s -replace "'", "''") + "'" }
    $who = $row.Name + $(if ($row.Session) { ', ' + ($row.Session -replace ' \(archived\)$', '') } else { '' })
    if ($tool.ByDev) {
        $parts = @('-Program', $tool.Crate)
        if ($row.KnowsEnd) { $parts += '-WithGame' }
        if ($row.KnowsWho) { $parts += (& $q ('--who=' + $who.Replace(' ', [string][char]0xA0))) }
        $run = '& ' + (& $q (Join-Path $rust 'tools\dev.ps1')) + ' ' + ($parts -join ' ')
    } else {
        # (Built as the game is, so what it built is shared; the window closes with the tool, and stays open on a failure, to show why.)
        $run = "cargo run --profile live -p $($tool.Crate); if (`$LASTEXITCODE) { Read-Host 'Enter to close' }"
    }
    $cmd = '$Host.UI.RawUI.WindowTitle = ' + (& $q "$($tool.Title): $who") + '; Remove-Item Env:CARGO_TARGET_DIR -ErrorAction SilentlyContinue; ' +
        'try { ' + $run + ' } catch { Write-Host $_ -ForegroundColor Red; Read-Host ''Enter to close'' }'
    $p = Start-Process -FilePath 'powershell.exe' -ArgumentList @('-NoProfile', '-Command', $cmd) -WorkingDirectory $rust -PassThru
    $ToolsStarted["$($row.Dir)|$($tool.Crate)"] = [pscustomobject]@{ Runner = $p; Dir = $row.Dir; Crate = $tool.Crate; Fronted = $false }
}

# Every quarter of a second: a tool's window come up is brought to the front, once; its runner gone (the tool closed), this window comes back.
function Test-Tools {
    $back = $false
    foreach ($k in @($ToolsStarted.Keys)) {
        $t = $ToolsStarted[$k]
        if ($t.Runner.HasExited) { $ToolsStarted.Remove($k); $back = $true; continue }
        if ($t.Fronted) { continue }
        $target = (Join-Path $t.Dir 'rust\target') + '\'
        $w = Get-Process -Name "$($t.Crate)*" -ErrorAction SilentlyContinue |
            Where-Object { $_.Path -and $_.Path.StartsWith($target, 'OrdinalIgnoreCase') -and $_.MainWindowHandle -ne [IntPtr]::Zero } | Select-Object -First 1
        if ($w) { [Builds.Native]::Front($w.MainWindowHandle); $t.Fronted = $true; Show-Open }
    }
    if ($back) { [Builds.Native]::Front($form.Handle); Show-Open }
}

# ---- A game closed by the player (its Quit, its window's cross): its runner ends with it, and this window comes back ----

$Watched = @{}   # worktree -> the game its runner opened, as last seen, and since when it is gone

# (Seen every 3 s, in Show-Open: only an older runner's game, which does not end its runner itself.)
function Watch-Games($open) {
    foreach ($dir in @($Started.Keys)) {
        $row = $script:rows | Where-Object { $_.Dir -eq $dir } | Select-Object -First 1
        if (-not $row -or $Started[$dir].Ends) { continue }
        $copy = (Get-OpenOf $row $open).Copies | Select-Object -First 1
        if (-not $copy -or ($Watched[$dir] -and $Watched[$dir].Game.Id -eq $copy.Id)) { continue }
        $g = Get-Process -Id $copy.Id -ErrorAction SilentlyContinue
        if (-not $g) { continue }
        # (Its handle held now: once it has ended, how it ended is read from it.)
        $null = $g.Handle
        $Watched[$dir] = @{ Game = $g; Gone = $null }
    }
}

# Every quarter of a second.
function Test-Ended {
    $back = $false
    foreach ($dir in @($Started.Keys)) {
        if ($Started[$dir].HasExited) { $Started.Remove($dir); $Watched.Remove($dir); $back = $true; continue }
        $w = $Watched[$dir]
        if (-not $w -or -not $w.Game.HasExited) { continue }
        # (Failed: its runner stays open, showing why.)
        if ($w.Game.ExitCode -ne 0) { $Watched.Remove($dir); continue }
        # (Rebuilt since it was opened: its runner closed it to open the new one, a moment after. Five seconds without one: closed by the player.)
        $built = Join-Path $dir 'rust\target\live\desk.exe'
        if ((Test-Path $built) -and [IO.File]::GetLastWriteTime($built) -gt $w.Game.StartTime) {
            if (-not $w.Gone) { $w.Gone = Get-Date }
            $row = $script:rows | Where-Object { $_.Dir -eq $dir } | Select-Object -First 1
            if ($row -and (Get-OpenOf $row (Get-Open)).Copies.Count) { $Watched.Remove($dir); continue }
            if (((Get-Date) - $w.Gone).TotalSeconds -lt 5) { continue }
        }
        & taskkill.exe /PID $Started[$dir].Id /T /F 2>&1 | Out-Null
        $Started.Remove($dir); $Watched.Remove($dir); $back = $true
    }
    if ($back) {
        [Builds.Native]::Front($form.Handle)
        Show-Open
    }
}

# ---- The desktop shortcut ----

if ($Shortcut) {
    # (It finds the launcher when clicked: the one of the worktree on rust-conversion, else the newest copy, so it outlives this worktree.)
    $find = "`$r='$Repo'; `$t=(git -C `$r worktree list --porcelain) -join ""``n""; `$m=[regex]::Match(`$t,'worktree (\S+)\r?\nHEAD \S+\r?\nbranch refs/heads/$Trunk');" +
        " `$f=if(`$m.Success){Join-Path `$m.Groups[1].Value 'rust\tools\launcher.ps1'}; if(-not `$f -or -not (Test-Path `$f)){`$f=(Get-ChildItem `"`$r\.claude\worktrees\*\rust\tools\launcher.ps1`" | Sort-Object LastWriteTime -Descending | Select-Object -First 1).FullName};" +
        " & `$f"
    $lnk = Join-Path ([Environment]::GetFolderPath('Desktop')) 'Stargate Galaxy Launcher (dev).lnk'
    $sh = (New-Object -ComObject WScript.Shell).CreateShortcut($lnk)
    $sh.TargetPath = (Get-Command powershell.exe).Source
    $sh.Arguments = '-NoProfile -WindowStyle Hidden -Command "' + ($find -replace '"', '\"') + '"'
    $sh.WorkingDirectory = $Repo
    $sh.IconLocation = "$env:SystemRoot\System32\imageres.dll,186"
    $sh.Description = $Title
    $sh.Save()
    Write-Host "Made: $lnk"
    return
}

# ---- Printed ----

if ($List) {
    $open = Get-Open
    $i = 0
    foreach ($r in Get-Builds) {
        $i++
        $mine = Get-OpenOf $r $open
        $when = if ($r.When) { Get-Ago $r.When } else { '' }
        $past = if ($r.Past -and $r.Past -ne '0') { "$($r.Past) past $Trunk" } else { '' }
        Write-Host ("{0,2}  {1}" -f $i, $r.Name) -ForegroundColor Cyan -NoNewline
        Write-Host $(if ($r.Session) { "  ($($r.Session))" } else { ' ' })
        Write-Host ("    {0} {1}  {2}  {3}" -f $r.Sha, $when, $past, (Get-Changed $r))
        Write-Host ("    {0}  {1}" -f $r.Build, (Get-OpenText $r $mine))
        if (@($r.Tools).Count) { Write-Host ("    tools: " + (@($r.Tools | ForEach-Object { $_.Title }) -join ', ')) }
        if ($r.Dir) { Write-Host "    $($r.Dir)" -ForegroundColor DarkGray }
    }
    Write-Host (Get-CopiesText $open)
    return
}

# ---- The window ----

Add-Type -AssemblyName System.Windows.Forms, System.Drawing
# The window is ours from edge to edge (the owner, 2026-12-21: "Get rid of the normal window UI, I want our own style applied fully"): no
# border nor title bar of Windows'; moved by its heading, sized by its edges (Frame), its corners cut.
Add-Type -ReferencedAssemblies System.Windows.Forms, System.Drawing -TypeDefinition @'
using System;
using System.Drawing;
using System.Runtime.InteropServices;
using System.Windows.Forms;
namespace Builds {
    public static class Native {
        [DllImport("gdi32.dll", CharSet = CharSet.Unicode)] public static extern int AddFontResourceEx(string name, uint fl, IntPtr res);
        [DllImport("user32.dll")] public static extern bool SetForegroundWindow(IntPtr w);
        [DllImport("user32.dll")] public static extern bool ShowWindow(IntPtr w, int how);
        [DllImport("user32.dll")] public static extern bool ReleaseCapture();
        [DllImport("user32.dll")] public static extern IntPtr SendMessage(IntPtr w, int msg, IntPtr a, IntPtr b);
        [DllImport("user32.dll")] static extern IntPtr GetForegroundWindow();
        [DllImport("user32.dll")] static extern bool IsIconic(IntPtr w);
        [DllImport("user32.dll")] static extern bool BringWindowToTop(IntPtr w);
        [DllImport("user32.dll")] static extern uint GetWindowThreadProcessId(IntPtr w, IntPtr pid);
        [DllImport("kernel32.dll")] static extern uint GetCurrentThreadId();
        [DllImport("user32.dll")] static extern bool AttachThreadInput(uint a, uint b, bool on);
        [DllImport("user32.dll")] static extern void keybd_event(byte key, byte scan, uint flags, UIntPtr extra);
        /// <summary>Brought to the front though another program has it: Windows lets a window take it only from the one that has it, or after a key.</summary>
        public static void Front(IntPtr w) {
            if (IsIconic(w)) ShowWindow(w, 9);
            IntPtr f = GetForegroundWindow();
            if (f == w) return;
            uint them = GetWindowThreadProcessId(f, IntPtr.Zero), me = GetCurrentThreadId();
            bool joined = f != IntPtr.Zero && them != me && AttachThreadInput(me, them, true);
            BringWindowToTop(w);
            SetForegroundWindow(w);
            if (joined) AttachThreadInput(me, them, false);
            if (GetForegroundWindow() == w) return;
            keybd_event(0x12, 0, 0, UIntPtr.Zero);
            keybd_event(0x12, 0, 2, UIntPtr.Zero);
            SetForegroundWindow(w);
        }
    }
    /// <summary>A dropdown's list, drawn flat in the colours given.</summary>
    public class Flat : ToolStripProfessionalRenderer {
        Color back, lit, edge;
        public Flat(Color back, Color lit, Color edge) { this.back = back; this.lit = lit; this.edge = edge; RoundedEdges = false; }
        protected override void OnRenderToolStripBackground(ToolStripRenderEventArgs e) { using (var b = new SolidBrush(back)) e.Graphics.FillRectangle(b, e.AffectedBounds); }
        protected override void OnRenderToolStripBorder(ToolStripRenderEventArgs e) { using (var p = new Pen(edge)) e.Graphics.DrawRectangle(p, 0, 0, e.ToolStrip.Width - 1, e.ToolStrip.Height - 1); }
        protected override void OnRenderMenuItemBackground(ToolStripItemRenderEventArgs e) { using (var b = new SolidBrush(e.Item.Selected ? lit : back)) e.Graphics.FillRectangle(b, new Rectangle(1, 0, e.Item.Width - 2, e.Item.Height)); }
    }
    public class Frame : Form {
        public int Grip = 8;
        public bool Full;
        Rectangle was;
        public Frame() {
            FormBorderStyle = FormBorderStyle.None;
            DoubleBuffered = true;
            SetStyle(ControlStyles.ResizeRedraw, true);
        }
        protected override CreateParams CreateParams {
            get { CreateParams p = base.CreateParams; p.Style |= 0x00020000; p.ClassStyle |= 0x00020000; return p; }
        }
        protected override void WndProc(ref Message m) {
            base.WndProc(ref m);
            if (m.Msg != 0x84 || Full || WindowState != FormWindowState.Normal) return;
            long lp = m.LParam.ToInt64();
            Point at = PointToClient(new Point((short)(lp & 0xFFFF), (short)((lp >> 16) & 0xFFFF)));
            bool l = at.X < Grip, r = at.X >= ClientSize.Width - Grip, t = at.Y < Grip, b = at.Y >= ClientSize.Height - Grip;
            int hit = t ? (l ? 13 : r ? 14 : 12) : b ? (l ? 16 : r ? 17 : 15) : l ? 10 : r ? 11 : 0;
            if (hit != 0) m.Result = (IntPtr)hit;
        }
        /// <summary>Moved as by a title bar.</summary>
        public void Drag() {
            if (Full) return;
            Native.ReleaseCapture();
            Native.SendMessage(Handle, 0xA1, (IntPtr)2, IntPtr.Zero);
        }
        /// <summary>Where it is when not the whole screen: what is kept between runs.</summary>
        public Rectangle Normal { get { return Full ? was : Bounds; } }
        /// <summary>The whole of its screen but the taskbar, or back.</summary>
        public void Toggle() {
            if (Full) { Full = false; Bounds = was; }
            else { was = Bounds; Full = true; Bounds = Screen.FromControl(this).WorkingArea; }
        }
    }
}
'@
[Windows.Forms.Application]::EnableVisualStyles()

# The gate room's computer (docs/UI_STYLE.md): its colours, its two typefaces (the game's own files, rust/ui/src/fonts), Segoe UI without them.
$C = @{
    Ground = '#01070d'; Glass = '#041421'; Frame = '#12809b'; Line = '#0a2a36'; Cyan = '#7fe9ff'; Head = '#6fa8ff'; Text = '#d3f4ff'
    Second = '#7fb6cb'; Green = '#3dff8f'; Lime = '#cbe83a'; Amber = '#ffb02e'
}
foreach ($k in @($C.Keys)) { $C[$k] = [Drawing.ColorTranslator]::FromHtml($C[$k]) }
$fonts = New-Object Drawing.Text.PrivateFontCollection
$read = 'Segoe UI'; $titled = 'Segoe UI Semibold'
foreach ($file in 'ChakraPetch-Medium.ttf', 'ChakraPetch-SemiBold.ttf', 'Michroma-Regular.ttf') {
    $path = Join-Path $Here "ui\src\fonts\$file"
    if (Test-Path $path) { $fonts.AddFontFile($path); $null = [Builds.Native]::AddFontResourceEx($path, 0x10, [IntPtr]::Zero) }
}
foreach ($fam in $fonts.Families) {
    if ($fam.Name -eq 'Chakra Petch') { $read = $fam.Name }
    if ($fam.Name -eq 'Michroma') { $titled = $fam.Name }
}
function New-Font([string]$name, [float]$size, $style = 'Regular') {
    $fam = $fonts.Families | Where-Object { $_.Name -eq $name } | Select-Object -First 1
    if ($fam) { return New-Object Drawing.Font($fam, $size, [Drawing.FontStyle]$style) }
    return New-Object Drawing.Font($name, $size, [Drawing.FontStyle]$style)
}

# Its frame: one teal edge, the corners cut at 45 degrees, a few notches along the sides (UI_STYLE, Parts); the window cut the same.
$cutFrame = 16
function Get-Cut([int]$w, [int]$h, [int]$c) {
    $path = New-Object Drawing.Drawing2D.GraphicsPath
    $path.AddPolygon([Drawing.Point[]]@(
            (New-Object Drawing.Point($c, 0)), (New-Object Drawing.Point(($w - $c), 0)), (New-Object Drawing.Point($w, $c)), (New-Object Drawing.Point($w, ($h - $c))),
            (New-Object Drawing.Point(($w - $c), $h)), (New-Object Drawing.Point($c, $h)), (New-Object Drawing.Point(0, ($h - $c))), (New-Object Drawing.Point(0, $c))))
    return $path
}
function Set-Framed($f) {
    $f.BackColor = $C.Ground
    $f.ForeColor = $C.Text
    $f.Add_Resize({ $this.Region = New-Object Drawing.Region((Get-Cut $this.Width $this.Height $cutFrame)); $this.Invalidate() })
    $f.Add_Paint({
            param($s, $e)
            $g = $e.Graphics
            $g.SmoothingMode = 'AntiAlias'
            $w = $s.ClientSize.Width; $h = $s.ClientSize.Height
            $inner = New-Object Drawing.Drawing2D.Matrix
            $inner.Translate(1, 1)
            $edge = Get-Cut ($w - 3) ($h - 3) ($cutFrame - 1)
            $edge.Transform($inner)
            $g.DrawPath((New-Object Drawing.Pen($C.Frame, 2)), $edge)
            # (The notches: short bright marks on the edge, a third and two thirds along each side.)
            $bright = New-Object Drawing.Pen($C.Cyan, 3)
            foreach ($x in [int]($w / 3), [int]($w * 2 / 3)) { $g.DrawLine($bright, $x - 14, 1, $x + 14, 1); $g.DrawLine($bright, $x - 14, $h - 2, $x + 14, $h - 2) }
            foreach ($y in [int]($h / 3), [int]($h * 2 / 3)) { $g.DrawLine($bright, 1, $y - 10, 1, $y + 10); $g.DrawLine($bright, $w - 2, $y - 10, $w - 2, $y + 10) }
        })
}

$form = New-Object Builds.Frame
$form.Text = $Title
Set-Framed $form
$form.Font = New-Font $read 10.5
$script:buttonFont = New-Font $read 10 'Bold'
$form.ClientSize = New-Object Drawing.Size(1280, 700)
$form.MinimumSize = New-Object Drawing.Size(1180, 360)
$form.StartPosition = 'CenterScreen'
$form.KeyPreview = $true
$form.Padding = New-Object Windows.Forms.Padding(22, 12, 22, 14)

$top = New-Object Windows.Forms.Panel
$top.Dock = 'Top'; $top.Height = 92
$heading = New-Object Windows.Forms.Label
$heading.Text = 'STARGATE GALAXY LAUNCHER (DEV)'
$heading.Font = New-Font $titled 15
$heading.ForeColor = $C.Cyan
$heading.AutoSize = $true
$heading.Location = New-Object Drawing.Point(0, 8)
$top.Controls.Add($heading)
$square = New-Object Windows.Forms.Panel
$square.BackColor = $C.Lime; $square.Size = New-Object Drawing.Size(9, 9); $square.Location = New-Object Drawing.Point(0, 64)
$top.Controls.Add($square)
$sub = New-Object Windows.Forms.Label
$sub.Font = New-Font $titled 8.5
$sub.ForeColor = $C.Head
$sub.AutoSize = $true
$sub.Location = New-Object Drawing.Point(16, 59)
$sub.Text = 'THE WORKTREES AND BRANCHES THAT HOLD THE GAME'
$top.Controls.Add($sub)
# (Its heading moves it, as a title bar would; twice, the whole screen.)
foreach ($handle in $top, $heading, $square, $sub) {
    $handle.Add_MouseDown({ param($s, $e) if ($e.Button -eq 'Left') { if ($e.Clicks -ge 2) { $form.Toggle() } else { $form.Drag() } } })
}

# The window's own three: put away, the whole screen, close. Drawn, lit where pointed at.
function New-Corner([string]$what, [scriptblock]$does) {
    $p = New-Object Windows.Forms.Panel
    $p.Size = New-Object Drawing.Size(38, 30); $p.Tag = @{ What = $what; Lit = $false }; $p.Cursor = 'Hand'; $p.Anchor = 'Top,Right'
    $p.Add_MouseEnter({ $this.Tag.Lit = $true; $this.Invalidate() })
    $p.Add_MouseLeave({ $this.Tag.Lit = $false; $this.Invalidate() })
    $p.Add_Click($does)
    $p.Add_Paint({
            param($s, $e)
            $g = $e.Graphics
            $g.SmoothingMode = 'AntiAlias'
            if ($s.Tag.Lit) { $g.Clear($C.Glass) } else { $g.Clear($C.Ground) }
            $pen = New-Object Drawing.Pen($(if ($s.Tag.Lit) { $C.Cyan } else { $C.Second }), 1.6)
            $x = 13; $y = 9; $d = 12
            switch ($s.Tag.What) {
                'away' { $g.DrawLine($pen, $x, $y + $d - 1, $x + $d, $y + $d - 1) }
                'full' {
                    if ($form.Full) { $g.DrawRectangle($pen, $x, $y + 3, $d - 3, $d - 3); $g.DrawLines($pen, [Drawing.Point[]]@((New-Object Drawing.Point(($x + 3), ($y + 3))), (New-Object Drawing.Point(($x + 3), $y)), (New-Object Drawing.Point(($x + $d), $y)), (New-Object Drawing.Point(($x + $d), ($y + $d - 3))), (New-Object Drawing.Point(($x + $d - 3), ($y + $d - 3))))) }
                    else { $g.DrawRectangle($pen, $x, $y, $d, $d) }
                }
                'close' { $g.DrawLine($pen, $x, $y, $x + $d, $y + $d); $g.DrawLine($pen, $x + $d, $y, $x, $y + $d) }
            }
        })
    return $p
}
$corners = @(
    (New-Corner 'away' { $form.WindowState = 'Minimized' }),
    (New-Corner 'full' { $form.Toggle(); foreach ($c2 in $corners) { $c2.Invalidate() }; Save-Place }),
    (New-Corner 'close' { $form.Close() }))
$top.Controls.AddRange($corners)

# The options given to the game at each start, and whether it starts where it was.
$optLabel = New-Object Windows.Forms.Label
$optLabel.Text = 'Options for the game'; $optLabel.ForeColor = $C.Second; $optLabel.AutoSize = $true
$optBox = New-Object Windows.Forms.Panel
$optBox.BackColor = $C.Frame; $optBox.Size = New-Object Drawing.Size(260, 28); $optBox.Padding = New-Object Windows.Forms.Padding(1)
$optIn = New-Object Windows.Forms.Panel
$optIn.BackColor = $C.Glass; $optIn.Dock = 'Fill'; $optIn.Padding = New-Object Windows.Forms.Padding(7, 4, 7, 0)
$options = New-Object Windows.Forms.TextBox
$options.BackColor = $C.Glass; $options.ForeColor = $C.Text; $options.BorderStyle = 'None'; $options.Dock = 'Fill'
# (A world to start in: a fresh start, or a worktree's first, needs one; else "no view 1km". Where it was wins at the others.)
$options.Text = '--world=3000'
$optIn.Controls.Add($options)
$optBox.Controls.Add($optIn)
# A choice, as a row with a state: a small square, filled when on, then its words.
function New-Toggle([string]$text, [bool]$on) {
    $t = New-Object Windows.Forms.Label
    $t.Text = $text; $t.Tag = $on; $t.AutoSize = $true; $t.ForeColor = $C.Second; $t.Cursor = 'Hand'
    $t.Padding = New-Object Windows.Forms.Padding(20, 2, 0, 2)
    $t.Add_Click({ $this.Tag = -not $this.Tag; $this.Invalidate() })
    $t.Add_MouseEnter({ $this.ForeColor = $C.Text })
    $t.Add_MouseLeave({ $this.ForeColor = $C.Second })
    $t.Add_Paint({
            param($s, $e)
            $y = [int](($s.Height - 12) / 2)
            $e.Graphics.DrawRectangle((New-Object Drawing.Pen($C.Frame)), 1, $y, 11, 11)
            if ($s.Tag) { $e.Graphics.FillRectangle((New-Object Drawing.SolidBrush($C.Cyan)), 4, $y + 3, 6, 6) }
        })
    return $t
}
$fresh = New-Toggle 'Fresh, not where it was' $false
$leave = New-Toggle 'Close the one I left' $true
$top.Controls.AddRange(@($optLabel, $optBox, $fresh, $leave))
$browse = $null # (Made with the buttons, further down.)
$place = {
    $w = $top.ClientSize.Width
    $x = $w
    foreach ($c2 in @($corners)[2..0]) { $x -= $c2.Width; $c2.Location = New-Object Drawing.Point($x, 0) }
    # (The options on the heading's line, left of the three; the choices under them.)
    if ($browse) { $browse.Location = New-Object Drawing.Point(($x - $browse.Width - 24), 2); $x = $browse.Left + 16 }
    # (Narrower where the window is: the box down to 170 px, then its label left out, never under the heading.)
    $room = $x - 24 - ($heading.Right + 24)
    $optBox.Width = [Math]::Max(170, [Math]::Min(260, $room - $optLabel.Width - 8))
    $optBox.Location = New-Object Drawing.Point(($x - $optBox.Width - 24), 2)
    $optLabel.Location = New-Object Drawing.Point(($optBox.Left - $optLabel.Width - 8), 6)
    $optLabel.Visible = $optLabel.Left -ge $heading.Right + 24
    $leave.Location = New-Object Drawing.Point(($w - $leave.Width), 58)
    $fresh.Location = New-Object Drawing.Point(($leave.Left - $fresh.Width - 22), 58)
}
$top.Add_Resize($place)

$grid = New-Object Windows.Forms.DataGridView
$grid.Dock = 'Fill'
# (The look of a list of the gate room's: shared by the builds' and the options'.)
function Set-GridLook($grid) {
    $grid.BackgroundColor = $C.Ground
    $grid.BorderStyle = 'None'
    $grid.GridColor = $C.Line
    $grid.CellBorderStyle = 'SingleHorizontal'
    $grid.ColumnHeadersBorderStyle = 'None'
    $grid.EnableHeadersVisualStyles = $false
    $grid.RowHeadersVisible = $false
    $grid.AllowUserToAddRows = $false; $grid.AllowUserToDeleteRows = $false; $grid.AllowUserToResizeRows = $false
    $grid.ReadOnly = $true
    $grid.MultiSelect = $false
    $grid.SelectionMode = 'FullRowSelect'
    $grid.AutoSizeRowsMode = 'None'
    $grid.RowTemplate.Height = 42
    $grid.ScrollBars = 'None' # (Windows' own: the window grows to hold its rows instead, and the wheel moves them.)
    $grid.ColumnHeadersHeight = 30
    $grid.ColumnHeadersHeightSizeMode = 'DisableResizing'
    $grid.DefaultCellStyle.BackColor = $C.Ground
    $grid.DefaultCellStyle.ForeColor = $C.Text
    $grid.DefaultCellStyle.SelectionBackColor = $C.Glass
    $grid.DefaultCellStyle.SelectionForeColor = [Drawing.Color]::White
    $grid.DefaultCellStyle.WrapMode = 'True'
    $grid.DefaultCellStyle.Padding = New-Object Windows.Forms.Padding(4, 2, 8, 2)
    $grid.ColumnHeadersDefaultCellStyle.BackColor = $C.Ground
    $grid.ColumnHeadersDefaultCellStyle.ForeColor = $C.Head
    $grid.ColumnHeadersDefaultCellStyle.SelectionBackColor = $C.Ground
    $grid.ColumnHeadersDefaultCellStyle.Font = New-Font $titled 7.5
    $grid.ColumnHeadersDefaultCellStyle.Padding = New-Object Windows.Forms.Padding(4, 0, 8, 0)
}
Set-GridLook $grid
foreach ($col in @(
        @('Key', '#', 30), @('Whose', 'WHOSE', 300), @('Commit', 'LAST COMMIT', 330), @('Build', 'BUILD', 290), @('Open', 'OPEN', 170))) {
    $column = New-Object Windows.Forms.DataGridViewTextBoxColumn
    $column.Name = $col[0]; $column.HeaderText = $col[1]; $column.Width = $col[2]; $column.SortMode = 'NotSortable'
    $null = $grid.Columns.Add($column)
}
$grid.Columns['Commit'].AutoSizeMode = 'Fill'
$grid.Columns['Key'].DefaultCellStyle.ForeColor = $C.Cyan
# The buttons, drawn as the gate room's are (cyan, dark letters, two corners cut; the lesser one faint text in a faint frame).
foreach ($col in @(@('Play', 100), @('Close', 84))) {
    $column = New-Object Windows.Forms.DataGridViewTextBoxColumn
    $column.Name = $col[0]; $column.HeaderText = ''; $column.Width = $col[1]; $column.SortMode = 'NotSortable'
    $null = $grid.Columns.Add($column)
}
$cut = 7
function Show-CellButton($e, [string]$text, [bool]$main, [bool]$chosen) {
    $b = $e.CellBounds
    $x = $b.Left + 8; $y = $b.Top + 9; $w = $b.Width - 16; $h = $b.Height - 18
    $pts = [Drawing.Point[]]@(
        (New-Object Drawing.Point(($x + $cut), $y)), (New-Object Drawing.Point(($x + $w), $y)), (New-Object Drawing.Point(($x + $w), ($y + $h - $cut))),
        (New-Object Drawing.Point(($x + $w - $cut), ($y + $h))), (New-Object Drawing.Point($x, ($y + $h))), (New-Object Drawing.Point($x, ($y + $cut))))
    $e.Graphics.SmoothingMode = 'AntiAlias'
    $box = New-Object Drawing.Rectangle($x, $y, $w, $h)
    if ($main) {
        $e.Graphics.FillPolygon((New-Object Drawing.SolidBrush($(if ($chosen) { [Drawing.Color]::White } else { $C.Cyan }))), $pts)
        [Windows.Forms.TextRenderer]::DrawText($e.Graphics, $text, $script:buttonFont, $box, $C.Ground, 'HorizontalCenter, VerticalCenter')
    } else {
        $e.Graphics.DrawPolygon((New-Object Drawing.Pen($C.Frame)), $pts)
        [Windows.Forms.TextRenderer]::DrawText($e.Graphics, $text, $form.Font, $box, $(if ($chosen) { $C.Text } else { $C.Second }), 'HorizontalCenter, VerticalCenter')
    }
}
$grid.Add_CellPainting({
        param($s, $e)
        if ($e.RowIndex -lt 0) { return }
        $name = $grid.Columns[$e.ColumnIndex].Name
        if ($name -eq 'Key') {
            # (The row one is on: a lime mark at its left, as the heading's square.)
            if ($e.RowIndex -lt $script:rows.Count -and $script:rows[$e.RowIndex].Key -eq $script:on) {
                $e.Paint($e.CellBounds, [Windows.Forms.DataGridViewPaintParts]::All)
                $e.Graphics.FillRectangle((New-Object Drawing.SolidBrush($C.Lime)), $e.CellBounds.Left, $e.CellBounds.Top + 6, 4, $e.CellBounds.Height - 12)
                $e.Handled = $true
            }
            return
        }
        if ($name -eq 'Commit') {
            # (Drawn in pieces: how long ago in the accent (the owner, 2026-12-22: "Make the "last commit xx min/hour ago" highligted with accent color"), the rest faint.)
            if ($e.RowIndex -ge $script:rows.Count -or -not $script:rows[$e.RowIndex].Sha) { return }
            $r = $script:rows[$e.RowIndex]
            $sel = ($e.State -band [Windows.Forms.DataGridViewElementStates]::Selected) -ne 0
            $e.PaintBackground($e.CellBounds, $true)
            $font = $e.CellStyle.Font
            $faint = if ($sel) { $C.Text } else { $C.Second }
            $flags = [Windows.Forms.TextFormatFlags]'NoPadding, SingleLine, EndEllipsis'
            $b = $e.CellBounds
            $lh = $font.Height
            $x = $b.Left + 4; $y = $b.Top + [int](($b.Height - 2 * $lh) / 2); $right = $b.Right - 8
            $rest = $(if ($r.Past -and $r.Past -ne '0') { ",  $($r.Past) past $Trunk" } else { '' }) + $(if ($r.Changed) { ',  ' + (Get-Changed $r) } else { '' })
            foreach ($piece in @(@("$($r.Sha)  ", $faint), @((Get-Ago $r.When), $C.Cyan), @($rest, $faint))) {
                if (-not $piece[0] -or $x -ge $right) { continue }
                $w = [Windows.Forms.TextRenderer]::MeasureText($e.Graphics, $piece[0], $font, (New-Object Drawing.Size(9999, $lh)), $flags).Width
                $box = New-Object Drawing.Rectangle($x, $y, [Math]::Min($w + 1, $right - $x), $lh)
                [Windows.Forms.TextRenderer]::DrawText($e.Graphics, $piece[0], $font, $box, $piece[1], $flags)
                $x += $w
            }
            [Windows.Forms.TextRenderer]::DrawText($e.Graphics, [string]$r.Subject, $font, (New-Object Drawing.Rectangle(($b.Left + 4), ($y + $lh), ($b.Width - 12), $lh)), $faint, $flags)
            $e.Handled = $true
            return
        }
        if ($name -ne 'Play' -and $name -ne 'Close') { return }
        $chosen = ($e.State -band [Windows.Forms.DataGridViewElementStates]::Selected) -ne 0
        $back = if ($chosen) { $C.Glass } else { $C.Ground }
        $e.Graphics.FillRectangle((New-Object Drawing.SolidBrush($back)), $e.CellBounds)
        $e.Graphics.DrawLine((New-Object Drawing.Pen($C.Line)), $e.CellBounds.Left, $e.CellBounds.Bottom - 1, $e.CellBounds.Right, $e.CellBounds.Bottom - 1)
        $text = [string]$e.Value
        if ($text) { Show-CellButton $e $text ($name -eq 'Play' -and $text -ne 'Switch') $chosen }
        $e.Handled = $true
    })
$grid.Add_CellMouseEnter({ param($s, $e) if ($e.RowIndex -ge 0 -and $grid.Columns[$e.ColumnIndex].Name -in 'Play', 'Close' -and $grid.Rows[$e.RowIndex].Cells[$e.ColumnIndex].Value) { $grid.Cursor = 'Hand' } else { $grid.Cursor = 'Default' } })

$bottom = New-Object Windows.Forms.Panel
$bottom.Dock = 'Bottom'; $bottom.Height = 92
$copies = New-Object Windows.Forms.Label
$copies.ForeColor = $C.Second; $copies.AutoSize = $false; $copies.Dock = 'Top'; $copies.Height = 24
$hints = New-Object Windows.Forms.FlowLayoutPanel
$hints.Dock = 'Right'; $hints.AutoSize = $true; $hints.WrapContents = $false; $hints.Padding = New-Object Windows.Forms.Padding(0, 4, 0, 0)
function Add-Hint([string]$key, [string]$what) {
    $k = New-Object Windows.Forms.Label
    $k.Text = $key; $k.BackColor = $C.Cyan; $k.ForeColor = $C.Ground; $k.AutoSize = $true; $k.Padding = New-Object Windows.Forms.Padding(5, 1, 5, 1)
    $k.Margin = New-Object Windows.Forms.Padding(14, 0, 5, 0); $k.Font = New-Font $read 9 'Bold'
    $w = New-Object Windows.Forms.Label
    $w.Text = $what; $w.ForeColor = $C.Text; $w.AutoSize = $true; $w.Margin = New-Object Windows.Forms.Padding(0, 1, 0, 0)
    $hints.Controls.AddRange(@($k, $w))
}
$press = New-Object Windows.Forms.Label
$press.Text = 'Press'; $press.ForeColor = $C.Text; $press.AutoSize = $true; $press.Margin = New-Object Windows.Forms.Padding(0, 1, 0, 0)
$hints.Controls.Add($press)
Add-Hint '1-9' 'switch to that one, then play'
Add-Hint 'Enter' 'the one chosen'
Add-Hint 'Del' 'close it'
Add-Hint 'F5' 'look again'
Add-Hint 'F1' "the game's options"
Add-Hint 'Ctrl+1-9' 'its tools'
Add-Hint 'F2' 'caches'
# (The tools of the row one is on, a line of their own over the keys: built from its folder, as its game is.)
$toolsBar = New-Object Windows.Forms.FlowLayoutPanel
$toolsBar.Dock = 'Fill'; $toolsBar.WrapContents = $false; $toolsBar.Padding = New-Object Windows.Forms.Padding(0, 2, 0, 0)
$toolsLabel = New-Object Windows.Forms.Label
$toolsLabel.Font = New-Font $titled 7.5; $toolsLabel.ForeColor = $C.Head; $toolsLabel.AutoSize = $true; $toolsLabel.Margin = New-Object Windows.Forms.Padding(0, 9, 6, 0)
$toolsBar.Controls.Add($toolsLabel)
$toolsRow = New-Object Windows.Forms.Panel
$toolsRow.Dock = 'Top'; $toolsRow.Height = 36
$toolsRow.Controls.Add($toolsBar)
$bottom.Controls.AddRange(@($hints, $toolsRow, $copies))

# A list's scroll bar, ours (none of Windows'): a thin track and its thumb, dragged, or a click above or below it a page; drawn only when the rows
# are more than the list shows. The wheel moves them too.
function Get-Scroll($b) {
    $l = $b.Tag.List
    $total = $l.Rows.GetRowCount('Visible')
    $shown = [Math]::Max(1, $l.DisplayedRowCount($false))
    $top = $l.ColumnHeadersHeight + 2
    $track = [Math]::Max(1, $b.ClientSize.Height - $top - 2)
    $max = $total - $shown
    $thumb = if ($total) { [Math]::Max(28, [int]($track * $shown / $total)) } else { $track }
    $first = [Math]::Max(0, $l.FirstDisplayedScrollingRowIndex)
    $y = $top + $(if ($max -gt 0) { [int](($track - $thumb) * [Math]::Min($first, $max) / $max) } else { 0 })
    return [pscustomobject]@{ Max = $max; Top = $top; Track = $track; Thumb = $thumb; Y = $y; Shown = $shown; First = $first }
}
function Set-Scroll($b, [int]$first) {
    $sc = Get-Scroll $b
    if ($sc.Max -le 0) { return }
    $b.Tag.List.FirstDisplayedScrollingRowIndex = [Math]::Max(0, [Math]::Min($sc.Max, $first))
    $b.Invalidate()
}
function New-Bar($list) {
    $b = New-Object Windows.Forms.Panel
    $b.Dock = 'Right'; $b.Width = 14; $b.Tag = @{ Grab = -1; Lit = $false; List = $list }
    $b.GetType().GetProperty('DoubleBuffered', [Reflection.BindingFlags]'NonPublic,Instance').SetValue($b, $true, $null)
    $b.Add_Paint({
            param($s, $e)
            $sc = Get-Scroll $s
            if ($sc.Max -le 0) { return }
            $x = [int](($s.Width - 4) / 2)
            $e.Graphics.FillRectangle((New-Object Drawing.SolidBrush($C.Line)), $x + 1, $sc.Top, 2, $sc.Track)
            $lit = $s.Tag.Lit -or $s.Tag.Grab -ge 0
            $e.Graphics.FillRectangle((New-Object Drawing.SolidBrush($(if ($lit) { $C.Cyan } else { $C.Frame }))), $x, $sc.Y, 4, $sc.Thumb)
        })
    $b.Add_MouseDown({
            param($s, $e)
            $sc = Get-Scroll $s
            if ($sc.Max -le 0) { return }
            if ($e.Y -ge $sc.Y -and $e.Y -lt $sc.Y + $sc.Thumb) { $s.Tag.Grab = $e.Y - $sc.Y; $s.Capture = $true }
            elseif ($e.Y -lt $sc.Y) { Set-Scroll $s ($sc.First - $sc.Shown) }
            else { Set-Scroll $s ($sc.First + $sc.Shown) }
        })
    $b.Add_MouseMove({
            param($s, $e)
            if ($s.Tag.Grab -lt 0) { return }
            $sc = Get-Scroll $s
            if ($sc.Track -le $sc.Thumb) { return }
            Set-Scroll $s ([int][Math]::Round(($e.Y - $s.Tag.Grab - $sc.Top) * $sc.Max / ($sc.Track - $sc.Thumb)))
        })
    $b.Add_MouseUp({ param($s, $e) $s.Tag.Grab = -1; $s.Capture = $false; $s.Invalidate() })
    $b.Add_MouseEnter({ $this.Tag.Lit = $true; $this.Invalidate() })
    $b.Add_MouseLeave({ $this.Tag.Lit = $false; $this.Invalidate() })
    $list.Tag = $b
    $list.Add_Scroll({ $this.Tag.Invalidate() })
    $list.Add_Resize({ $this.Tag.Invalidate() })
    $list.Add_MouseWheel({ param($s, $e) Set-Scroll $s.Tag ($s.FirstDisplayedScrollingRowIndex - [Math]::Sign($e.Delta)) })
    return $b
}
$bar = New-Bar $grid

$form.Controls.AddRange(@($grid, $bar, $bottom, $top))

# A button of the gate room's: cyan, dark letters, two corners cut; the lesser one its frame alone, lit where pointed at.
function New-Button([string]$text, [bool]$main, [scriptblock]$does) {
    $b = New-Object Windows.Forms.Panel
    $b.Size = New-Object Drawing.Size(150, 34); $b.Cursor = 'Hand'; $b.Tag = @{ Text = $text; Main = $main; Lit = $false }
    $b.Add_MouseEnter({ $this.Tag.Lit = $true; $this.Invalidate() })
    $b.Add_MouseLeave({ $this.Tag.Lit = $false; $this.Invalidate() })
    $b.Add_Click($does)
    $b.Add_Paint({
            param($s, $e)
            $g = $e.Graphics
            $g.Clear($C.Ground)
            $g.SmoothingMode = 'AntiAlias'
            $w = $s.Width - 1; $h = $s.Height - 1; $bevel = 8  # (Not $c: names ignore case, and $C is the colours.)
            $pts = [Drawing.Point[]]@((New-Object Drawing.Point($bevel, 0)), (New-Object Drawing.Point($w, 0)), (New-Object Drawing.Point($w, ($h - $bevel))),
                (New-Object Drawing.Point(($w - $bevel), $h)), (New-Object Drawing.Point(0, $h)), (New-Object Drawing.Point(0, $bevel)))
            $box = New-Object Drawing.Rectangle(0, 0, $s.Width, $s.Height)
            if ($s.Tag.Main) {
                $g.FillPolygon((New-Object Drawing.SolidBrush($(if ($s.Tag.Lit) { [Drawing.Color]::White } else { $C.Cyan }))), $pts)
                [Windows.Forms.TextRenderer]::DrawText($g, $s.Tag.Text, $script:buttonFont, $box, $C.Ground, 'HorizontalCenter, VerticalCenter')
            } else {
                $g.DrawPolygon((New-Object Drawing.Pen($(if ($s.Tag.Lit) { $C.Cyan } else { $C.Frame }))), $pts)
                [Windows.Forms.TextRenderer]::DrawText($g, $s.Tag.Text, $form.Font, $box, $(if ($s.Tag.Lit) { $C.Text } else { $C.Second }), 'HorizontalCenter, VerticalCenter')
            }
        })
    return $b
}

# Beside the options: the list of those the game knows (F1).
$browse = New-Button 'Browse' $false { Show-Options }
$browse.Size = New-Object Drawing.Size(92, 28)
$top.Controls.Add($browse)
# At the right of the tools' line: what the game and its builds keep, to be deleted (F2).
$keeps = New-Button 'Caches' $false { Show-Caches }
$keeps.Dock = 'Right'; $keeps.Width = 92
$keepsIn = New-Object Windows.Forms.Panel
$keepsIn.Dock = 'Right'; $keepsIn.Width = 92; $keepsIn.Padding = New-Object Windows.Forms.Padding(0, 2, 0, 4)
$keepsIn.Controls.Add($keeps)
$toolsRow.Controls.Add($keepsIn)
& $place

# A question, in a window of ours as the rest (none of Windows' message boxes). Esc or Enter: no.
function Show-Ask([string]$text, [string]$yes, $over = $form, [string]$heading = 'BEFORE IT GOES ON', [int]$more = 0) {
    $d = New-Object Builds.Frame
    $d.Text = $Title
    Set-Framed $d
    $d.Font = $form.Font
    $d.ClientSize = New-Object Drawing.Size(600, (200 + $more))
    $d.StartPosition = 'CenterParent'
    $d.ShowInTaskbar = $false
    $d.KeyPreview = $true
    $d.Tag = $false
    $head = New-Object Windows.Forms.Label
    $head.Text = $heading; $head.Font = New-Font $titled 8.5; $head.ForeColor = $C.Head; $head.AutoSize = $true
    $head.Location = New-Object Drawing.Point(30, 24)
    $words = New-Object Windows.Forms.Label
    $words.Text = $text; $words.ForeColor = $C.Text; $words.AutoSize = $false
    $words.Location = New-Object Drawing.Point(30, 52); $words.Size = New-Object Drawing.Size(540, (70 + $more))
    $no = New-Button $(if ($yes) { 'No' } else { 'Close' }) $false { $this.FindForm().Close() }
    $ok = New-Button $yes $true { $f = $this.FindForm(); $f.Tag = $true; $f.Close() }
    $no.Location = New-Object Drawing.Point((600 - 30 - $no.Width), (140 + $more))
    $ok.Location = New-Object Drawing.Point(($no.Left - 14 - $ok.Width), (140 + $more))
    $ok.Visible = [bool]$yes
    $d.Controls.AddRange(@($head, $words, $ok, $no))
    $d.Add_KeyDown({ param($s, $e) if ($e.KeyCode -in 'Escape', 'Enter') { $s.Close() } })
    $null = $d.ShowDialog($over)
    $answer = [bool]$d.Tag
    $d.Dispose()
    return $answer
}

# ---- The game's options, browsed ----

# What a build of the game is told it can be told: its --help (HELP, rust/desk/src/told.rs), read from its source (a worktree's, or a branch's by git), so no build is needed.
# One entry a name: "--full, --free    full screen; as many frames..." is two, its words shared out where they are as many.
function Get-Options($row) {
    $text = ''
    if ($row -and $row.Dir) {
        $told = Join-Path $row.Dir 'rust\desk\src\told.rs'
        if (Test-Path $told) { $text = [IO.File]::ReadAllText($told) }
    } elseif ($row -and $row.Branch) {
        $text = (Get-Git $Repo @('show', "$($row.Branch):rust/desk/src/told.rs")) -join "`n"
    } else { $text = [IO.File]::ReadAllText((Join-Path $Here 'desk\src\told.rs')) }
    if ($text -notmatch '(?s)pub const HELP: &str = "(.*?)";') { return @() }
    $all = New-Object System.Collections.Generic.List[object]
    $last = $null
    foreach ($line in ($Matches[1] -replace '\\"', '"' -split "`r?`n" | Select-Object -Skip 1)) {
        if ($line -match '^\s{2}(--\S.*?)\s{2,}(\S.*)$') {
            # (Names part at a comma and a space: a value's own commas have none, --gate=0.1,0.9,0.2,4.7.)
            $names = @($Matches[1] -split ',\s+' | Where-Object { $_ -like '--*' })
            $words = @($Matches[2] -split ';\s*')
            $last = @()
            for ($k = 0; $k -lt $names.Count; $k++) {
                $flag, $value = $names[$k] -split '=', 2
                $what = if ($names.Count -gt 1 -and $words.Count -eq $names.Count) { $words[$k] } else { $Matches[2] }
                # (Given at each start already: --who by the launcher, --resume by the runner; -Fresh is its way out.)
                $given = $flag -in '--who', '--resume'
                $o = [pscustomobject]@{ Flag = $flag; Shown = $names[$k]; Value = [string]$value; What = $what; Given = $given }
                $all.Add($o); $last += $o
            }
        } elseif ($last -and $line -match '^\s{3,}(\S.*)$') {
            foreach ($o in $last) { $o.What += ' ' + $Matches[1] }
        }
    }
    return $all
}

# The options box as words, and whether one is in it.
function Test-Told([string]$flag) {
    return [bool](@($options.Text -split '\s+') | Where-Object { $_ -eq $flag -or $_.StartsWith("$flag=") })
}
function Switch-Told($o) {
    if ($o.Given) { return }
    $words = @($options.Text -split '\s+' | Where-Object { $_ })
    if (Test-Told $o.Flag) { $words = @($words | Where-Object { $_ -ne $o.Flag -and -not $_.StartsWith("$($o.Flag)=") }); $script:added = $null }
    else { $words += $o.Shown; $script:added = $o }
    $options.Text = $words -join ' '
}
# Its value in the box: none when it is not there, '' when it is there bare.
function Get-ToldValue([string]$flag) {
    foreach ($w in @($options.Text -split '\s+')) {
        if ($w -eq $flag) { return '' }
        if ($w.StartsWith("$flag=")) { return $w.Substring($flag.Length + 1) }
    }
    return $null
}
# Put in with that value, where it was or at the end; an empty value takes it out. (No spaces: the box is cut at them.)
function Set-ToldValue($o, [string]$value) {
    $value = $value -replace '\s', ''
    $words = New-Object System.Collections.Generic.List[string]
    $put = $false
    foreach ($w in @($options.Text -split '\s+' | Where-Object { $_ })) {
        if ($w -eq $o.Flag -or $w.StartsWith("$($o.Flag)=")) { if ($value -and -not $put) { $words.Add("$($o.Flag)=$value") }; $put = $true }
        else { $words.Add($w) }
    }
    if ($value -and -not $put) { $words.Add("$($o.Flag)=$value") }
    $options.Text = $words -join ' '
    $script:added = $null
}

# A row of the list shown as the box now has it: the value it holds (the help's, faint, when it is not in it).
function Update-Told($l, [int]$i) {
    $o = $l.Rows[$i].Tag
    if ($o.Value -and -not $o.Given) {
        $v = Get-ToldValue $o.Flag
        $cell = $l.Rows[$i].Cells['Value']
        $cell.Value = $(if ($v) { $v } else { $o.Value })
        $cell.Style.ForeColor = $(if ($null -ne $v) { $C.Text } else { $C.Second })
    }
    $l.InvalidateRow($i)
}

# A value changed in place: a box of ours over its cell. Enter keeps it, Esc leaves it as it was, a click elsewhere keeps it if it was changed.
function Start-ToldEdit($l, [int]$i) {
    $o = $l.Rows[$i].Tag
    if ($o.Given -or -not $o.Value) { return }
    $l.CurrentCell = $l.Rows[$i].Cells['Option']
    $r = $l.GetCellDisplayRectangle($l.Columns['Value'].Index, $i, $false)
    $box = $script:editBox
    $box.Bounds = New-Object Drawing.Rectangle(($r.Left + 2), ($r.Top + [int](($r.Height - 30) / 2)), ($r.Width - 10), 30)
    $v = Get-ToldValue $o.Flag
    $script:edit.Text = $(if ($v) { $v } else { $o.Value })
    $script:editAt = $i; $script:editWas = $script:edit.Text; $script:editing = $true
    $box.Visible = $true; $box.BringToFront()
    $null = $script:edit.Focus(); $script:edit.SelectAll()
}
function Stop-ToldEdit($l, [bool]$keep) {
    if (-not $script:editing) { return }
    $script:editing = $false
    $script:editBox.Visible = $false
    if ($keep -or $script:edit.Text -ne $script:editWas) { Set-ToldValue $l.Rows[$script:editAt].Tag $script:edit.Text }
    Update-Told $l $script:editAt
    $null = $l.FindForm().Controls[2].Controls[3].Controls[0].Controls[0].Focus()
}

# A list of them, of the build one is on: a click puts one in the options or takes it out, a click on its value changes it there; one with no value, a switch.
function Show-Options {
    # (The options of the build one is on: the one that plays.)
    $row = $script:rows | Where-Object { $_.Key -eq $script:on } | Select-Object -First 1
    $all = @(Get-Options $row)
    $script:added = $null
    $d = New-Object Builds.Frame
    $d.Text = $Title
    Set-Framed $d
    $d.Font = $form.Font
    $d.ClientSize = New-Object Drawing.Size(1000, 660)
    $d.MinimumSize = New-Object Drawing.Size(700, 360)
    $d.StartPosition = 'CenterParent'
    $d.ShowInTaskbar = $false
    $d.KeyPreview = $true
    $d.Padding = New-Object Windows.Forms.Padding(26, 18, 26, 16)
    $head = New-Object Windows.Forms.Panel
    $head.Dock = 'Top'; $head.Height = 74
    $h1 = New-Object Windows.Forms.Label
    $whose = if ($row) { $row.Name } else { Split-Path -Leaf (Split-Path -Parent $Here) }
    $h1.Text = "THE GAME'S OPTIONS: " + $whose.ToUpperInvariant(); $h1.Font = New-Font $titled 11; $h1.ForeColor = $C.Cyan; $h1.AutoSize = $true
    $h1.Location = New-Object Drawing.Point(0, 4)
    $h2 = New-Object Windows.Forms.Label
    $h2.Font = New-Font $titled 7.5; $h2.ForeColor = $C.Head; $h2.AutoSize = $true; $h2.Location = New-Object Drawing.Point(0, 38)
    $h2.Text = $(if ($all.Count) { "$($all.Count) OPTIONS, AS ITS BUILD READS THEM" } else { 'NONE FOUND IN ITS SOURCE' })
    foreach ($handle in $head, $h1, $h2) { $handle.Add_MouseDown({ param($s, $e) if ($e.Button -eq 'Left') { $this.FindForm().Drag() } }) }
    # (Finding one: its name or its words.)
    $findBox = New-Object Windows.Forms.Panel
    $findBox.BackColor = $C.Frame; $findBox.Size = New-Object Drawing.Size(280, 28); $findBox.Padding = New-Object Windows.Forms.Padding(1); $findBox.Anchor = 'Top,Right'
    $findIn = New-Object Windows.Forms.Panel
    $findIn.BackColor = $C.Glass; $findIn.Dock = 'Fill'; $findIn.Padding = New-Object Windows.Forms.Padding(7, 4, 7, 0)
    $find = New-Object Windows.Forms.TextBox
    $find.BackColor = $C.Glass; $find.ForeColor = $C.Text; $find.BorderStyle = 'None'; $find.Dock = 'Fill'
    $findIn.Controls.Add($find); $findBox.Controls.Add($findIn)
    $findLabel = New-Object Windows.Forms.Label
    $findLabel.Text = 'Find'; $findLabel.ForeColor = $C.Second; $findLabel.AutoSize = $true; $findLabel.Anchor = 'Top,Right'
    $head.Controls.AddRange(@($h1, $h2, $findLabel, $findBox))
    $head.Add_Resize({ $fb = $this.Controls[3]; $fb.Location = New-Object Drawing.Point(($this.ClientSize.Width - $fb.Width), 2); $fl = $this.Controls[2]; $fl.Location = New-Object Drawing.Point(($fb.Left - $fl.Width - 8), 6) })

    $list = New-Object Windows.Forms.DataGridView
    $list.Dock = 'Fill'
    Set-GridLook $list
    $list.AutoSizeRowsMode = 'AllCells'
    $list.DefaultCellStyle.Padding = New-Object Windows.Forms.Padding(4, 7, 8, 7)
    foreach ($col in @(@('On', '', 34), @('Option', 'OPTION', 190), @('Value', 'VALUE', 210), @('What', 'WHAT IT DOES', 400))) {
        $column = New-Object Windows.Forms.DataGridViewTextBoxColumn
        $column.Name = $col[0]; $column.HeaderText = $col[1]; $column.Width = $col[2]; $column.SortMode = 'NotSortable'
        $null = $list.Columns.Add($column)
    }
    $list.Columns['What'].AutoSizeMode = 'Fill'
    $list.Columns['Option'].DefaultCellStyle.ForeColor = $C.Cyan
    $list.Columns['What'].DefaultCellStyle.ForeColor = $C.Second
    $list.Columns['Value'].DefaultCellStyle.ForeColor = $C.Second
    foreach ($o in $all) {
        $n = $list.Rows.Add('', $o.Flag, $o.Value, $(if ($o.Given) { $o.What + '  (given at each start already)' } else { $o.What }))
        $list.Rows[$n].Tag = $o
        if ($o.Given) { $list.Rows[$n].Cells['Option'].Style.ForeColor = $C.Second }
        Update-Told $list $n
    }
    # (Its square: filled when it is in the options; none for those given already. An option with no value: a switch, false or true.)
    $script:smallFont = New-Font $read 8.5 'Bold'
    $list.Add_CellPainting({
            param($s, $e)
            if ($e.RowIndex -lt 0) { return }
            $name = $s.Columns[$e.ColumnIndex].Name
            $o = $s.Rows[$e.RowIndex].Tag
            if ($name -eq 'On') {
                $e.PaintBackground($e.CellBounds, $true)
                if (-not $o.Given) {
                    $x = $e.CellBounds.Left + 11; $y = $e.CellBounds.Top + [int](($e.CellBounds.Height - 12) / 2)
                    $e.Graphics.DrawRectangle((New-Object Drawing.Pen($C.Frame)), $x, $y, 11, 11)
                    if (Test-Told $o.Flag) { $e.Graphics.FillRectangle((New-Object Drawing.SolidBrush($C.Cyan)), $x + 3, $y + 3, 6, 6) }
                }
                $e.Handled = $true
            } elseif ($name -eq 'Value' -and -not $o.Value) {
                $e.PaintBackground($e.CellBounds, $true)
                if (-not $o.Given) {
                    $on = Test-Told $o.Flag
                    $y = $e.CellBounds.Top + [int](($e.CellBounds.Height - 22) / 2)
                    $x = $e.CellBounds.Left + 4
                    foreach ($half in @(@('false', -not $on), @('true', $on))) {
                        $r = New-Object Drawing.Rectangle($x, $y, 56, 22)
                        if ($half[1]) {
                            $e.Graphics.FillRectangle((New-Object Drawing.SolidBrush($C.Cyan)), $r)
                            [Windows.Forms.TextRenderer]::DrawText($e.Graphics, $half[0], $script:smallFont, $r, $C.Ground, 'HorizontalCenter, VerticalCenter')
                        } else {
                            $e.Graphics.DrawRectangle((New-Object Drawing.Pen($C.Frame)), $x, $y, 55, 21)
                            [Windows.Forms.TextRenderer]::DrawText($e.Graphics, $half[0], $script:smallFont, $r, $C.Second, 'HorizontalCenter, VerticalCenter')
                        }
                        $x += 56
                    }
                }
                $e.Handled = $true
            }
        })
    # (A click on a value changes it; on a switch, or anywhere else on the row, puts the option in or takes it out.)
    $list.Add_CellClick({
            param($s, $e)
            if ($e.RowIndex -lt 0) { return }
            $o = $s.Rows[$e.RowIndex].Tag
            if ($s.Columns[$e.ColumnIndex].Name -eq 'Value' -and $o.Value) { Start-ToldEdit $s $e.RowIndex; return }
            Switch-Told $o; Update-Told $s $e.RowIndex
        })
    # (The box a value is changed in: as the options' own.)
    $script:editBox = New-Object Windows.Forms.Panel
    $script:editBox.BackColor = $C.Cyan; $script:editBox.Padding = New-Object Windows.Forms.Padding(1); $script:editBox.Visible = $false
    $editIn = New-Object Windows.Forms.Panel
    $editIn.BackColor = $C.Glass; $editIn.Dock = 'Fill'; $editIn.Padding = New-Object Windows.Forms.Padding(7, 5, 7, 0)
    $script:edit = New-Object Windows.Forms.TextBox
    $script:edit.BackColor = $C.Glass; $script:edit.ForeColor = $C.Text; $script:edit.BorderStyle = 'None'; $script:edit.Dock = 'Fill'
    $editIn.Controls.Add($script:edit); $script:editBox.Controls.Add($editIn)
    $list.Controls.Add($script:editBox)
    $script:editing = $false
    $script:edit.Add_LostFocus({ Stop-ToldEdit $this.FindForm().Controls['list'] $false })
    $list.Add_CellMouseEnter({ param($s, $e) if ($e.RowIndex -ge 0 -and -not $s.Rows[$e.RowIndex].Tag.Given) { $s.Cursor = 'Hand' } else { $s.Cursor = 'Default' } })
    # (No scroll bar of Windows': the wheel moves the rows, as in the builds' list.)
    $list.Add_MouseWheel({
            param($s, $e)
            Stop-ToldEdit $s $false
            $i = $s.FirstDisplayedScrollingRowIndex
            if ($i -lt 0) { return }
            $next = if ($e.Delta -lt 0) { $s.Rows.GetNextRow($i, 'Visible') } else { $s.Rows.GetPreviousRow($i, 'Visible') }
            if ($next -ge 0) { $s.FirstDisplayedScrollingRowIndex = $next }
        })
    $find.Add_TextChanged({
            $t = $this.Text.Trim()
            $l = $this.FindForm().Controls['list']
            Stop-ToldEdit $l $false
            $l.CurrentCell = $null
            foreach ($r in $l.Rows) { $r.Visible = (-not $t) -or $r.Tag.Shown.IndexOf($t, [StringComparison]::OrdinalIgnoreCase) -ge 0 -or $r.Tag.What.IndexOf($t, [StringComparison]::OrdinalIgnoreCase) -ge 0 }
            $first = $l.Rows.GetFirstRow('Visible')
            if ($first -ge 0) { $l.CurrentCell = $l.Rows[$first].Cells['Option'] }
        })
    $list.Name = 'list'

    $foot = New-Object Windows.Forms.Panel
    $foot.Dock = 'Bottom'; $foot.Height = 46
    $done = New-Button 'Done' $true { $this.FindForm().Close() }
    $done.Size = New-Object Drawing.Size(120, 32); $done.Anchor = 'Bottom,Right'
    $keys = New-Object Windows.Forms.FlowLayoutPanel
    $keys.AutoSize = $true; $keys.WrapContents = $false; $keys.Location = New-Object Drawing.Point(0, 18)
    foreach ($pair in @(@('Click', 'put in or take out'), @('Click its value', 'change it'), @('Enter', 'change the one chosen'), @('Del', 'take it out'), @('Esc', 'done'))) {
        $k = New-Object Windows.Forms.Label
        $k.Text = $pair[0]; $k.BackColor = $C.Cyan; $k.ForeColor = $C.Ground; $k.AutoSize = $true; $k.Padding = New-Object Windows.Forms.Padding(5, 1, 5, 1)
        $k.Margin = New-Object Windows.Forms.Padding(0, 0, 5, 0); $k.Font = New-Font $read 9 'Bold'
        $w = New-Object Windows.Forms.Label
        $w.Text = $pair[1]; $w.ForeColor = $C.Text; $w.AutoSize = $true; $w.Margin = New-Object Windows.Forms.Padding(0, 1, 18, 0)
        $keys.Controls.AddRange(@($k, $w))
    }
    $foot.Controls.AddRange(@($keys, $done))
    $foot.Add_Resize({ $b = $this.Controls[1]; $b.Location = New-Object Drawing.Point(($this.ClientSize.Width - $b.Width), 12) })
    $d.Controls.AddRange(@($list, $foot, $head))
    # (The words typed go to Find; the arrows move in the list; Enter changes the chosen one's value, or flips its switch; Del takes it out.
    # A value being changed: Enter keeps it, Esc leaves it.)
    $d.Add_KeyDown({
            param($s, $e)
            $l = $s.Controls['list']
            if ($script:editing) {
                if ($e.KeyCode -in 'Enter', 'Escape') { Stop-ToldEdit $l ($e.KeyCode -eq 'Enter'); $e.Handled = $true; $e.SuppressKeyPress = $true }
                elseif ($e.KeyCode -in 'Up', 'Down') { Stop-ToldEdit $l $false }
                else { return }
            }
            if ($e.Handled) { return }
            if ($e.KeyCode -eq 'Escape') { $s.Close(); $e.Handled = $true }
            elseif ($e.KeyCode -eq 'Delete' -and $l.CurrentRow -and -not $s.Controls[2].Controls[3].Controls[0].Controls[0].Text) {
                $o = $l.CurrentRow.Tag
                if ((Test-Told $o.Flag) -and -not $o.Given) { Switch-Told $o; Update-Told $l $l.CurrentRow.Index }
                $e.Handled = $true
            }
            elseif ($e.KeyCode -in 'Up', 'Down' -and $l.CurrentRow) {
                $i = $l.CurrentRow.Index
                $next = if ($e.KeyCode -eq 'Down') { $l.Rows.GetNextRow($i, 'Visible') } else { $l.Rows.GetPreviousRow($i, 'Visible') }
                if ($next -ge 0) { $l.CurrentCell = $l.Rows[$next].Cells['Option'] }
                $e.Handled = $true
            } elseif ($e.KeyCode -eq 'Enter' -and $l.CurrentRow) {
                $o = $l.CurrentRow.Tag
                if ($o.Value) { Start-ToldEdit $l $l.CurrentRow.Index } else { Switch-Told $o; Update-Told $l $l.CurrentRow.Index }
                $e.Handled = $true; $e.SuppressKeyPress = $true
            }
        })
    $d.Add_Shown({ $this.Controls[2].Controls[3].Controls[0].Controls[0].Focus() })
    $null = $d.ShowDialog($form)
    $d.Dispose()
    $script:editing = $false
    # (The value of the last one put in by its square, its help's, chosen in the box: typed over at once.)
    $o = $script:added
    if ($o -and $o.Value) {
        $at = $options.Text.LastIndexOf($o.Shown)
        if ($at -ge 0) { $null = $options.Focus(); $options.Select($at + $o.Flag.Length + 1, $o.Value.Length) }
    }
}

# ---- What the game and its builds keep, to be deleted ----

# One of many, as a dropdown: its box, the words of the one picked, and a list that opens under it.
function New-Pick([string[]]$words, [int]$at, [int]$width, [scriptblock]$does) {
    $p = New-Object Windows.Forms.Panel
    $p.Size = New-Object Drawing.Size($width, 28); $p.Cursor = 'Hand'
    $menu = New-Object Windows.Forms.ContextMenuStrip
    $menu.ShowImageMargin = $false; $menu.BackColor = $C.Glass; $menu.ForeColor = $C.Text; $menu.Font = $form.Font
    $menu.Renderer = New-Object Builds.Flat($C.Glass, $C.Frame, $C.Frame)
    $p.Tag = @{ Words = $words; At = $at; Menu = $menu; Does = $does; Lit = $false }
    for ($n = 0; $n -lt $words.Count; $n++) {
        $item = New-Object Windows.Forms.ToolStripMenuItem($words[$n])
        $item.ForeColor = $C.Text; $item.AutoSize = $false; $item.Size = New-Object Drawing.Size(($width - 2), 28); $item.Tag = @{ Of = $p; At = $n }
        $item.Add_Click({ $of = $this.Tag.Of; $of.Tag.At = $this.Tag.At; $of.Invalidate(); & $of.Tag.Does })
        $null = $menu.Items.Add($item)
    }
    $p.Add_MouseEnter({ $this.Tag.Lit = $true; $this.Invalidate() })
    $p.Add_MouseLeave({ $this.Tag.Lit = $false; $this.Invalidate() })
    $p.Add_Click({ $this.Tag.Menu.Show($this, 0, $this.Height) })
    $p.Add_Paint({
            param($s, $e)
            $g = $e.Graphics
            $g.Clear($C.Glass)
            $edge = if ($s.Tag.Lit) { $C.Cyan } else { $C.Frame }
            $g.DrawRectangle((New-Object Drawing.Pen($edge)), 0, 0, $s.Width - 1, $s.Height - 1)
            [Windows.Forms.TextRenderer]::DrawText($g, $s.Tag.Words[$s.Tag.At], $form.Font, (New-Object Drawing.Rectangle(8, 0, ($s.Width - 32), $s.Height)), $C.Text, 'VerticalCenter, EndEllipsis')
            $g.SmoothingMode = 'AntiAlias'
            $x = $s.Width - 20; $y = [int]($s.Height / 2) - 2
            $g.DrawLines((New-Object Drawing.Pen($C.Cyan, 1.6)), [Drawing.Point[]]@((New-Object Drawing.Point($x, $y)), (New-Object Drawing.Point(($x + 5), ($y + 5))), (New-Object Drawing.Point(($x + 10), $y))))
        })
    return $p
}

# Work of tools/caches.ps1 run apart from the window, on a thread of its own.
function Start-Apart([string]$call, $with) {
    $rs = [runspacefactory]::CreateRunspace()
    $rs.Open()
    foreach ($k in $with.Keys) { $rs.SessionStateProxy.SetVariable($k, $with[$k]) }
    $ps = [powershell]::Create()
    $ps.Runspace = $rs
    $null = $ps.AddScript("`$ErrorActionPreference = 'Stop'; Set-StrictMode -Version 2; . '$($Rules -replace "'", "''")'; try { $call } catch { `$Shared.Error = `$_.Exception.Message }")
    return @{ Ps = $ps; Rs = $rs; Async = $ps.BeginInvoke() }
}

$script:freeing = $null   # what is being deleted: it goes on with the list closed, and is told again as it is opened
$script:cached = $null    # the list open: what its thread found, its window's parts
$CacheKinds = @('Everything', 'Builds', 'Shared libraries', 'Compiled shaders', 'Graphics driver')
$CacheKindOf = @('', 'builds', 'libraries', 'shaders', 'driver')
$CacheAges = @(0, 1, 3, 7)

# A row as it stands: what is said of it, and whether it may be deleted alone, and with all.
function Get-CacheState($r) {
    $doing = if ($script:freeing -and $script:freeing.States.ContainsKey($r.Path)) { [string]$script:freeing.States[$r.Path] } else { '' }
    $said = $doing; $alone = $false; $all = $false; $tint = $C.Second
    if ($doing -like 'freed*') { $tint = $C.Green }
    elseif ($doing -in 'waiting', 'deleting...') { $tint = $C.Cyan }
    elseif ($r.Left -and $script:freeing -and -not $script:freeing.Done) { $said = 'being deleted'; $tint = $C.Cyan }
    elseif ($r.Use) { $said = $r.Use; $tint = $C.Amber }
    elseif ($r.Git) { $said = 'a git checkout: not a cache' }
    elseif ($r.Bytes -ge 0) {
        $alone = $true; $all = Test-WithAll $r $script:cached.Trunk
        if ($r.Other.Count) {
            $n = $r.Other.Count
            $said = "holds other files`n" + (@($r.Other | Select-Object -First 3) -join ', ') + $(if ($n -gt 3) { ", $($n - 3) more" } else { '' })
        } elseif ($r.Left) { $said = 'left half deleted' }
        if ($doing) { $said = $doing; $tint = $C.Amber }
    }
    return [pscustomobject]@{ Said = $said; Alone = $alone; All = $all; Tint = $tint }
}
function Get-CacheName($r) {
    if ($r.Kind -eq 'driver') { return "$($r.Name)`nshared with your other games" }
    if ($r.Kind -eq 'libraries') { return "$(Split-Path -Leaf $BuildRoot)\$($r.Name)`nused by every session's builds" }
    if ($r.Apart) { return "$(Split-Path -Leaf $BuildRoot)\$($r.Name)" }
    $of = $script:rows | Where-Object { $_.Dir -and $_.Dir -eq $r.Worktree } | Select-Object -First 1
    if ($of) { return $of.Name + $(if ($of.Session) { "`n" + $of.Session } else { '' }) }
    return $r.Name
}
function Get-CacheLoss([string]$kind) { switch ($kind) { 'shaders' { 'next start slower' } 'driver' { 'every game''s next start slower' } 'libraries' { 'next first build slower' } default { 'next build in full' } } }

# The rows the two dropdowns let through, the longest unused first once all are measured.
function Get-CacheShown {
    $u = $script:cached
    $kind = $u.Kind.Tag.At; $days = $CacheAges[$u.Age.Tag.At]
    $rows = @(@(if ($u.Shared.Rows) { $u.Shared.Rows }) | Where-Object {
            ($kind -eq 0 -or $_.Kind -eq $CacheKindOf[$kind]) -and
            ($days -eq 0 -or ($_.Bytes -ge 0 -and $_.Newest -lt [DateTime]::UtcNow.AddDays(-$days))) })
    if ($u.Shared.Measured) { $rows = @($rows | Sort-Object Newest) }
    return $rows
}

function Update-Caches([switch]$Again) {
    $u = $script:cached
    if (-not $u) { return }
    $l = $u.List
    $rows = @(Get-CacheShown)
    # (Filled again only when the rows are others or in another order; else each cell put right where it is.)
    $key = @($rows | ForEach-Object { $_.Path }) -join '|'
    if ($Again -or $key -ne $u.Key) {
        $u.Key = $key
        $l.Rows.Clear()
        foreach ($r in $rows) {
            $n = $l.Rows.Add($CacheKinds[$CacheKindOf.IndexOf($r.Kind)], (Get-CacheName $r), '', '', (Get-CacheLoss $r.Kind), '', '')
            $l.Rows[$n].Tag = $r
        }
        $l.ClearSelection()
        $l.Tag.Invalidate()
    }
    $sum = [long]0; $count = 0; $total = [long]0; $waits = 0; $here = 0
    foreach ($g in $l.Rows) {
        $r = $g.Tag
        $st = Get-CacheState $r
        $gone = $st.Said -like 'freed*'
        if (-not $gone) { $here++ }
        if ($r.Bytes -lt 0) { $waits++ } elseif (-not $gone) { $total += $r.Bytes }
        if ($st.All) { $sum += $r.Bytes; $count++ }
        $cells = @{
            Used = $(if ($r.Bytes -lt 0) { '' } elseif ($r.Newest -eq [DateTime]::MinValue) { 'empty' } else { Get-Ago $r.Newest.ToLocalTime() })
            Size = $(if ($gone) { '' } elseif ($r.Bytes -lt 0) { 'measuring...' } else { Get-CacheSize $r.Bytes })
            State = $st.Said; Delete = $(if ($st.Alone) { 'Delete' } else { '' })
        }
        foreach ($k in $cells.Keys) { if ([string]$g.Cells[$k].Value -ne $cells[$k]) { $g.Cells[$k].Value = $cells[$k] } }
        if ($g.Cells['State'].Style.ForeColor -ne $st.Tint) { $g.Cells['State'].Style.ForeColor = $st.Tint }
    }
    $f = $script:freeing
    $busy = $f -and -not $f.Done
    $words = if ($u.Shared.Error) { 'LOOKING FAILED: ' + $u.Shared.Error }
    elseif (-not $u.Shared.Rows) { 'LOOKING FOR THEM...' }
    else { "$here $(if ($here -eq 1) { 'FOLDER' } else { 'FOLDERS' }), $(Get-CacheSize $total)" + $(if ($waits) { ", $waits STILL MEASURED" } else { '' }) }
    if ($u.Words.Text -ne $words) { $u.Words.Text = $words }
    $done = ''
    if ($f) {
        $done = $(if ($busy) { 'Deleting: ' } else { '' }) + "freed $(Get-CacheSize $f.Freed) in $($f.Count) $(if ($f.Count -eq 1) { 'folder' } else { 'folders' })" + $(if ($f.Refused) { ", $($f.Refused) not deleted" } else { '' })
        if ($f.Error) { $done = 'Deleting stopped: ' + $f.Error }
    }
    if ($u.Done.Text -ne $done) { $u.Done.Text = $done }
    $u.Sum = $sum; $u.Count = $count
    $u.All.Visible = $count -gt 0 -and -not $waits -and -not $busy
    $text = "Delete all $count, $(Get-CacheSize $sum)"
    if ($u.All.Tag.Text -ne $text) { $u.All.Tag.Text = $text; $u.All.Invalidate() }
}

# Those rows deleted, after the question.
function Invoke-Clear($rows, [string]$text, [int]$more = 0) {
    if ($script:freeing -and -not $script:freeing.Done) { return }
    if (-not (Show-Ask $text 'Delete' $script:cached.Window 'DELETED FOR GOOD' $more)) { return }
    $asked = @{}
    $states = [hashtable]::Synchronized(@{})
    # (Those freed before stay said so while the list is open.)
    if ($script:freeing) { foreach ($path in @($script:freeing.States.Keys)) { if ($script:freeing.States[$path] -like 'freed*') { $states[$path] = $script:freeing.States[$path] } } }
    foreach ($r in $rows) { $asked[$r.Path] = $(if ($r.Kind -eq 'driver') { 'driver' } elseif ($r.Other.Count) { 'other' } else { '' }); $states[$r.Path] = 'waiting' }
    $shared = [hashtable]::Synchronized(@{ States = $states; Freed = [long]0; Count = 0; Refused = 0; Done = $false; Error = '' })
    $script:freeing = $shared
    $script:freeingJob = Start-Apart 'Clear-Caches $Shared $Asked $Repo $BuildRoot $LocalData' @{ Shared = $shared; Asked = $asked; Repo = $Repo; BuildRoot = $BuildRoot; LocalData = $LocalData }
    Update-Caches
}

function Show-Caches {
    $d = New-Object Builds.Frame
    $d.Text = $Title
    Set-Framed $d
    $d.Font = $form.Font
    $d.ClientSize = New-Object Drawing.Size(1240, 680)
    $d.MinimumSize = New-Object Drawing.Size(1000, 360)
    $d.StartPosition = 'CenterParent'
    $d.ShowInTaskbar = $false
    $d.KeyPreview = $true
    $d.Padding = New-Object Windows.Forms.Padding(26, 18, 18, 16)
    $head = New-Object Windows.Forms.Panel
    $head.Dock = 'Top'; $head.Height = 74
    $h1 = New-Object Windows.Forms.Label
    $h1.Text = 'CACHES'; $h1.Font = New-Font $titled 11; $h1.ForeColor = $C.Cyan; $h1.AutoSize = $true; $h1.Location = New-Object Drawing.Point(0, 4)
    $words = New-Object Windows.Forms.Label
    $words.Font = New-Font $titled 7.5; $words.ForeColor = $C.Head; $words.AutoSize = $true; $words.Location = New-Object Drawing.Point(0, 38)
    $help = New-Object Windows.Forms.Label
    $help.Text = '?'; $help.Font = New-Font $read 10 'Bold'; $help.ForeColor = $C.Cyan; $help.AutoSize = $true; $help.Cursor = 'Hand'; $help.Location = New-Object Drawing.Point(104, 5)
    $help.Add_Click({
            $null = Show-Ask ("Compiled shaders: made again at the game's next start there, which is then slower.`nBuilds: made again by the next build there, in full, some minutes.`n" +
                "Shared libraries: what every session's builds take ready made. Deleted only by its own button; made again as they build.`n" +
                "Graphics driver: its own copy of every game's shaders, not ours alone. Deleted only by its own button; made again as each game starts.`n`n" +
                "One in use cannot be deleted: a game, a tool or cargo runs from it, or its dev runner is open.`nOne that holds other files (pictures, copies of the game) is left out of Delete all, and so is the build of the newest game ($Trunk), which would not start until it is built again.") '' $script:cached.Window 'WHAT IS LOST' 160
        })
    foreach ($handle in $head, $h1, $words) { $handle.Add_MouseDown({ param($s, $e) if ($e.Button -eq 'Left') { $this.FindForm().Drag() } }) }
    $kindPick = New-Pick $CacheKinds 0 190 { Update-Caches }
    $agePick = New-Pick @('Of any age', 'Unused for a day', 'Unused for 3 days', 'Unused for a week') 0 190 { Update-Caches }
    $head.Controls.AddRange(@($h1, $words, $help, $kindPick, $agePick))
    $head.Add_Resize({ $a = $this.Controls[4]; $a.Location = New-Object Drawing.Point(($this.ClientSize.Width - $a.Width - 8), 2); $k = $this.Controls[3]; $k.Location = New-Object Drawing.Point(($a.Left - $k.Width - 12), 2) })

    $list = New-Object Windows.Forms.DataGridView
    $list.Dock = 'Fill'
    Set-GridLook $list
    foreach ($col in @(@('Kind', 'KIND', 140), @('Whose', 'WHOSE', 300), @('Used', 'LAST USED', 110), @('Size', 'SIZE', 110), @('Loss', 'WHAT IS LOST', 200), @('State', '', 220), @('Delete', '', 100))) {
        $column = New-Object Windows.Forms.DataGridViewTextBoxColumn
        $column.Name = $col[0]; $column.HeaderText = $col[1]; $column.Width = $col[2]; $column.SortMode = 'NotSortable'
        $null = $list.Columns.Add($column)
    }
    $list.Columns['State'].AutoSizeMode = 'Fill'
    $list.Columns['Kind'].DefaultCellStyle.ForeColor = $C.Second
    $list.Columns['Used'].DefaultCellStyle.ForeColor = $C.Cyan
    $list.Columns['Loss'].DefaultCellStyle.ForeColor = $C.Second
    $list.Add_CellPainting({
            param($s, $e)
            if ($e.RowIndex -lt 0 -or $s.Columns[$e.ColumnIndex].Name -ne 'Delete') { return }
            $chosen = ($e.State -band [Windows.Forms.DataGridViewElementStates]::Selected) -ne 0
            $e.PaintBackground($e.CellBounds, $true)
            if ($e.Value) { Show-CellButton $e ([string]$e.Value) $false $chosen }
            $e.Handled = $true
        })
    $list.Add_CellMouseEnter({ param($s, $e) if ($e.RowIndex -ge 0 -and $s.Columns[$e.ColumnIndex].Name -eq 'Delete' -and $s.Rows[$e.RowIndex].Cells['Delete'].Value) { $s.Cursor = 'Hand' } else { $s.Cursor = 'Default' } })
    $list.Add_CellClick({
            param($s, $e)
            if ($e.RowIndex -lt 0 -or $s.Columns[$e.ColumnIndex].Name -ne 'Delete') { return }
            $r = $s.Rows[$e.RowIndex].Tag
            if (-not (Get-CacheState $r).Alone) { return }
            $name = (Get-CacheName $r) -split "`n" | Select-Object -First 1
            $what = if ($r.Kind -eq 'shaders') { 'the compiled shaders' } else { 'the builds' }
            $text = "Delete $what of $name, $(Get-CacheSize $r.Bytes)?  $(if ($r.Kind -eq 'shaders') { 'Its next start is slower.' } else { 'Its next build is in full.' })"
            if (Test-NewestGame $r $script:cached.Trunk) { $text = "Delete $what of $name, $(Get-CacheSize $r.Bytes)?  It is the newest game: it will not start until it is built again in full, some minutes." }
            if ($r.Kind -eq 'driver') {
                $text = "Delete what the graphics driver keeps ($name), $(Get-CacheSize $r.Bytes)?`n`nIt is shared with your other games: the next start of this game, and of each of them, is slower while the driver compiles again. What a running program holds stays."
            }
            if ($r.Kind -eq 'libraries') {
                $text = "Delete the shared libraries ($name), $(Get-CacheSize $r.Bytes)?`n`nEvery session's builds take them from there: the next build from nothing, in any of them, is some minutes longer, once. Builds under way go on."
            }
            if ($r.Other.Count) { $text += "`n`nWith them, for good, what is no cache: " + (@($r.Other | Select-Object -First 12) -join ', ') + $(if ($r.Other.Count -gt 12) { " and $($r.Other.Count - 12) more" } else { '' }) + '.' }
            Invoke-Clear @($r) $text $(if ($r.Other.Count) { 60 } elseif ($r.Kind -in 'driver', 'libraries') { 40 } else { 0 })
        })

    $foot = New-Object Windows.Forms.Panel
    $foot.Dock = 'Bottom'; $foot.Height = 46
    $freed = New-Object Windows.Forms.Label
    $freed.ForeColor = $C.Green; $freed.AutoSize = $true; $freed.Location = New-Object Drawing.Point(0, 18)
    $allButton = New-Button 'Delete all' $true {
        $u = $script:cached
        $rows = @(Get-CacheShown | Where-Object { (Get-CacheState $_).All })
        if (-not $rows.Count) { return }
        $sum = [long]($rows | Measure-Object Bytes -Sum).Sum
        $nb = @($rows | Where-Object { $_.Kind -eq 'builds' }).Count; $ns = $rows.Count - $nb
        $what = @($(if ($nb) { "$nb folders of builds" }), $(if ($ns) { "$ns of compiled shaders" }) | Where-Object { $_ }) -join ' and '
        # (Those of work under way: the sessions there would wait for it.)
        $new = @($rows | Where-Object { $_.Newest -gt [DateTime]::UtcNow.AddDays(-1) }).Count
        $stay = if (@(Get-CacheShown | Where-Object { Test-NewestGame $_ $u.Trunk }).Count) { "The newest game's build ($Trunk), those in use and those that hold other files stay." } else { 'Those in use and those that hold other files stay.' }
        Invoke-Clear $rows "Delete $what, $(Get-CacheSize $sum) in all?  $(if ($new) { "$new of them used in the last day.  " })$(if ($nb) { 'The next build of each is in full, some minutes.' } else { 'The next start of each is slower.' })`n$stay" 40
    }
    $allButton.Size = New-Object Drawing.Size(230, 32); $allButton.Visible = $false
    $close = New-Button 'Close' $false { $this.FindForm().Close() }
    $close.Size = New-Object Drawing.Size(100, 32)
    $foot.Controls.AddRange(@($freed, $allButton, $close))
    $foot.Add_Resize({ $b = $this.Controls[2]; $b.Location = New-Object Drawing.Point(($this.ClientSize.Width - $b.Width - 8), 12); $a = $this.Controls[1]; $a.Location = New-Object Drawing.Point(($b.Left - $a.Width - 12), 12) })
    $scroll = New-Bar $list
    $d.Controls.AddRange(@($list, $scroll, $foot, $head))
    $d.Add_KeyDown({ param($s, $e) if ($e.KeyCode -eq 'Escape') { $s.Close(); $e.Handled = $true } })

    # (What was deleted before is told no more once all of it is done.)
    if ($script:freeing -and $script:freeing.Done) { $script:freeing = $null }
    [Builds.Disk]::Stop = $false
    $shared = [hashtable]::Synchronized(@{ Rows = $null; Measured = $false; Stop = $false; Error = '' })
    $script:cached = @{ Shared = $shared; Trunk = (Get-CacheTrunk $Repo $Trunk); Window = $d; List = $list; Kind = $kindPick; Age = $agePick; Words = $words; Done = $freed; All = $allButton; Key = ''; Sum = 0; Count = 0 }
    $job = Start-Apart 'Watch-Caches $Shared $Repo $BuildRoot $LocalData' @{ Shared = $shared; Repo = $Repo; BuildRoot = $BuildRoot; LocalData = $LocalData }
    $beat = New-Object Windows.Forms.Timer
    $beat.Interval = 400
    $beat.Add_Tick({ Update-Caches })
    $beat.Start()
    Update-Caches
    $null = $d.ShowDialog($form)
    $beat.Dispose()
    # (Its thread told to end, and let go once it has.)
    $shared.Stop = $true; [Builds.Disk]::Stop = $true
    $null = $job.Ps.BeginStop($null, $null)
    $script:cached = $null
    $d.Dispose()
}

# ---- The chosen row's tools, as buttons ----

$script:toolsOf = $null
function Show-Tools {
    $row = $script:rows | Where-Object { $_.Key -eq $script:on } | Select-Object -First 1
    $tools = @(if ($row -and $row.Dir) { $row.Tools })
    $key = if ($row) { $row.Key + '|' + (@($tools | ForEach-Object { $_.Crate }) -join ',') } else { '' }
    if ($key -ne $script:toolsOf) {
        $script:toolsOf = $key
        foreach ($b in @($toolsBar.Controls | Select-Object -Skip 1)) { $toolsBar.Controls.Remove($b); $b.Dispose() }
        $toolsLabel.Text = $(if (-not $row) { '' } elseif ($tools.Count) { 'TOOLS OF ' + $row.Name.ToUpperInvariant() } else { 'NO TOOLS IN ' + $row.Name.ToUpperInvariant() })
        for ($n = 0; $n -lt $tools.Count; $n++) {
            $b = New-Button $tools[$n].Title $false { Invoke-Tool $this.Tag.Index }
            $b.Tag.Index = $n
            $b.Margin = New-Object Windows.Forms.Padding(8, 0, 0, 0)
            $toolsBar.Controls.Add($b)
        }
    }
    for ($n = 0; $n -lt $tools.Count; $n++) {
        $b = $toolsBar.Controls[$n + 1]
        $st = Get-ToolOpen $row $tools[$n] $script:open
        $text = $tools[$n].Title + $(if ($st.Copy) { ': open' } elseif ($st.Building) { ': building...' } else { '' })
        if ($b.Tag.Text -ne $text) { $b.Tag.Text = $text; $b.Invalidate() }
        $b.Size = New-Object Drawing.Size(([Windows.Forms.TextRenderer]::MeasureText($text, $form.Font).Width + 34), 30)
    }
}

# A tool of the row one is on: brought to the front if open, left to its runner while it builds, else started.
function Invoke-Tool([int]$n) {
    $row = $script:rows | Where-Object { $_.Key -eq $script:on } | Select-Object -First 1
    if (-not $row -or -not $row.Dir -or $n -lt 0 -or $n -ge @($row.Tools).Count) { return }
    $tool = @($row.Tools)[$n]
    $open = Get-Open
    $st = Get-ToolOpen $row $tool $open
    if ($st.Copy) {
        $p = Get-Process -Id $st.Copy.Id -ErrorAction SilentlyContinue
        if ($p -and $p.MainWindowHandle -ne [IntPtr]::Zero) { [Builds.Native]::Front($p.MainWindowHandle) }
        return
    }
    if ($st.Building) { return }
    # (The owner's rule, CLAUDE.md: one game at a time when anything is timed; a tool on the same card counts.)
    $timing = @(Get-Every $open | Where-Object { $_.Who -match ', timing$' })
    if ($timing.Count) {
        if (-not (Show-Ask "$($timing[0].Who) is timing something: a tool on the same card would make its figures wrong. Open it anyway?" 'Open it')) { return }
    }
    Start-Tool $row $tool
    $script:open = $open
    Show-Tools
}

# ---- Filling it ----

$script:rows = @()
$script:open = $null

function Show-Open {
    $script:open = Get-Open
    Watch-Games $script:open
    foreach ($g in $grid.Rows) {
        $r = $script:rows[$g.Index]
        $mine = Get-OpenOf $r $script:open
        $text = Get-OpenText $r $mine
        $g.Cells['Open'].Value = $text
        $g.Cells['Open'].Style.ForeColor = $(if ($text -like 'playing*') { $C.Lime } elseif ($text -like 'build failed*') { $C.Amber } elseif ($text) { $C.Amber } else { $C.Second })
        # (None while its runner builds: it opens the game itself.)
        $g.Cells['Play'].Value = $(if (-not $r.Playable) { '' } elseif ($r.Key -ne $script:on) { 'Switch' } elseif ($mine.Copies.Count) { 'To front' } elseif ($mine.Runners.Count) { '' } else { 'Play' })
        $g.Cells['Close'].Value = $(if ($mine.Copies.Count -or $mine.Runners.Count) { 'Close' } else { '' })
    }
    $copies.Text = Get-CopiesText $script:open
    Show-Tools
    $copies.ForeColor = $(if ($copies.Text -match 'timing') { $C.Amber } else { $C.Second })
}

# Git and the builds read apart (a second or two), the window filled once they are.
$script:looking = $null
function Start-Looking {
    if ($script:looking) { return }
    $rs = [runspacefactory]::CreateRunspace()
    $rs.Open()
    foreach ($v in 'Repo', 'Trees', 'Trunk', 'FirstBuild') { $rs.SessionStateProxy.SetVariable($v, (Get-Variable $v -ValueOnly)) }
    $ps = [powershell]::Create()
    $ps.Runspace = $rs
    $null = $ps.AddScript($Data.ToString() + "`nSet-StrictMode -Version 2`nGet-Builds")
    $script:looking = @{ Ps = $ps; Rs = $rs; Async = $ps.BeginInvoke() }
    $sub.Text = 'LOOKING AT THE WORKTREES...'
}

function Wait-Looking {
    $l = $script:looking
    if (-not $l -or -not $l.Async.IsCompleted) { return }
    $script:looking = $null
    try {
        $found = @($l.Ps.EndInvoke($l.Async))
        if ($l.Ps.HadErrors) { $sub.Text = 'LOOKING FAILED: ' + [string]$l.Ps.Streams.Error[0] } else { $sub.Text = 'THE WORKTREES AND BRANCHES THAT HOLD THE GAME'; Show-All $found }
    } catch { $sub.Text = 'LOOKING FAILED: ' + $_.Exception.Message }
    finally { $l.Ps.Dispose(); $l.Rs.Dispose() }
}

function Show-All($found) {
    $form.Cursor = 'WaitCursor'
    try {
        $chosen = if ($grid.CurrentRow) { $script:rows[$grid.CurrentRow.Index].Key } else { $null }
        $was = $grid.FirstDisplayedScrollingRowIndex
        $script:rows = $found
        foreach ($r in $found) { foreach ($t in @($r.Tools)) { $null = $ToolCrates.Add($t.Crate) } }
        if (-not @($found | Where-Object { $_.Key -eq $script:on -and $_.Playable }).Count) { $script:on = @($found | Where-Object { $_.Playable } | ForEach-Object { $_.Key }) | Select-Object -First 1 }
        $grid.Rows.Clear()
        $i = 0
        foreach ($r in $script:rows) {
            $i++
            $whose = $r.Name + $(if ($r.Session) { "`n" + $r.Session } else { '' })
            $commit = if ($r.Sha) { "$($r.Sha)  $(Get-Ago $r.When)" + $(if ($r.Past -and $r.Past -ne '0') { ",  $($r.Past) past $Trunk" } else { '' }) + $(if ($r.Changed) { ',  ' + (Get-Changed $r) } else { '' }) + "`n" + $r.Subject } else { '' }
            $n = $grid.Rows.Add($(if ($i -le 9) { "$i" } else { '' }), $whose, $commit, $r.Build, '', '', '')
            $g = $grid.Rows[$n]
            $g.Cells['Build'].Style.ForeColor = switch ($r.State) { 'good' { $C.Green } 'behind' { $C.Amber } 'never' { $C.Amber } default { $C.Second } }
            $g.Cells['Commit'].Style.ForeColor = $C.Second
            if ($r.Key -eq $chosen) { $grid.CurrentCell = $g.Cells['Whose'] }
        }
        Show-Open
        # (Where it was scrolled to, kept: it is filled again every 30 s.)
        if ($was -gt 0 -and $grid.Rows.Count) { $grid.FirstDisplayedScrollingRowIndex = [Math]::Min($was, $grid.Rows.Count - 1) }
        $bar.Invalidate()
    } finally { $form.Cursor = 'Default' }
}

# The worktree one is on (the owner, 2026-12-22: "before being able to play on a branch, you have to switch to that branch first"): the launcher's
# own choice, kept with its window; never a branch switched in a checkout. Its row alone plays, and its tools are those shown.
function Invoke-Switch([int]$i) {
    if ($i -lt 0 -or $i -ge $script:rows.Count) { return }
    $r = $script:rows[$i]
    if (-not $r.Playable -or $r.Key -eq $script:on) { return }
    # (Leaving one: the game this window opened there closed, as the toggle says.)
    if ($leave.Tag) {
        $open = Get-Open
        foreach ($other in @($script:rows | Where-Object { $_.Dir -and $_.Dir -ne $r.Dir -and $Started.ContainsKey($_.Dir) })) { Stop-Build $other $open }
    }
    $script:on = $r.Key
    Save-Place
    Show-Open
    $grid.InvalidateColumn($grid.Columns['Key'].Index)
}

function Invoke-Play([int]$i) {
    if ($i -lt 0 -or $i -ge $script:rows.Count) { return }
    $r = $script:rows[$i]
    if (-not $r.Playable) { return }
    if ($r.Key -ne $script:on) { Invoke-Switch $i; return }
    $open = Get-Open
    $mine = Get-OpenOf $r $open
    $front = $mine.Copies | Select-Object -First 1
    if ($front) {
        $p = Get-Process -Id $front.Id -ErrorAction SilentlyContinue
        if ($p -and $p.MainWindowHandle -ne [IntPtr]::Zero) { $null = [Builds.Native]::ShowWindow($p.MainWindowHandle, 9); $null = [Builds.Native]::SetForegroundWindow($p.MainWindowHandle) }
        return
    }
    if ($mine.Runners.Count) { return } # (Its runner is building: it opens the game itself.)
    # (The owner's rule, CLAUDE.md: one game at a time when anything is timed.)
    $timing = @($open.Copies | Where-Object { $_.Who -match ', timing$' })
    if ($timing.Count) {
        if (-not (Show-Ask "$($timing[0].Who) is timing something: another copy of the game would make its figures wrong. Open this one anyway?" 'Open it')) { return }
    }
    if ($leave.Tag) {
        foreach ($other in @($script:rows | Where-Object { $_.Dir -and $_.Dir -ne $r.Dir -and $Started.ContainsKey($_.Dir) })) { Stop-Build $other $open }
    }
    $null = Start-Build $r $open $options.Text ([bool]$fresh.Tag)
    Start-Sleep -Milliseconds 300
    Show-Open
}

function Invoke-Close([int]$i) {
    if ($i -lt 0 -or $i -ge $script:rows.Count) { return }
    $r = $script:rows[$i]
    $open = Get-Open
    $mine = Get-OpenOf $r $open
    if (-not ($mine.Copies.Count -or $mine.Runners.Count)) { return }
    # (A copy opened by someone else, a session trying things: asked first.)
    $theirs = @($mine.Copies | Where-Object { -not $Started.ContainsKey($r.Dir) -and $_.Who })
    if ($theirs.Count) {
        if (-not (Show-Ask "This copy was opened by ""$($theirs[0].Who)"". Close it?" 'Close it')) { return }
    }
    Stop-Build $r $open
    Show-Open
}

$grid.Add_SelectionChanged({ if ($script:open) { Show-Tools } })
$grid.Add_CellClick({
        param($s, $e)
        if ($e.RowIndex -lt 0 -or $e.ColumnIndex -lt 0 -or -not $grid.Rows[$e.RowIndex].Cells[$e.ColumnIndex].Value) { return }
        if ($grid.Columns[$e.ColumnIndex].Name -eq 'Play') { Invoke-Play $e.RowIndex }
        elseif ($grid.Columns[$e.ColumnIndex].Name -eq 'Close') { Invoke-Close $e.RowIndex }
    })
$grid.Add_CellDoubleClick({ param($s, $e) if ($e.RowIndex -ge 0 -and $e.ColumnIndex -ge 0 -and $grid.Columns[$e.ColumnIndex].Name -notin 'Play', 'Close') { Invoke-Play $e.RowIndex } })
$form.Add_KeyDown({
        param($s, $e)
        if ($options.Focused) { return }
        $k = [int]$e.KeyCode
        if ($e.Control -and $k -ge 49 -and $k -le 57) { Invoke-Tool ($k - 49); $e.Handled = $true }
        elseif ($e.Control -and $k -ge 97 -and $k -le 105) { Invoke-Tool ($k - 97); $e.Handled = $true }
        elseif ($k -ge 49 -and $k -le 57) { Invoke-Play ($k - 49); $e.Handled = $true }
        elseif ($k -ge 97 -and $k -le 105) { Invoke-Play ($k - 97); $e.Handled = $true }
        elseif ($e.KeyCode -eq 'Enter' -and $grid.CurrentRow) { Invoke-Play $grid.CurrentRow.Index; $e.Handled = $true; $e.SuppressKeyPress = $true }
        elseif ($e.KeyCode -eq 'Delete' -and $grid.CurrentRow) { Invoke-Close $grid.CurrentRow.Index; $e.Handled = $true }
        elseif ($e.KeyCode -eq 'F5') { Start-Looking; $e.Handled = $true }
        elseif ($e.KeyCode -eq 'F1') { Show-Options; $e.Handled = $true }
        elseif ($e.KeyCode -eq 'F2') { Show-Caches; $e.Handled = $true }
    })

# What is open, every 3 s; the rest (git, the builds) every 30 s and at F5.
$fast = New-Object Windows.Forms.Timer
$fast.Interval = 250
$script:ticks = 0
$fast.Add_Tick({
        Wait-Looking
        Test-Ended
        Test-Tools
        $script:ticks++
        if ($script:ticks % 120 -eq 0) { Start-Looking } elseif ($script:ticks % 12 -eq 0 -and $script:rows.Count) { Show-Open }
    })
# (Shown as it is meant, whatever way the PowerShell that runs it was started: Windows gives its first window the console's.)
# Its size and place, and whether it held the whole screen, kept between runs: written as it is moved or sized and as it closes, read as it opens
# if they are still on a screen. Out of the repository: this computer's own.
$Kept = Join-Path $env:LOCALAPPDATA 'Stargate Galaxy Launcher\window.json'
function Save-Place {
    if ($form.WindowState -ne 'Normal') { return }
    $b = $form.Normal
    try {
        $null = New-Item -ItemType Directory -Force (Split-Path -Parent $Kept)
        [IO.File]::WriteAllText($Kept, (@{ X = $b.X; Y = $b.Y; W = $b.Width; H = $b.Height; Full = $form.Full; On = $script:on } | ConvertTo-Json -Compress))
    } catch { }
}
$script:fullAtStart = $false
$script:on = $null
try {
    if (Test-Path $Kept) {
        $k = [IO.File]::ReadAllText($Kept) | ConvertFrom-Json
        if ($k.PSObject.Properties['On']) { $script:on = [string]$k.On }
        $r = New-Object Drawing.Rectangle([int]$k.X, [int]$k.Y, [Math]::Max([int]$k.W, $form.MinimumSize.Width), [Math]::Max([int]$k.H, $form.MinimumSize.Height))
        $seen = @([Windows.Forms.Screen]::AllScreens | Where-Object { $in = [Drawing.Rectangle]::Intersect($_.WorkingArea, $r); $in.Width -ge 200 -and $in.Height -ge 100 })
        if ($seen.Count) { $form.StartPosition = 'Manual'; $form.Bounds = $r; $script:fullAtStart = [bool]$k.Full }
    }
} catch { }
$form.Add_ResizeEnd({ Save-Place })
$form.Add_Shown({
        $form.WindowState = 'Normal'; $form.Activate()
        if ($script:fullAtStart) { $form.Toggle(); foreach ($c2 in $corners) { $c2.Invalidate() } }
        & $place; Start-Looking; $fast.Start(); $null = $grid.Focus()
    })
$form.Add_FormClosing({ Save-Place })
$form.Add_FormClosed({ $fast.Stop() })
[void]$form.ShowDialog()
