# The caches of the Rust game on this computer, for the launcher to show and delete (rust/docs/recipes/every-build-tried.md, "Its caches"):
# the compiled shaders of each worktree (rust/cache: made again at the game's next start, which is then slower) and the builds (rust/target, and
# the build folders beside the repository, stargate-build\<name>: made again by the next build, in full, some minutes).
#
# Of those beside the repository, three are no builds: sccache, the libraries every session's builds take ready made (docs/WORKFLOW.md, 4), emptied file
# by file with its folders kept, as sccache writes nothing without them until it starts again; and turns, the sessions' turns at work, never offered, as
# overview, the owner's overview and what it is told (rust/docs/systems/the-overview.md).
#
# And one place outside the project's folders, the only one: what the graphics driver keeps of every program's shaders, ours and the other games'
# (NVIDIA's, under this user's LocalAppData): never deleted with the others, and emptied file by file, those a program holds left.
#
# Only those folders, by full path and by a fixed list of shapes; no link or junction followed; nothing git tracks; never one in use. What is not
# plainly cargo's or the shaders' is told apart ("holds other files"), and a git checkout is never offered.
# Loaded by tools/launcher.ps1 and tools/caches.tests.ps1 (from rust/: powershell -NoProfile -File tools\caches.tests.ps1).

if (-not ('Builds.Disk' -as [type])) {
    Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.IO;
using System.Runtime.InteropServices;
using Microsoft.Win32.SafeHandles;
namespace Builds {
    public class Measured {
        public long Bytes;
        public long Files;
        public DateTime Newest;
    }
    public class Emptied {
        public long Freed, Left;
        public int Files, Others;
    }
    public static class Disk {
        /// <summary>Set, a measure under way ends where it is.</summary>
        public static volatile bool Stop;
        [StructLayout(LayoutKind.Sequential, Pack = 4)]
        struct Told { public uint Attributes; public long Made, Read, Written; public uint Volume, SizeHigh, SizeLow, Links, IndexHigh, IndexLow; }
        [DllImport("kernel32.dll", CharSet = CharSet.Unicode, SetLastError = true)]
        static extern SafeFileHandle CreateFile(string name, uint access, uint share, IntPtr security, uint how, uint flags, IntPtr template);
        [DllImport("kernel32.dll")] static extern bool GetFileInformationByHandle(SafeFileHandle h, out Told t);

        /// <summary>How many names a file has on the disk, and which file it is: cargo gives its programs two (live\desk.exe, live\deps\desk.exe).</summary>
        static uint Names(string path, out ulong which) {
            which = 0;
            using (var h = CreateFile(path, 0, 7, IntPtr.Zero, 3, 0, IntPtr.Zero)) {
                Told t;
                if (h.IsInvalid || !GetFileInformationByHandle(h, out t)) return 1;
                which = ((ulong)t.IndexHigh << 32) | t.IndexLow;
                return t.Links;
            }
        }
        // (Asked of files this big only: the small ones are many and weigh little.)
        const long Big = 1 << 20;

        static bool Linked(FileSystemInfo e) { return (e.Attributes & FileAttributes.ReparsePoint) != 0; }

        /// <summary>Its size, its files and the newest of their times: a link is counted as nothing and never followed.</summary>
        public static Measured Measure(string dir) {
            var m = new Measured();
            Walk(new DirectoryInfo(dir), m, new HashSet<ulong>());
            return m;
        }
        static void Walk(DirectoryInfo d, Measured m, HashSet<ulong> met) {
            // (A build may take files away meanwhile: what is gone is not counted.)
            try {
                foreach (var e in d.EnumerateFileSystemInfos()) {
                    if (Stop) return;
                    if (Linked(e)) continue;
                    var f = e as FileInfo;
                    if (f == null) { Walk((DirectoryInfo)e, m, met); continue; }
                    try {
                        ulong which;
                        long n = f.Length;
                        if (n >= Big && Names(f.FullName, out which) > 1 && !met.Add(which)) continue;
                        m.Bytes += n; m.Files++;
                        if (f.LastWriteTimeUtc > m.Newest) m.Newest = f.LastWriteTimeUtc;
                    } catch (IOException) { }
                }
            } catch (IOException) { } catch (UnauthorizedAccessException) { }
        }

        [DllImport("kernel32.dll", SetLastError = true)]
        static extern bool SetFileInformationByHandle(SafeFileHandle h, int what, ref byte info, uint size);

        /// <summary>A cache emptied file by file, its folders kept: the files whose names are its own (the pattern, whose group "set" tells those that go
        /// together). The driver keeps its files in sets (an index and what it leads to): a set
        /// goes whole, or stays whole if a program holds any of it. Each file is had alone first, and deleted by that same hold, so none can take it
        /// in between. A file of any other name is left, and a link never followed.</summary>
        public static Emptied Empty(string dir, string own) {
            var done = new Emptied();
            EmptyIn(new DirectoryInfo(dir), done, new System.Text.RegularExpressions.Regex(own));
            return done;
        }
        static void EmptyIn(DirectoryInfo d, Emptied done, System.Text.RegularExpressions.Regex own) {
            var sets = new Dictionary<string, List<FileInfo>>(StringComparer.OrdinalIgnoreCase);
            foreach (var e in d.GetFileSystemInfos()) {
                if (Linked(e)) { done.Others++; continue; }
                var f = e as FileInfo;
                if (f == null) { EmptyIn((DirectoryInfo)e, done, own); continue; }
                // (The mark that says a folder is a cache stays with it.)
                if (f.Name == "CACHEDIR.TAG") continue;
                var m = own.Match(f.Name);
                if (!m.Success) { done.Others++; continue; }
                string set = m.Groups["set"].Value;
                if (!sets.ContainsKey(set)) sets[set] = new List<FileInfo>();
                sets[set].Add(f);
            }
            foreach (var set in sets.Values) {
                var held = new List<SafeFileHandle>();
                try {
                    bool all = true;
                    // (To delete, shared with none; a link put there meanwhile is opened itself.)
                    foreach (var f in set) {
                        var h = CreateFile(f.FullName, 0x00010000, 0, IntPtr.Zero, 3, 0x00200000, IntPtr.Zero);
                        held.Add(h);
                        if (h.IsInvalid) { all = false; break; }
                    }
                    for (int i = 0; i < set.Count; i++) {
                        byte yes = 1;
                        if (all && SetFileInformationByHandle(held[i], 4, ref yes, 1)) { done.Freed += set[i].Length; done.Files++; }
                        else done.Left += set[i].Length;
                    }
                } finally { foreach (var h in held) h.Dispose(); }
            }
        }

        /// <summary>Whether a git checkout stands anywhere in it.</summary>
        public static bool HoldsGit(string dir) {
            foreach (var e in new DirectoryInfo(dir).EnumerateFileSystemInfos()) {
                if (e.Name == ".git") return true;
                if (e is DirectoryInfo && !Linked(e) && HoldsGit(e.FullName)) return true;
            }
            return false;
        }

        /// <summary>Deleted, and what that freed: a link is taken away itself, never what it leads to.</summary>
        public static long Remove(string dir) {
            long freed = 0;
            foreach (var e in new DirectoryInfo(dir).EnumerateFileSystemInfos()) {
                if (Linked(e)) {
                    if (e is DirectoryInfo) Directory.Delete(e.FullName, false); else File.Delete(e.FullName);
                    continue;
                }
                var f = e as FileInfo;
                if (f != null) {
                    if (f.IsReadOnly) f.IsReadOnly = false;
                    // (A file of two names frees its place with the last of them.)
                    ulong which;
                    long n = f.Length;
                    if (n >= Big && Names(f.FullName, out which) > 1) n = 0;
                    f.Delete();
                    freed += n;
                } else freed += Remove(e.FullName);
            }
            Directory.Delete(dir, false);
            return freed;
        }

        /// <summary>Whether a lock file is held: cargo locks its whole length while it builds.</summary>
        public static bool Held(string path) {
            try {
                using (var s = new FileStream(path, FileMode.Open, FileAccess.ReadWrite, FileShare.ReadWrite | FileShare.Delete)) {
                    s.Lock(0, 1);
                    s.Unlock(0, 1);
                    return false;
                }
            } catch (IOException) { return true; }
            catch (UnauthorizedAccessException) { return true; }
        }
    }
}
'@
}

# The name a folder left half deleted carries: renamed before it is deleted, so a build started meanwhile makes a new one beside it.
$CacheDeleting = '.deleting-'

function Test-Linked([string]$path) {
    $i = Get-Item -LiteralPath $path -Force -ErrorAction SilentlyContinue
    return $i -and (($i.Attributes -band [IO.FileAttributes]::ReparsePoint) -ne 0)
}

# The names of the files kept by those emptied file by file: a file of any other name is left.
$OwnFiles = @{
    driver    = '^(?:[0-9a-f]{4}(?<set>[0-9a-f]{12})\.nvph|(?<set>[0-9a-f]{16})\.(?:bin|toc))$'
    libraries = '^(?<set>[0-9a-f]{64})$'
}
# A cache's place, if the path is one of the shapes allowed, else $null: <worktree>\rust\cache (compiled shaders), <worktree>\rust\target (builds),
# either left half deleted (<name>.deleting-<n>), or <build root>\<name> (builds apart; sccache, the
# shared libraries; never turns, nor overview). A full path as given, no "..", no link on the way from the
# worktree or the build root to it. And the driver's two, <this user's LocalAppData>\NVIDIA\DXCache and GLCache ($local: the tests' own).
$DriverCaches = @{ DXCache = 'NVIDIA, Direct3D'; GLCache = 'NVIDIA, OpenGL and Vulkan' }
function Get-LocalData { return [Environment]::GetFolderPath('LocalApplicationData') }
function Get-CachePlace([string]$path, [string[]]$worktrees, [string]$buildRoot, [string]$local = (Get-LocalData)) {
    if (-not $path -or -not [IO.Path]::IsPathRooted($path)) { return $null }
    $path = $path.TrimEnd('\')
    if ($path -match '(^|\\)\.\.?(\\|$)' -or $path.Contains('/')) { return $null }
    if ([IO.Path]::GetFullPath($path) -ne $path) { return $null }
    if ($local) {
        $maker = Join-Path $local.TrimEnd('\') 'NVIDIA'
        foreach ($name in $DriverCaches.Keys) {
            if ($path -ne (Join-Path $maker $name)) { continue }
            if ((Test-Linked $local) -or (Test-Linked $maker) -or (Test-Linked $path)) { return $null }
            return [pscustomobject]@{ Path = $path; Kind = 'driver'; Worktree = ''; Name = $DriverCaches[$name]; Apart = $true; Left = $false }
        }
    }
    foreach ($w in $worktrees) {
        $w = $w.TrimEnd('\')
        $rust = Join-Path $w 'rust'
        foreach ($shape in @(@('cache', 'shaders'), @('target', 'builds'))) {
            $base = Join-Path $rust $shape[0]
            if ($path -eq $base -or ($path.StartsWith($base + $CacheDeleting, 'OrdinalIgnoreCase') -and $path.Substring($base.Length + $CacheDeleting.Length) -match '^\d+$')) {
                if ((Test-Linked $w) -or (Test-Linked $rust) -or (Test-Linked $path)) { return $null }
                return [pscustomobject]@{ Path = $path; Kind = $shape[1]; Worktree = $w; Name = (Split-Path -Leaf $w); Apart = $false; Left = ($path -ne $base) }
            }
        }
    }
    if ($buildRoot) {
        $root = $buildRoot.TrimEnd('\')
        if ((Split-Path -Parent $path) -eq $root -and (Split-Path -Leaf $path) -match '^[^.\\][^\\]*$') {
            if ((Test-Linked $root) -or (Test-Linked $path)) { return $null }
            # (Who has a turn at work and who waits, not a cache: deleted, every session would start at once.)
            # (Nor the owner's overview: the plan as it stands, what was told it, its program.)
            if ((Split-Path -Leaf $path) -in 'turns', 'overview') { return $null }
            if ((Split-Path -Leaf $path) -eq 'sccache') { return [pscustomobject]@{ Path = $path; Kind = 'libraries'; Worktree = ''; Name = 'sccache'; Apart = $true; Left = $false } }
            return [pscustomobject]@{ Path = $path; Kind = 'builds'; Worktree = ''; Name = (Split-Path -Leaf $path); Apart = $true; Left = $false }
        }
    }
    return $null
}

# Every cache there is: the shapes of each worktree, and each folder of the build root.
function Get-CachePlaces([string[]]$worktrees, [string]$buildRoot, [string]$local = (Get-LocalData)) {
    $all = New-Object System.Collections.Generic.List[object]
    foreach ($w in $worktrees) {
        $rust = Join-Path $w 'rust'
        if (-not (Test-Path -LiteralPath $rust)) { continue }
        foreach ($d in @(Get-ChildItem -LiteralPath $rust -Directory -Force -ErrorAction SilentlyContinue | Where-Object { $_.Name -match '^(cache|target)(\.deleting-\d+)?$' })) {
            $p = Get-CachePlace $d.FullName $worktrees $buildRoot $local
            if ($p) { $all.Add($p) }
        }
    }
    if ($buildRoot -and (Test-Path -LiteralPath $buildRoot)) {
        foreach ($d in @(Get-ChildItem -LiteralPath $buildRoot -Directory -Force -ErrorAction SilentlyContinue)) {
            $p = Get-CachePlace $d.FullName $worktrees $buildRoot $local
            if ($p) { $all.Add($p) }
        }
    }
    foreach ($name in $(if ($local) { $DriverCaches.Keys | Sort-Object } else { @() })) {
        $dir = Join-Path $local "NVIDIA\$name"
        if (-not (Test-Path -LiteralPath $dir)) { continue }
        $p = Get-CachePlace $dir $worktrees $buildRoot $local
        if ($p) { $all.Add($p) }
    }
    return $all
}

# What a cache holds besides what is plainly cargo's or the shaders': none, or the names of the rest (a few). A git checkout says so.
$CargoFiles = '^(CACHEDIR\.TAG|\.rustc_info\.json|\.rustdoc_fingerprint\.json|\.cargo-(artifact-|build-)?lock|\.package-cache)$'
$CargoMade = '^\.(exe|pdb|d|rlib|rmeta|dll|lib|exp|wasm|so|a|dylib|json)$'
function Test-Profile([IO.DirectoryInfo]$d) {
    foreach ($inner in '.fingerprint', 'deps', 'build', 'incremental') { if (Test-Path -LiteralPath (Join-Path $d.FullName $inner)) { return $true } }
    return $false
}
function Get-CacheOther($place) {
    # (The driver's and the libraries': what is not their own is left there as they are emptied.)
    if ($OwnFiles.ContainsKey($place.Kind)) { return [pscustomobject]@{ Git = $false; Other = @() } }
    $other = New-Object System.Collections.Generic.List[string]
    $top = @(Get-ChildItem -LiteralPath $place.Path -Force -ErrorAction Stop)
    if (@($top | Where-Object { $_.Name -eq '.git' }).Count) { return [pscustomobject]@{ Git = $true; Other = @('.git') } }
    if ($place.Kind -eq 'shaders') {
        foreach ($e in $top) {
            if ($e.PSIsContainer -and $e.Name -eq 'dxil') {
                $odd = @(Get-ChildItem -LiteralPath $e.FullName -Force -ErrorAction Stop | Where-Object { $_.PSIsContainer -or ($_.Extension -notin '.dxil', '.hlsl' -and $_.Name -notmatch '^[0-9a-f]{16}\.\d+-ThreadId\d+\.part$') })
                foreach ($o in $odd) { $other.Add("dxil\$($o.Name)") }
            } elseif ($e.PSIsContainer -and $e.Name -eq 'worlds') {
                # (What stands on the worlds last opened, kept from one start to the next: rust/desk/src/stood.rs.)
                $odd = @(Get-ChildItem -LiteralPath $e.FullName -Force -ErrorAction Stop | Where-Object { $_.PSIsContainer -or $_.Name -notmatch '^[0-9a-f]{16}-(trees|lies|heights)(-\d+)+(\.\d+-ThreadId\d+\.part)?$' })
                foreach ($o in $odd) { $other.Add("worlds\$($o.Name)") }
            } elseif ($e.PSIsContainer -or $e.Name -ne 'took.txt') { $other.Add($e.Name) }
        }
        return [pscustomobject]@{ Git = $false; Other = $other.ToArray() }
    }
    # (Builds: a target's own, its profiles' folders, its targets' (wasm32-unknown-unknown), tmp, and dev.ps1's copies of the game.)
    $look = { param($dirs, $depth)
        foreach ($e in $dirs) {
            if (-not $e.PSIsContainer) {
                if ($e.Name -notmatch $CargoFiles) { $other.Add($e.Name) }
                continue
            }
            if ($e.Name -eq 'tmp') { continue }
            if ($e.Name -eq 'dev-run') {
                foreach ($f in @(Get-ChildItem -LiteralPath $e.FullName -Force -ErrorAction Stop)) {
                    # (Its two copies in turn, each in a folder of its own since 2026-12-23; those of before, side by side.)
                    if ($f.PSIsContainer -and $f.Name -match '^[01]$') {
                        foreach ($g in @(Get-ChildItem -LiteralPath $f.FullName -Force -ErrorAction Stop)) { if ($g.PSIsContainer -or $g.Name -notmatch '^\w+\.(exe|pdb)$') { $other.Add("dev-run\$($f.Name)\$($g.Name)") } }
                    } elseif ($f.PSIsContainer -or $f.Name -notmatch '^\w+-\d+\.(exe|pdb)$') { $other.Add("dev-run\$($f.Name)") }
                }
                continue
            }
            if (Test-Profile $e) {
                foreach ($f in @(Get-ChildItem -LiteralPath $e.FullName -File -Force -ErrorAction Stop)) {
                    if ($f.Name -notmatch $CargoFiles -and $f.Extension -notmatch $CargoMade) { $other.Add("$($e.Name)\$($f.Name)") }
                }
                continue
            }
            # (A folder apart may hold its target one deeper.)
            if ($depth -eq 0 -and $place.Apart -and $e.Name -eq 'target') { & $look @(Get-ChildItem -LiteralPath $e.FullName -Force -ErrorAction Stop) 0; continue }
            if ($depth -eq 0 -and $e.Name -match '^[a-z0-9_]+(-[a-z0-9_]+){2,3}$') { & $look @(Get-ChildItem -LiteralPath $e.FullName -Force -ErrorAction Stop) 1; continue }
            $other.Add($e.Name + '\')
        }
    }
    & $look $top 0
    return [pscustomobject]@{ Git = $false; Other = $other.ToArray() }
}

# What runs that holds it, as words, or '' when nothing does: a program run from inside it or told of it (a game, a tool, cargo or rustc: their
# command lines name their folders), a lock cargo holds in it, a dev runner of its worktree (it rebuilds on save) or its build under way.
# $procs: Win32_Process as Get-CimInstance gives them (ProcessId, Name, ExecutablePath, CommandLine).
function Get-CacheUse($place, $procs) {
    # (The driver's is in use while any program draws: its files say so one by one. But never while a session times something, as every start after
    # it is slower. A shell that only tells of such a copy is not one.)
    if ($place.Kind -eq 'driver') {
        foreach ($p in $procs) {
            if ($p.Name -match '^(powershell|pwsh|cmd|bash|sh|node|claude|git|conhost|WindowsTerminal)(\.exe)?$') { continue }
            if ([string]$p.CommandLine -match '--who="?([^"]*?),\s*timing\b') { return "in use: $($Matches[1] -replace '\s', ' ') is timing" }
        }
        return ''
    }
    # (The libraries' may go at any time: a build under way compiles what it no longer finds.)
    if ($place.Kind -eq 'libraries') { return '' }
    $inside = $place.Path + '\'
    $where = if ($place.Kind -eq 'shaders') { (Join-Path $place.Worktree 'rust') + '\' } else { $inside }
    foreach ($p in $procs) {
        $exe = [string]$p.ExecutablePath
        $line = [string]$p.CommandLine
        if ($exe -and $exe.StartsWith($where, 'OrdinalIgnoreCase')) { return "in use: $($p.Name) runs from it" }
        if ($line -and $line.IndexOf($place.Path, [StringComparison]::OrdinalIgnoreCase) -ge 0 -and $p.ProcessId -ne $PID) { return "in use: $($p.Name) works in it" }
        if ($place.Kind -eq 'shaders' -and $line -and $p.Name -match '^(desk|ascended|frames)' -and $line.IndexOf($place.Worktree, [StringComparison]::OrdinalIgnoreCase) -ge 0) { return "in use: $($p.Name) of its worktree" }
        # (A copy of the game run from elsewhere reads the shaders of the folder it was started in, which its line does not tell: any may be its.)
        if ($place.Kind -eq 'shaders' -and $p.Name -match '^(desk|ascended)' -and $exe -notmatch '\\rust\\target\\') { return "in use: perhaps by $($p.Name)" }
        if ($place.Worktree -and $line -match 'dev\.ps1' -and $line.IndexOf((Join-Path $place.Worktree 'rust\tools\dev.ps1'), [StringComparison]::OrdinalIgnoreCase) -ge 0) { return 'in use: its dev runner is open' }
    }
    if ($place.Kind -eq 'builds') {
        foreach ($lock in @(Get-CacheLocks $place.Path)) { if ([Builds.Disk]::Held($lock)) { return 'in use: cargo is building in it' } }
        if ($place.Worktree) {
            # (A runner stopped short leaves its word behind: believed for a quarter of an hour. Cargo's lock tells the rest.)
            foreach ($s in @(Get-ChildItem -LiteralPath (Join-Path $place.Worktree 'rust\out') -Filter 'dev-build*.txt' -Force -ErrorAction SilentlyContinue | Where-Object { $_.LastWriteTime -gt (Get-Date).AddMinutes(-15) })) {
                if ((Get-Content -LiteralPath $s.FullName -Raw -ErrorAction SilentlyContinue) -match 'building') { return 'in use: its dev runner is building' }
            }
        }
    }
    return ''
}
# Cargo's lock files, down to three folders deep (target\<profile>, target\<triple>\<profile>, <build>\target\<profile>).
function Get-CacheLocks([string]$dir, [int]$depth = 0) {
    foreach ($e in @(Get-ChildItem -LiteralPath $dir -Force -ErrorAction Stop)) {
        if ($e.PSIsContainer) {
            if ($depth -lt 3 -and ($e.Attributes -band [IO.FileAttributes]::ReparsePoint) -eq 0 -and $e.Name -notin 'deps', '.fingerprint', 'build', 'incremental') { Get-CacheLocks $e.FullName ($depth + 1) }
        } elseif ($e.Name -match '^\.cargo-(artifact-|build-)?lock$') { $e.FullName }
    }
}

# Whether git keeps any of it: in the worktree's index (a cache is ignored; a file kept there would be lost).
function Test-CacheTracked($place) {
    if (-not $place.Worktree) { return $false }
    $rel = $place.Path.Substring($place.Worktree.TrimEnd('\').Length + 1) -replace '\\', '/'
    # (Its stderr is an error of PowerShell's under Stop: let go here, and its exit code read. No answer is no leave to delete.)
    $ErrorActionPreference = 'Continue'
    $kept = @(git -C $place.Worktree --no-optional-locks ls-files -- $rel 2>$null)
    if ($LASTEXITCODE -ne 0) { throw "git does not answer for it: $($place.Path)" }
    return $kept.Count -gt 0
}

# Deleted, after every rule is looked at again: its place, git, what runs, and a rename that fails if anything holds a file of it. What it freed.
# ($running: what lists the programs running; the tests give their own. A listing that fails throws: nothing is deleted unseen.)
# The driver's goes only when it is asked by name (-Driver); it and the libraries' give what was freed, what a program holds and so was left (Builds.Emptied).
function Remove-Cache([string]$path, [string[]]$worktrees, [string]$buildRoot, [switch]$Other, [switch]$Driver, [string]$local = (Get-LocalData),
    [scriptblock]$Running = { Get-CimInstance Win32_Process -ErrorAction Stop }) {
    $place = Get-CachePlace $path $worktrees $buildRoot $local
    if (-not $place) { throw "not a cache's place: $path" }
    if (($place.Kind -eq 'driver') -ne [bool]$Driver) { throw "the graphics driver's goes only by itself: $path" }
    if (Test-CacheTracked $place) { throw "git keeps files in it: $path" }
    $held = Get-CacheOther $place
    if ($held.Git) { throw "a git checkout: $path" }
    if ($held.Other.Count -and -not $Other) { throw "it holds other files: $path" }
    if ($held.Other.Count -and [Builds.Disk]::HoldsGit($path)) { throw "a git checkout inside it: $path" }
    $procs = @(& $Running)
    if (-not $procs.Count) { throw "the programs running could not be listed: $path" }
    $use = Get-CacheUse $place $procs
    if ($use) { throw "$use`: $path" }
    if ($OwnFiles.ContainsKey($place.Kind)) { return [Builds.Disk]::Empty($path, $OwnFiles[$place.Kind]) }
    $away = $path
    if (-not $place.Left) {
        $away = $path + $CacheDeleting + [DateTime]::UtcNow.ToString('yyyyMMddHHmmss')
        # (Refused by Windows while a file in it is open: one more check that nothing holds it.)
        try { [IO.Directory]::Move($path, $away) } catch { throw "in use: a file in it is open ($($_.Exception.InnerException.Message)): $path" }
    }
    return [Builds.Disk]::Remove($away)
}

# Sizes as said: 630 MB, 26.8 GB.
function Get-CacheSize([long]$bytes) {
    $as = [Globalization.CultureInfo]::InvariantCulture
    if ($bytes -ge 1GB) { return ($bytes / 1GB).ToString('0.0', $as) + ' GB' }
    if ($bytes -ge 1MB) { return ($bytes / 1MB).ToString('0', $as) + ' MB' }
    return [Math]::Ceiling($bytes / 1KB).ToString('0', $as) + ' KB'
}

# Every worktree of the repository, as git has them.
function Get-CacheTrees([string]$repo) {
    $ErrorActionPreference = 'Continue'
    $all = @(git -C $repo --no-optional-locks worktree list --porcelain 2>$null)
    if ($LASTEXITCODE -ne 0) { throw 'git does not tell the worktrees' }
    return @($all | Where-Object { $_ -like 'worktree *' } | ForEach-Object { $_.Substring(9) -replace '/', '\' })
}

# The worktree the newest game is played from: the one on that branch, or, while git has it on none (a merge being looked at), the one so named; else ''.
function Get-CacheTrunk([string]$repo, [string]$branch) {
    $ErrorActionPreference = 'Continue'
    $all = @(git -C $repo --no-optional-locks worktree list --porcelain 2>$null)
    if ($LASTEXITCODE -ne 0) { throw 'git does not tell the worktrees' }
    $dir = ''; $named = ''
    foreach ($line in $all) {
        if ($line -like 'worktree *') { $dir = $line.Substring(9) -replace '/', '\'; if ((Split-Path -Leaf $dir) -eq $branch) { $named = $dir } }
        elseif ($line -eq "branch refs/heads/$branch") { return $dir }
    }
    return $named
}
# Whether it goes with all the others, or by its own button only: the driver's is every game's, the libraries every session's, what holds other files is
# no cache alone, and without the newest game's build that game does not start until it is built again in full (ticket 127; the owner, 2026-12-24: "Only the
# newest game": every other build goes, used of late or not). One of it left half deleted starts nothing: it goes.
function Test-NewestGame($r, [string]$trunk) { return [bool]($trunk -and $r.Kind -eq 'builds' -and -not $r.Left -and $r.Worktree -eq $trunk) }
function Test-WithAll($r, [string]$trunk) { return -not @($r.Other).Count -and $r.Kind -notin 'driver', 'libraries' -and -not (Test-NewestGame $r $trunk) }

# The caches looked at apart from the window that shows them: all listed first, then measured one by one on one core, then what uses them again every
# ten seconds, until $Shared.Stop. $Shared.Rows is the list; a row's Bytes is -1 until it is measured.
function Watch-Caches($Shared, [string]$repo, [string]$buildRoot, [string]$local = (Get-LocalData)) {
    [Threading.Thread]::CurrentThread.Priority = 'Lowest'
    $trees = Get-CacheTrees $repo
    $rows = @(Get-CachePlaces $trees $buildRoot $local | ForEach-Object {
            [pscustomobject]@{ Path = $_.Path; Kind = $_.Kind; Name = $_.Name; Worktree = $_.Worktree; Apart = $_.Apart; Left = $_.Left; Place = $_
                Git = $false; Other = @(); Use = 'looking...'; Bytes = [long]-1; Newest = [DateTime]::MinValue }
        })
    $used = {
        $procs = @(Get-CimInstance Win32_Process -ErrorAction Stop)
        foreach ($r in $rows) {
            if (-not (Test-Path -LiteralPath $r.Path)) { continue }
            # (What cannot be read is being changed: not offered.)
            try {
                $held = Get-CacheOther $r.Place
                $r.Git = $held.Git; $r.Other = $held.Other
                $r.Use = Get-CacheUse $r.Place $procs
            } catch { $r.Use = 'in use: it is changing' }
        }
    }
    $Shared.Rows = $rows
    & $used
    $last = Get-Date
    foreach ($r in $rows) {
        if ($Shared.Stop) { return }
        $m = [Builds.Disk]::Measure($r.Path)
        if ($Shared.Stop) { return }
        $r.Newest = $m.Newest; $r.Bytes = $m.Bytes
        if (((Get-Date) - $last).TotalSeconds -gt 10) { & $used; $last = Get-Date }
    }
    $Shared.Measured = $true
    while (-not $Shared.Stop) {
        Start-Sleep -Milliseconds 500
        if (((Get-Date) - $last).TotalSeconds -gt 10) { & $used; $last = Get-Date }
    }
}

# Those asked deleted, one after the other, apart from the window: $Shared.States says each one's (its path -> waiting, deleting, freed..., or why not).
# $asked: path -> '', 'other' (it may hold other files) or 'driver' (the graphics driver's, asked by itself).
function Clear-Caches($Shared, $asked, [string]$repo, [string]$buildRoot, [string]$local = (Get-LocalData)) {
    [Threading.Thread]::CurrentThread.Priority = 'BelowNormal'
    foreach ($path in @($asked.Keys)) {
        $Shared.States[$path] = 'deleting...'
        try {
            $gone = Remove-Cache $path (Get-CacheTrees $repo) $buildRoot -local $local -Other:($asked[$path] -eq 'other') -Driver:($asked[$path] -eq 'driver')
            $said = ''
            if ($gone -is [Builds.Emptied]) {
                $freed = $gone.Freed
                if ($gone.Left) { $said += ", $(Get-CacheSize $gone.Left) in use" }
                if ($gone.Others) { $said += ", $($gone.Others) not its own left" }
            } else { $freed = $gone }
            $Shared.Freed += $freed; $Shared.Count++
            $Shared.States[$path] = 'freed ' + (Get-CacheSize $freed) + $said
        } catch { $Shared.Refused++; $Shared.States[$path] = 'not deleted: ' + ($_.Exception.Message -replace [regex]::Escape(": $path"), '') }
    }
    $Shared.Done = $true
}
