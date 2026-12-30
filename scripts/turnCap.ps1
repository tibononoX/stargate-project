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
# It says as well what the turn is at, by the programs that run: `<-Ticket>.steps`, beside the turns, {steps: [{kind, from, marks: [[name, at], ...]}], now}, times in ms since it
# began (the owner, 2026-12-25: "to actually show the progression of the current thing being done"). A mark: a crate compiled, a program of tests over.
#   -Server  the compilers' server of the computer, which all the turns share, is held too: the real turns' alone, or a try would slow what they build
#   -Share   a file with the threads the turn may take now (scripts/turnShare.mjs), and -Jobs the name of the counter it hands them out by, to cargo and its compilers
#   -Still   so many seconds with next to nothing done by any of it; 0, never      -Long   so many seconds in all; 0, never
# (Not a group of Windows' own, a job object: Node ties what it starts to itself by one, and with another around it an open game was closed with its turn.)
param([int]$Of, [string]$Dir, [int]$Slow, [int]$Normal, [int]$Full, [string]$Also, [string]$Ticket, [int]$Still, [int]$Long, [string]$Share, [string]$Jobs, [switch]$Server)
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
    [DllImport("ntdll.dll")] static extern int NtQuerySystemInformation(int what, IntPtr into, int size, out int needs);
    // Whether any of it is ready for the processor at this moment, and has it or waits its turn for it: that one works, however little it gets. What hangs waits for something else.
    public static bool Wants(uint first) {
        int size = 1 << 20, needs;
        for (int tries = 0; tries < 5; tries++) {
            IntPtr all = Marshal.AllocHGlobal(size);
            try {
                int said = NtQuerySystemInformation(5, all, size, out needs);
                if (said == unchecked((int)0xC0000004)) { size = Math.Max(2 * size, needs + (1 << 16)); continue; }
                if (said != 0 || IntPtr.Size != 8) return false;
                // (A program and its threads after it, as Windows lays them on 64 bits: how far the next is, how many threads; its number at 0x50; the threads from 0x100, 0x50 each, the state at 0x44: ready, running, next, about to be ready.)
                for (long at = all.ToInt64(); ; ) {
                    int next = Marshal.ReadInt32(new IntPtr(at)), many = Marshal.ReadInt32(new IntPtr(at + 4));
                    uint id = (uint)Marshal.ReadInt64(new IntPtr(at + 0x50));
                    if (id != first && ours.ContainsKey(id) && !shared.Contains(id))
                        for (int k = 0; k < many; k++) { int state = Marshal.ReadInt32(new IntPtr(at + 0x100 + 0x50 * k + 0x44)); if (state == 1 || state == 2 || state == 3 || state == 7) return true; }
                    if (next == 0) return false;
                    at += next;
                }
            } finally { Marshal.FreeHGlobal(all); }
        }
        return false;
    }
    // Whether anything of it runs but its own program.
    public static bool Any(uint first) { foreach (uint id in ours.Keys) if (id != first && !shared.Contains(id)) return true; return false; }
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
    public static void Anew() { asked.Clear(); }
    // Adds those that carry the turn's ticket, whoever started them.
    static void Carry(List<Entry> all, Dictionary<uint, long> there) {
        if (mark == null || IntPtr.Size != 8) return;
        HashSet<uint> now = new HashSet<uint>();
        long time = DateTime.UtcNow.ToFileTimeUtc();
        foreach (Entry e in all) {
            now.Add(e.Id);
            // (Those of the compilers' server too: it hands each what the one who asked has, and so all our compilers come by it.)
            long made = ours.ContainsKey(e.Id) && (!shared.Contains(e.Id) || e.Name == "sccache.exe") ? 0 : Made(e.Id), was;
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
    // What a program was started with; null, it cannot be read, or not yet.
    static string Command(uint id) {
        IntPtr h = OpenProcess(0x1010, false, id);
        if (h == IntPtr.Zero || IntPtr.Size != 8) return null;
        try {
            IntPtr[] about = new IntPtr[6];
            int n;
            if (NtQueryInformationProcess(h, 0, about, 6 * IntPtr.Size, out n) != 0) return null;
            byte[] at = Read(h, about[1].ToInt64() + 0x20, 8);
            byte[] line = at == null ? null : Read(h, BitConverter.ToInt64(at, 0) + 0x70, 16);
            if (line == null) return null;
            int size = BitConverter.ToUInt16(line, 0);
            byte[] all = size == 0 ? null : Read(h, BitConverter.ToInt64(line, 8), size);
            return all == null ? null : System.Text.Encoding.Unicode.GetString(all);
        } finally { CloseHandle(h); }
    }
    class Step { public string Kind; public long From; public List<KeyValuePair<string, long>> Marks = new List<KeyValuePair<string, long>>(); }
    static readonly List<Step> steps = new List<Step>();
    // What each of the turn's programs is: "c" and a crate it compiles, "t" and a program of tests, "k" and what a cargo does, "g" the game; empty, nothing told.
    static readonly Dictionary<uint, string> what = new Dictionary<uint, string>();
    static readonly Dictionary<uint, long> met = new Dictionary<uint, long>();
    static Dictionary<uint, string> names = new Dictionary<uint, string>();
    static string last = "";
    static System.Text.RegularExpressions.Match In(string s, string what) { return System.Text.RegularExpressions.Regex.Match(s, what, System.Text.RegularExpressions.RegexOptions.IgnoreCase); }
    static string Told(string name, uint id) {
        // (One of the game's runs as test-<its crate>-<its name>.exe, tools/steady.cjs: till 2026-12-26 it was met by its hash alone, and 127 of 133 jobs with tests said "Building".)
        System.Text.RegularExpressions.Match test = In(name, @"^(?:test-([\w-]+)|([\w-]+)-[0-9a-f]{16})\.exe$");
        if (test.Success) return "t" + test.Groups[1].Value + test.Groups[2].Value;
        if (In(name, @"^(desk|ascended|stargate 3d)").Success) return "g";
        if (!In(name, "^(" + Rustc + @"|clippy-driver|sccache|cargo|node)\.exe$").Success) return "";
        string line = Command(id);
        if (line == null) return null;
        if (In(name, "^node").Success) return line.Contains("vitest") ? "tvitest" : "";
        if (In(name, "^cargo").Success) {
            System.Text.RegularExpressions.Match does = In(line, @"\s(check|clippy|build|b|test|t|run|r|bench)(\s|$)");
            return !does.Success ? "" : In(does.Groups[1].Value, "^c").Success ? "kcheck" : "kbuild";
        }
        System.Text.RegularExpressions.Match crate = In(line, @"--crate-name\s+(\w+)");
        if (!crate.Success || crate.Groups[1].Value.StartsWith("build_script") || crate.Groups[1].Value.StartsWith("___")) return "";
        return "c" + crate.Groups[1].Value + (In(line, @"\s--test(\s|$)").Success ? "+" : "");
    }
    // What the turn is at, `now` ms since it began, written in `file` when it has changed. After a look.
    public static void Steps(string file, long now) {
        foreach (uint id in new List<uint>(what.Keys)) {
            if (ours.ContainsKey(id)) continue;
            string was = what[id];
            what.Remove(id);
            met.Remove(id);
            Step at = steps.Count > 0 ? steps[steps.Count - 1] : null;
            if (at == null || was == "" || (was[0] == 't') != (at.Kind == "test") || (was[0] != 't' && was[0] != 'c') || at.Kind == "game") continue;
            // (Those that end together are one mark; so many are enough.)
            bool near = at.Marks.Count > 0 && now - at.Marks[at.Marks.Count - 1].Value < 500;
            if (!near && at.Marks.Count < 120) at.Marks.Add(new KeyValuePair<string, long>(was.Substring(1), now));
        }
        string crate = null, test = null, does = "build";
        bool game = false;
        // (Tests that go on beside a check or a build begun after them are no step of their own as the compiler rests.)
        foreach (uint id in ours.Keys) {
            string of, name;
            if (shared.Contains(id)) continue;
            if (!what.TryGetValue(id, out of)) {
                if (!names.TryGetValue(id, out name)) continue;
                of = Told(name, id);
                if (of == null) continue;
                what[id] = of;
                met[id] = now;
            }
            if (of == "") continue;
            if (of[0] == 'c') crate = of.Substring(1); else if (of[0] == 't') { if (steps.Count == 0 || steps[steps.Count - 1].Kind == "test" || met[id] >= steps[steps.Count - 1].From) test = of.Substring(1); } else if (of[0] == 'k') does = of.Substring(1); else game = true;
        }
        string kind = crate != null ? does : test != null ? "test" : game ? "game" : null;
        if (kind != null && (steps.Count == 0 || steps[steps.Count - 1].Kind != kind)) {
            if (steps.Count < 24) steps.Add(new Step { Kind = kind, From = steps.Count == 0 ? 0 : now });
        }
        if (steps.Count == 0) return;
        System.Text.StringBuilder s = new System.Text.StringBuilder("{\"steps\":[");
        foreach (Step one in steps) {
            if (one != steps[0]) s.Append(',');
            s.Append("{\"kind\":\"" + one.Kind + "\",\"from\":" + one.From + ",\"marks\":[");
            for (int k = 0; k < one.Marks.Count; k++) s.Append((k > 0 ? "," : "") + "[\"" + one.Marks[k].Key + "\"," + one.Marks[k].Value + "]");
            s.Append("]}");
        }
        s.Append("],\"now\":\"" + (crate ?? test ?? "") + "\"}");
        if (s.ToString() == last) return;
        System.IO.File.WriteAllText(file + ".new", s.ToString());
        if (System.IO.File.Exists(file)) System.IO.File.Replace(file + ".new", file, null); else System.IO.File.Move(file + ".new", file);
        last = s.ToString();
    }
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
    public static bool server;
    public static bool Came(long ours, long there, long made) { return made >= ours && (there == ours || there == 0 || made < there); }
    // What came of them since the last look. Those over are forgotten at once: Windows gives their numbers again, a build's by the hundred, and what those
    // others start is not the turn's.
    static void Follow() {
        List<Entry> all = All();
        names = new Dictionary<uint, string>();
        foreach (Entry e in all) names[e.Id] = e.Name;
        asks = false;
        // (The server that compiles a library met for the first time, for every worktree: no turn started it, their builds are what it works for.)
        foreach (Entry e in all) {
            if (e.Name != "sccache.exe") continue;
            // (One that a program of the turn started asks that server for it, and is the turn's own.)
            string by;
            if (ours.ContainsKey(e.Parent) && !shared.Contains(e.Parent) && names.TryGetValue(e.Parent, out by) && by != "sccache.exe") { asks = true; continue; }
            if (!server) continue;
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
    // The places to compile that the turn's cargo takes and gives back, one for each compiler beside its first (GNU make's "jobserver", a counter of Windows' by its name).
    static System.Threading.Semaphore jobs;
    static int given, owed, idle, may = 4;
    public static void Jobs(string name) { jobs = new System.Threading.Semaphore(0, 256, name); }
    // So many threads from now on. More are there at once; one taken away is waited for, in line with those who ask for one: a compiler at work goes on to its end.
    public static void Share(int threads) {
        int n = Math.Max(threads, 1) - 1;
        may = Math.Max(threads, 1);
        for (; given < n; given++) jobs.Release();
        for (; given > n; given--) {
            System.Threading.Interlocked.Increment(ref owed);
            System.Threading.Thread t = new System.Threading.Thread(delegate() { jobs.WaitOne(); System.Threading.Interlocked.Decrement(ref owed); }, 1 << 16);
            t.IsBackground = true;
            t.Start();
        }
    }
    // What each of its programs of tests was begun under, and those that step back.
    static readonly Dictionary<uint, int> born = new Dictionary<uint, int>();
    static readonly HashSet<uint> back = new HashSet<uint>();
    static int held = -1;
    // Those at work beyond what it may take now, others having begun since, let the others go first and have what they leave: cargo gives no place back while it has crates to compile (watched, 2026-12-29:
    // fourteen compilers still, a minute after the turn was left four), and a program of tests keeps the threads it began with, eight at most. Nothing stands idle for it. After a look.
    public static void StepBack(int cap) {
        if (cap != held) { back.Clear(); held = cap; }
        int compilers = 0;
        Dictionary<uint, bool> of = new Dictionary<uint, bool>();
        foreach (uint id in ours.Keys) {
            string name;
            if (shared.Contains(id) || !names.TryGetValue(id, out name)) continue;
            bool compiles = In(name, "^(" + Rustc + @"|clippy-driver)\.exe$").Success;
            if (!compiles && !In(name, @"^(test-.+|.+-[0-9a-f]{16})\.exe$").Success) continue;
            of[id] = compiles;
            if (compiles) compilers++;
            if (!born.ContainsKey(id)) born[id] = Math.Min(may, 8);
        }
        foreach (uint id in new List<uint>(born.Keys)) if (!of.ContainsKey(id)) { born.Remove(id); back.Remove(id); }
        foreach (KeyValuePair<uint, bool> one in of) {
            // (One more than that is one that ends as the next begins.)
            bool over = one.Value ? compilers > may + 1 : born[one.Key] > may;
            if (over == back.Contains(one.Key)) continue;
            Class(one.Key, over ? (cap > 0 ? 0x40u : 0x4000u) : (cap > 0 ? 0x4000u : 0x20u));
            if (over) back.Add(one.Key); else back.Remove(one.Key);
        }
    }
    // (Its tests' compilers have a name of their own: the turn they are run in would hold them too.)
    static readonly string Rustc = Environment.GetEnvironmentVariable("STARGATE_RUSTC") ?? "rustc";
    // (For its tests: whom it moved, as other programs may move them too.)
    static void Told(uint id, uint to) { string file = Environment.GetEnvironmentVariable("STARGATE_CAPLOG"); if (file != null) try { System.IO.File.AppendAllText(file, id + " " + to + "\n"); } catch { } }
    static void Class(uint id, uint to) {
        if (Made(id) != ours[id]) return;
        Told(id, to);
        IntPtr h = OpenProcess(0x1200, false, id);
        if (h == IntPtr.Zero) return;
        SetPriorityClass(h, to);
        CloseHandle(h);
    }
    // A compiler that was killed never gives its place back: with none at work for some looks, the counter is put right. After a look.
    public static void Whole() {
        foreach (uint id in ours.Keys) { string name; if (!shared.Contains(id) && names.TryGetValue(id, out name) && In(name, "^(cargo|" + Rustc + @"|clippy-driver)\.exe$").Success) { idle = 0; return; } }
        if (++idle < 5) return;
        if (owed > 0) { jobs.Release(); return; }
        while (jobs.WaitOne(0)) { }
        if (given > 0) jobs.Release(given);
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
    public static void LetGo(uint[] but) { foreach (uint id in back) if (ours.ContainsKey(id)) Class(id, 0x20u); foreach (uint id in ours.Keys) if (Array.IndexOf(but, id) < 0) Hold(id, ours[id], 0); }
}
'@
$turn = [Diagnostics.Process]::GetProcessById($Of)
[void]$turn.Handle
[Turns]::server = $Server
# (Next to no work, but it must come by the processor where that is full: ten seconds went by there before it looked again.)
(Get-Process -Id $PID).PriorityClass = 'AboveNormal'
if (-not [Turns]::Add($Of)) { throw 'no such turn' }
if ($Ticket) { [Turns]::Marked($Ticket, $Of) }
foreach ($id in ($Also -split ',' | Where-Object { $_ })) { [void][Turns]::Add([uint32]$id) }
if ($Jobs) { [Turns]::Jobs($Jobs) }
$threads = 0
$file = Join-Path $Dir 'mode.json'
$mode = ''
$worked = 0.0
$quiet = 0.0
$last = 0.0
$sure = 0
$wants = 0
$whole = [Diagnostics.Stopwatch]::StartNew()
for ($k = 0; -not $turn.HasExited; $k++) {
    if (Test-Path -LiteralPath $file) { try { $mode = (Get-Content -Raw -LiteralPath $file | ConvertFrom-Json).mode } catch { } } else { $mode = '' }
    $cap = switch ($mode) { 'slow' { $Slow } 'full' { $Full } default { $Normal } }
    $did = [Turns]::Look($Of, $cap)
    if ($Jobs) { try { $threads = [int][IO.File]::ReadAllText($Share) } catch { }; [Turns]::Share($threads); [Turns]::Whole(); [Turns]::StepBack($cap) }
    if ($k -eq 0) { if (-not $did) { throw 'not held' }; [Console]::Out.WriteLine('held'); [Console]::Out.Flush() }
    # (Where another reads it at that moment, it is written at the next look.)
    if ($Ticket) { try { [Turns]::Steps((Join-Path $Dir "$Ticket.steps"), $whole.ElapsedMilliseconds) } catch { } }
    # (Next to nothing: under 1.5 % of one thread. A hung program's own clock ticks on.)
    $worked += [Turns]::Worked($Of)
    # (By what was looked at, two seconds a look at most: where the computer is full this waits for its own turn, and that time says nothing of the others.)
    $at = $whole.Elapsed.TotalSeconds
    $quiet += [Math]::Min(2, $at - $last)
    $last = $at
    if ($worked -gt 0.15 + 0.015 * $quiet) { $worked = $quiet = 0.0; $sure = 0 }
    # (Before it is stopped every program is asked anew whether it is the turn's, and three more looks are had: one missed once, that works, would be stopped with
    # it. 2026-12-25, a test beside three heavy jobs.)
    if ($Still -and $quiet -ge $Still) { if ($sure -eq 0) { [Turns]::Anew(); $wants = 0 }; $sure++; if ([Turns]::Wants($Of)) { $wants++ } }
    # (Twice in those looks it was after the processor: it works, on a computer so full that it gets next to nothing of it. 2026-12-29, a test's program given 4 % of a thread. Once may be a hung one's clock.)
    if ($sure -and $wants -ge 2) { $worked = $quiet = 0.0; $sure = $wants = 0 }
    $why = if ($sure -gt 3) { 'still' } elseif ($Long -and $whole.Elapsed.TotalSeconds -ge $Long) { 'long' }
    # (Nothing left to stop: the turn has done, and is ending, which takes seconds on a full computer.)
    if ($why -and -not $turn.HasExited -and [Turns]::Any($Of)) {
        [IO.File]::WriteAllText((Join-Path $Dir "$Of.stopped"), $why)
        [Turns]::Stop($Of)
        $Still = $Long = 0
    }
    [void]$turn.WaitForExit(1000)
}
# (A reason written in the moment the turn ended is read by nobody: a later turn that Windows gives the same number would tell its session it was stopped.)
Remove-Item -LiteralPath (Join-Path $Dir "$Of.stopped") -Force -ErrorAction SilentlyContinue
# (What outlives its turn, a compiler's own server, is let go of; not a copy that stays open, which the turn that keeps it holds from now on.)
[Turns]::LetGo([uint32[]]@(Get-ChildItem -LiteralPath $Dir -Filter *.copy -ErrorAction SilentlyContinue | ForEach-Object { [uint32]$_.BaseName }))
