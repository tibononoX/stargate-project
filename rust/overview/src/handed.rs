//! What the owner hands the window for a ticket: words, files or a picture from the clipboard, and a file chosen from the disk.
use std::io::Cursor;
use std::path::{Path, PathBuf};

use winsafe::prelude::*;
use winsafe::{self as w, co};

use crate::clock::DAY;
use crate::read::machine;

#[derive(Debug, PartialEq)]
pub enum Held {
    Files(Vec<PathBuf>),
    Words(String),
    /// A picture, as Windows holds it.
    Picture(Vec<u8>),
    Nothing,
}

/// What the clipboard holds: files first, then words (a copied text can carry a picture of itself), then a picture.
pub fn held() -> Held {
    let Ok(clip) = w::HWND::NULL.OpenClipboard() else { return Held::Nothing };
    let of = |format| clip.GetClipboardData(format).ok();
    if let Some(files) = of(co::CF::HDROP).map(|b| dropped(&b)).filter(|f| !f.is_empty()) {
        return Held::Files(files);
    }
    if let Some(words) = of(co::CF::UNICODETEXT) {
        return Held::Words(wide(&words).replace("\r\n", "\n"));
    }
    of(co::CF::DIB).map_or(Held::Nothing, Held::Picture)
}
pub fn copy(words: &str) {
    let Some(clip) = machine::mine().and_then(|h| h.OpenClipboard().ok()) else { return };
    let bytes: Vec<u8> = words.replace('\n', "\r\n").encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect();
    if clip.EmptyClipboard().is_ok() {
        clip.SetClipboardData(co::CF::UNICODETEXT, &bytes).ok();
    }
}

/// Windows' letters, up to their end.
fn wide(bytes: &[u8]) -> String {
    let letters: Vec<u16> = bytes.chunks_exact(2).map(|b| u16::from_le_bytes([b[0], b[1]])).take_while(|c| *c != 0).collect();
    String::from_utf16_lossy(&letters)
}
/// The files of a list as Windows hands it: where the names begin, then each, an empty one last.
fn dropped(bytes: &[u8]) -> Vec<PathBuf> {
    let from = bytes.first_chunk::<4>().map_or(usize::MAX, |b| u32::from_le_bytes(*b) as usize);
    // (Letters of two bytes, as every Windows since 2000 says.)
    let (Some(mut rest), Some(1..)) = (bytes.get(from..), bytes.get(16)) else { return Vec::new() };
    let mut out = Vec::new();
    loop {
        let name = wide(rest);
        if name.is_empty() {
            return out;
        }
        rest = rest.get(2 * (name.encode_utf16().count() + 1)..).unwrap_or_default();
        out.push(PathBuf::from(name));
    }
}

/// A picture from the clipboard, written in `dir` as a file to be copied beside its ticket.
pub fn picture(bytes: &[u8], dir: &Path, at: i64) -> Option<PathBuf> {
    let read = image::codecs::bmp::BmpDecoder::new_without_file_header(Cursor::new(bytes)).ok()?;
    // (What Windows leaves for how clear each point is says nothing, or nothing true.)
    let picture = image::DynamicImage::from_decoder(read).ok()?.to_rgb8();
    std::fs::create_dir_all(dir).ok()?;
    let file = dir.join(format!("picture-{at}.png"));
    picture.save(&file).ok()?;
    Some(file)
}
/// Those of tickets never written, a day old, go.
pub fn sweep(dir: &Path, now: i64) {
    for e in std::fs::read_dir(dir).into_iter().flatten().flatten() {
        if crate::read::mark(&e.path()).is_some_and(|m| now - m.0 > DAY) {
            std::fs::remove_file(e.path()).ok();
        }
    }
}

/// A file chosen in Windows' own window; it holds the thread till then.
pub fn chosen() -> Option<PathBuf> {
    let _com = w::CoInitializeEx(co::COINIT::APARTMENTTHREADED | co::COINIT::DISABLE_OLE1DDE).ok()?;
    let window = w::CoCreateInstance::<w::IFileOpenDialog>(&co::CLSID::FileOpenDialog, None::<&w::IUnknown>, co::CLSCTX::INPROC_SERVER).ok()?;
    window.SetOptions(window.GetOptions().ok()? | co::FOS::FORCEFILESYSTEM | co::FOS::FILEMUSTEXIST).ok()?;
    if !window.Show(&machine::mine().unwrap_or(w::HWND::NULL)).ok()? {
        return None;
    }
    window.GetResult().ok()?.GetDisplayName(co::SIGDN::FILESYSPATH).ok().map(PathBuf::from)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_files_copied_are_read_as_windows_lists_them() {
        let mut bytes = vec![0; 20];
        (bytes[0], bytes[16]) = (20, 1);
        for name in [r"C:\a b\é.png", r"C:\run.mp4", ""] {
            bytes.extend(name.encode_utf16().chain([0]).flat_map(u16::to_le_bytes));
        }
        assert_eq!(dropped(&bytes), [PathBuf::from(r"C:\a b\é.png"), PathBuf::from(r"C:\run.mp4")]);
        assert!(dropped(&[]).is_empty() && dropped(&[9; 30]).is_empty());
    }

    #[test]
    fn a_picture_copied_becomes_a_file_with_its_colours() {
        // (Two points across, one down, four bytes each, blue first; how clear they are said to be, nothing.)
        let mut bytes: Vec<u8> = Vec::new();
        for v in [40u32, 2, 1, 1 | 32 << 16, 0, 8, 0, 0, 0, 0] {
            bytes.extend(v.to_le_bytes());
        }
        bytes.extend([10, 20, 200, 0, 250, 0, 0, 0]);
        let dir = std::env::temp_dir().join(format!("overview-picture-{}", std::process::id()));
        let file = picture(&bytes, &dir, 7).expect("written");
        let read = image::open(&file).expect("read").to_rgb8();
        std::fs::remove_dir_all(&dir).ok();
        assert_eq!((read.dimensions(), read.get_pixel(0, 0).0, read.get_pixel(1, 0).0), ((2, 1), [200, 20, 10], [0, 0, 250]));
    }
}
