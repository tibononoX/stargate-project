//! What the player's own keys are called: a W is Z on a French keyboard, at the same place.
#![allow(unsafe_code)] // (Windows' own keyboard, read by its calls alone.)

/// What is written on the player's own letters' and signs' keys, by the keys' places (`ui::controls::CAPPED`), as Windows has their keyboard now: a French one's W is a Z.
#[cfg(windows)]
pub fn caps() -> Vec<(&'static str, char)> {
    use windows_sys::Win32::UI::Input::KeyboardAndMouse::{GetKeyboardLayout, MAPVK_VK_TO_CHAR, MAPVK_VSC_TO_VK_EX, MapVirtualKeyExW};
    // (Each one's scan code, in that list's order.)
    const SCANS: [u32; 37] = [
        0x1e, 0x30, 0x2e, 0x20, 0x12, 0x21, 0x22, 0x23, 0x17, 0x24, 0x25, 0x26, 0x32, 0x31, 0x18, 0x19, 0x10, 0x13, 0x1f, 0x14, 0x16, 0x2f, 0x11, 0x2d, 0x15, 0x2c, 0x33, 0x34, 0x27, 0x28,
        0x35, 0x2b, 0x1a, 0x1b, 0x0c, 0x0d, 0x29,
    ];
    // SAFETY: both only read the keyboard this thread has.
    let of = |scan: u32| unsafe {
        let layout = GetKeyboardLayout(0);
        MapVirtualKeyExW(MapVirtualKeyExW(scan, MAPVK_VSC_TO_VK_EX, layout), MAPVK_VK_TO_CHAR, layout)
    };
    // (A dead key's, an accent's own, has its highest bit set.)
    let written = |scan: u32| char::from_u32(of(scan) & 0x7fff_ffff).filter(|c| !c.is_control() && !c.is_whitespace());
    ui::controls::CAPPED.into_iter().zip(SCANS).filter_map(|(at, scan)| Some((at, written(scan)?))).collect()
}
#[cfg(not(windows))]
pub fn caps() -> Vec<(&'static str, char)> {
    Vec::new()
}

#[cfg(all(test, windows))]
mod tests {
    use super::*;

    /// Every letter's key has a cap, whichever keyboard this is, and no two the same.
    #[test]
    fn the_keys_are_named_as_they_are_written() {
        let mut letters: Vec<char> = caps().into_iter().filter(|(at, _)| at.starts_with("Key")).map(|c| c.1).collect();
        let all = letters.len();
        letters.sort_unstable();
        letters.dedup();
        assert!(all == 26 && letters.len() == 26, "{letters:?}");
    }
}
