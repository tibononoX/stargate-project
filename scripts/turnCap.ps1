# What Windows alone can do for the turns: hold all that a turn runs to so many of the processor's threads, the last ones, and let the owner's own programs, which
# have the others to themselves, go first. How many goes by the mode they picked in their overview (scripts/turnLoad.mjs, MODES; mode.json, beside the turns),
# looked at every second, so that what already runs is held too, and let go of again. scripts/turn.mjs starts one of these beside each turn that runs, which
# ends with it; it says "held" once the turn is, before its command is started: whatever is started is held as what started it.
#   -Of      the turn's program: it, and all that comes of it, whatever became of those between      -Also   copies of the game it keeps open, by their numbers
#   -Slow, -Normal, -Full   the shares of the processor, percent; 0, all of it
# (Not a group of Windows' own, a job object: Node ties what it starts to itself by one, and with another around it an open game was closed with its turn.)
param([int]$Of, [string]$Dir, [int]$Slow, [int]$Normal, [int]$Full, [string]$Also)
$ErrorActionPreference = 'Stop'
Add-Type -TypeDefinition @'
using System;
using System.Collections.Generic;
using System.Runtime.InteropServices;
public static class Turns {
    [StructLayout(LayoutKind.Sequential, CharSet = CharSet.Unicode)] struct Entry {
        public uint Size, Used, Id; public IntPtr Heap; public uint Module, Threads, Parent; public int Priority; public uint Flags;
        [MarshalAs(UnmanagedType.ByValTStr, SizeConst = 260)] public string Name;
    }
    [DllImport("kernel32.dll")] static extern IntPtr CreateToolhelp32Snapshot(uint flags, uint id);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool Process32FirstW(IntPtr all, ref Entry e);
    [DllImport("kernel32.dll", CharSet = CharSet.Unicode)] static extern bool Process32NextW(IntPtr all, ref Entry e);
    [DllImport("kernel32.dll")] static extern IntPtr OpenProcess(uint access, bool inherit, uint id);
    [DllImport("kernel32.dll")] static extern bool CloseHandle(IntPtr h);
    [DllImport("kernel32.dll")] static extern bool GetProcessTimes(IntPtr h, out long made, out long ended, out long kernel, out long user);
    [DllImport("kernel32.dll")] static extern bool GetProcessAffinityMask(IntPtr h, out UIntPtr own, out UIntPtr all);
    [DllImport("kernel32.dll")] static extern bool SetProcessAffinityMask(IntPtr h, UIntPtr own);
    [DllImport("kernel32.dll")] static extern bool SetPriorityClass(IntPtr h, uint c);
    // Those that are the turn's, by their numbers, and when each was made: a number is given again once its program is over.
    static readonly Dictionary<uint, long> ours = new Dictionary<uint, long>();
    static long Made(uint id) {
        IntPtr h = OpenProcess(0x1000, false, id);
        if (h == IntPtr.Zero) return 0;
        long made, b, c, d;
        bool ok = GetProcessTimes(h, out made, out b, out c, out d);
        CloseHandle(h);
        return ok ? made : 0;
    }
    public static bool Add(uint id) { long made = Made(id); if (made != 0) ours[id] = made; return made != 0; }
    static List<Entry> All() {
        List<Entry> list = new List<Entry>();
        IntPtr all = CreateToolhelp32Snapshot(2, 0);
        Entry e = new Entry(); e.Size = (uint)Marshal.SizeOf(typeof(Entry));
        for (bool more = Process32FirstW(all, ref e); more; more = Process32NextW(all, ref e)) list.Add(e);
        CloseHandle(all);
        return list;
    }
    // Whether one made at `made`, whose parent had the number that was given to the turn's own at `ours`, came of that one: not where another has the
    // number since (`there`, when that one was made; 0, nobody).
    public static bool Came(long ours, long there, long made) { return made >= ours && (there == ours || there == 0 || made < there); }
    // What came of them since the last look. Those over are forgotten at once: Windows gives their numbers again, a build's by the hundred, and what those
    // others start is not the turn's.
    static void Follow() {
        List<Entry> all = All();
        // (The server that compiles a library met for the first time, for every worktree: no turn started it, their builds are what it works for.)
        foreach (Entry e in all) if (e.Name == "sccache.exe" && !ours.ContainsKey(e.Id)) Add(e.Id);
        Dictionary<uint, long> there = new Dictionary<uint, long>();
        foreach (Entry e in all) if (ours.ContainsKey(e.Id)) there[e.Id] = Made(e.Id);
        for (bool more = true; more;) {
            more = false;
            foreach (Entry e in all) {
                long parent;
                if (ours.ContainsKey(e.Id) || !ours.TryGetValue(e.Parent, out parent)) continue;
                long made = Made(e.Id), now;
                if (!there.TryGetValue(e.Parent, out now)) now = 0;
                if (made != 0 && Came(parent, now, made)) { ours[e.Id] = there[e.Id] = made; more = true; }
            }
        }
        foreach (uint id in new List<uint>(ours.Keys)) { long now; if (!there.TryGetValue(id, out now) || (now != 0 && now != ours[id])) ours.Remove(id); }
    }
    // Holds them to `share` percent of the threads, the last ones; 0, all of them.
    static bool Hold(uint id, long made, int share) {
        if (Made(id) != made) return false;
        IntPtr h = OpenProcess(0x1200, false, id);
        if (h == IntPtr.Zero) return false;
        UIntPtr own, all;
        bool ok = GetProcessAffinityMask(h, out own, out all);
        int n = Environment.ProcessorCount;
        int some = share <= 0 ? n : Math.Max(1, (int)Math.Round(n * share / 100.0));
        ulong want = all.ToUInt64();
        for (int k = 0; k < n - some; k++) want &= ~(1UL << k);
        if (ok && own.ToUInt64() != want) ok = SetProcessAffinityMask(h, new UIntPtr(want)) && SetPriorityClass(h, share > 0 ? 0x4000u : 0x20u);
        CloseHandle(h);
        return ok;
    }
    public static bool Look(uint first, int share) {
        Follow();
        bool ok = false;
        foreach (uint id in new List<uint>(ours.Keys)) { bool did = Hold(id, ours[id], share); if (id == first) ok = did; }
        return ok;
    }
    public static void LetGo(uint[] but) { foreach (uint id in ours.Keys) if (Array.IndexOf(but, id) < 0) Hold(id, ours[id], 0); }
}
'@
$turn = [Diagnostics.Process]::GetProcessById($Of)
[void]$turn.Handle
if (-not [Turns]::Add($Of)) { throw 'no such turn' }
foreach ($id in ($Also -split ',' | Where-Object { $_ })) { [void][Turns]::Add([uint32]$id) }
$file = Join-Path $Dir 'mode.json'
$mode = ''
for ($k = 0; -not $turn.HasExited; $k++) {
    if (Test-Path -LiteralPath $file) { try { $mode = (Get-Content -Raw -LiteralPath $file | ConvertFrom-Json).mode } catch { } } else { $mode = '' }
    $share = switch ($mode) { 'slow' { $Slow } 'full' { $Full } default { $Normal } }
    $did = [Turns]::Look($Of, $share)
    if ($k -eq 0) { if (-not $did) { throw 'not held' }; [Console]::Out.WriteLine('held'); [Console]::Out.Flush() }
    [void]$turn.WaitForExit(1000)
}
# (What outlives its turn, a compiler's own server, is let go of; not a copy that stays open, which the turn that keeps it holds from now on.)
[Turns]::LetGo([uint32[]]@(Get-ChildItem -LiteralPath $Dir -Filter *.copy -ErrorAction SilentlyContinue | ForEach-Object { [uint32]$_.BaseName }))
