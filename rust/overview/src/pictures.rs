//! The pictures of tickets, small, and the one opened large: each read by a thread once it is first to be drawn, at the size it is drawn at, and let go with its ticket.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::{ColorImage, TextureHandle, TextureOptions};

/// A picture, and the most pixels across and down it is drawn in.
pub type Wanted = (PathBuf, [u32; 2]);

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
        let one = (path.to_path_buf(), most);
        if let Some(held) = self.held.get(&one) {
            return if let Held::Is(t) = held { Some(t.clone()) } else { None };
        }
        self.wanted.push(one.clone());
        self.held.insert(one, Held::Asked);
        None
    }
    pub fn cannot(&self, path: &Path, most: [u32; 2]) -> bool {
        matches!(self.held.get(&(path.to_path_buf(), most)), Some(Held::Cannot))
    }
    /// This one alone is held large.
    pub fn one_large(&mut self, path: &Path, most: [u32; 2]) {
        self.held.retain(|(p, m), _| m[0] < LARGE || (p == path && *m == most));
    }
    /// None is.
    pub fn none_large(&mut self) {
        self.held.retain(|(_, m), _| m[0] < LARGE);
    }
    pub fn come(&mut self, ctx: &egui::Context, one: Wanted, picture: Option<ColorImage>) {
        // (Not if its ticket was left meanwhile.)
        if let Some(held) = self.held.get_mut(&one) {
            *held = picture.map_or(Held::Cannot, |p| Held::Is(ctx.load_texture(one.0.to_string_lossy(), p, TextureOptions::NEAREST)));
        }
    }
}

/// Read and made small; none, if it is no picture we can read.
pub fn read((path, most): &Wanted) -> Option<ColorImage> {
    let picture = image::ImageReader::open(path).ok()?.with_guessed_format().ok()?.decode().ok()?;
    let small = if picture.width() > most[0] || picture.height() > most[1] { picture.thumbnail(most[0], most[1]) } else { picture };
    let rgba = small.to_rgba8();
    Some(ColorImage::from_rgba_unmultiplied([rgba.width() as usize, rgba.height() as usize], &rgba))
}
