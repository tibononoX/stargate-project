//! The pictures of tickets, small: each read by a thread once it is first to be drawn, at the size it is drawn at, and let go with its ticket.
use std::collections::HashMap;
use std::path::{Path, PathBuf};

use egui::{ColorImage, TextureHandle, TextureOptions};

/// A picture, and the most pixels across and down it is drawn in.
pub type Wanted = (PathBuf, [u32; 2]);

#[derive(Clone, Default)]
pub struct Pictures {
    held: HashMap<Wanted, Option<TextureHandle>>,
    /// Those to read, taken by the window.
    pub wanted: Vec<Wanted>,
}
impl Pictures {
    /// The picture, once it has been read; asked for the first time.
    pub fn of(&mut self, path: &Path, most: [u32; 2]) -> Option<TextureHandle> {
        let one = (path.to_path_buf(), most);
        if let Some(held) = self.held.get(&one) {
            return held.clone();
        }
        self.wanted.push(one.clone());
        self.held.insert(one, None);
        None
    }
    pub fn come(&mut self, ctx: &egui::Context, one: Wanted, picture: Option<ColorImage>) {
        // (Not if its ticket was left meanwhile.)
        if let (Some(held), Some(picture)) = (self.held.get_mut(&one), picture) {
            *held = Some(ctx.load_texture(one.0.to_string_lossy(), picture, TextureOptions::NEAREST));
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
