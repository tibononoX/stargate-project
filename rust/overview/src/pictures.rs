//! The pictures of tickets and of what came into the game, small, and the one opened large: each read by a thread once it is first to be drawn, at the size it is drawn at, and let go with its ticket.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::{ColorImage, TextureHandle, TextureOptions};

/// A picture, and the most pixels across and down it is drawn in; whether it fills them, what is over cut off its foot or its sides.
pub type Wanted = (PathBuf, [u32; 2], bool);

/// Wider than this it is one opened large, pixels: held only while it is shown.
const LARGE: u32 = 800;

#[derive(Clone)]
enum Held {
    Asked,
    /// It is no picture we can read.
    Cannot,
    Is(TextureHandle),
}

/// One that fills its place, at one size at a time: another asked for is read once the last asked has come, and till then this one stands for it.
#[derive(Clone, Default)]
struct Filled {
    is: Option<([u32; 2], TextureHandle)>,
    asked: Option<[u32; 2]>,
    cannot: bool,
}

#[derive(Clone, Default)]
pub struct Pictures {
    held: HashMap<Wanted, Held>,
    filled: HashMap<PathBuf, Filled>,
    /// Those to read, taken by the window.
    pub wanted: Vec<Wanted>,
}
impl Pictures {
    /// The picture, once it has been read; asked for the first time.
    pub fn of(&mut self, path: &Path, most: [u32; 2]) -> Option<TextureHandle> {
        self.held((path.to_path_buf(), most, false))
    }
    /// The same for one that fills its place, at another size until it has been read at this one.
    pub fn filled(&mut self, path: &Path, all: [u32; 2]) -> Option<TextureHandle> {
        let f = self.filled.entry(path.to_path_buf()).or_default();
        if f.asked.is_none() && !f.cannot && f.is.as_ref().is_none_or(|i| i.0 != all) {
            f.asked = Some(all);
            self.wanted.push((path.to_path_buf(), all, true));
        }
        f.is.as_ref().map(|i| i.1.clone())
    }
    fn held(&mut self, one: Wanted) -> Option<TextureHandle> {
        if let Some(held) = self.held.get(&one) {
            return if let Held::Is(t) = held { Some(t.clone()) } else { None };
        }
        self.wanted.push(one.clone());
        self.held.insert(one, Held::Asked);
        None
    }
    pub fn cannot(&self, path: &Path, most: [u32; 2]) -> bool {
        matches!(self.held.get(&(path.to_path_buf(), most, false)), Some(Held::Cannot))
    }
    /// This one alone is held large.
    pub fn one_large(&mut self, path: &Path, most: [u32; 2]) {
        self.held.retain(|(p, m, _), _| m[0] < LARGE || (p == path && *m == most));
    }
    /// None is.
    pub fn none_large(&mut self) {
        self.held.retain(|(_, m, _), _| m[0] < LARGE);
    }
    /// None fills its place: what showed them is left.
    pub fn none_filled(&mut self) {
        self.filled.clear();
    }
    pub fn come(&mut self, ctx: &egui::Context, one: Wanted, picture: Option<ColorImage>) {
        let made = picture.map(|p| ctx.load_texture(one.0.to_string_lossy(), p, TextureOptions::NEAREST));
        // (Not if its ticket, or its page, was left meanwhile.)
        if one.2 {
            if let Some(f) = self.filled.get_mut(&one.0).filter(|f| f.asked == Some(one.1)) {
                (f.asked, f.cannot) = (None, made.is_none());
                f.is = made.map(|t| (one.1, t)).or(f.is.take());
            }
        } else if let Some(held) = self.held.get_mut(&one) {
            *held = made.map_or(Held::Cannot, Held::Is);
        }
    }
}

/// Read and made small; none, if it is no picture we can read.
pub fn read((path, most, fills): &Wanted) -> Option<ColorImage> {
    let picture = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?;
    if *fills {
        // (Its middle across, its top down: a sheet of several has its first there.)
        let (w, h) = (most[0].max(1), most[1].max(1));
        let by = (w as f32 / picture.width() as f32).max(h as f32 / picture.height() as f32);
        let [wide, high] = [picture.width(), picture.height()].map(|v| (v as f32 * by).ceil() as u32);
        let whole = picture.resize_exact(wide.max(w), high.max(h), image::imageops::FilterType::Triangle);
        let cut = whole.crop_imm((whole.width() - w) / 2, 0, w, h).to_rgba8();
        return Some(ColorImage::from_rgba_unmultiplied([w as usize, h as usize], &cut));
    }
    let small = if picture.width() > most[0] || picture.height() > most[1] { picture.thumbnail(most[0], most[1]) } else { picture };
    let rgba = small.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A window being made larger asks for each picture at one size at a time, and shows the one it has meanwhile.
    #[test]
    fn a_picture_that_fills_its_place_is_read_at_one_size_at_a_time() {
        let (ctx, mut all, file) = (egui::Context::default(), Pictures::default(), Path::new("a.jpg"));
        let come = |all: &mut Pictures| {
            let one = all.wanted.remove(0);
            let picture = ColorImage::filled(one.1.map(|v| v as usize), egui::Color32::WHITE);
            all.come(&ctx, one, Some(picture));
        };
        assert!([[900, 500], [910, 505], [920, 510]].iter().all(|s| all.filled(file, *s).is_none()));
        assert_eq!(all.wanted.len(), 1);
        come(&mut all);
        all.none_large();
        assert_eq!(all.filled(file, [920, 510]).map(|t| t.resolution()), Some([900, 500]), "the one it has, meanwhile");
        come(&mut all);
        assert_eq!((all.filled(file, [920, 510]).map(|t| t.resolution()), all.wanted.len()), (Some([920, 510]), 0));
        all.none_filled();
        assert!(all.filled.is_empty());
        all.come(&ctx, (file.into(), [920, 510], true), None);
        assert!(all.filled.is_empty(), "what comes once its page is left is let go");
    }
}
