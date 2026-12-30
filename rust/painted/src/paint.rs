//! egui's triangles drawn by the processor alone, into the window's own picture: no graphics card, whose memory and time are the game's.
use std::collections::HashMap;

use egui::epaint::textures::TexturesDelta;
use egui::epaint::{ClippedPrimitive, ClippedShape, ImageData, Mesh, Primitive, TextureId, Vertex};
use egui::{Color32, Pos2, Rect};

/// A picture to draw in: a pixel four bytes, blue lowest, as Windows takes it; the highest, how much it hides what is behind the window, is
/// given last (`cut_corners`).
pub struct Sheet<'a> {
    pub pixels: &'a mut [u32],
    pub size: [usize; 2],
}
/// A picture of letters: how much each point is covered.
#[derive(Default)]
struct Letters {
    size: [usize; 2],
    cover: Vec<u8>,
}
/// A picture in colours, a point as the sheet's.
struct Picture {
    size: [usize; 2],
    points: Vec<u32>,
}
#[derive(Default)]
pub struct Painter {
    letters: HashMap<TextureId, Letters>,
    pictures: HashMap<TextureId, Picture>,
}

fn packed(c: Color32) -> u32 {
    u32::from(c.r()) << 16 | u32::from(c.g()) << 8 | u32::from(c.b())
}
/// A colour, multiplied by its own opacity already, over what is there.
fn over(under: u32, colour: u32, alpha: u32) -> u32 {
    let through = |two: u32| {
        let t = two * (255 - alpha) + 0x0080_0080;
        (t + (t >> 8 & 0x00ff_00ff)) >> 8 & 0x00ff_00ff
    };
    colour + through(under & 0x00ff_00ff) + (through(under >> 8 & 0x00ff_00ff) << 8 & 0x0000_ff00)
}
/// A colour covered by so much (of 255).
fn covered(c: Color32, by: u8) -> (u32, u32) {
    if by == 255 {
        return (packed(c), u32::from(c.a()));
    }
    let k = |v: u8| (u32::from(v) * u32::from(by) + 127) / 255;
    (k(c.r()) << 16 | k(c.g()) << 8 | k(c.b()), k(c.a()))
}

/// A list that goes on past where it is seen: what is cut by just that `clip` fades into what is behind it (the owner, 2026-12-23: "fade transparent
/// when reaching their viewport limit instead of cutting them abruptly"), by so much at its top and at its bottom, of 1; `across`, at its left and its right.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Fade {
    pub clip: Rect,
    pub ends: [f32; 2],
    pub across: bool,
}
/// How far from its end a list begins to fade, units.
pub const FADES: f32 = 2.2;
impl Fade {
    /// How much is seen of a row of pixels, or of a column of them, by its middle, of 255.
    fn at(&self, y: f32, ppp: f32) -> u32 {
        let (from, to) = if self.across { (self.clip.min.x, self.clip.max.x) } else { (self.clip.min.y, self.clip.max.y) };
        let far = [y / ppp - from, to - y / ppp];
        let seen = |k: usize| 1.0 - self.ends[k] * (1.0 - (far[k] / (FADES * ui::look::UNIT)).clamp(0.0, 1.0));
        (seen(0) * seen(1) * 255.0).round() as u32
    }
}
/// From one pixel to another, by so much of 255.
fn between(from: u32, to: u32, by: u32) -> u32 {
    let one = |shift: u32| (((from >> shift & 255) * (255 - by) + (to >> shift & 255) * by + 127) / 255) << shift;
    one(0) | one(8) | one(16)
}

/// A part of the sheet, in pixels: from, to.
pub type Cut = [i32; 4];
pub fn all_of(size: [usize; 2]) -> Cut {
    [0, 0, size[0] as i32, size[1] as i32]
}
fn within(a: Cut, b: Cut) -> Cut {
    [a[0].max(b[0]), a[1].max(b[1]), a[2].min(b[2]), a[3].min(b[3])]
}
fn empty(c: Cut) -> bool {
    c[0] >= c[2] || c[1] >= c[3]
}
/// Adds a part to those there are, joined with every one it meets: none of them ever covers another.
pub fn join(parts: &mut Vec<Cut>, mut one: Cut) {
    if empty(one) {
        return;
    }
    while let Some(k) = parts.iter().position(|p| !empty(within(*p, one))) {
        let p = parts.swap_remove(k);
        one = [one[0].min(p[0]), one[1].min(p[1]), one[2].max(p[2]), one[3].max(p[3])];
    }
    parts.push(one);
}
/// Where a shape may be seen: a pixel more all round, for its soft edges.
fn seen(s: &ClippedShape, ppp: f32, size: [usize; 2]) -> Cut {
    let r = s.shape.visual_bounding_rect().expand(1.0 / ppp);
    let clip = cut_of(s.clip_rect, ppp, size);
    if !r.is_finite() || r.is_negative() {
        // (Nothing drawn, or nobody knows where.)
        return if r.is_negative() { [0; 4] } else { clip };
    }
    let out = |v: f32, by: f32| (v * ppp + by).clamp(-1e6, 1e6);
    within(clip, [out(r.min.x, -1.0).floor() as i32, out(r.min.y, -1.0).floor() as i32, out(r.max.x, 1.0).ceil() as i32, out(r.max.y, 1.0).ceil() as i32])
}
/// The parts of the sheet that two frames differ in, added to `parts`.
pub fn changed(parts: &mut Vec<Cut>, was: &[ClippedShape], is: &[ClippedShape], ppp: f32, size: [usize; 2]) {
    let head = was.iter().zip(is).take_while(|(a, b)| a == b).count();
    let (was, is) = (&was[head..], &is[head..]);
    let tail = was.iter().rev().zip(is.iter().rev()).take_while(|(a, b)| a == b).count();
    let (was, is) = (&was[..was.len() - tail], &is[..is.len() - tail]);
    // (As many as before: each is what it was, or changed where it stands.)
    let same = |k: usize| was.len() == is.len() && was[k] == is[k];
    for s in was.iter().chain(is).enumerate().filter(|(k, _)| !same(k % was.len().max(1))).map(|(_, s)| s) {
        join(parts, seen(s, ppp, size));
    }
}

impl Painter {
    /// egui's pictures as they change: its letters', of which only how much they cover is kept, and those of tickets.
    pub fn take(&mut self, changes: &TexturesDelta) {
        for (id, deltas) in &changes.set {
            for d in deltas {
                let ImageData::Color(image) = &d.image;
                if *id != TextureId::default() {
                    self.pictures.insert(*id, Picture { size: image.resolution(), points: image.pixels().iter().map(|c| packed(*c)).collect() });
                    continue;
                }
                let ([w, h], cover) = (image.resolution(), image.pixels().iter().map(|c| c.a()));
                match d.pos {
                    None => {
                        self.letters.insert(*id, Letters { size: [w, h], cover: cover.collect() });
                    }
                    Some([x, y]) => {
                        let Some(l) = self.letters.get_mut(id) else { continue };
                        let part: Vec<u8> = cover.collect();
                        for (row, line) in part.chunks(w.max(1)).enumerate().take(h) {
                            let from = (y + row) * l.size[0] + x;
                            l.cover[from..from + w].copy_from_slice(line);
                        }
                    }
                }
            }
        }
        for id in &changes.free {
            self.letters.remove(id);
            self.pictures.remove(id);
        }
    }

    /// `ppp`: how many pixels a point of egui's is.
    pub fn paint(&self, sheet: &mut Sheet, prims: &[ClippedPrimitive], fades: &[Fade], ppp: f32) {
        self.paint_in(sheet, prims, fades, ppp, all_of(sheet.size));
    }
    /// The same in one part of the sheet, nothing touched outside it.
    pub fn paint_in(&self, sheet: &mut Sheet, prims: &[ClippedPrimitive], fades: &[Fade], ppp: f32, part: Cut) {
        for p in prims {
            let Primitive::Mesh(mesh) = &p.primitive else { continue };
            let cut = within(cut_of(p.clip_rect, ppp, sheet.size), part);
            if empty(cut) {
                continue;
            }
            // (Drawn whole, then given back that much of what was there.)
            let part = |y: i32| y as usize * sheet.size[0] + cut[0] as usize..y as usize * sheet.size[0] + cut[2] as usize;
            let fade = fades.iter().find(|f| f.clip == p.clip_rect);
            if let Some(f) = fade.filter(|f| f.across) {
                self.across(sheet, mesh, f, cut, ppp);
                continue;
            }
            let rows = fade.into_iter().flat_map(|f| (cut[1]..cut[3]).map(|y| (y, f.at(y as f32 + 0.5, ppp)))).filter(|r| r.1 < 255);
            let was: Vec<_> = rows.map(|(y, by)| (part(y), by, sheet.pixels[part(y)].to_vec())).collect();
            self.mesh(sheet, mesh, cut, ppp);
            for (at, by, was) in was {
                sheet.pixels[at].iter_mut().zip(was).for_each(|(p, was)| *p = between(was, *p, by));
            }
        }
    }

    /// The same of what goes on past its sides: a column at a time given back, those that fade alone.
    fn across(&self, sheet: &mut Sheet, mesh: &Mesh, fade: &Fade, cut: Cut, ppp: f32) {
        let faint: Vec<(usize, u32)> = (cut[0]..cut[2]).map(|x| (x as usize, fade.at(x as f32 + 0.5, ppp))).filter(|c| c.1 < 255).collect();
        let wide = sheet.size[0];
        let rows = cut[1] as usize..cut[3] as usize;
        let was: Vec<u32> = rows.clone().flat_map(|y| faint.iter().map(move |(x, _)| y * wide + x)).map(|k| sheet.pixels[k]).collect();
        self.mesh(sheet, mesh, cut, ppp);
        let all = rows.flat_map(|y| faint.iter().map(move |(x, by)| (y * wide + x, *by)));
        for ((k, by), was) in all.zip(was) {
            sheet.pixels[k] = between(was, sheet.pixels[k], by);
        }
    }

    fn mesh(&self, sheet: &mut Sheet, mesh: &Mesh, cut: Cut, ppp: f32) {
        if let Some(p) = self.pictures.get(&mesh.texture_id) {
            return laid(sheet, Rect::from_points(&mesh.vertices.iter().map(|v| v.pos * ppp).collect::<Vec<_>>()), p, cut);
        }
        let letters = self.letters.get(&mesh.texture_id);
        let at = |k: usize| {
            let v = mesh.vertices[mesh.indices[k] as usize];
            Vertex { pos: Pos2::new(v.pos.x * ppp, v.pos.y * ppp), ..v }
        };
        let mut k = 0;
        while k + 2 < mesh.indices.len() {
            let three = [at(k), at(k + 1), at(k + 2)];
            // (Two triangles that make an upright rectangle of one colour: a letter, a box. Most of what there is.)
            if k + 5 < mesh.indices.len()
                && let Some((r, uv)) = upright(&three, &[at(k + 3), at(k + 4), at(k + 5)])
            {
                rectangle(sheet, r, uv, three[0].color, letters, cut);
                k += 6;
                continue;
            }
            triangle(sheet, &three, letters, cut);
            k += 3;
        }
    }
}

/// A picture upright in its rectangle, each pixel the nearest of its points.
fn laid(sheet: &mut Sheet, r: Rect, p: &Picture, cut: Cut) {
    let near = |v: i32, from: f32, long: f32, points: usize| (((v as f32 + 0.5 - from) / long * points as f32) as usize).min(points - 1);
    for y in first(r.min.y).max(cut[1])..first(r.max.y).min(cut[3]) {
        let row = near(y, r.min.y, r.height(), p.size[1]) * p.size[0];
        for x in first(r.min.x).max(cut[0])..first(r.max.x).min(cut[2]) {
            sheet.pixels[y as usize * sheet.size[0] + x as usize] = p.points[row + near(x, r.min.x, r.width(), p.size[0])];
        }
    }
}

fn cut_of(r: Rect, ppp: f32, size: [usize; 2]) -> Cut {
    let within = |v: f32, most: usize| (v * ppp).round().clamp(0.0, most as f32) as i32;
    [within(r.min.x, size[0]), within(r.min.y, size[1]), within(r.max.x, size[0]), within(r.max.y, size[1])]
}

/// The rectangle two triangles make, and where it is in the letters' picture; none, if they make none.
fn upright(a: &[Vertex; 3], b: &[Vertex; 3]) -> Option<(Rect, Rect)> {
    let all = [a[0], a[1], a[2], b[0], b[1], b[2]];
    if all.iter().any(|v| v.color != a[0].color) {
        return None;
    }
    let shared = a.iter().filter(|v| b.iter().any(|o| o.pos == v.pos)).count();
    let (r, uv) = (Rect::from_points(&all.map(|v| v.pos)), Rect::from_points(&all.map(|v| v.uv)));
    let corner = |v: &Vertex| (v.pos.x == r.min.x || v.pos.x == r.max.x) && (v.pos.y == r.min.y || v.pos.y == r.max.y);
    let straight = |v: &Vertex| {
        let (left, top) = (v.pos.x == r.min.x, v.pos.y == r.min.y);
        v.uv.x == if left { uv.min.x } else { uv.max.x } && v.uv.y == if top { uv.min.y } else { uv.max.y }
    };
    let whole = |t: &[Vertex; 3]| {
        let has = |f: &dyn Fn(&Vertex) -> bool| t.iter().any(f);
        has(&|v| v.pos.x == r.min.x) && has(&|v| v.pos.x == r.max.x) && has(&|v| v.pos.y == r.min.y) && has(&|v| v.pos.y == r.max.y)
    };
    (shared == 2 && r.width() > 0.0 && r.height() > 0.0 && all.iter().all(corner) && all.iter().all(straight) && whole(a) && whole(b)).then_some((r, uv))
}

/// The first pixel whose middle is at or past `v`.
fn first(v: f32) -> i32 {
    (v - 0.5).ceil() as i32
}

fn rectangle(sheet: &mut Sheet, r: Rect, uv: Rect, colour: Color32, letters: Option<&Letters>, cut: Cut) {
    let (x0, x1) = (first(r.min.x).max(cut[0]), first(r.max.x).min(cut[2]));
    let (y0, y1) = (first(r.min.y).max(cut[1]), first(r.max.y).min(cut[3]));
    if x0 >= x1 || y0 >= y1 {
        return;
    }
    let lettered = letters.filter(|_| uv.width() > 0.0 || uv.height() > 0.0);
    for y in y0..y1 {
        let row = y as usize * sheet.size[0];
        let line = &mut sheet.pixels[row + x0 as usize..row + x1 as usize];
        let Some(l) = lettered else {
            let (c, a) = (packed(colour), u32::from(colour.a()));
            match a {
                255 => line.fill(c),
                _ => line.iter_mut().for_each(|p| *p = over(*p, c, a)),
            }
            continue;
        };
        let part = |v: f32, from: f32, to: f32| (v - from) / (to - from);
        let v = uv.min.y + uv.height() * part(y as f32 + 0.5, r.min.y, r.max.y);
        for (k, p) in line.iter_mut().enumerate() {
            let u = uv.min.x + uv.width() * part((x0 + k as i32) as f32 + 0.5, r.min.x, r.max.x);
            let by = l.near(u, v);
            if by > 0 {
                let (c, a) = covered(colour, by);
                *p = over(*p, c, a);
            }
        }
    }
}

impl Letters {
    /// The point it is in: letters lie pixel on pixel.
    fn near(&self, u: f32, v: f32) -> u8 {
        let (x, y) = ((u * self.size[0] as f32) as usize, (v * self.size[1] as f32) as usize);
        self.cover.get(y.min(self.size[1] - 1) * self.size[0] + x.min(self.size[0] - 1)).copied().unwrap_or(0)
    }
    /// Between its points: for letters turned.
    fn between(&self, u: f32, v: f32) -> u8 {
        let (x, y) = (u * self.size[0] as f32 - 0.5, v * self.size[1] as f32 - 0.5);
        let (fx, fy) = (x - x.floor(), y - y.floor());
        let at = |i: f32, j: f32| f32::from(self.near((x.floor() + i + 0.5) / self.size[0] as f32, (y.floor() + j + 0.5) / self.size[1] as f32));
        let mix = |a: f32, b: f32, t: f32| a + (b - a) * t;
        mix(mix(at(0.0, 0.0), at(1.0, 0.0), fx), mix(at(0.0, 1.0), at(1.0, 1.0), fx), fy) as u8
    }
}

/// What changes from corner to corner: a value at the first, and how much it gains across and down.
struct Slope {
    at: f32,
    across: f32,
    down: f32,
}
impl Slope {
    fn of(t: &[Vertex; 3], v: [f32; 3], area: f32) -> Slope {
        let (a, b) = (t[1].pos - t[0].pos, t[2].pos - t[0].pos);
        let (p, q) = (v[1] - v[0], v[2] - v[0]);
        Slope { at: v[0], across: (p * b.y - q * a.y) / area, down: (q * a.x - p * b.x) / area }
    }
    fn on(&self, x: f32, y: f32) -> f32 {
        self.at + self.across * x + self.down * y
    }
}

fn triangle(sheet: &mut Sheet, t: &[Vertex; 3], letters: Option<&Letters>, cut: Cut) {
    let (a, b) = (t[1].pos - t[0].pos, t[2].pos - t[0].pos);
    let area = a.x * b.y - a.y * b.x;
    if area.abs() < 1e-6 || t.iter().all(|v| v.color.a() == 0 && v.color == Color32::TRANSPARENT) {
        return;
    }
    let one = (t[0].color == t[1].color && t[1].color == t[2].color).then_some(t[0].color);
    let of = |f: fn(&Vertex) -> f32| Slope::of(t, [f(&t[0]), f(&t[1]), f(&t[2])], area);
    let colours = [of(|v| f32::from(v.color.r())), of(|v| f32::from(v.color.g())), of(|v| f32::from(v.color.b())), of(|v| f32::from(v.color.a()))];
    let lettered = letters.filter(|_| t[0].uv != t[1].uv || t[1].uv != t[2].uv).map(|l| (l, of(|v| v.uv.x), of(|v| v.uv.y)));
    let (low, high) = (t.iter().map(|v| v.pos.y).fold(f32::MAX, f32::min), t.iter().map(|v| v.pos.y).fold(f32::MIN, f32::max));
    for y in first(low).max(cut[1])..first(high).min(cut[3]) {
        let mid = y as f32 + 0.5;
        // (Where the row meets its sides: a side counts from its top to before its bottom, so two triangles never share a pixel.)
        let (mut from, mut to) = (f32::MAX, f32::MIN);
        for k in 0..3 {
            let (p, q) = (t[k].pos, t[(k + 1) % 3].pos);
            if (p.y <= mid) != (q.y <= mid) {
                let x = p.x + (q.x - p.x) * (mid - p.y) / (q.y - p.y);
                (from, to) = (from.min(x), to.max(x));
            }
        }
        if from >= to {
            continue;
        }
        let row = y as usize * sheet.size[0];
        for x in first(from).max(cut[0])..first(to).min(cut[2]) {
            let (dx, dy) = (x as f32 + 0.5 - t[0].pos.x, mid - t[0].pos.y);
            let colour = one.unwrap_or_else(|| {
                let c = |k: usize| colours[k].on(dx, dy).round().clamp(0.0, 255.0) as u8;
                Color32::from_rgba_premultiplied(c(0).min(c(3)), c(1).min(c(3)), c(2).min(c(3)), c(3))
            });
            let by = lettered.as_ref().map_or(255, |(l, u, v)| l.between(u.on(dx, dy), v.on(dx, dy)));
            if by > 0 {
                let (c, a) = covered(colour, by);
                let p = &mut sheet.pixels[row + x as usize];
                *p = over(*p, c, a);
            }
        }
    }
}

/// The glass behind all: black, lit blue from within, a grid of hair lines on it; its corners, cut by `cut` pixels, the ground's.
pub fn glass(sheet: &mut Sheet, cut: f32, grid: f32) {
    const TONES: usize = 256;
    let [w, h] = sheet.size;
    let (dark, lit) = (ui::look::GLASS[0], ui::look::GLASS[1]);
    // (Each tone at four strengths apart by less than one step, laid by turns: a faint light with no rings in it.)
    const TURNS: [[usize; 2]; 2] = [[0, 2], [3, 1]];
    let tone = |k: usize, turn: usize| {
        let t = (1.0 - k as f32 / (TONES - 1) as f32).powi(2);
        let mix = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * t + (turn as f32 + 0.5) / 4.0) as u32;
        mix(dark.r(), lit.r()) << 16 | mix(dark.g(), lit.g()) << 8 | mix(dark.b(), lit.b())
    };
    let tones: Vec<[u32; 4]> = (0..TONES).map(|k| std::array::from_fn(|t| tone(k, t))).collect();
    let line = ui::look::faded(ui::look::LINE, 0.05);
    let (thin, alpha) = (packed(line), u32::from(line.a()));
    let ground = packed(ui::look::GROUND);
    let ruled = |k: usize| (k as f32 / grid).fract() * grid < 1.0 && k as f32 >= grid;
    let across: Vec<f32> = (0..w).map(|x| ((x as f32 / w as f32 - 0.45) / 0.75).powi(2)).collect();
    for (y, row) in sheet.pixels.chunks_mut(w).enumerate().take(h) {
        let down = ((y as f32 / h as f32 - 0.25) / 0.95).powi(2);
        let ruled_row = ruled(y);
        let off = off(cut, y, h);
        for (x, p) in row.iter_mut().enumerate() {
            let k = (((across[x] + down) * (TONES - 1) as f32) as usize).min(TONES - 1);
            *p = tones[k][TURNS[y % 2][x % 2]];
            if ruled_row {
                *p = over(*p, thin, alpha);
            }
        }
        for x in (0..w).filter(|x| ruled(*x)) {
            row[x] = over(row[x], thin, alpha);
        }
        row[..off.min(w)].fill(ground);
        row[w - off.min(w)..].fill(ground);
    }
}

/// The window's picture, kept from one frame to the next: what is behind all of it is made once, and each frame paints only where it differs.
#[derive(Default)]
pub struct Kept {
    /// The glass, and the size, the cut and the grid it was made for.
    glass: (Vec<u32>, [usize; 2], [f32; 2]),
    last: (Vec<ClippedShape>, Vec<Fade>),
    /// What of the picture is not as the last frame has it.
    stale: Vec<Cut>,
}
impl Kept {
    /// The frame to show from now on; whether any of it differs from what is painted. `ground`: how far the corners are cut and the grid's step, pixels.
    pub fn take(&mut self, shapes: Vec<ClippedShape>, fades: Vec<Fade>, size: [usize; 2], ground: [f32; 2], ppp: f32) -> bool {
        if (self.glass.1, self.glass.2) != (size, ground) {
            self.glass = (vec![0; size[0] * size[1]], size, ground);
            glass(&mut Sheet { pixels: &mut self.glass.0, size }, ground[0], ground[1]);
            self.all();
        } else {
            changed(&mut self.stale, &self.last.0, &shapes, ppp, size);
            let (was, is) = (&self.last.1, &fades);
            for f in was.iter().filter(|f| !is.contains(f)).chain(is.iter().filter(|f| !was.contains(f))) {
                join(&mut self.stale, cut_of(f.clip, ppp, size));
            }
        }
        self.last = (shapes, fades);
        !self.stale.is_empty()
    }
    /// The picture is not the one painted before: all of it is painted again.
    pub fn all(&mut self) {
        self.stale = vec![all_of(self.glass.1)];
    }
    /// Paints what differs in `pixels`, the picture painted last; the parts it did.
    pub fn paint(&mut self, painter: &Painter, ctx: &egui::Context, pixels: &mut [u32], ppp: f32) -> Vec<Cut> {
        let (ground, size, [cut, _]) = (&self.glass.0, self.glass.1, self.glass.2);
        let mut sheet = Sheet { pixels, size };
        for part in &self.stale {
            for y in part[1] as usize..part[3] as usize {
                let row = y * size[0] + part[0] as usize..y * size[0] + part[2] as usize;
                sheet.pixels[row.clone()].copy_from_slice(&ground[row]);
            }
            let met = self.last.0.iter().filter(|s| !empty(within(seen(s, ppp, size), *part)));
            painter.paint_in(&mut sheet, &ctx.tessellate(met.cloned().collect(), ppp), &self.last.1, ppp, *part);
            cut_corners_in(&mut sheet, cut, *part);
        }
        std::mem::take(&mut self.stale)
    }
}

/// How many pixels of a row are off, at each of its ends, where the corners are cut.
fn off(cut: f32, y: usize, h: usize) -> usize {
    (cut - y as f32).max(cut - (h - 1 - y) as f32).max(0.0) as usize
}
/// The sheet done: what is behind the window seen in its corners, cut by `cut` pixels, and nowhere else.
pub fn cut_corners(sheet: &mut Sheet, cut: f32) {
    cut_corners_in(sheet, cut, all_of(sheet.size));
}
fn cut_corners_in(sheet: &mut Sheet, cut: f32, part: Cut) {
    let [w, h] = sheet.size;
    let [x0, y0, x1, y1] = part.map(|v| v as usize);
    for y in y0..y1 {
        let (off, row) = (off(cut, y, h).min(w), &mut sheet.pixels[y * w..][..w]);
        row[x0..x1].iter_mut().for_each(|p| *p |= 0xff00_0000);
        row[x0..x1.min(off).max(x0)].fill(0);
        row[x0.max(w - off).min(x1)..x1].fill(0);
    }
}

/// A sheet as a PNG would have it: red, green, blue.
pub fn rgb(pixels: &[u32]) -> Vec<u8> {
    pixels.iter().flat_map(|p| [(p >> 16) as u8, (p >> 8) as u8, *p as u8]).collect()
}
