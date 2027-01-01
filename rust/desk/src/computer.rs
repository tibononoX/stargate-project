//! What the computer is, for a run's log (docs/systems/profiler.md): "slow on what?". Its kind alone: no name it was given, no number of its own.
#![allow(unsafe_code)] // (Windows' registry and its power, had by its own calls alone.)
use serde_json::{Value, json};
use winit::window::Window;

/// Windows' version (Wine's too, where that is what it is), the graphics cards it lists, the processor and its threads, the screens' number, the size and refresh of the one played on, whether it runs on its battery. (The
/// card and its driver are facts of every run; the memory is told with what is held of it.)
pub fn told(window: &Window) -> Value {
    let own = window.current_monitor();
    json!({
        "windows": wine().map_or_else(windows, |w| Some(format!("{}, by Wine {w}", windows().unwrap_or("Windows".into())))),
        "cards": cards(),
        "processor": processor(),
        "threads": std::thread::available_parallelism().map_or(0, usize::from),
        "screens": window.available_monitors().count(),
        "screen": own.as_ref().map(|m| [m.size().width, m.size().height]),
        "refresh": own.as_ref().and_then(winit::monitor::MonitorHandle::refresh_rate_millihertz).map(|r| (f64::from(r) / 100.0).round() / 10.0),
        "scale": window.scale_factor(),
        "battery": battery(),
    })
}

#[cfg(windows)]
mod asked {
    use windows_sys::Win32::System::Power::{GetSystemPowerStatus, SYSTEM_POWER_STATUS};
    use windows_sys::Win32::System::Registry::{HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, RRF_RT_REG_SZ, RegGetValueW};

    /// Which part of the registry: these two alone, always open, so that no key that is closed or was never one can be handed to Windows.
    #[derive(Clone, Copy)]
    pub enum Root {
        /// The computer's own.
        Machine,
        /// The player's, of Windows' user.
        User,
    }

    /// A text of Windows' registry; none: it is not there, or empty.
    pub fn registered(root: Root, key: &str, value: &str) -> Option<String> {
        let root = match root {
            Root::Machine => HKEY_LOCAL_MACHINE,
            Root::User => HKEY_CURRENT_USER,
        };
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (key, value) = (wide(key), wide(value));
        let mut buf = [0u16; 256];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: the root is one of Windows' own, always open; every pointer is to a live buffer of the size told; the key and the value end in 0.
        let status = unsafe { RegGetValueW(root, key.as_ptr(), value.as_ptr(), RRF_RT_REG_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &raw mut size) };
        if status != 0 {
            return None;
        }
        let n = (size as usize / 2).min(buf.len());
        let text = String::from_utf16_lossy(&buf[..n]).trim_end_matches('\0').trim().to_string();
        (!text.is_empty()).then_some(text)
    }
    pub fn battery() -> Option<bool> {
        let mut now = SYSTEM_POWER_STATUS::default();
        // SAFETY: a place for its answer.
        let known = unsafe { GetSystemPowerStatus(&raw mut now) } != 0;
        // (1: plugged in; 0: not; anything else: not known.)
        known.then_some(now.ACLineStatus).filter(|a| *a <= 1).map(|a| a == 0)
    }
}
#[cfg(windows)]
use asked::battery;
#[cfg(windows)]
pub use asked::{Root, registered};

/// Wine's version, where Windows is that: on Linux, by Proton too.
#[cfg(windows)]
pub fn wine() -> Option<String> {
    use std::ffi::{CStr, c_char, c_void};
    #[link(name = "kernel32")]
    unsafe extern "system" {
        fn GetModuleHandleA(name: *const c_char) -> *mut c_void;
        fn GetProcAddress(of: *mut c_void, name: *const c_char) -> *const c_void;
    }
    // SAFETY: both names end in 0; a call only Wine's own ntdll has, of that form, whose text stays for good.
    unsafe {
        let own = GetProcAddress(GetModuleHandleA(c"ntdll.dll".as_ptr()), c"wine_get_version".as_ptr());
        if own.is_null() {
            return None;
        }
        let version = std::mem::transmute::<*const c_void, unsafe extern "C" fn() -> *const c_char>(own)();
        (!version.is_null()).then(|| CStr::from_ptr(version).to_string_lossy().into_owned())
    }
}
#[cfg(not(windows))]
pub fn wine() -> Option<String> {
    None
}
/// The graphics cards Windows lists, usable by the game or not: `NVIDIA GeForce RTX 2070, 8 GB`.
#[cfg(windows)]
pub fn cards() -> Vec<String> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIFactory1};
    // SAFETY: DXGI's own calls, each answer checked.
    unsafe {
        let Ok(factory) = CreateDXGIFactory1::<IDXGIFactory1>() else { return Vec::new() };
        let all = (0..16).map_while(|i| factory.EnumAdapters1(i).ok()).filter_map(|a| a.GetDesc1().ok());
        all.map(|d| format!("{}, {:.0} GB", String::from_utf16_lossy(&d.Description).trim_end_matches('\0').trim(), d.DedicatedVideoMemory as f64 / (1u64 << 30) as f64)).collect()
    }
}
#[cfg(not(windows))]
pub fn cards() -> Vec<String> {
    Vec::new()
}

/// `10.0.19045, 22H2`.
#[cfg(windows)]
fn windows() -> Option<String> {
    let of = |value: &str| registered(Root::Machine, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", value);
    // (Windows 11 calls itself 10 there: its build's number, over 22000, tells them apart.)
    let build = of("CurrentBuildNumber")?;
    let name = if build.parse::<u32>().is_ok_and(|b| b >= 22_000) { 11 } else { 10 };
    Some(format!("Windows {name}, build {build}{}", of("DisplayVersion").map_or(String::new(), |v| format!(", {v}"))))
}
#[cfg(windows)]
fn processor() -> Option<String> {
    registered(Root::Machine, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
}
#[cfg(not(windows))]
fn windows() -> Option<String> {
    None
}
#[cfg(not(windows))]
fn processor() -> Option<String> {
    None
}
#[cfg(not(windows))]
fn battery() -> Option<bool> {
    None
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    #[test]
    fn windows_and_the_processor_are_known() {
        assert!(windows().is_some_and(|w| w.starts_with("Windows 1") && w.contains("build")), "{:?}", windows());
        assert!(processor().is_some_and(|p| p.len() > 4), "{:?}", processor());
        assert!(wine().is_none() && cards().iter().all(|c| c.ends_with(" GB") && c.len() > 8), "{:?}", cards());
        assert_eq!(registered(Root::Machine, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "no such value"), None);
    }
}
