//! What the computer is, for a run's log (docs/systems/profiler.md): "slow on what?". Its kind alone: no name it was given, no number of its own.
#![allow(unsafe_code)] // (Windows' registry and its power, had by its own calls alone.)
use serde_json::{Value, json};
use winit::window::Window;

/// Windows' version, the processor and its threads, the screens' number, the size and refresh of the one played on, whether it runs on its battery. (The
/// card and its driver are facts of every run; the memory is told with what is held of it.)
pub fn told(window: &Window) -> Value {
    let own = window.current_monitor();
    json!({
        "windows": windows(),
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
    pub use windows_sys::Win32::System::Registry::{HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE};
    use windows_sys::Win32::System::Registry::{RRF_RT_REG_SZ, RegGetValueW};

    /// A text of Windows' registry; none: it is not there, or empty.
    pub fn registered(root: HKEY, key: &str, value: &str) -> Option<String> {
        let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
        let (key, value) = (wide(key), wide(value));
        let mut buf = [0u16; 256];
        let mut size = (buf.len() * 2) as u32;
        // SAFETY: every pointer is to a live buffer of the size told; the key and the value end in 0.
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
pub use asked::{HKEY_CURRENT_USER, registered};
#[cfg(windows)]
use asked::{HKEY_LOCAL_MACHINE, battery};

/// `10.0.19045, 22H2`.
#[cfg(windows)]
fn windows() -> Option<String> {
    let of = |value: &str| registered(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", value);
    // (Windows 11 calls itself 10 there: its build's number, over 22000, tells them apart.)
    let build = of("CurrentBuildNumber")?;
    let name = if build.parse::<u32>().is_ok_and(|b| b >= 22_000) { 11 } else { 10 };
    Some(format!("Windows {name}, build {build}{}", of("DisplayVersion").map_or(String::new(), |v| format!(", {v}"))))
}
#[cfg(windows)]
fn processor() -> Option<String> {
    registered(HKEY_LOCAL_MACHINE, r"HARDWARE\DESCRIPTION\System\CentralProcessor\0", "ProcessorNameString")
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
        assert_eq!(registered(HKEY_LOCAL_MACHINE, r"SOFTWARE\Microsoft\Windows NT\CurrentVersion", "no such value"), None);
    }
}
