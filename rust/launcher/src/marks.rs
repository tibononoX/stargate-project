//! What Windows is told of the game, for this user alone: a shortcut in the Start menu, one on the desktop if they want it, a line among the apps
//! installed, which removes it. Nothing here asks for an administrator's rights.
#![allow(unsafe_code)] // (Windows' own calls.)
use std::path::{Path, PathBuf};

use windows::Win32::Foundation::{ERROR_SUCCESS, HWND};
use windows::Win32::Storage::FileSystem::GetDiskFreeSpaceExW;
use windows::Win32::System::Com::{CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED, CoCreateInstance, CoInitializeEx, CoTaskMemFree, IPersistFile};
use windows::Win32::System::Registry::{HKEY_CURRENT_USER, REG_DWORD, REG_SZ, RRF_RT_REG_SZ, RegDeleteTreeW, RegGetValueW, RegSetKeyValueW};
use windows::Win32::UI::Shell::{
    FOLDERID_Desktop, FOLDERID_Programs, FOS_FORCEFILESYSTEM, FOS_PATHMUSTEXIST, FOS_PICKFOLDERS, FileOpenDialog, IFileOpenDialog, IShellItem, IShellLinkW, KF_FLAG_DEFAULT,
    SHCreateItemFromParsingName, SHGetKnownFolderPath, SIGDN_FILESYSPATH, ShellExecuteW, ShellLink,
};
use windows::Win32::UI::WindowsAndMessaging::{FindWindowW, IDYES, MB_DEFBUTTON2, MB_ICONERROR, MB_ICONQUESTION, MB_OK, MB_YESNO, MessageBoxW, SW_RESTORE, SW_SHOWNORMAL, SetForegroundWindow, ShowWindow};
use windows::core::{GUID, HSTRING, Interface, PCWSTR, w};

use crate::home::Home;

pub const TITLE: &str = "Stargate Galaxy Launcher";
const NAME: &str = "Stargate Galaxy";
const APPS: &str = r"Software\Microsoft\Windows\CurrentVersion\Uninstall\Stargate Galaxy";

fn known(which: &GUID) -> Option<PathBuf> {
    // SAFETY: the text Windows gives is read before it is let go of, once.
    unsafe {
        let text = SHGetKnownFolderPath(which, KF_FLAG_DEFAULT, None).ok()?;
        let path = text.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(text.0.cast()));
        path
    }
}
fn links() -> [Option<PathBuf>; 2] {
    [&FOLDERID_Programs, &FOLDERID_Desktop].map(|f| known(f).map(|d| d.join(format!("{NAME}.lnk"))))
}
/// A shortcut to a program, its picture the program's own.
pub fn link(at: &Path, to: &Path) -> Result<(), String> {
    let text = |p: &Path| HSTRING::from(p.as_os_str());
    // SAFETY: the texts outlive the calls; the objects are let go of as they are left.
    unsafe {
        // (Begun already on this thread: said, and no fault.)
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let done = || -> windows::core::Result<()> {
            let l: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            l.SetPath(&text(to))?;
            l.SetWorkingDirectory(&text(to.parent().unwrap_or(to)))?;
            l.SetIconLocation(&text(to), 0)?;
            l.SetDescription(w!("Stargate Galaxy"))?;
            l.cast::<IPersistFile>()?.Save(&text(at), true)
        };
        done().map_err(|e| e.message())
    }
}
/// All of it said; the desktop's shortcut only if `desktop`. The first that couldn't be.
pub fn set(home: &Home, desktop: bool) -> Result<(), String> {
    let to = home.launcher();
    let [menu, table] = links();
    link(&menu.ok_or("no Start menu was found")?, &to)?;
    if desktop && let Some(t) = table {
        // (Windows may let nothing be written there: the game has its place in the Start menu all the same.)
        link(&t, &to).ok();
    }
    let exe = to.display().to_string();
    for (name, value) in [("DisplayName", NAME.to_string()), ("DisplayIcon", exe.clone()), ("InstallLocation", home.0.display().to_string()), ("UninstallString", format!("\"{exe}\" --remove"))] {
        let wide: Vec<u16> = value.encode_utf16().chain([0]).collect();
        told(name, REG_SZ.0, wide.as_ptr().cast(), wide.len() * 2)?;
    }
    for name in ["NoModify", "NoRepair"] {
        told(name, REG_DWORD.0, (&raw const ONE).cast(), 4)?;
    }
    Ok(())
}
static ONE: u32 = 1;
fn told(name: &str, kind: u32, value: *const std::ffi::c_void, long: usize) -> Result<(), String> {
    // SAFETY: `value` is of a thing of so many bytes that outlives the call.
    let r = unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, &HSTRING::from(APPS), &HSTRING::from(name), kind, Some(value), long as u32) };
    if r == ERROR_SUCCESS { Ok(()) } else { Err(format!("Windows' list of apps refused it ({})", r.0)) }
}
pub fn unset() {
    links().into_iter().flatten().for_each(|l| _ = std::fs::remove_file(l));
    // SAFETY: the text outlives the call; only what `set` made is under it.
    let _ = unsafe { RegDeleteTreeW(HKEY_CURRENT_USER, &HSTRING::from(APPS)) };
}

/// Where Windows was told that the launcher is.
pub fn place() -> Option<PathBuf> {
    let mut text = [0u16; 1024];
    let mut long = size_of_val(&text) as u32;
    // SAFETY: `text` is as long as `long` says, and outlives the call.
    let r = unsafe { RegGetValueW(HKEY_CURRENT_USER, &HSTRING::from(APPS), w!("InstallLocation"), RRF_RT_REG_SZ, None, Some(text.as_mut_ptr().cast()), Some(&mut long)) };
    let end = text.iter().position(|c| *c == 0)?;
    (r == ERROR_SUCCESS && end > 0).then(|| PathBuf::from(String::from_utf16_lossy(&text[..end])))
}
/// Whether there is a shortcut on the desktop.
pub fn desktop() -> bool {
    links()[1].as_ref().is_some_and(|l| l.exists())
}
/// A folder picked in Windows' own window, over the launcher's (`over`), begun where it is now; it holds the thread till then.
pub fn picked(title: &str, now: &Path, over: isize) -> Option<PathBuf> {
    let from = now.ancestors().find(|d| d.is_dir())?;
    // SAFETY: the texts outlive the calls; the objects are let go of as they are left, the text Windows gives once it is read.
    unsafe {
        let _ = CoInitializeEx(None, COINIT_APARTMENTTHREADED);
        let window: IFileOpenDialog = CoCreateInstance(&FileOpenDialog, None, CLSCTX_INPROC_SERVER).ok()?;
        window.SetOptions(window.GetOptions().ok()? | FOS_PICKFOLDERS | FOS_FORCEFILESYSTEM | FOS_PATHMUSTEXIST).ok()?;
        window.SetTitle(&HSTRING::from(title)).ok()?;
        if let Ok(at) = SHCreateItemFromParsingName::<_, _, IShellItem>(&HSTRING::from(from.as_os_str()), None) {
            window.SetFolder(&at).ok();
        }
        window.Show(Some(HWND(over as *mut _))).ok()?;
        let text = window.GetResult().ok()?.GetDisplayName(SIGDN_FILESYSPATH).ok()?;
        let path = text.to_string().ok().map(PathBuf::from);
        CoTaskMemFree(Some(text.0.cast()));
        path
    }
}

/// How much is free for this user on the disk of a folder that is there, bytes.
pub fn free(folder: &Path) -> Option<u64> {
    let mut free = 0;
    // SAFETY: `free` outlives the call.
    unsafe { GetDiskFreeSpaceExW(&HSTRING::from(folder.as_os_str()), Some(&mut free), None, None) }.ok()?;
    Some(free)
}
/// A folder of ours shown in Windows' own window.
pub fn show(folder: &Path) {
    // SAFETY: the texts outlive the call.
    unsafe { ShellExecuteW(None, w!("explore"), &HSTRING::from(folder.as_os_str()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
}
/// A page of the site opened in the player's own browser.
pub fn goes(address: &str) {
    // SAFETY: the texts outlive the call.
    unsafe { ShellExecuteW(None, w!("open"), &HSTRING::from(address), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
}
/// The launcher already open brought to the front.
pub fn front() {
    // SAFETY: plain calls on a window that may be gone meanwhile: they then do nothing.
    unsafe {
        if let Ok(w) = FindWindowW(PCWSTR::null(), &HSTRING::from(TITLE)) {
            let _ = ShowWindow(w, SW_RESTORE);
            let _ = SetForegroundWindow(w);
        }
    }
}
/// A word before there is a window, or after.
pub fn said(text: &str) {
    // SAFETY: the texts outlive the call; it is of no window.
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(NAME), MB_OK | MB_ICONERROR) };
}
pub fn sure(text: &str) -> bool {
    // SAFETY: the same.
    unsafe { MessageBoxW(None, &HSTRING::from(text), &HSTRING::from(NAME), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES }
}

/// Whether the game can run on this processor: it is built for those of 2013 and after (x86-64-v3), and elsewhere stops before a word.
pub fn able() -> bool {
    use std::arch::is_x86_feature_detected as has;
    has!("avx2") && has!("bmi1") && has!("bmi2") && has!("fma") && has!("f16c") && has!("lzcnt") && has!("movbe")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_shortcut_is_written_where_it_is_told() {
        let dir = std::env::temp_dir().join(format!("stargate-link-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("a folder");
        let at = dir.join("a.lnk");
        link(&at, &dir.join("no such program.exe")).expect("a shortcut");
        // (Every shortcut begins by the length of its head, 76.)
        assert_eq!(std::fs::read(&at).expect("written")[..4], [0x4c, 0, 0, 0]);
        std::fs::remove_dir_all(&dir).expect("cleared");
    }
    #[test]
    fn there_is_room_somewhere() {
        assert!(free(&std::env::temp_dir()).is_some_and(|f| f > 0));
    }
}
