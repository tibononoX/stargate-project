//! The land baked for afar (docs/rust-plan/06, 9b y; the owner, 2026-12-22, of the land from 2,800 km against 754: "The 754km one should be what the
//! 2800km displays", then "Build the bake"): for each square of the map's coarser levels seen from far enough, a page of `SIDE` points a side, each
//! point the mean of the far land's own rules read some 0.6 km apart there; baked once by the card, read from afar at its size (farPages.wgsl
//! `bakedGround`). Here: which pages are wanted round an eye, which of the map's squares each is baked from, which are baked this beat and into which
//! page. The card does as told (draw's `afar.rs`).
use std::sync::atomic::Ordering;

use crate::map::ways::{V3, dot, face_point, face_way, long, unit, way_face};
use crate::tiles::{TILE, TileKey, finest, level_size};
use crate::worlds::{Placed, Squares};

/// Points along a page's side; pages held (some 134 MB on the card with their half sizes: twelve bytes a point, farPages.wgsl `Page_`).
pub const SIDE: u32 = 128;
pub const PAGES: usize = 512;
/// Its levels, each with its pages along a face of the cube: a square of the map's first level; one of its second; a quarter of one of those; a
/// sixteenth (as wide as one of its third level's).
pub const ACROSS: [u32; 4] = [6, 24, 48, 96];
/// The map's level each is baked from.
const FROM: [u32; 4] = [1, 2, 2, 2];
/// How many of the rules' places each way a point of a page is the mean of, by its level: as far apart as half the finest's points (some 0.6 km on a
/// world of 7,600 km, as wide as a pixel of its land drawn from 754 km, 2560 pixels across, where the finest pages begin to be read: so that what they
/// hold is what the land drawn live shows there); 3.9 km on the first level's, whose map is too coarse for more.
pub const READS: [u32; 4] = [4, 8, 4, 2];
/// Where each level's pages begin in the table the card reads them by; then each page's own row, how far it has come in (0 to 255); then how wide a
/// pixel is in the middle of the view, radians (an f32's bits): `TABLE` of them in all. farPages.wgsl reads them by these numbers.
const BEGINS: [usize; 4] = [0, 6 * 36, 6 * (36 + 576), 6 * (36 + 576 + 2304)];
const PLACES: usize = 6 * (36 + 576 + 2304 + 9216);
const PIXEL: usize = PLACES + PAGES;
pub const TABLE: usize = PIXEL + 1;
/// How many of the rules' readings a beat may bake (some 10 ns each on the owner's card, 2026-12-22: 2.7 ms): a page of the third level's, or four of the
/// finest; a quarter of one of the second level's, its 128 by 128 points of 8 by 8 reads, whose rows are baked over beats, so that no beat takes more.
const A_BEAT: u32 = SIDE * SIDE * 16;
/// How many of the map's squares it may ask for at once.
pub const ASKS: usize = 48;
/// For which pixels a page of each level is wanted, by how many times as wide as its points they are, log 2: from as wide as its points, where the
/// finer is wanted (the finest's from half as wide, to be there by the time a pixel is as wide as its points, where it is first read: farPages.wgsl
/// `bakedGround`), to twice as wide, where the coarser's points are as wide as the pixel (the second level's to 4 times, the first level's points being 4 times
/// as wide; the first level's always, which stands in for all). So a place has one level's page, but where a page reaches past the next level's.
const WANTED: [(f64, f64); 4] = [(-0.5, f64::INFINITY), (0.0, 2.0), (0.0, 1.0), (-1.0, 1.0)];
/// Room for the places wanted before the farthest past `PAGES` are let go, and for what a beat bakes, lays in and tells: never more in a beat,
/// so that a beat asks for no memory (desk's memory tests).
const ROOM: usize = 8 * PAGES;
const A_FEW: usize = 64;
/// How long a page takes to come in over what stood for it, s.
const FADE: f64 = 0.6;
/// As high as land stands, m: what is past the horizon may still be seen over it.
const HIGHEST: f64 = 9000.0;

/// The rows of the table that tell how far each page has come in.
pub fn fades() -> core::ops::Range<usize> {
    PLACES..PLACES + PAGES
}

/// A page's place: its level, its face, which along and down it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub level: u8,
    pub face: u8,
    pub i: u16,
    pub j: u16,
}
impl Leaf {
    /// Its row in the table.
    pub fn index(self) -> usize {
        let n = ACROSS[self.level as usize] as usize;
        BEGINS[self.level as usize] + (self.face as usize * n + self.j as usize) * n + self.i as usize
    }
    /// The map's square it is baked from.
    pub fn from(self) -> TileKey {
        let by = u32::from(self.level.saturating_sub(1));
        TileKey { level: FROM[self.level as usize], face: u32::from(self.face), i: u32::from(self.i) >> by, j: u32::from(self.j) >> by }
    }
    /// How many of the rules' readings its bake takes.
    pub fn reads(self) -> u32 {
        SIDE * SIDE * READS[self.level as usize].pow(2)
    }
}

/// The finest page a table (`Afar::table`) has there, `d` a way of any length on the map's frame: its place, which page (from 0), where in it (across,
/// down: 0 to 1).
pub fn there(table: &[u32], d: V3) -> Option<(Leaf, usize, [f64; 2])> {
    let (face, s, t) = way_face(d);
    (0..ACROSS.len()).rev().find_map(|l| {
        let [x, y] = [s, t].map(|v| v * f64::from(ACROSS[l]));
        let [i, j] = [x, y].map(|v| (v as u32).min(ACROSS[l] - 1) as u16);
        let leaf = Leaf { level: l as u8, face: face as u8, i, j };
        let page = table[leaf.index()].checked_sub(1)?;
        Some((leaf, page as usize, [x - f64::from(i), y - f64::from(j)]))
    })
}

/// A page baked this beat, or some of its rows: into which of them, of what; its first row and the one past its last; whether it is whole with them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Bake {
    pub page: u16,
    pub leaf: Leaf,
    pub rows: [u32; 2],
    pub whole: bool,
}

/// A page begun, its rows baked so far, counted from 1; whether it is new (shown and come in once whole) or baked again (shown as it was meanwhile).
#[derive(Clone, Copy, Debug)]
struct Begun {
    page: u16,
    leaf: Leaf,
    next: u32,
    new: bool,
}
/// A page of the second level's laid into its first level's (its size a quarter of a quarter: 32 points a side), at that place of it: so that the coarser
/// page shows what the finer map has, where that has been baked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Laid {
    pub from: u16,
    pub to: u16,
    pub at: [u32; 2],
}

#[derive(Clone, Copy, Debug)]
struct Held {
    leaf: Leaf,
    /// The last beat it was wanted; when it was first baked, s; in which season.
    seen: u64,
    came: f64,
    season: u32,
}

pub struct Afar {
    /// Each place's page, counted from 1; each page's place.
    of: Vec<u16>,
    held: Vec<Option<Held>>,
    begun: Option<Begun>,
    beat: u64,
    season: u32,
    wanted: Vec<(f64, Leaf)>,
    /// This beat's: the pages baked; those laid into their coarser ones after; the map's squares wanted for the next.
    pub bakes: Vec<Bake>,
    pub laid: Vec<Laid>,
    pub asks: Vec<TileKey>,
    /// Each place's page, counted from 1; then how far each page has come in, 0 to 255; then the pixel's width. The rows changed this beat (but
    /// pages' coming in); whether all of it is to be told again (the first beat: the card may hold another world's); whether pages are coming in
    /// (their rows, `fades`, told each beat while they are).
    pub table: Vec<u32>,
    pub rows: Vec<usize>,
    pub told: bool,
    pub coming_in: bool,
    /// Whether the card can bake a page in the beat it is told to (its program is there): none is baked till then, nor shown.
    pub able: bool,
    /// None shown nor baked, whatever is held (the reference drawing, rust-plan/13 step 0: the land as the map's finest level has it, everywhere).
    pub off: bool,
    /// How many of the squares it asked for have their room and are being made; the most pages wanted at once, before those past `PAGES` were let go.
    coming: usize,
    pub most: usize,
}
impl Default for Afar {
    fn default() -> Afar {
        Afar {
            of: vec![0; TABLE],
            held: vec![None; PAGES],
            begun: None,
            beat: 0,
            season: 0,
            wanted: Vec::with_capacity(ROOM),
            bakes: Vec::with_capacity(A_FEW),
            laid: Vec::with_capacity(A_FEW),
            asks: Vec::with_capacity(ASKS),
            table: vec![0; TABLE],
            rows: Vec::with_capacity(A_FEW),
            told: false,
            coming_in: false,
            able: false,
            off: false,
            coming: 0,
            most: 0,
        }
    }
}
impl Afar {
    /// Its pages to be baked again, as they are wanted, each shown as it was meanwhile: another season.
    pub fn anew(&mut self) {
        self.season += 1;
    }
    /// How many pages it holds.
    pub fn pages(&self) -> usize {
        self.held.iter().flatten().count()
    }
    /// Whether it is at work: a page baked this beat, or a square it asked for being made. Squares that find no room are not waited for.
    pub fn waits(&self) -> bool {
        !self.bakes.is_empty() || self.coming > 0
    }

    /// A beat: the pages an eye at `eye` (the map's frame, m) wants within `sides` (as `Hiding` has them), its pixels `pixel` radians wide, the
    /// nearest first; those it lacks baked as far as a beat may, once the map's squares they read are held, or those asked for; its table told. None
    /// of it with today's look or land.
    pub fn beat(&mut self, p: &Placed, squares: &Squares, (sides, pixel): (&[[f64; 4]], f64), eye: V3, now: f64) {
        self.bakes.clear();
        self.laid.clear();
        self.asks.clear();
        self.rows.clear();
        self.told = self.beat == 0;
        self.beat += 1;
        if !(p.mapped.facts.ranges && p.globe.from_high.load(Ordering::Relaxed)) {
            if self.held.iter().any(Option::is_some) {
                *self = Afar { season: self.season, beat: self.beat, able: self.able, off: self.off, ..Afar::default() };
                self.told = true;
            }
            return;
        }
        // (Off: its pixel's width told as none, so that no pixel is as wide as a page's point; nothing asked for.)
        if self.off {
            if self.table[PIXEL] != 0 {
                self.table[PIXEL] = 0;
                self.rows.push(PIXEL);
            }
            self.coming = 0;
            return;
        }
        let radius = p.globe.radius + p.globe.land[0];
        let levels = if finest(p.globe.radius / 1000.0) >= 2 { 4 } else { 1 };
        self.wanted.clear();
        let look = Look { eye, radius, sides, pixel, levels };
        for face in 0..6u8 {
            for (i, j) in (0..6u16).flat_map(|j| (0..6u16).map(move |i| (i, j))) {
                look.at(Leaf { level: 0, face, i, j }, &mut self.wanted);
            }
        }
        self.most = self.most.max(self.wanted.len());
        // (The coarsest first, which stand in for all; then the nearest.)
        self.wanted.sort_unstable_by(|a, b| (a.1.level != 0).cmp(&(b.1.level != 0)).then(a.0.total_cmp(&b.0)));
        self.wanted.truncate(PAGES);
        // (All it holds that is wanted kept first: none taken for another.)
        for (_, leaf) in &self.wanted {
            if let Some(page) = self.of[leaf.index()].checked_sub(1) {
                self.held[page as usize].as_mut().expect("held").seen = self.beat;
            }
        }
        let pixel_bits = (pixel as f32).to_bits();
        if self.table[PIXEL] != pixel_bits {
            self.table[PIXEL] = pixel_bits;
            self.rows.push(PIXEL);
        }
        let mut budget = if self.able { A_BEAT } else { 0 };
        // (A page begun in a beat before, its next rows first.)
        if let Some(b) = self.begun
            && budget > 0
        {
            self.rows_of(b, &mut budget, now);
        }
        for n in 0..self.wanted.len() {
            let leaf = self.wanted[n].1;
            let page = self.of[leaf.index()];
            if page != 0 && self.held[page as usize - 1].is_some_and(|h| h.season == self.season) || self.begun.is_some_and(|b| b.leaf == leaf) {
                continue;
            }
            // (Its square and those round it, which its map is read aside into: wanted till it is baked.)
            let key = leaf.from();
            let mut all = true;
            round_of(key, |k| {
                if squares.get(k).is_none() {
                    all = false;
                }
                if self.asks.len() < ASKS && !self.asks.contains(&k) {
                    self.asks.push(k);
                }
            });
            // (A page whole in what is left of the beat; or begun, its rows baked over beats, one such at a time.)
            if !all || budget == 0 || (leaf.reads() > budget && self.begun.is_some()) {
                continue;
            }
            let new = page == 0;
            let Some(page) = (if new { self.take(leaf, now) } else { Some(page) }) else { continue };
            self.held[page as usize - 1].as_mut().expect("held").season = self.season;
            self.rows_of(Begun { page, leaf, next: 0, new }, &mut budget, now);
        }
        self.lay();
        self.coming = self.asks.iter().filter(|k| squares.coming(**k)).count();
        // (How far each page has come in, while any is coming.)
        self.coming_in = self.held.iter().flatten().any(|h| now - h.came < FADE + 0.1);
        if self.coming_in {
            for (k, h) in self.held.iter().enumerate() {
                self.table[PLACES + k] = h.map_or(0, |h| (((now - h.came) / FADE).clamp(0.0, 1.0) * 255.0).round() as u32);
            }
        }
    }
    /// As many of a page's rows as are left of the beat's reads, at least one; once it is whole, a new page shown and come in from now.
    fn rows_of(&mut self, b: Begun, budget: &mut u32, now: f64) {
        let row = SIDE * READS[b.leaf.level as usize].pow(2);
        let to = (b.next + (*budget / row).max(1)).min(SIDE);
        *budget = budget.saturating_sub((to - b.next) * row);
        let whole = to == SIDE;
        self.bakes.push(Bake { page: b.page - 1, leaf: b.leaf, rows: [b.next, to], whole });
        self.begun = (!whole).then_some(Begun { next: to, ..b });
        if whole && b.new {
            self.table[b.leaf.index()] = u32::from(b.page);
            self.rows.push(b.leaf.index());
            self.held[b.page as usize - 1].as_mut().expect("held").came = now;
        }
    }
    /// A page for a place: one held by none, or the one wanted longest ago, not this beat. Counted from 1.
    fn take(&mut self, leaf: Leaf, now: f64) -> Option<u16> {
        let k = self.held.iter().position(Option::is_none).or_else(|| {
            let old = self.held.iter().enumerate().filter_map(|(k, h)| h.filter(|h| h.seen < self.beat).map(|h| (k, h.seen)));
            old.min_by_key(|o| o.1).map(|o| o.0)
        })?;
        if let Some(was) = self.held[k] {
            self.of[was.leaf.index()] = 0;
            self.table[was.leaf.index()] = 0;
            self.rows.push(was.leaf.index());
        }
        // (A page begun given to another: what was baked of it lost.)
        if self.begun.is_some_and(|b| usize::from(b.page) == k + 1) {
            self.begun = None;
        }
        self.held[k] = Some(Held { leaf, seen: self.beat, came: now, season: self.season });
        self.of[leaf.index()] = k as u16 + 1;
        Some(k as u16 + 1)
    }
    /// Each page of the second level's baked laid into its first level's; each of the first level's baked, all its second level's held laid in.
    fn lay(&mut self) {
        for b in 0..self.bakes.len() {
            let Bake { page, leaf, whole, .. } = self.bakes[b];
            if !whole {
                continue;
            }
            match leaf.level {
                1 => {
                    let up = Leaf { level: 0, i: leaf.i / 4, j: leaf.j / 4, ..leaf };
                    // (Once it is whole: till then, laid in as it is made so.)
                    if let Some(to) = self.of[up.index()].checked_sub(1)
                        && self.table[up.index()] != 0
                    {
                        self.laid.push(Laid { from: page, to, at: [u32::from(leaf.i % 4) * SIDE / 4, u32::from(leaf.j % 4) * SIDE / 4] });
                    }
                }
                0 => {
                    for (a, c) in (0..4u16).flat_map(|c| (0..4u16).map(move |a| (a, c))) {
                        let down = Leaf { level: 1, i: leaf.i * 4 + a, j: leaf.j * 4 + c, ..leaf };
                        let Some(from) = self.of[down.index()].checked_sub(1) else { continue };
                        // (Laid in already, if it was made whole this beat too; not if it is not whole yet.)
                        if !self.bakes.iter().any(|b| b.leaf == down) && self.table[down.index()] != 0 {
                            self.laid.push(Laid { from, to: page, at: [u32::from(a) * SIDE / 4, u32::from(c) * SIDE / 4] });
                        }
                    }
                }
                _ => {}
            }
        }
    }
}

/// What an eye sees of the pages.
struct Look<'a> {
    eye: V3,
    radius: f64,
    sides: &'a [[f64; 4]],
    pixel: f64,
    levels: u8,
}
impl Look<'_> {
    /// A place and those finer within it, each if it is seen as near as its level's pages are wanted for, with how near it is.
    fn at(&self, leaf: Leaf, wanted: &mut Vec<(f64, Leaf)>) {
        let (face, l) = (usize::from(leaf.face), usize::from(leaf.level));
        let n = f64::from(ACROSS[l]);
        let corner = |a: f64, b: f64| face_way(face, (f64::from(leaf.i) + a) / n, (f64::from(leaf.j) + b) / n).map(|v| v * self.radius);
        let c = corner(0.5, 0.5);
        let off = |a: V3, b: V3| long([a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
        let r = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().fold(0.0f64, |r, (a, b)| r.max(off(c, corner(*a, *b)))) + HIGHEST;
        let (far, d) = (long(self.eye), off(self.eye, c));
        // (Past the horizon, as far as its highest land could still be seen over it; or out of the eye's sides.)
        if far > self.radius {
            let sees = (far * far - self.radius * self.radius).sqrt() + ((self.radius + HIGHEST).powi(2) - self.radius * self.radius).sqrt();
            if d - r > sees {
                return;
            }
        }
        if self.sides.iter().any(|s| dot([s[0], s[1], s[2]], c) + s[3] < -r) {
            return;
        }
        // (How wide a point of it is, m: as its face's middle has them, less towards its edges and corners, as the cube's are.)
        let (s, t) = ((2.0 * f64::from(leaf.i) + 1.0) / n - 1.0, (2.0 * f64::from(leaf.j) + 1.0) / n - 1.0);
        let point = self.radius * 2.0 / (n * f64::from(SIDE)) * (1.0 + s * s + t * t).powf(-0.75);
        let near = (d - r).max(far - self.radius - HIGHEST).max(1.0);
        // (A pixel as wide as the far land reads its pages by: so far away, its ground seen so slant there, the sphere's; farPages.wgsl `bakedGround`.)
        let to = [self.eye[0] - c[0], self.eye[1] - c[1], self.eye[2] - c[2]];
        let slant = (dot(to, c) / (long(to) * long(c)).max(1.0)).max(0.05);
        let wide = 0.7 * (1.0 + 1.0 / (slant * slant)).sqrt();
        let size = |x: f64| (x * self.pixel * wide / point).log2();
        let (lo, hi) = WANTED[l];
        if size(d + r) >= lo && size(near) <= hi && wanted.len() < wanted.capacity() {
            wanted.push((near, leaf));
        }
        // (Its finer pages, if any of it is near enough for them: theirs are four times, then twice, as fine.)
        let (by, step) = match l {
            0 if self.levels > 1 => (4, 2.0),
            1 | 2 => (2, 1.0),
            _ => return,
        };
        if size(near) + step > WANTED[l + 1].1 {
            return;
        }
        for (a, b) in (0..by).flat_map(|b| (0..by).map(move |a| (a, b))) {
            self.at(Leaf { level: leaf.level + 1, face: leaf.face, i: leaf.i * by + a, j: leaf.j * by + b }, wanted);
        }
    }
}

/// A square of the map and the eight round it, past its face's edges too: those its map is read aside into (`asideOf`: some 0.015 radii, less than one
/// of the second level's squares).
fn round_of(key: TileKey, mut put: impl FnMut(TileKey)) {
    let n = level_size(key.level) / TILE;
    let at = |v: f64| ((v * f64::from(n)).floor().max(0.0) as u32).min(n - 1);
    for (a, b) in (-1..=1).flat_map(|b| (-1..=1).map(move |a| (a, b))) {
        let (s, t) = ((f64::from(key.i) + 0.5 + f64::from(a)) / f64::from(n), (f64::from(key.j) + 0.5 + f64::from(b)) / f64::from(n));
        let (face, s, t) = if (0.0..1.0).contains(&s) && (0.0..1.0).contains(&t) { (key.face as usize, s, t) } else { way_face(unit(face_point(key.face as usize, s, t))) };
        let k = TileKey { level: key.level, face: face as u32, i: at(s), j: at(t) };
        put(k);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The finest page of a place found back by a way in it, and where in it; a coarser one where the finer is not made; none where none is.
    #[test]
    fn a_place_s_finest_page_is_found() {
        let mut table = vec![0; TABLE];
        let (coarse, fine) = (Leaf { level: 0, face: 4, i: 2, j: 3 }, Leaf { level: 3, face: 4, i: 40, j: 50 });
        (table[coarse.index()], table[fine.index()]) = (7, 9);
        let (leaf, page, [x, y]) = there(&table, face_way(4, 40.25 / 96.0, 50.75 / 96.0)).expect("its finest");
        assert!(leaf == fine && page == 8 && (x - 0.25).abs() < 1e-9 && (y - 0.75).abs() < 1e-9, "{leaf:?} {page} {x} {y}");
        let (leaf, page, _) = there(&table, face_way(4, 41.5 / 96.0, 50.5 / 96.0)).expect("its coarser");
        assert!(leaf == coarse && page == 6);
        assert!(there(&table, face_way(4, 0.1, 0.1)).is_none() && there(&table, face_way(1, 0.42, 0.52)).is_none());
    }

    #[test]
    fn each_place_has_its_own_row() {
        let mut rows = vec![false; PLACES];
        for (l, n) in ACROSS.iter().enumerate() {
            for (face, i, j) in (0..6u8).flat_map(|f| (0..*n as u16).flat_map(move |j| (0..*n as u16).map(move |i| (f, i, j)))) {
                let k = Leaf { level: l as u8, face, i, j }.index();
                assert!(!rows[k], "{l} {face} {i} {j}");
                rows[k] = true;
            }
        }
        assert!(rows.iter().all(|r| *r));
    }

    #[test]
    fn the_far_land_reads_the_table_as_it_is() {
        let rules = include_str!("../../rules/farPages.wgsl");
        // (Read finest first there: its levels' pages along a face each half as many as the one before, the coarsest a sixteenth.)
        assert_eq!([3, 2, 1, 0].map(|l| (ACROSS[3] / ACROSS[l]).ilog2()), [0, 1, 2, 4]);
        assert!(ACROSS.iter().all(|n| ACROSS[3].is_multiple_of(*n)));
        for said in [
            format!("let begins: i32 = select(select(select({}, {}, level == 2), {}, level == 1), {}, level == 0);", BEGINS[0], BEGINS[1], BEGINS[2], BEGINS[3]),
            format!("const BAKED_FADES_: i32 = {PLACES};"),
            format!("const BAKED_PIXEL_: i32 = {PIXEL};"),
            "let finer: f32 = select(f32(level), 4.0, level == 3);".into(),
            format!("let n: f32 = {}.0 * exp2(-finer);", ACROSS[3]),
            format!("world_.R_ * 2.0 / ({}.0 * BAKED_SIDE_)", ACROSS[3]),
            format!("const BAKED_SIDE_: f32 = {SIDE}.0;"),
        ] {
            assert!(rules.contains(&said), "farPages.wgsl lacks: {said}");
        }
    }

    #[test]
    fn a_square_and_the_eight_round_it_past_its_face() {
        let mut round = Vec::new();
        round_of(TileKey { level: 2, face: 0, i: 0, j: 5 }, |k| round.push(k));
        assert_eq!(round.len(), 9);
        let mut faces: Vec<u32> = round.iter().map(|k| k.face).collect();
        faces.sort_unstable();
        faces.dedup();
        assert_eq!(faces.len(), 2, "{round:?}");
        // (Its own face's to its right, the next face's to its left, each one of its own.)
        assert!(round.contains(&TileKey { level: 2, face: 0, i: 1, j: 5 }));
        let mut keys = round.clone();
        keys.sort_unstable_by_key(|k| (k.face, k.i, k.j));
        keys.dedup();
        assert_eq!(keys.len(), 9);
    }
}
