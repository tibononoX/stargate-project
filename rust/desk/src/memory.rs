//! How much memory the game holds, for the developer's panel (the owner, 2026-12-21: "display vram and ram usage too like XX/XX"): its own in the
//! machine's, what of it is in memory now (its working set) over all the machine has; its own on the graphics card over the card's own memory
//! (DXGI's figures for the process, whatever speaks to the card: Direct3D 12 or Vulkan). Windows alone; elsewhere none.
#![allow(unsafe_code)]

/// Bytes: what is held, and of how much.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub ram: Option<[u64; 2]>,
    pub vram: Option<[u64; 2]>,
}

/// The card's adapter as DXGI knows it, found once by its name.
#[derive(Default)]
pub struct Memory {
    #[cfg(windows)]
    card: Option<(windows::Win32::Graphics::Dxgi::IDXGIAdapter3, u64)>,
    looked: bool,
}

impl Memory {
    /// What is held now; `card`, the graphics card's name as wgpu gives it.
    pub fn held(&mut self, card: &str) -> Held {
        if !self.looked {
            self.looked = true;
            #[cfg(windows)]
            {
                self.card = adapter(card);
            }
        }
        let _ = card;
        Held { ram: ram(), vram: self.vram() }
    }
    #[cfg(windows)]
    fn vram(&self) -> Option<[u64; 2]> {
        use windows::Win32::Graphics::Dxgi::{DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO};
        let (a, own) = self.card.as_ref()?;
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        // SAFETY: a live adapter, and a place for its answer.
        unsafe { a.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &raw mut info) }.ok()?;
        Some([info.CurrentUsage, *own])
    }
    #[cfg(not(windows))]
    fn vram(&self) -> Option<[u64; 2]> {
        None
    }
}

/// The adapter whose name is the card's (the first if none is), and its own memory, bytes.
#[cfg(windows)]
fn adapter(card: &str) -> Option<(windows::Win32::Graphics::Dxgi::IDXGIAdapter3, u64)> {
    use windows::Win32::Graphics::Dxgi::{CreateDXGIFactory1, IDXGIAdapter3, IDXGIFactory1};
    use windows::core::Interface;
    // SAFETY: DXGI's own calls, each answer checked.
    unsafe {
        let factory: IDXGIFactory1 = CreateDXGIFactory1().ok()?;
        let mut first = None;
        for i in 0..16 {
            let Ok(a) = factory.EnumAdapters1(i) else { break };
            let Ok(d) = a.GetDesc1() else { continue };
            let name = String::from_utf16_lossy(&d.Description);
            let found = (a.cast::<IDXGIAdapter3>().ok()?, d.DedicatedVideoMemory as u64);
            if name.trim_end_matches('\0').trim() == card.trim() {
                return Some(found);
            }
            first.get_or_insert(found);
        }
        first
    }
}

/// The game's working set and all the machine's memory, bytes.
#[cfg(windows)]
fn ram() -> Option<[u64; 2]> {
    use windows_sys::Win32::System::ProcessStatus::{K32GetProcessMemoryInfo, PROCESS_MEMORY_COUNTERS};
    use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
    use windows_sys::Win32::System::Threading::GetCurrentProcess;
    let size = std::mem::size_of::<PROCESS_MEMORY_COUNTERS>() as u32;
    // SAFETY: plain structures, their sizes told.
    unsafe {
        let mut own: PROCESS_MEMORY_COUNTERS = std::mem::zeroed();
        own.cb = size;
        if K32GetProcessMemoryInfo(GetCurrentProcess(), &raw mut own, size) == 0 {
            return None;
        }
        let mut all: MEMORYSTATUSEX = std::mem::zeroed();
        all.dwLength = std::mem::size_of::<MEMORYSTATUSEX>() as u32;
        if GlobalMemoryStatusEx(&raw mut all) == 0 {
            return None;
        }
        Some([own.WorkingSetSize as u64, all.ullTotalPhys])
    }
}
#[cfg(not(windows))]
fn ram() -> Option<[u64; 2]> {
    None
}

/// "3.2 / 8.0 GB".
pub fn told([held, of]: [u64; 2]) -> String {
    let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
    format!("{:.1} / {:.1} GB", gb(held), gb(of))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_held_is_told_in_gigabytes() {
        assert_eq!(told([3_435_973_837, 8 << 30]), "3.2 / 8.0 GB");
        #[cfg(windows)]
        {
            let held = Memory::default().held("no such card");
            let [own, all] = held.ram.expect("this process's memory");
            assert!(own > 0 && own < all, "{own} of {all}");
        }
    }
}
