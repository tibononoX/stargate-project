//! The computer: what is left on its disks, the copies of the game open; and whether this window is seen at all.
use winsafe::prelude::Handle;
use winsafe::{self as w, co};

use crate::clock::{Clock, MINUTE, now};

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Disk {
    pub name: char,
    /// GB, whole: it is said so, and a file written changes nothing shown.
    pub free: u64,
    pub whole: u64,
}
/// A game or a tool open: its program's name, the folder it was built in.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Open {
    pub name: String,
    pub path: String,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Machine {
    pub disks: Vec<Disk>,
    pub open: Vec<Open>,
}

pub fn clock() -> Clock {
    let t = w::GetLocalTime();
    let here = crate::clock::stamp(&format!("{:04}-{:02}-{:02}T{:02}:{:02}:{:02}", t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond)).unwrap_or(0);
    // (To the quarter of an hour: the two were not read at the same instant.)
    let quarter = 15 * MINUTE;
    Clock { ahead: ((here - now()) as f64 / quarter as f64).round() as i64 * quarter }
}

/// The game's copies and its tools', by their programs' names (`desk-0.exe`, a runner's).
const PROGRAMS: [(&str, &str); 3] = [("desk", "The game"), ("ascended", "The Ascended Editor"), ("frames", "Frame tiles")];

pub fn read() -> Machine {
    Machine { disks: ['C', 'F'].into_iter().filter_map(disk).collect(), open: open().unwrap_or_default() }
}
fn disk(name: char) -> Option<Disk> {
    const GB: u64 = 1 << 30;
    let (mut free, mut whole) = (0, 0);
    w::GetDiskFreeSpaceEx(Some(&format!("{name}:\\")), Some(&mut free), Some(&mut whole), None).ok()?;
    Some(Disk { name, free: free / GB, whole: whole / GB })
}
fn open() -> w::SysResult<Vec<Open>> {
    let mut all = w::HPROCESSLIST::CreateToolhelp32Snapshot(co::TH32CS::SNAPPROCESS, None)?;
    let mut out = Vec::new();
    for p in all.iter_processes() {
        let p = p?;
        let exe = p.szExeFile().to_lowercase();
        let Some((_, name)) = PROGRAMS.iter().find(|(n, _)| exe.strip_prefix(n).is_some_and(|rest| rest == ".exe" || rest.starts_with('-'))) else { continue };
        let path = path_of(p.th32ProcessID);
        // (A test of the crate, or what builds it, is not the program.)
        if !path.contains("/deps/") && !path.contains("/build/") {
            out.push(Open { name: (*name).to_string(), path });
        }
    }
    Ok(out)
}

/// What the processor has done since the computer started: its time idle, and in all.
pub fn processor() -> Option<[u64; 2]> {
    let of = |t: w::FILETIME| u64::from(t.dwHighDateTime) << 32 | u64::from(t.dwLowDateTime);
    // (Windows counts the idle time in the kernel's too.)
    w::GetSystemTimes().ok().map(|(idle, kernel, user)| [of(idle), of(kernel) + of(user)])
}
/// Its memory, bytes: taken, and in all.
pub fn memory() -> [u64; 2] {
    w::GlobalMemoryStatusEx().map_or([0; 2], |m| [m.ullTotalPhys - m.ullAvailPhys, m.ullTotalPhys])
}

/// Where the program of a process lies.
fn path_of(process: u32) -> String {
    let path = w::HPROCESS::OpenProcess(co::PROCESS::QUERY_LIMITED_INFORMATION, false, process).and_then(|h| h.QueryFullProcessImageName(co::PROCESS_NAME::WIN32));
    path.unwrap_or_default().replace('\\', "/")
}

/// Brings to the front the window that is the one meant, by its title and where its program lies; whether there is one.
pub fn front(is: impl Fn(&str, &str) -> bool) -> bool {
    let mut found = None;
    let _ = w::EnumWindows(|h: w::HWND| {
        if h.IsWindowVisible() && is(&h.GetWindowText().unwrap_or_default(), &path_of(h.GetWindowThreadProcessId().1)) {
            found = Some(h);
        }
        found.is_none()
    });
    let Some(h) = found else { return false };
    if h.IsIconic() {
        h.ShowWindow(co::SW::RESTORE);
    }
    h.SetForegroundWindow();
    true
}

/// This program's own window.
pub fn mine() -> Option<w::HWND> {
    let me = w::GetCurrentProcessId();
    let mut mine = None;
    // (An error is the listing ended as soon as ours is found.)
    let _ = w::EnumWindows(|h: w::HWND| {
        if h.IsWindowVisible() && h.GetWindowThreadProcessId().1 == me {
            mine = Some(h);
        }
        mine.is_none()
    });
    mine
}

/// Whether the window is put away, on the taskbar.
pub fn away() -> bool {
    mine().is_some_and(|h| h.IsIconic())
}
pub fn put_away() {
    if let Some(h) = mine() {
        h.ShowWindow(co::SW::MINIMIZE);
    }
}

/// The window's corners cut by `cut` pixels, what is behind it seen there; none cut, whole.
pub fn cut_corners(size: Option<[i32; 2]>, cut: i32) -> w::SysResult<()> {
    let Some(h) = mine() else { return Ok(()) };
    let Some([width, height]) = size else { return h.SetWindowRgn(&w::HRGN::NULL, true) };
    let row = |inset: i32, top: i32, bottom: i32| w::HRGN::CreateRectRgn(w::RECT { left: inset, top, right: width - inset, bottom });
    let mut whole = row(0, cut, height - cut)?;
    for k in 0..cut {
        for one in [row(cut - k, k, k + 1)?, row(cut - k, height - k - 1, height - k)?] {
            whole.CombineRgn(&whole, &one, co::RGN::OR)?;
        }
    }
    // (Windows keeps the shape it is given: it is not ours to let go.)
    h.SetWindowRgn(&whole.leak(), true)
}

/// Whether any of this program's window is seen: not put away, and not wholly under others.
pub fn seen() -> bool {
    let Some(h) = mine() else { return true };
    if h.IsIconic() {
        return false;
    }
    let Ok(r) = h.GetWindowRect() else { return true };
    const ACROSS: i32 = 6;
    const DOWN: i32 = 4;
    (0..ACROSS * DOWN).any(|k| {
        let (i, j) = (k % ACROSS, k / ACROSS);
        let at = w::POINT { x: r.left + (r.right - r.left) * (2 * i + 1) / (2 * ACROSS), y: r.top + (r.bottom - r.top) * (2 * j + 1) / (2 * DOWN) };
        w::HWND::WindowFromPoint(at).is_some_and(|o| o.GetAncestor(co::GA::ROOT).is_some_and(|o| o == h))
    })
}
