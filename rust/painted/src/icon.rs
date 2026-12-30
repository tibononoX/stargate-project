//! A program's own picture, for the taskbar and its shortcut: the gate, every chevron locked, drawn as on the page and made small; what is in it is the program's.
use egui::{Pos2, RawInput, Rect, Vec2};
use ui::look;

use crate::gate;
use crate::paint::{Painter, Sheet};

/// Drawn so large, then halved.
const DRAWN: usize = 256;
/// What is drawn within the gate: its middle, how far its ring's inner edge is.
pub type Inside = fn(&egui::Painter, Pos2, f32);
/// The sizes a shortcut's file holds.
const SIZES: [usize; 3] = [64, 32, 16];

/// `size` across, red, green, blue and how solid, a pixel after the other.
pub fn rgba(size: usize, inside: Inside) -> Vec<u8> {
    let (ctx, mut painter) = (egui::Context::default(), Painter::default());
    look::set(&ctx);
    let mut pixels = vec![0; DRAWN * DRAWN];
    let all = Rect::from_min_size(Pos2::ZERO, Vec2::splat(DRAWN as f32));
    for _ in 0..2 {
        let mut raw = RawInput { screen_rect: Some(all), ..RawInput::default() };
        raw.viewports.entry(egui::ViewportId::ROOT).or_default().native_pixels_per_point = Some(1.0);
        let out = ctx.run_ui(raw, |ui| {
            ui.painter().circle_filled(all.center(), 126.0, look::GLASS[0]);
            gate::draw(ui.painter(), all.center(), 126.0, 9);
            inside(ui.painter(), all.center(), 82.0);
        });
        painter.take(&out.textures_delta);
        painter.paint(&mut Sheet { pixels: &mut pixels, size: [DRAWN; 2] }, &ctx.tessellate(out.shapes, 1.0), &[], 1.0);
    }
    let by = DRAWN / size;
    let mut out = Vec::with_capacity(size * size * 4);
    for k in 0..size * size {
        let (x, y) = (k % size * by, k / size * by);
        let mut sum = [0u32; 4];
        for q in 0..by * by {
            let (x, y) = (x + q % by, y + q / by);
            let p = pixels[y * DRAWN + x];
            let (dx, dy) = (x as f32 + 0.5 - 128.0, y as f32 + 0.5 - 128.0);
            let solid = u32::from(dx * dx + dy * dy < 126.0 * 126.0);
            for (s, v) in sum.iter_mut().zip([p >> 16 & 255, p >> 8 & 255, p & 255, 255]) {
                *s += v * solid;
            }
        }
        let solid = sum[3].max(1);
        out.extend([sum[0], sum[1], sum[2]].map(|v| (v * 255 / solid) as u8));
        out.push((sum[3] / (by * by) as u32) as u8);
    }
    out
}

/// A shortcut's file (.ico): each size as a picture of Windows' own, its lines from the bottom.
pub fn file(inside: Inside) -> Vec<u8> {
    let mut out: Vec<u8> = [0u16, 1, SIZES.len() as u16].iter().flat_map(|v| v.to_le_bytes()).collect();
    let mut at = 6 + 16 * SIZES.len();
    let mut pictures = Vec::new();
    for size in SIZES {
        let mut p: Vec<u8> = Vec::new();
        for v in [40u32, size as u32, 2 * size as u32, 1 | 32 << 16, 0, 0, 0, 0, 0, 0] {
            p.extend(v.to_le_bytes());
        }
        let all = rgba(size, inside);
        for line in all.chunks(size * 4).rev() {
            p.extend(line.chunks(4).flat_map(|c| [c[2], c[1], c[0], c[3]]));
        }
        // (The mask of old, nothing hidden by it: a bit a pixel, its lines by four bytes.)
        p.extend(vec![0; size.div_ceil(32) * 4 * size]);
        out.extend([size as u8, size as u8, 0, 0, 1, 0, 32, 0]);
        out.extend((p.len() as u32).to_le_bytes());
        out.extend((at as u32).to_le_bytes());
        at += p.len();
        pictures.extend(p);
    }
    out.extend(pictures);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_says_where_each_size_is() {
        let within: Inside = |p, c, r| _ = p.circle_filled(c, r, look::BLUE);
        let f = file(within);
        let whole = |at: usize| u32::from_le_bytes([f[at], f[at + 1], f[at + 2], f[at + 3]]) as usize;
        for (k, size) in SIZES.into_iter().enumerate() {
            let entry = 6 + 16 * k;
            let (long, at) = (whole(entry + 8), whole(entry + 12));
            assert_eq!((f[entry] as usize, whole(at), whole(at + 4)), (size, 40, size));
            assert_eq!(long, 40 + size * size * 4 + size.div_ceil(32) * 4 * size);
            assert!(at + long <= f.len());
        }
        let picture = rgba(32, within);
        assert_eq!((picture[3], picture[(16 * 32 + 16) * 4 + 3]), (0, 255), "its corner clear, its middle solid");
    }
}
