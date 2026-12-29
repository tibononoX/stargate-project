//! The window's picture taken as it is about to be shown, for the order that asked for it, and written as a PNG; those since the last sheet in one.
use std::path::{Path, PathBuf};
use std::task::Poll;

use super::Order;
use crate::card::Card;

/// A picture asked for by an order: where it is written, the view's part of the window alone or all of it; then how it went.
#[derive(Default)]
pub struct Shooting {
    wanted: Option<(PathBuf, bool)>,
    done: Option<Result<String, String>>,
    kept: super::sheet::Kept,
}
impl Shooting {
    /// A picture's order, asked each frame till the frame's own hand has taken it (`taken`); none: another order. `folder`: the orders' own.
    pub fn does(&mut self, folder: &Path, order: &Order, first: bool) -> Option<Poll<Result<String, String>>> {
        if let Order::Sheet(to) = order {
            let Some((sheet, names)) = self.kept.sheet() else { return Some(Poll::Ready(Err("no picture taken since the last sheet".into()))) };
            return Some(Poll::Ready(written(&sheet, &folder.join(to)).map(|w| format!("{w}: {names}"))));
        }
        if let Order::SheetOf(to, many) = order {
            self.kept.last(*many);
            let Some((sheet, _)) = self.kept.sheet() else { return Some(Poll::Ready(Err("no picture was taken".into()))) };
            return Some(Poll::Ready(written(&sheet, &folder.join(to))));
        }
        let Order::Shot(to, view) = order else { return None };
        if cfg!(target_arch = "wasm32") {
            return Some(Poll::Ready(Err("a page's pictures are taken by who drives it: tools/page.mjs, 'shot a.png'".into())));
        }
        if first {
            (self.wanted, self.done) = (Some((folder.join(to), *view)), None);
        }
        Some(self.done.take().map_or(Poll::Pending, Poll::Ready))
    }
    /// The file the next frame's picture goes to, if one is asked for.
    pub fn wanted(&self) -> Option<&Path> {
        self.wanted.as_ref().map(|w| w.0.as_path())
    }
    /// A picture that is not the window's, sent to the card already: written, and kept by its name for a sheet.
    pub fn of(&mut self, card: &Card, picture: &wgpu::Texture, name: &str, to: &Path) -> Result<String, String> {
        let p = read(card, picture, None)?;
        self.kept.keep(name, &p);
        written(&p, to)
    }
    /// The same of a scene's own picture (`Scene::picture`), whose first row is the lowest.
    pub fn of_scene(&mut self, card: &Card, picture: &wgpu::Texture, name: &str, to: &Path) -> Result<String, String> {
        let (wide, high, rows) = read(card, picture, None)?;
        let p = (wide, high, rows.chunks_exact(wide as usize * 3).rev().flatten().copied().collect());
        self.kept.keep(name, &p);
        written(&p, to)
    }
    /// Those kept put in this order, by their names.
    pub fn ordered(&mut self, names: &[String]) {
        self.kept.ordered(names);
    }
    /// Those kept in one, so wide, px, so many across.
    pub fn sheet(&mut self, to: &Path, [wide, across]: [u32; 2]) -> Result<String, String> {
        let (sheet, _) = self.kept.sheet_of(wide, Some(across)).ok_or("no picture was taken")?;
        written(&sheet, to)
    }
    /// A frame about to be shown, all of it sent to the card: its picture written if it was asked for. `view`: where the view is in it, px (left, top,
    /// width, height).
    pub fn taken(&mut self, card: &Card, picture: &wgpu::Texture, view: Option<[u32; 4]>) {
        if let Some((to, alone)) = self.wanted.take() {
            let name = to.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned());
            self.done = Some(read(card, picture, view.filter(|_| alone)).and_then(|p| {
                if !super::answer::is_wrong(&name) {
                    self.kept.keep(&name, &p);
                }
                written(&p, &to)
            }));
        }
    }
}

/// How wide, how high, its bytes: red, green, blue.
pub type Picture = (u32, u32, Vec<u8>);

fn read(card: &Card, picture: &wgpu::Texture, part: Option<[u32; 4]>) -> Result<Picture, String> {
    if !picture.usage().contains(wgpu::TextureUsages::COPY_SRC) {
        return Err("this card does not give its window's picture back".into());
    }
    let all = draw::pictures::read(&card.device, &card.queue, picture)?;
    let blue_first = matches!(picture.format().remove_srgb_suffix(), wgpu::TextureFormat::Bgra8Unorm);
    Ok(cut(&all, [picture.width(), picture.height()], part, blue_first))
}
/// A picture sent to the card already, written; it is not kept for a sheet.
pub fn of_card(card: &Card, picture: &wgpu::Texture, to: &Path) -> Result<String, String> {
    written(&read(card, picture, None)?, to)
}
/// A picture written as a PNG; what it says of it.
#[cfg(target_arch = "wasm32")]
pub fn written(_: &Picture, _: &Path) -> Result<String, String> {
    Err("a page has no files".into())
}
/// A picture written as a PNG, its folder made: where, how large.
#[cfg(not(target_arch = "wasm32"))]
pub fn written((w, h, rgb): &Picture, to: &Path) -> Result<String, String> {
    if let Some(folder) = to.parent() {
        std::fs::create_dir_all(folder).map_err(|e| format!("{}: {e}", folder.display()))?;
    }
    image::save_buffer_with_format(to, rgb, *w, *h, image::ExtendedColorType::Rgb8, image::ImageFormat::Png).map_err(|e| format!("{}: {e}", to.display()))?;
    Ok(format!("{}, {w} x {h}", to.display()))
}
/// The part asked of a picture of four bytes a pixel (all of it: none), as red, green and blue.
fn cut(all: &[u8], [wide, high]: [u32; 2], part: Option<[u32; 4]>, blue_first: bool) -> Picture {
    let [l, t, w, h] = part.unwrap_or([0, 0, wide, high]);
    let (l, t) = (l.min(wide), t.min(high));
    let (w, h) = (w.min(wide - l), h.min(high - t));
    let mut rgb = Vec::with_capacity(w as usize * h as usize * 3);
    for row in all.chunks_exact(wide as usize * 4).skip(t as usize).take(h as usize) {
        for p in row[l as usize * 4..(l + w) as usize * 4].chunks_exact(4) {
            rgb.extend(if blue_first { [p[2], p[1], p[0]] } else { [p[0], p[1], p[2]] });
        }
    }
    (w, h, rgb)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_part_of_a_picture_is_cut_out_its_colours_in_order() {
        let all: Vec<u8> = (0..4 * 3).flat_map(|k| [k, 100 + k, 200 + k, 255]).collect();
        let (w, h, rgb) = cut(&all, [4, 3], Some([1, 1, 2, 9]), true);
        assert_eq!((w, h), (2, 2), "never past its edges");
        assert_eq!(rgb, [205, 105, 5, 206, 106, 6, 209, 109, 9, 210, 110, 10]);
        assert_eq!(cut(&all, [4, 3], None, false).2.len(), 4 * 3 * 3);
    }
}
