//! How much memory the game holds, for the developer's panel (the owner, 2026-12-21: "display vram and ram usage too like XX/XX"): its own in the
//! machine's, what of it is in memory now (its working set) over all the machine has; its own on the graphics card over the card's own memory
//! (DXGI's figures for the process, whatever speaks to the card: Direct3D 12 or Vulkan). Windows alone; elsewhere none.
#![allow(unsafe_code)]

/// Bytes: what is held, and of how much.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Held {
    pub ram: Option<[u64; 2]>,
    pub vram: Option<[u64; 2]>,
    /// What the system lets the game have of the card's now, others wanting it too.
    pub budget: Option<u64>,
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
        let (vram, budget) = self.vram().unzip();
        Held { ram: ram(), vram, budget }
    }
    #[cfg(windows)]
    fn vram(&self) -> Option<([u64; 2], u64)> {
        use windows::Win32::Graphics::Dxgi::{DXGI_MEMORY_SEGMENT_GROUP_LOCAL, DXGI_QUERY_VIDEO_MEMORY_INFO};
        let (a, own) = self.card.as_ref()?;
        let mut info = DXGI_QUERY_VIDEO_MEMORY_INFO::default();
        // SAFETY: a live adapter, and a place for its answer.
        unsafe { a.QueryVideoMemoryInfo(0, DXGI_MEMORY_SEGMENT_GROUP_LOCAL, &raw mut info) }.ok()?;
        Some(([info.CurrentUsage, *own], info.Budget))
    }
    #[cfg(not(windows))]
    fn vram(&self) -> Option<([u64; 2], u64)> {
        None
    }
}

/// How much memory of its own the card of that name has, bytes; none where nothing tells it.
pub fn own(card: &str) -> Option<u64> {
    #[cfg(windows)]
    return adapter(card).map(|a| a.1);
    #[cfg(not(windows))]
    {
        let _ = card;
        None
    }
}

/// The adapter whose name the card's begins with (`Card.name` has what it is spoken to by after it; the first if none), and its own memory, bytes.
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
            if card.starts_with(name.trim_end_matches('\0').trim()) {
                return Some(found);
            }
            first.get_or_insert(found);
        }
        first
    }
}

/// The game's working set and all the machine's memory, bytes.
fn ram() -> Option<[u64; 2]> {
    asked().map(|a| [a[0], a[1]])
}
/// The game's working set, all the machine's memory, what the game was promised of it (in memory now or not: what a small card has no room for is there too), and how much
/// more Windows can promise anybody: with none left a program ends. Bytes.
#[cfg(windows)]
fn asked() -> Option<[u64; 4]> {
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
        Some([own.WorkingSetSize as u64, all.ullTotalPhys, own.PagefileUsage as u64, all.ullAvailPageFile])
    }
}
#[cfg(not(windows))]
fn asked() -> Option<[u64; 4]> {
    None
}

fn gb(b: u64) -> f64 {
    b as f64 / (1u64 << 30) as f64
}
/// "3.2 / 8.0 GB".
pub fn told([held, of]: [u64; 2]) -> String {
    format!("{:.1} / {:.1} GB", gb(held), gb(of))
}
/// All of it in a line, for the order `held`: the card's as Windows has it, how much of it the game may have now; the computer's (`asked`).
pub fn in_words(card: &str) -> String {
    let held = Memory::default().held(card);
    let of_card = held.vram.zip(held.budget).map(|(v, b)| format!("the card's: {}, {:.1} GB allowed now", told(v), gb(b)));
    let own = asked().map(|[now, all, kept, left]| format!("the computer's: {} in use, {:.1} GB promised, {:.1} GB more to be had", told([now, all]), gb(kept), gb(left)));
    [of_card, own].into_iter().flatten().collect::<Vec<_>>().join("; ")
}

/// What the card's memory holds, by its names, the largest first, `most` of them: how many of each and MB; before them all of it, how much was taken of
/// the card for it, in how many blocks. No card that tells it (a page's), an error.
pub fn by_name(device: &wgpu::Device, most: usize) -> Result<String, String> {
    let all = device.generate_allocator_report().ok_or("this card does not tell what its memory holds")?;
    let mut names: std::collections::BTreeMap<&str, (usize, u64)> = std::collections::BTreeMap::new();
    for a in &all.allocations {
        let of = names.entry(&a.name).or_default();
        *of = (of.0 + 1, of.1 + a.size);
    }
    let mut names: Vec<_> = names.into_iter().collect();
    names.sort_by_key(|(_, (_, size))| std::cmp::Reverse(*size));
    let mb = |b: u64| b as f64 / f64::from(1 << 20);
    let mut out = format!("{:.0} MB held in {:.0} MB taken, {} blocks", mb(all.total_allocated_bytes), mb(all.total_reserved_bytes), all.blocks.len());
    for (name, (n, size)) in names.iter().take(most) {
        out += &format!("\n{:8.1} MB  {n:5}  {name}", mb(*size));
    }
    Ok(out)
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
            assert!(in_words("no such card").contains("the computer's: "));
        }
    }
}
