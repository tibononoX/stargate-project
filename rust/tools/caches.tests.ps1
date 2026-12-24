# The rules of tools/caches.ps1 tried on folders made for the purpose in a throwaway place, never on a real cache.
# From rust/:  powershell -NoProfile -File tools\caches.tests.ps1      (some seconds, one core; it says each rule, and fails with the count of those broken)
$ErrorActionPreference = 'Stop'
Set-StrictMode -Version 2
. (Join-Path $PSScriptRoot 'caches.ps1')

$script:failed = 0
function Test-That([string]$what, [scriptblock]$holds) {
    $ok = $false
    try { $ok = [bool](& $holds) } catch { $ok = $false; $what += " (threw: $($_.Exception.Message))" }
    if ($ok) { Write-Host "ok    $what" -ForegroundColor Green } else { Write-Host "FAIL  $what" -ForegroundColor Red; $script:failed++ }
}
function Test-Throws([string]$what, [string]$says, [scriptblock]$does) {
    $msg = ''
    try { & $does; $msg = '(nothing thrown)' } catch { $msg = $_.Exception.Message }
    if ($msg -like "*$says*") { Write-Host "ok    $what" -ForegroundColor Green } else { Write-Host "FAIL  $what ($msg)" -ForegroundColor Red; $script:failed++ }
}
function New-File([string]$path, [int]$bytes = 100) {
    $null = New-Item -ItemType Directory -Force (Split-Path -Parent $path)
    [IO.File]::WriteAllBytes($path, (New-Object byte[] $bytes))
}

$root = Join-Path ([IO.Path]::GetTempPath()) ('caches-tests-' + [Guid]::NewGuid().ToString('N').Substring(0, 8))
$wt = Join-Path $root 'wt'
$builds = Join-Path $root 'builds'
$precious = Join-Path $root 'precious'
$copy = $null
try {
    # A worktree's builds and shaders, plainly cargo's and the game's; a folder outside them, reached by a junction inside its build.
    $target = Join-Path $wt 'rust\target'
    New-File "$target\CACHEDIR.TAG"; New-File "$target\.rustc_info.json"
    New-File "$target\debug\.fingerprint\x\a" 300; New-File "$target\debug\deps\a.rlib" 1000; New-File "$target\debug\desk.exe" 2000; New-File "$target\debug\.cargo-build-lock" 0
    New-File "$target\wasm32-unknown-unknown\release\deps\b.wasm" 500
    New-File "$target\dev-run\desk-1.exe" 400; New-File "$target\dev-run\0\desk.exe" 300
    $cache = Join-Path $wt 'rust\cache'
    New-File "$cache\dxil\0a.dxil" 50; New-File "$cache\dxil\0a.hlsl" 50
    New-File "$precious\keep.txt" 10
    $null = cmd /c mklink /J "$target\debug\link" "$precious" 2>&1
    # Builds apart: one plain, one with pictures and a game copy beside, one a git checkout.
    New-File "$builds\plain\CACHEDIR.TAG"; New-File "$builds\plain\release\.fingerprint\f" 10; New-File "$builds\plain\release\x.exe" 10
    New-File "$builds\mixed\target\release\deps\c.rlib" 10; New-File "$builds\mixed\pic.png" 10; New-File "$builds\mixed\desk-g1.exe" 10
    New-File "$builds\checkout\.git\HEAD" 10; New-File "$builds\checkout\rust\Cargo.toml" 10
    # What the driver keeps, in a LocalAppData of the test's own, and beside it what is not its cache.
    $local = Join-Path $root 'local'
    $dx = "$local\NVIDIA\DXCache"; $gl = "$local\NVIDIA\GLCache"
    New-File "$dx\0000a939668f4bb8.nvph" 5000; New-File "$dx\e1efa939668f4bb8.nvph" 10; New-File "$dx\0000b7000668f4bb.nvph" 700; New-File "$dx\e1efb7000668f4bb.nvph" 7
    New-File "$dx\notes.txt" 3
    New-File "$gl\cc75\27a0\c001c2919bd6acac.bin" 80; New-File "$gl\cc75\27a0\c001c2919bd6acac.toc" 8
    New-File "$local\NVIDIA\OptixCache\a.db" 5; New-File "$local\OtherGame\DXCache\0000a939668f4bb8.nvph" 5
    New-File "$builds\nested\src\deep\.git\HEAD" 10
    # The libraries every build takes ready made, and the sessions' turns, beside the builds.
    $libs = "$builds\sccache"; $lib = '0123456789abcdef' * 4
    New-File "$libs\cache\0\1\$lib" 900; New-File "$libs\cache\a\b\$($lib -replace '^0', 'a')" 90; New-File "$libs\cache\CACHEDIR.TAG" 5; New-File "$libs\cache\notes.txt" 3
    New-File "$builds\turns\1.ticket" 7; New-File "$builds\overview\told.jsonl" 7
    $null = git init -q $wt
    $trees = @($wt)
    # (Only what this test runs: another session's game must not decide how it goes.)
    $ours = { Get-CimInstance Win32_Process -ErrorAction Stop | Where-Object { $_.ProcessId -eq $PID -or ([string]$_.ExecutablePath).StartsWith($root, 'OrdinalIgnoreCase') } }

    Write-Host "What goes with all the others"
    $row = { param($kind, $tree, $left, $other) [pscustomobject]@{ Kind = $kind; Worktree = $tree; Left = $left; Other = @($other) } }
    Test-That 'the newest game''s build: by its own button only' { -not (Test-WithAll (& $row 'builds' 'C:\r\trunk' $false @()) 'C:\r\trunk') }
    Test-That 'any other build goes' { (Test-WithAll (& $row 'builds' 'C:\r\else' $false @()) 'C:\r\trunk') -and (Test-WithAll (& $row 'builds' '' $false @()) 'C:\r\trunk') }
    Test-That 'its shaders go, and a build of it left half deleted' { (Test-WithAll (& $row 'shaders' 'C:\r\trunk' $false @()) 'C:\r\trunk') -and (Test-WithAll (& $row 'builds' 'C:\r\trunk' $true @()) 'C:\r\trunk') }
    Test-That 'no newest game known: a build apart goes' { Test-WithAll (& $row 'builds' '' $false @()) '' }
    Test-That 'the driver''s, the libraries and what holds other files do not' { -not (Test-WithAll (& $row 'driver' '' $false @()) '') -and -not (Test-WithAll (& $row 'libraries' '' $false @()) '') -and -not (Test-WithAll (& $row 'builds' '' $false @('pic.png')) '') }
    $two = Join-Path $root 'two'; $far = Join-Path $root 'far\newest'
    $null = git init -q $two; $null = git -C $two -c user.name=t -c user.email=t@t commit -q --allow-empty -m a; $null = git -C $two worktree add -q -b newest $far 2>&1
    Test-That 'the newest game''s worktree is the one on its branch' { (Get-Item (Get-CacheTrunk $two 'newest')).FullName -eq (Get-Item $far).FullName }
    $null = git -C $far checkout -q --detach 2>&1
    Test-That 'and by its name while it is on none' { (Get-Item (Get-CacheTrunk $two 'newest')).FullName -eq (Get-Item $far).FullName }
    Test-That 'no such worktree: none' { (Get-CacheTrunk $two 'other') -eq '' }

    Write-Host "The shapes allowed"
    Test-That 'a worktree''s rust\target is builds' { (Get-CachePlace $target $trees $builds).Kind -eq 'builds' }
    Test-That 'a worktree''s rust\cache is shaders' { (Get-CachePlace $cache $trees $builds).Kind -eq 'shaders' }
    Test-That 'one left half deleted is its kind, left' { $p = Get-CachePlace "$target.deleting-20261223010203" $trees $builds; $p.Kind -eq 'builds' -and $p.Left }
    Test-That 'sccache there is the shared libraries' { (Get-CachePlace $libs $trees $builds).Kind -eq 'libraries' }
    Test-That 'the sessions'' turns are no cache' { $null -eq (Get-CachePlace "$builds\turns" $trees $builds) }
    Test-That 'the owner''s overview is no cache' { $null -eq (Get-CachePlace "$builds\overview" $trees $builds) }
    Test-That 'a folder of the build root is builds apart' { $p = Get-CachePlace "$builds\plain" $trees $builds; $p.Kind -eq 'builds' -and $p.Apart }
    Test-That 'a trailing \ is the same place' { (Get-CachePlace "$target\" $trees $builds).Path -eq $target }
    Test-That 'every one is found' { @(Get-CachePlaces $trees $builds $local).Count -eq 9 }

    Write-Host "The shapes refused"
    foreach ($bad in @(
            @('its rust folder', (Join-Path $wt 'rust')),
            @('a folder inside a build', "$target\debug"),
            @('a path with ..', "$wt\rust\debug\..\target"),
            @('a relative path', 'rust\target'),
            @('forward slashes', ($target -replace '\\', '/')),
            @('the build root itself', $builds),
            @('a folder two deep in the build root', "$builds\plain\release"),
            @('a target of a folder that is no worktree', (Join-Path $root 'elsewhere\rust\target')),
            @('the worktree itself', $wt),
            @('another name beside them', (Join-Path $wt 'rust\targets')),
            @('a half-deleted name not made by it', "$target.deleting-x"),
            @('nothing', ''))) {
        Test-That "refused: $($bad[0])" { $null -eq (Get-CachePlace $bad[1] $trees $builds) }
    }
    $linked = Join-Path $root 'wt2'
    $null = New-Item -ItemType Directory -Force (Join-Path $linked 'rust')
    $null = cmd /c mklink /J (Join-Path $linked 'rust\target') "$precious" 2>&1
    Test-That 'refused: a target that is a junction' { $null -eq (Get-CachePlace (Join-Path $linked 'rust\target') @($linked) $builds) }

    Write-Host "The graphics driver's, the one place outside"
    Test-That 'its Direct3D and OpenGL caches are the driver''s' { (Get-CachePlace $dx $trees $builds $local).Kind -eq 'driver' -and (Get-CachePlace $gl $trees $builds $local).Kind -eq 'driver' }
    Test-That 'by itself it is under this user''s LocalAppData' { (Get-LocalData) -eq $env:LOCALAPPDATA -and $null -eq (Get-CachePlace $dx $trees $builds) }
    foreach ($bad in @(
            @('NVIDIA''s folder', "$local\NVIDIA"), @('another folder of NVIDIA''s', "$local\NVIDIA\OptixCache"), @('a folder inside its cache', "$gl\cc75"),
            @('the same name elsewhere in LocalAppData', "$local\OtherGame\DXCache"), @('LocalAppData itself', $local), @('a name of ours beside it', "$dx.deleting-1"),
            @('its path with ..', "$local\OtherGame\..\NVIDIA\DXCache"))) {
        Test-That "refused: $($bad[0])" { $null -eq (Get-CachePlace $bad[1] $trees $builds $local) }
    }
    $far = Join-Path $root 'local2'
    $null = New-Item -ItemType Directory -Force $far
    $null = cmd /c mklink /J "$far\NVIDIA" "$local\NVIDIA" 2>&1
    Test-That 'refused: reached by a junction' { $null -eq (Get-CachePlace "$far\NVIDIA\DXCache" $trees $builds $far) }

    Write-Host "What they hold"
    Test-That 'a plain target holds nothing else' { @((Get-CacheOther (Get-CachePlace $target $trees $builds)).Other).Count -eq 0 }
    Test-That 'plain shaders hold nothing else' { (Get-CacheOther (Get-CachePlace $cache $trees $builds)).Other.Count -eq 0 }
    Test-That 'a plain build apart holds nothing else' { (Get-CacheOther (Get-CachePlace "$builds\plain" $trees $builds)).Other.Count -eq 0 }
    Test-That 'pictures and game copies beside a build are told' { $o = (Get-CacheOther (Get-CachePlace "$builds\mixed" $trees $builds)).Other; ($o -contains 'pic.png') -and ($o -contains 'desk-g1.exe') -and $o.Count -eq 2 }
    Test-That 'a picture left in a profile is told' { New-File "$target\release\.fingerprint\f" 1; New-File "$target\release\shot.png" 5; $o = (Get-CacheOther (Get-CachePlace $target $trees $builds)).Other; Remove-Item -Recurse "$target\release"; $o -contains 'release\shot.png' }
    Test-That 'a git checkout is told' { (Get-CacheOther (Get-CachePlace "$builds\checkout" $trees $builds)).Git }

    Write-Host "In use"
    $procs = @(& $ours)
    Test-That 'nothing holds the target at first' { (Get-CacheUse (Get-CachePlace $target $trees $builds) $procs) -eq '' }
    $lock = New-Object IO.FileStream("$target\debug\.cargo-build-lock", 'Open', 'ReadWrite', 'ReadWrite')
    $lock.Lock(0, 1000)
    Test-That 'a lock cargo holds: in use' { (Get-CacheUse (Get-CachePlace $target $trees $builds) $procs) -like '*cargo is building*' }
    Test-Throws 'a held lock: not deleted' 'cargo is building' { Remove-Cache $target $trees $builds -Running $ours }
    $lock.Unlock(0, 1000); $lock.Dispose()
    # (A program run from inside: a copy of Windows' ping, waiting.)
    Copy-Item "$env:SystemRoot\System32\PING.EXE" "$target\debug\ping-copy.exe"
    $copy = Start-Process "$target\debug\ping-copy.exe" -ArgumentList '-n', '60', '127.0.0.1' -WindowStyle Hidden -PassThru
    Start-Sleep -Milliseconds 500
    $procs = @(& $ours)
    Test-That 'a program run from inside the target: in use' { (Get-CacheUse (Get-CachePlace $target $trees $builds) $procs) -like '*runs from it*' }
    Test-That 'a program run from inside the worktree: its shaders in use' { (Get-CacheUse (Get-CachePlace $cache $trees $builds) $procs) -like '*runs from it*' }
    Test-Throws 'a program running from it: not deleted' 'in use' { Remove-Cache $target $trees $builds -Running $ours }
    Test-That 'and nothing of it was deleted' { (Test-Path "$target\debug\deps\a.rlib") -and (Test-Path $target) }
    Stop-Process -Id $copy.Id -Force; $copy.WaitForExit(); $copy = $null
    Remove-Item "$target\debug\ping-copy.exe"

    $told = { param($name, $exe, $line) , @([pscustomobject]@{ ProcessId = 1; Name = $name; ExecutablePath = $exe; CommandLine = $line }) }
    Test-That 'rustc told of the target: in use' { (Get-CacheUse (Get-CachePlace $target $trees $builds) (& $told 'rustc.exe' 'C:\r\rustc.exe' "rustc --out-dir $target\debug\deps")) -like '*works in it*' }
    Test-That 'its dev runner open: in use' { (Get-CacheUse (Get-CachePlace $target $trees $builds) (& $told 'powershell.exe' 'C:\p.exe' "powershell & '$wt\rust\tools\dev.ps1'")) -like '*dev runner*' }
    Test-That 'a game copy from elsewhere: any shaders may be its' { (Get-CacheUse (Get-CachePlace $cache $trees $builds) (& $told 'desk-g1.exe' 'F:\x\desk-g1.exe' 'desk-g1.exe')) -like '*perhaps*' }
    Test-That 'a neighbour whose name begins the same is not it' { (Get-CacheUse (Get-CachePlace "$builds\plain" $trees $builds) (& $told 'desk.exe' "$builds\plain-2\desk.exe" 'desk.exe')) -eq '' }
    Test-Throws 'no list of the programs running: not deleted' 'could not be listed' { Remove-Cache $target $trees $builds -Running { } }

    New-File "$wt\rust\out\dev-build.txt"; [IO.File]::WriteAllText("$wt\rust\out\dev-build.txt", 'building')
    Test-That 'its dev runner says it builds: in use' { (Get-CacheUse (Get-CachePlace $target $trees $builds) @()) -like '*runner is building' }
    (Get-Item "$wt\rust\out\dev-build.txt").LastWriteTime = (Get-Date).AddHours(-13)
    Test-That 'a word left behind by a runner stopped short: not in use' { (Get-CacheUse (Get-CachePlace $target $trees $builds) @()) -eq '' }
    New-File "$cache\dxil\4f0c54854229de4b.17184-ThreadId5.part" 0
    New-File "$cache\worlds\0f0c54854229de4b-trees-2-15-7" 0; New-File "$cache\worlds\0f0c54854229de4b-lies-1-2-15-7.17184-ThreadId5.part" 0; New-File "$cache\took.txt" 0
    Test-That 'what stands on the worlds last opened is the game''s own' { (Get-CacheOther (Get-CachePlace $cache $trees $builds)).Other.Count -eq 0 }
    New-File "$cache\worlds\notes.txt" 0; New-File "$target\dev-run\0\pic.png" 0
    Test-That 'a file among them that is not is told' { (Get-CacheOther (Get-CachePlace $cache $trees $builds)).Other -join ' ' -eq 'worlds\notes.txt' }
    Test-That 'and one beside the runner''s copy' { (Get-CacheOther (Get-CachePlace $target $trees $builds)).Other -join ' ' -eq 'dev-run\0\pic.png' }
    Remove-Item "$cache\worlds\notes.txt", "$target\dev-run\0\pic.png"
    Test-That 'a shader half written is the shaders'' own' { (Get-CacheOther (Get-CachePlace $cache $trees $builds)).Other.Count -eq 0 }

    $theirs = Get-CachePlace $dx $trees $builds $local
    Test-That 'the driver''s while a game times: not to be picked' { (Get-CacheUse $theirs (& $told 'desk-1.exe' 'F:\x\desk-1.exe' 'desk-1.exe "--who=load times, timing" --world=3000')) -eq 'in use: load times is timing' }
    Test-That 'and so with no-break spaces' { (Get-CacheUse $theirs (& $told 'before.exe' 'F:\x\before.exe' "before.exe --who=load$([char]0xA0)times,$([char]0xA0)timing")) -eq 'in use: load times is timing' }
    Test-That 'the driver''s while a game only plays: it can be' { (Get-CacheUse $theirs (& $told 'desk-1.exe' 'F:\x\desk-1.exe' 'desk-1.exe "--who=timing screens"')) -eq '' }
    Test-That 'a shell that tells of a timing copy is not one' { (Get-CacheUse $theirs (& $told 'bash.exe' 'C:\bash.exe' 'bash -c "x --who=a, timing"')) -eq '' }

    Write-Host "Deleting"
    Test-Throws 'other files: not deleted unless said' 'holds other files' { Remove-Cache "$builds\mixed" $trees $builds -Running $ours }
    Test-That 'other files: deleted when said' { (Remove-Cache "$builds\mixed" $trees $builds -Running $ours -Other) -eq 30 -and -not (Test-Path "$builds\mixed") }
    Test-Throws 'a git checkout: never deleted' 'git checkout' { Remove-Cache "$builds\checkout" $trees $builds -Running $ours -Other }
    Test-Throws 'a git checkout deeper in it: never deleted' 'git checkout inside' { Remove-Cache "$builds\nested" $trees $builds -Running $ours -Other }
    Test-Throws 'a file held open: not deleted' 'a file in it is open' {
        $h = [IO.File]::Open("$target\debug\desk.exe", 'Open', 'Read', 'None')
        try { Remove-Cache $target $trees $builds -Running $ours } finally { $h.Dispose() }
    }
    Test-Throws 'a place not allowed: never deleted' 'not a cache' { Remove-Cache "$target\debug" $trees $builds -Running $ours }
    Test-That 'the target deleted, what it freed told' { (Remove-Cache $target $trees $builds -Running $ours) -eq (100 + 100 + 300 + 1000 + 2000 + 0 + 500 + 700) -and -not (Test-Path $target) }
    Test-That 'the junction''s folder kept whole' { (Test-Path "$precious\keep.txt") -and (Get-Item "$precious\keep.txt").Length -eq 10 }
    Test-That 'nothing left half deleted beside it' { @(Get-ChildItem (Join-Path $wt 'rust') -Filter 'target*').Count -eq 0 }
    Test-That 'the shaders deleted' { (Remove-Cache $cache $trees $builds -Running $ours) -eq 100 -and -not (Test-Path $cache) }
    New-File "$target.deleting-20261223010203\debug\deps\z.rlib" 40
    Test-That 'one left half deleted, deleted' { (Remove-Cache "$target.deleting-20261223010203" $trees $builds -Running $ours) -eq 40 }

    New-File "$target\debug\deps\big.exe" 2097152
    $null = New-Item -ItemType HardLink -Path "$target\debug\big.exe" -Value "$target\debug\deps\big.exe"
    Test-That 'a program of two names weighed once' { [Builds.Disk]::Measure($target).Bytes -eq 2097152 }
    Test-That 'and freed once' { (Remove-Cache $target $trees $builds -Running $ours) -eq 2097152 }

    Write-Host "Emptying the driver's"
    Test-Throws 'never with the others' 'only by itself' { Remove-Cache $dx $trees $builds -Running $ours -local $local }
    Test-Throws 'nor when other files are allowed' 'only by itself' { Remove-Cache $dx $trees $builds -Running $ours -local $local -Other }
    Test-Throws 'nor one of ours by the driver''s way' 'only by itself' { Remove-Cache "$builds\plain" $trees $builds -Running $ours -local $local -Driver }
    Test-Throws 'not while something times' 'is timing' { Remove-Cache $dx $trees $builds -local $local -Driver -Running { [pscustomobject]@{ ProcessId = 1; Name = 'desk.exe'; ExecutablePath = 'x'; CommandLine = 'desk --who=a, timing' } } }
    $null = cmd /c mklink /J "$dx\link" "$precious" 2>&1
    $rights = (Get-Acl $dx).Sddl; $made = (Get-Item $dx).CreationTimeUtc
    # (As the driver holds one: read and written, shared with all. Even so it is not had alone.)
    $h = [IO.File]::Open("$dx\e1efa939668f4bb8.nvph", 'Open', 'ReadWrite', 'ReadWrite, Delete')
    try { $e = Remove-Cache $dx $trees $builds -Running $ours -local $local -Driver } finally { $h.Dispose() }
    Test-That 'what no program holds freed, a set held in part left whole' { $e.Freed -eq 707 -and $e.Left -eq 5010 -and $e.Files -eq 2 -and (Test-Path "$dx\0000a939668f4bb8.nvph") -and (Test-Path "$dx\e1efa939668f4bb8.nvph") -and -not (Test-Path "$dx\0000b7000668f4bb.nvph") }
    Test-That 'a file not its own left, a junction not followed' { $e.Others -eq 2 -and (Test-Path "$dx\notes.txt") -and (Test-Path "$precious\keep.txt") }
    Test-That 'its folder kept, the same one, with its rights' { (Get-Acl $dx).Sddl -eq $rights -and (Get-Item $dx).CreationTimeUtc -eq $made }
    Test-That 'let go, the rest goes' { (Remove-Cache $dx $trees $builds -Running $ours -local $local -Driver).Freed -eq 5010 -and @(Get-ChildItem $dx -Filter *.nvph).Count -eq 0 }
    [IO.Directory]::Delete("$dx\link", $false)
    New-File "$dx\0000a939668f4bb8.nvph" 5000

    Write-Host "Emptying the shared libraries"
    Test-Throws 'the sessions'' turns: never deleted' 'not a cache' { Remove-Cache "$builds\turns" $trees $builds -Running $ours -Other }
    Test-That 'never in use, nor said to hold other files' { -not (Get-CacheUse (Get-CachePlace $libs $trees $builds) @(& $ours)) -and -not (Get-CacheOther (Get-CachePlace $libs $trees $builds)).Other.Count }
    $h = [IO.File]::Open("$libs\cache\0\1\$lib", 'Open', 'Read', 'ReadWrite, Delete')
    try { $e = Remove-Cache $libs $trees $builds -Running $ours } finally { $h.Dispose() }
    Test-That 'freed but for the one being read' { $e.Freed -eq 90 -and $e.Left -eq 900 -and $e.Files -eq 1 }
    Test-That 'a file not its own left, the mark not told as one' { $e.Others -eq 1 -and (Test-Path "$libs\cache\notes.txt") -and (Test-Path "$libs\cache\CACHEDIR.TAG") }
    Test-That 'let go, it goes; its folders kept' { (Remove-Cache $libs $trees $builds -Running $ours).Freed -eq 900 -and (Test-Path "$libs\cache\0\1") -and (Test-Path "$libs\cache\a\b") }

    Write-Host "Apart from the window"
    New-File "$target\debug\deps\a.rlib" 3000; New-File "$builds\second\release\deps\a.rlib" 400; New-File "$builds\second\note.txt" 4
    $shared = [hashtable]::Synchronized(@{ Rows = $null; Measured = $false; Stop = $false; Error = '' })
    $watch = [powershell]::Create()
    $null = $watch.AddScript('param($Shared, $Rules, $Repo, $Root, $Local) $ErrorActionPreference = "Stop"; . $Rules; try { Watch-Caches $Shared $Repo $Root $Local } catch { $Shared.Error = $_.Exception.Message }').AddArgument($shared).AddArgument((Join-Path $PSScriptRoot 'caches.ps1')).AddArgument($wt).AddArgument($builds).AddArgument($local)
    $going = $watch.BeginInvoke()
    $until = (Get-Date).AddSeconds(30)
    while (-not $shared.Measured -and -not $shared.Error -and (Get-Date) -lt $until) { Start-Sleep -Milliseconds 100 }
    $shared.Stop = $true
    Test-That "the list found and measured $($shared.Error)" { $shared.Measured -and @($shared.Rows).Count -eq 8 }
    Test-That 'its sizes right' { (@($shared.Rows | Where-Object { $_.Path -eq $target })[0].Bytes -eq 3000) -and (@($shared.Rows | Where-Object { $_.Name -eq 'second' })[0].Bytes -eq 404) }
    Test-That 'the other files of one told' { @($shared.Rows | Where-Object { $_.Name -eq 'second' })[0].Other -contains 'note.txt' }
    Test-That 'it ends when told to' { $going.AsyncWaitHandle.WaitOne(5000) }
    $watch.Dispose()
    $doing = [hashtable]::Synchronized(@{ States = [hashtable]::Synchronized(@{}); Freed = [long]0; Count = 0; Refused = 0; Done = $false; Error = '' })
    Clear-Caches $doing @{ $target = ''; "$builds\second" = ''; "$builds\checkout" = 'other' } $wt $builds $local
    Test-That 'one deleted, two refused, each said' { $doing.Done -and $doing.Count -eq 1 -and $doing.Refused -eq 2 -and $doing.Freed -eq 3000 -and $doing.States[$target] -like 'freed*' -and $doing.States["$builds\second"] -like '*holds other files' -and $doing.States["$builds\checkout"] -like '*git checkout' }
    Test-That 'those refused still there' { (Test-Path "$builds\second\note.txt") -and (Test-Path "$builds\checkout\.git\HEAD") -and -not (Test-Path $target) }

    $doing = [hashtable]::Synchronized(@{ States = [hashtable]::Synchronized(@{}); Freed = [long]0; Count = 0; Refused = 0; Done = $false; Error = '' })
    $h = [IO.File]::Open("$gl\cc75\27a0\c001c2919bd6acac.toc", 'Open', 'Read', 'ReadWrite, Delete')
    $timed = [bool](Get-CacheUse $theirs @(Get-CimInstance Win32_Process))
    try { Clear-Caches $doing @{ $dx = 'driver'; $gl = 'driver' } $wt $builds $local } finally { $h.Dispose() }
    # (This one looks at the programs really running: refused, as it should be, if a session times something just now.)
    Test-That "the driver's freed, what is in use told$(if ($timed) { ' (refused: a session is timing)' })" { if ($timed) { $doing.Refused -eq 2 } else { $doing.States[$dx] -eq 'freed 5 KB, 1 not its own left' -and $doing.States[$gl] -eq 'freed 0 KB, 1 KB in use' -and $doing.Freed -eq 5000 } }

    # A worktree where git keeps a file in rust\target: never deleted.
    $kept = Join-Path $root 'kept'
    New-File "$kept\rust\target\kept.txt" 3
    $null = git -C $kept init -q 2>&1; $null = git -C $kept add -f 'rust/target/kept.txt' 2>&1
    Test-Throws 'a file git keeps: never deleted' 'git keeps' { Remove-Cache "$kept\rust\target" @($kept) $builds -Running $ours }
} finally {
    if ($copy -and -not $copy.HasExited) { Stop-Process -Id $copy.Id -Force; $copy.WaitForExit() }
    # (The junctions taken away first, as links: the throwaway folder then removed whole.)
    foreach ($j in @(Get-ChildItem -Recurse -Force -Attributes ReparsePoint $root -ErrorAction SilentlyContinue)) { [IO.Directory]::Delete($j.FullName, $false) }
    Remove-Item -Recurse -Force $root -ErrorAction SilentlyContinue
}
Write-Host $(if ($script:failed) { "$($script:failed) failed" } else { 'all hold' })
exit $script:failed
