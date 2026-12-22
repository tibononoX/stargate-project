//! The HUD's letters (rust/docs/systems/the-jumpers-hud.md): Chakra Petch's, 600, drawn once into a picture of their own at the sizes the HUD asks, two
//! bytes a pixel, a letter's cover and the dark edge round it, with where each letter lies in it and how far it moves the pen. Made again where the
//! window or the view's width changes, never in a frame: the HUD lays its words out of it by hand.
use egui::epaint::text::{Fonts, TextOptions};
use egui::{Color32, FontFamily, FontId};

/// The letters drawn: those of ASCII that print, then these.
pub const MORE: [char; 6] = ['°', '·', '∞', '−', '²', '³'];
pub const COUNT: usize = 95 + MORE.len();
/// Room left round each letter for its dark edge, px; how wide the picture is.
const ROOM: usize = 3;
const WIDE: usize = 1024;

/// A letter in the picture: its corner and size there (its room round it included), its corner from the pen on the line it stands on, how far it moves
/// the pen; px.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Letter {
    pub at: [u16; 2],
    pub size: [u16; 2],
    pub from: [f32; 2],
    pub advance: f32,
}
/// The letters at each size asked: the picture (`size` px, its rows from the top, cover and edge a pixel), each size's letters in `COUNT`s; how high a
/// capital stands over its line at each size.
pub struct Letters {
    pub size: [u32; 2],
    pub picture: Vec<u8>,
    pub table: Vec<Letter>,
    pub caps: Vec<f32>,
}
impl Letters {
    /// A letter at a size (its place among those asked); none, a letter not drawn.
    pub fn of(&self, size: usize, c: char) -> Option<&Letter> {
        self.table.get(size * COUNT + index(c)?)
    }
    /// How wide a word is at a size, px, as the HUD lays it: figures as wide as the widest of them.
    pub fn wide(&self, size: usize, word: &str) -> f32 {
        word.chars().map(|c| self.advance(size, c)).sum()
    }
    /// How far a letter moves the pen: a figure as far as the widest, so that a figure that changes moves none beside it.
    pub fn advance(&self, size: usize, c: char) -> f32 {
        let of = |c: char| self.of(size, c).map_or(0.0, |l| l.advance);
        if c.is_ascii_digit() { ('0'..='9').map(of).fold(0.0, f32::max) } else { of(c) }
    }
}

fn index(c: char) -> Option<usize> {
    match u32::from(c) {
        32..=126 => Some(u32::from(c) as usize - 32),
        _ => MORE.iter().position(|m| *m == c).map(|k| 95 + k),
    }
}

/// The letters at these sizes, px (a size's place in the list is its number).
pub fn made(sizes: &[f32]) -> Letters {
    let options = TextOptions { subpixel_binning: false, ..TextOptions::default() };
    let mut fonts = Fonts::new(options, crate::look::faces());
    let all: Vec<char> = (32u8..=126).map(char::from).chain(MORE).collect();
    // (Each letter alone, its place in egui's own picture; read from it once all are drawn there.)
    let mut laid = Vec::with_capacity(sizes.len() * COUNT);
    let mut caps = Vec::with_capacity(sizes.len());
    for px in sizes {
        let id = FontId::new(px.max(4.0), FontFamily::Name("semi".into()));
        let mut view = fonts.with_pixels_per_point(1.0);
        caps.push(view.layout_no_wrap("H".into(), id.clone(), Color32::WHITE).rows.first().and_then(|r| r.row.glyphs.first()).map_or(0.7 * px, |g| -g.uv_rect.offset.y));
        for c in &all {
            let galley = view.layout_no_wrap(c.to_string(), id.clone(), Color32::WHITE);
            laid.push(galley.rows.first().and_then(|r| r.row.glyphs.first()).map(|g| (g.uv_rect, g.advance_width)));
        }
    }
    let image = fonts.image();
    let w = image.width();
    let cover = |x: usize, y: usize| image.pixels().get(y * w + x).map_or(0, |p| p.a());
    // (Laid in rows, each as high as its highest letter.)
    let (mut table, mut at, mut row) = (Vec::with_capacity(laid.len()), [0usize; 2], 0usize);
    let mut boxes = Vec::with_capacity(laid.len());
    for l in &laid {
        let (uv, advance) = l.unwrap_or_default();
        let size = [usize::from(uv.max[0].saturating_sub(uv.min[0])) + 2 * ROOM, usize::from(uv.max[1].saturating_sub(uv.min[1])) + 2 * ROOM];
        if at[0] + size[0] > WIDE {
            at = [0, at[1] + row];
            row = 0;
        }
        row = row.max(size[1]);
        table.push(Letter { at: [at[0] as u16, at[1] as u16], size: [size[0] as u16, size[1] as u16], from: [uv.offset.x - ROOM as f32, uv.offset.y - ROOM as f32], advance });
        boxes.push((uv.min, at, size));
        at[0] += size[0];
    }
    let tall = (at[1] + row).max(1);
    let mut picture = vec![0u8; WIDE * tall * 2];
    for (min, at, size) in boxes {
        for y in ROOM..size[1] - ROOM {
            for x in ROOM..size[0] - ROOM {
                picture[((at[1] + y) * WIDE + at[0] + x) * 2] = cover(usize::from(min[0]) + x - ROOM, usize::from(min[1]) + y - ROOM);
            }
        }
    }
    edged(&mut picture, WIDE, tall);
    Letters { size: [WIDE as u32, tall as u32], picture, table, caps }
}

/// The dark edge round the letters, in each pixel's second byte: the most cover within two pixels, half of it at the second.
fn edged(picture: &mut [u8], w: usize, h: usize) {
    for y in 0..h {
        for x in 0..w {
            let mut most = 0u8;
            for dy in -2i32..=2 {
                for dx in -2i32..=2 {
                    let (sx, sy) = (x as i32 + dx, y as i32 + dy);
                    if sx < 0 || sy < 0 || sx >= w as i32 || sy >= h as i32 || dx * dx + dy * dy > 5 {
                        continue;
                    }
                    let c = picture[(sy as usize * w + sx as usize) * 2];
                    most = most.max(if dx * dx + dy * dy <= 2 { c } else { c / 2 });
                }
            }
            picture[(y * w + x) * 2 + 1] = most;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_letter_asked_is_drawn() {
        let l = made(&[26.0, 13.0]);
        assert_eq!((l.table.len(), l.caps.len(), l.picture.len()), (2 * COUNT, 2, (l.size[0] * l.size[1] * 2) as usize));
        for size in 0..2 {
            for c in "0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ%/.,:+-°·".chars() {
                let g = l.of(size, c).copied().unwrap_or_default();
                let ink: u32 = (0..g.size[1])
                    .flat_map(|y| (0..g.size[0]).map(move |x| (x, y)))
                    .map(|(x, y)| u32::from(l.picture[((usize::from(g.at[1] + y)) * l.size[0] as usize + usize::from(g.at[0] + x)) * 2]))
                    .sum();
                assert!(ink > 0 && g.advance > 0.0, "{c} at size {size}: {g:?}");
            }
        }
        assert!(l.caps[0] > 15.0 && l.caps[0] < 22.0 && l.caps[1] > 7.0 && l.caps[1] < 11.0, "{:?}", l.caps);
        assert!(l.of(0, ' ').is_some_and(|g| g.advance > 3.0), "a space moves the pen");
        assert_eq!(l.advance(0, '1'), l.advance(0, '8'), "figures as wide as one another");
    }
}
