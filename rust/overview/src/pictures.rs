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

#[derive(Clone, Default)]
pub struct Pictures {
    held: HashMap<Wanted, Held>,
    /// Those to read, taken by the window.
    pub wanted: Vec<Wanted>,
}
impl Pictures {
    /// The picture, once it has been read; asked for the first time.
    pub fn of(&mut self, path: &Path, most: [u32; 2]) -> Option<TextureHandle> {
        self.held((path.to_path_buf(), most, false))
    }
    /// The same, all of the place filled.
    pub fn filled(&mut self, path: &Path, all: [u32; 2]) -> Option<TextureHandle> {
        self.held((path.to_path_buf(), all, true))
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
        self.held.retain(|(p, m, fills), _| *fills || m[0] < LARGE || (p == path && *m == most));
    }
    /// None is.
    pub fn none_large(&mut self) {
        self.held.retain(|(_, m, fills), _| *fills || m[0] < LARGE);
    }
    /// Of those that fill their place, the small ones alone, or none: what showed them is left.
    pub fn filled_small(&mut self, small: bool) {
        self.held.retain(|(_, m, fills), _| !fills || small && m[0] < LARGE);
    }
    pub fn come(&mut self, ctx: &egui::Context, one: Wanted, picture: Option<ColorImage>) {
        // (Not if its ticket was left meanwhile.)
        if let Some(held) = self.held.get_mut(&one) {
            *held = picture.map_or(Held::Cannot, |p| Held::Is(ctx.load_texture(one.0.to_string_lossy(), p, TextureOptions::NEAREST)));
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
