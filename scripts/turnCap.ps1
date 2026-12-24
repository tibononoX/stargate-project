# What Windows alone can do for the turns: hold all that a turn runs to so many of the processor's threads, the last ones, and let the owner's own programs, which
# have the others to themselves, go first. How many goes by the mode they picked in their overview (scripts/turnLoad.mjs, MODES; mode.json, beside the turns),
# looked at every second, so that what already runs is held too, and let go of again. scripts/turn.mjs starts one of these beside each turn that runs, which
# ends with it; it says "held" once the turn is, before its command is started: whatever is started is held as what started it.
#   -Of      the turn's program: it, and all that comes of it      -Also   copies of the game it keeps open, by their numbers
#   -Ticket  its ticket's name, which all that it starts has in its environment (STARGATE_TICKETS, with those of the turns it runs in): so what was started by a program over between two looks is known as well (Git Bash
#            starts most of what it runs so: on 2026-12-24 four turns that worked were lost sight of, and stopped as hung)
#   -Slow, -Normal, -Full   the shares of the processor, percent; 0, all of it
# It also stops what the turn runs where that hangs (the owner, 2026-12-24: "Prevent sessions from having hanging stuff like this"): the turn then ends, and its
# session is told by that. The reason goes in <-Of>.stopped, beside the turns.
#   -Still   so many seconds with next to nothing done by any of it; 0, never      -Long   so many seconds in all; 0, never
# (Not a group of Windows' own, a job object: Node ties what it starts to itself by one, and with another around it an open game was closed with its turn.)
param([int]$Of, [string]$Dir, [int]$Slow, [int]$Normal, [int]$Full, [string]$Also, [string]$Ticket, [int]$Still, [int]$Long)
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
    [DllImport("kernel32.dll")] static extern bool TerminateProcess(IntPtr h, uint code);
    // Those that are the turn's, by their numbers, and when each was made: a number is given again once its program is over.
    static readonly Dictionary<uint, long> ours = new Dictionary<uint, long>();
    // Those of them that work for the other turns too, never stopped: the compilers' server, and what it starts.
    static readonly HashSet<uint> shared = new HashSet<uint>();
    // Whether the turn waits for that server now: only then is its work the turn's.
    static bool asks;
    // What each had used of the processor at the last look, in tenths of a microsecond.
    static readonly Dictionary<uint, long> used = new Dictionary<uint, long>();
    // What all of them used since the last look, seconds; not the turn's own program, which only waits.
    public static double Worked(uint first) {
        long sum = 0;
        foreach (uint id in ours.Keys) {
            if (id == first) continue;
            IntPtr h = OpenProcess(0x1000, false, id);
            if (h == IntPtr.Zero) continue;
            long a, b, kernel, user, was;
            if (GetProcessTimes(h, out a, out b, out kernel, out user)) {
                used.TryGetValue(id, out was);
                if (asks || !shared.Contains(id)) sum += Math.Max(0, kernel + user - was);
                used[id] = kernel + user;
            }
            CloseHandle(h);
        }
        return sum / 1e7;
    }
    // Ends all that the turn runs, not its own program: that one tells the session.
    public static void Stop(uint first) {
        for (int k = 0; k < 3; k++) {
            Follow();
            foreach (uint id in new List<uint>(ours.Keys)) {
                if (id == first || shared.Contains(id) || Made(id) != ours[id]) continue;
                IntPtr h = OpenProcess(0x1, false, id);
                if (h != IntPtr.Zero) { TerminateProcess(h, 124); CloseHandle(h); }
            }
            System.Threading.Thread.Sleep(200);
        }
    }
    [DllImport("kernel32.dll")] static extern bool ReadProcessMemory(IntPtr h, IntPtr at, byte[] into, IntPtr size, out IntPtr read);
    [DllImport("ntdll.dll")] static extern int NtQueryInformationProcess(IntPtr h, int what, IntPtr[] into, int size, out int read);
    static byte[] Read(IntPtr h, long at, int size) {
        byte[] into = new byte[size];
        IntPtr read;
        return ReadProcessMemory(h, new IntPtr(at), into, new IntPtr(size), out read) ? into : null;
    }
    // Whether a program's environment holds `mark`; null, it cannot be read, or not yet. (Its block, by the addresses Windows keeps in 64 bits.)
    public static bool? Has(uint id, byte[] mark) {
        IntPtr h = OpenProcess(0x1010, false, id);
        if (h == IntPtr.Zero) return null;
        try {
            IntPtr[] about = new IntPtr[6];
            int n;
            if (NtQueryInformationProcess(h, 0, about, 6 * IntPtr.Size, out n) != 0) return null;
            byte[] at = Read(h, about[1].ToInt64() + 0x20, 8);
            if (at == null) return null;
            long told = BitConverter.ToInt64(at, 0);
            byte[] where = Read(h, told + 0x80, 8), size = Read(h, told + 0x3F0, 8);
            if (where == null || size == null) return null;
            long many = BitConverter.ToInt64(size, 0);
            if (many <= 0 || many > 1 << 20) return null;
            byte[] all = Read(h, BitConverter.ToInt64(where, 0), (int)many);
            if (all == null) return null;
            return System.Text.Encoding.Unicode.GetString(all).Contains(System.Text.Encoding.Unicode.GetString(mark));
        } finally { CloseHandle(h); }
    }
    static byte[] mark;
    static long began;
    public static void Marked(string ticket, uint first) { mark = System.Text.Encoding.Unicode.GetBytes(";" + ticket + ";"); began = Made(first); }
    // Those looked at, and when each was made: none is asked twice.
    static readonly Dictionary<uint, long> asked = new Dictionary<uint, long>();
    // Adds those that carry the turn's ticket, whoever started them.
    static void Carry(List<Entry> all, Dictionary<uint, long> there) {
        if (mark == null || IntPtr.Size != 8) return;
        HashSet<uint> now = new HashSet<uint>();
        long time = DateTime.UtcNow.ToFileTimeUtc();
        foreach (Entry e in all) {
            now.Add(e.Id);
            long made = ours.ContainsKey(e.Id) ? 0 : Made(e.Id), was;
            if (made < began || made == 0 || (asked.TryGetValue(e.Id, out was) && was == made)) continue;
            bool? has = Has(e.Id, mark);
            // (One just made may have none yet: looked at again for a few seconds.)
            if (has != null || time - made > 5 * 10000000L) asked[e.Id] = made;
            if (has == true) { ours[e.Id] = there[e.Id] = made; used.Remove(e.Id); shared.Remove(e.Id); }
        }
        foreach (uint id in new List<uint>(asked.Keys)) if (!now.Contains(id)) asked.Remove(id);
    }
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
        Dictionary<uint, string> names = new Dictionary<uint, string>();
        foreach (Entry e in all) names[e.Id] = e.Name;
        asks = false;
        // (The server that compiles a library met for the first time, for every worktree: no turn started it, their builds are what it works for.)
        foreach (Entry e in all) {
            if (e.Name != "sccache.exe") continue;
            // (One that a program of the turn started asks that server for it, and is the turn's own.)
            string by;
            if (ours.ContainsKey(e.Parent) && !shared.Contains(e.Parent) && names.TryGetValue(e.Parent, out by) && by != "sccache.exe") { asks = true; continue; }
            if (!ours.ContainsKey(e.Id)) Add(e.Id);
            shared.Add(e.Id);
        }
        Dictionary<uint, long> there = new Dictionary<uint, long>();
        foreach (Entry e in all) if (ours.ContainsKey(e.Id)) there[e.Id] = Made(e.Id);
        for (bool more = true; more;) {
            more = false;
            foreach (Entry e in all) {
                long parent;
                if (ours.ContainsKey(e.Id) || !ours.TryGetValue(e.Parent, out parent)) continue;
                long made = Made(e.Id), now;
                if (!there.TryGetValue(e.Parent, out now)) now = 0;
                if (made != 0 && Came(parent, now, made)) { ours[e.Id] = there[e.Id] = made; more = true; used.Remove(e.Id); if (shared.Contains(e.Parent)) shared.Add(e.Id); else shared.Remove(e.Id); }
            }
        }
        Carry(all, there);
        foreach (uint id in new List<uint>(ours.Keys)) { long now; if (!there.TryGetValue(id, out now) || (now != 0 && now != ours[id])) { ours.Remove(id); shared.Remove(id); used.Remove(id); } }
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
if ($Ticket) { [Turns]::Marked($Ticket, $Of) }
foreach ($id in ($Also -split ',' | Where-Object { $_ })) { [void][Turns]::Add([uint32]$id) }
$file = Join-Path $Dir 'mode.json'
$mode = ''
$worked = 0.0
$quiet = [Diagnostics.Stopwatch]::StartNew()
$whole = [Diagnostics.Stopwatch]::StartNew()
for ($k = 0; -not $turn.HasExited; $k++) {
    if (Test-Path -LiteralPath $file) { try { $mode = (Get-Content -Raw -LiteralPath $file | ConvertFrom-Json).mode } catch { } } else { $mode = '' }
    $share = switch ($mode) { 'slow' { $Slow } 'full' { $Full } default { $Normal } }
    $did = [Turns]::Look($Of, $share)
    if ($k -eq 0) { if (-not $did) { throw 'not held' }; [Console]::Out.WriteLine('held'); [Console]::Out.Flush() }
    # (Next to nothing: under 1.5 % of one thread. A hung program's own clock ticks on.)
    $worked += [Turns]::Worked($Of)
    if ($worked -gt 0.15 + 0.015 * $quiet.Elapsed.TotalSeconds) { $worked = 0; $quiet.Restart() }
    $why = if ($Still -and $quiet.Elapsed.TotalSeconds -ge $Still) { 'still' } elseif ($Long -and $whole.Elapsed.TotalSeconds -ge $Long) { 'long' }
    if ($why) {
        [IO.File]::WriteAllText((Join-Path $Dir "$Of.stopped"), $why)
        [Turns]::Stop($Of)
        $Still = $Long = 0
    }
    [void]$turn.WaitForExit(1000)
}
# (What outlives its turn, a compiler's own server, is let go of; not a copy that stays open, which the turn that keeps it holds from now on.)
[Turns]::LetGo([uint32[]]@(Get-ChildItem -LiteralPath $Dir -Filter *.copy -ErrorAction SilentlyContinue | ForEach-Object { [uint32]$_.BaseName }))
