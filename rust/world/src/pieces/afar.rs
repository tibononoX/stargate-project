//! The land baked for afar (docs/rust-plan/06, 9b y; the owner, 2026-12-22, of the land from 2,800 km against 754: "The 754km one should be what the
//! 2800km displays", then "Build the bake"): for each square of the map's coarser levels seen from far enough, a page of `SIDE` points a side, each
//! point the mean of the far land's own rules read some 0.6 km apart there; baked once by the card, read from afar at its size (farPages.wgsl
//! `bakedGround`). Here: which pages are wanted round an eye, which of the map's squares each is baked from, which are baked this beat and into which
//! page. The card does as told (draw's `afar.rs`).
use std::sync::atomic::Ordering;

use super::bounds::Bounds;
use super::nodes::Node;
use crate::map::ways::{V3, aside, dot, face_point, face_way, long, unit, way_face};
use crate::tiles::{TILE, TileKey, finest, level_size};
use crate::worlds::{Placed, Squares};

/// Points along a page's side; pages held (some 134 MB on the card with their half sizes: twelve bytes a point, farPages.wgsl `Page_`).
pub const SIDE: u32 = 128;
pub const PAGES: usize = 512;
/// Its levels, each with its pages along a face of the cube: a square of the map's first level; one of its second; a quarter of one of those; one of its
/// third; a quarter of one of those; one of its fourth (a point some 0.24 km wide on a world of 7,600 km).
pub const ACROSS: [u32; LEVELS] = [6, 24, 48, 96, 192, 384];
pub const LEVELS: usize = 6;
/// The depth of the land's pieces as wide as each level's pages (`Leaf::node`).
const DEPTHS: [u8; LEVELS] = [1, 3, 4, 5, 6, 7];
/// The map's level each is baked from, or the finest its world has: from its third, whose cells are twice their points, at 48 and 96 a face (rust-plan/13,
/// step 3): from its second, a cell 7.4 km wide on such a world, half of it shelf and half deep sea, was all drawn deep, a shelf's outer edge some 5 km
/// short of its place.
const FROM: [u32; LEVELS] = [1, 2, 3, 3, 3, 4];
/// How many of the land's places each way a point of a page is the mean of, by its level: each worked out by the pieces' own rule, as wide as they are apart
/// (some 60 m on the finest level's of a world of 7,600 km, 1 km on the second's, 4 km on the first's). (8 each way on the second's took the card three
/// times longer than as many readings of the others: too few points at once.)
pub const READS: [u32; LEVELS] = [4, 4, 4, 2, 2, 2];
/// Where each level's pages begin in the table the card reads them by; then each page's own row, how far it has come in (0 to 255); then how wide a
/// pixel is in the middle of the view, radians (an f32's bits): `TABLE` of them in all. farPages.wgsl reads them by these numbers.
const BEGINS: [usize; LEVELS] = [begins(0), begins(1), begins(2), begins(3), begins(4), begins(5)];
const PLACES: usize = begins(LEVELS);
const fn begins(level: usize) -> usize {
    if level == 0 { 0 } else { begins(level - 1) + 6 * (ACROSS[level - 1] * ACROSS[level - 1]) as usize }
}
const PIXEL: usize = PLACES + PAGES;
pub const TABLE: usize = PIXEL + 1;
/// How many times a beat's bakes may work out the land (`Leaf::reads`; some 1 to 2.5 ms on the owner's card, 2026-12-22): a page of the three finest levels', two
/// fifths of a coarser one's, whose rows are baked over beats, so that no beat takes more.
pub const A_BEAT: u32 = SIDE * SIDE * 8;
/// The same in a beat that nobody sees (`Land::hurried`): `BAKES` pages of the finest levels'.
const A_BEAT_HURRIED: u32 = SIDE * SIDE * 5 * BAKES as u32;
/// The most pages baked in a beat, whatever their reads: as many as the card has room for (draw's `afar.rs`).
pub const BAKES: usize = 8;
/// How many of the map's squares it may ask for at once (`worlds::squares::BAKED` holds them all).
pub const ASKS: usize = 112;
/// For which pixels a page of each level is wanted, by how many times as wide as its points they are, log 2: from as wide as its points, where the
/// finer is wanted (the finest's from half as wide, to be there by the time a pixel is as wide as its points, where it is first read: farPages.wgsl
/// `bakedGround`), to twice as wide, where the coarser's points are as wide as the pixel (the second level's to 4 times, the first level's points being 4 times
/// as wide; the first level's always, which stands in for all). So a place has one level's page, but where a page reaches past the next level's,
/// and over the last 0.3 of each level's sizes, where its page gives way to the coarser by degrees (`BAKED_GIVES_`): that one is wanted from there on.
const WANTED: [(f64, f64); LEVELS] = [(-0.5, f64::INFINITY), (-0.3, 2.0), (-0.3, 1.0), (-0.3, 1.0), (-0.3, 1.0), (-1.0, 1.0)];
/// Room for the places wanted before the farthest past `PAGES` are let go, and for what a beat bakes, lays in and tells: never more in a beat,
/// so that a beat asks for no memory (desk's memory tests).
const ROOM: usize = 8 * PAGES;
const A_FEW: usize = 64;
/// How many parts a side of a page is cut in, to tell which of the map's squares it is baked from.
const OVER: u32 = 4;
/// Pages laid into their coarser ones in a beat, but those of a page just baked.
const LAID: usize = 4;
/// How many pages of another season are let go in a beat, at most.
const LET_GO: usize = 16;
/// How long a page takes to come in over what stood for it, s.
const FADE: f64 = 0.6;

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
    /// The map's squares of a level (`from_level`) it is baked from, some of them told more than once: those its map is read in, which is read aside of its
    /// place (`aside`, as the shaders' `asideOf`: up to 0.005 radii, one of the fourth level's squares). By ways over it a quarter of it apart, and
    /// those as far round each as half the way to the next and a little more, as wide as that reading may stretch them. None of level 0: a moon so small
    /// (under some 18 km in radius, `finest`) has its whole map alone. (Told as squares of a level there is none of, they ended the game: ticket 305.)
    pub fn from(self, level: u32, radius_km: f64, mut put: impl FnMut(TileKey)) {
        if level == 0 {
            return;
        }
        let (n, across) = (f64::from(level_size(level) / TILE), f64::from(ACROSS[self.level as usize]));
        let round = 1.1 * n / across / f64::from(OVER);
        // (A hundred places in a few squares: one told among the last few is not told again, each being looked up by who asks.)
        let (mut last, mut told) = ([None; 8], 0);
        for (a, b) in (0..=OVER).flat_map(|b| (0..=OVER).map(move |a| (a, b))) {
            let at = |of: u16, k: u32| (f64::from(of) + f64::from(k) / f64::from(OVER)) / across;
            let (face, s, t) = way_face(aside(face_way(self.face as usize, at(self.i, a), at(self.j, b)), radius_km));
            for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
                let key = there_past(TileKey { level, face: face as u32, i: 0, j: 0 }, [s * n + round * x, t * n + round * y].map(|v| v.floor() as i64));
                if !last.contains(&Some(key)) {
                    last[told % last.len()] = Some(key);
                    told += 1;
                    put(key);
                }
            }
        }
    }
    /// The piece of land as wide as it: its level's pages are as many along a face as its depth's pieces.
    pub fn node(self) -> Node {
        Node { face: self.face, depth: DEPTHS[self.level as usize], i: self.i.into(), j: self.j.into() }
    }
    /// The map's level it is baked from, of a world whose finest is `finest`.
    pub fn from_level(self, finest: u32) -> u32 {
        FROM[self.level as usize].min(finest)
    }
    /// How many times its bake works out the land: at each of its points' reads, and four times more for its slope.
    pub fn reads(self) -> u32 {
        SIDE * SIDE * (READS[self.level as usize].pow(2) + 4)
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
    /// The map's level it is baked from.
    pub from: u32,
}

/// A page begun, its rows baked so far, counted from 1; whether it is new (shown and come in once whole) or baked again (shown as it was meanwhile).
#[derive(Clone, Copy, Debug)]
struct Begun {
    page: u16,
    leaf: Leaf,
    from: u32,
    next: u32,
    new: bool,
}
/// A page laid into the coarser one it is in, its half size as wide as its part of it: which part, along and down, of `by` each way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Laid {
    pub from: u16,
    pub to: u16,
    pub at: [u32; 2],
    pub by: u32,
}

#[derive(Clone, Copy, Debug)]
struct Held {
    leaf: Leaf,
    /// The last beat it was wanted; when it was first baked, s; in which season.
    seen: u64,
    came: f64,
    season: u32,
    /// Whether it is laid into its coarser one as it is now.
    laid: bool,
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
    /// All of it to be told the next beat: what this one's told was not taken, or another scene is to draw it (its pages with it).
    pub all: bool,
    /// Whether the card can bake a page in the beat it is told to (its program is there): none is baked till then, nor shown.
    pub able: bool,
    /// More baked in a beat, which nobody sees (`Land::hurried`).
    pub hurried: bool,
    /// How many times one that is seen may work out the land (`A_BEAT`; fewer where the card cannot follow).
    pub reads: u32,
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
            hurried: false,
            reads: A_BEAT,
            off: false,
            all: false,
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
    /// None of its pages held, all of its table told again: as if new, for the card as it is.
    pub(super) fn afresh(&mut self) {
        *self = Afar { season: self.season, able: self.able, off: self.off, hurried: self.hurried, reads: self.reads, ..Afar::default() };
    }
    /// How many pages it holds.
    pub fn pages(&self) -> usize {
        self.held.iter().flatten().count()
    }
    /// How many it holds of each level, the coarsest first; how many it wants now.
    pub fn many(&self) -> ([usize; LEVELS], usize) {
        let mut many = [0; LEVELS];
        self.held.iter().flatten().for_each(|h| many[h.leaf.level as usize] += 1);
        (many, self.wanted.len())
    }
    /// Whether it is at work: a page baked this beat, or a square it asked for being made. Squares that find no room are not waited for.
    pub fn waits(&self) -> bool {
        !self.bakes.is_empty() || self.coming > 0
    }

    /// A beat: the pages an eye at `eye` (the map's frame, m) wants within `sides` (as `Hiding` has them), its pixels `pixel` radians wide, the
    /// nearest first; those it lacks baked as far as a beat may, once the map's squares they read are held, or those asked for; its table told. `bounds`: its land's. None
    /// of it with today's look or land.
    pub fn beat(&mut self, p: &Placed, squares: &Squares, (sides, pixel, bounds): (&[[f64; 4]], f64, &Bounds), eye: V3, now: f64) {
        let all = std::mem::take(&mut self.all);
        // (Bakes the card never took: baked again.)
        self.season += u32::from(all && !self.bakes.is_empty());
        self.bakes.clear();
        self.laid.clear();
        self.asks.clear();
        self.rows.clear();
        self.told = all || self.beat == 0;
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
        let finest = finest(p.globe.radius / 1000.0);
        let levels = if finest >= 2 { LEVELS as u8 } else { 1 };
        self.wanted.clear();
        let look = Look { eye, radius, sides, pixel, levels, lowest: bounds.lowest, heights: &|n| bounds.of(n) };
        for face in 0..6u8 {
            for (i, j) in (0..6u16).flat_map(|j| (0..6u16).map(move |i| (i, j))) {
                look.at(Leaf { level: 0, face, i, j }, &mut self.wanted);
            }
        }
        self.most = self.most.max(self.wanted.len());
        in_room(&mut self.wanted);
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
        let mut budget = if self.able { [self.reads, A_BEAT_HURRIED][usize::from(self.hurried)] } else { 0 };
        // (A page begun in a beat before, its next rows first.)
        if let Some(b) = self.begun
            && budget > 0
        {
            self.rows_of(b, &mut budget, now);
        }
        for n in 0..self.wanted.len() {
            // (All it may ask for asked for: the rest in their turn.)
            if self.asks.len() == ASKS {
                break;
            }
            let leaf = self.wanted[n].1;
            let page = self.of[leaf.index()];
            if page != 0 && self.held[page as usize - 1].is_some_and(|h| h.season == self.season) || self.begun.is_some_and(|b| b.leaf == leaf) {
                continue;
            }
            // (The squares its map is read in: wanted till it is baked.)
            let mut all = true;
            leaf.from(leaf.from_level(finest), p.globe.radius / 1000.0, |k| {
                if squares.baked(k).is_none() {
                    all = false;
                }
                if self.asks.len() < ASKS && !self.asks.contains(&k) {
                    self.asks.push(k);
                }
            });
            // (A page whole in what is left of the beat; or begun, its rows baked over beats, one such at a time.)
            if !all || budget == 0 || self.bakes.len() == BAKES || (leaf.reads() > budget && self.begun.is_some()) {
                continue;
            }
            let new = page == 0;
            let Some(page) = (if new { self.take(leaf, now) } else { Some(page) }) else { continue };
            let held = self.held[page as usize - 1].as_mut().expect("held");
            (held.season, held.laid) = (self.season, false);
            self.rows_of(Begun { page, leaf, from: leaf.from_level(finest), next: 0, new }, &mut budget, now);
        }
        self.lay(now);
        self.outlived();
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
        let row = b.leaf.reads() / SIDE;
        let to = (b.next + (*budget / row).max(1)).min(SIDE);
        *budget = budget.saturating_sub((to - b.next) * row);
        let whole = to == SIDE;
        self.bakes.push(Bake { page: b.page - 1, leaf: b.leaf, rows: [b.next, to], whole, from: b.from });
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
        self.held[k] = Some(Held { leaf, seen: self.beat, came: now, season: self.season, laid: false });
        self.of[leaf.index()] = k as u16 + 1;
        Some(k as u16 + 1)
    }
    /// Pages of another season that nobody wants now let go, a few a beat, each once the one it lies in is of this season: the finest there is is the one shown, and only
    /// what is wanted is baked again. Those round a gate, baked as its world was opened, stayed a green cross in its winter seen from space (ticket 273).
    fn outlived(&mut self) {
        let mut few = 0;
        for k in 0..self.held.len() {
            let Some(h) = self.held[k].filter(|h| h.season != self.season && h.seen < self.beat && h.leaf.level > 0) else { continue };
            if !self.stands_in(h.leaf) || self.begun.is_some_and(|b| usize::from(b.page) == k + 1) {
                continue;
            }
            (self.of[h.leaf.index()], self.table[h.leaf.index()], self.held[k]) = (0, 0, None);
            self.rows.push(h.leaf.index());
            few += 1;
            if few == LET_GO {
                break;
            }
        }
    }
    /// Whether the page a place lies in, the nearest coarser one held, is shown and whole as this season has it.
    fn stands_in(&self, mut leaf: Leaf) -> bool {
        while leaf.level > 0 {
            let by = finer(leaf.level - 1).unwrap_or(1);
            leaf = Leaf { level: leaf.level - 1, i: leaf.i / by, j: leaf.j / by, ..leaf };
            if let Some(page) = self.of[leaf.index()].checked_sub(1) {
                let of_now = self.held[page as usize].is_some_and(|h| h.season == self.season);
                return of_now && self.table[leaf.index()] != 0 && self.begun.is_none_or(|b| b.leaf != leaf);
            }
        }
        false
    }
    /// Each page's finer ones laid into it, their half sizes in its points' place, so that a coarser page shows what the finest land has wherever that
    /// was baked: as it is baked, all those held; after, each finer one once it has come in whole, when nothing of the coarser one is seen there any
    /// more, a few a beat. What is laid in goes on up by the same way.
    fn lay(&mut self, now: f64) {
        for b in 0..self.bakes.len() {
            let Bake { page, leaf, whole, .. } = self.bakes[b];
            let Some(by) = finer(leaf.level).filter(|_| whole) else { continue };
            for (a, c) in (0..by).flat_map(|c| (0..by).map(move |a| (a, c))) {
                let down = Leaf { level: leaf.level + 1, i: leaf.i * by + a, j: leaf.j * by + c, ..leaf };
                let Some(from) = self.of[down.index()].checked_sub(1) else { continue };
                if self.table[down.index()] != 0 && self.held[from as usize].is_some_and(|h| h.season == self.season) {
                    self.laid.push(Laid { from, to: page, at: [u32::from(a), u32::from(c)], by: u32::from(by) });
                }
            }
        }
        let mut few = 0;
        for k in 0..self.held.len() {
            let Some(h) = self.held[k].filter(|h| !h.laid && h.leaf.level > 0 && h.season == self.season && now - h.came > FADE) else { continue };
            if self.table[h.leaf.index()] == 0 || self.begun.is_some_and(|b| usize::from(b.page) == k + 1) {
                continue;
            }
            let by = finer(h.leaf.level - 1).unwrap_or(1);
            let up = Leaf { level: h.leaf.level - 1, i: h.leaf.i / by, j: h.leaf.j / by, ..h.leaf };
            // (None to lay it in, or not of this season yet: laid as that one is baked.)
            let to = self.of[up.index()].checked_sub(1).filter(|to| self.table[up.index()] != 0 && self.held[*to as usize].is_some_and(|u| u.season == self.season));
            if let Some(to) = to {
                if few == LAID {
                    break;
                }
                few += 1;
                let at = [u32::from(h.leaf.i % by), u32::from(h.leaf.j % by)];
                self.laid.push(Laid { from: k as u16, to, at, by: u32::from(by) });
                if let Some(u) = &mut self.held[to as usize] {
                    u.laid = false;
                }
            }
            if let Some(h) = &mut self.held[k] {
                h.laid = true;
            }
        }
    }
}

/// How many times as fine the next level's pages are, along a side; none finer than the finest.
fn finer(level: u8) -> Option<u16> {
    let l = usize::from(level);
    Some((ACROSS.get(l + 1)? / ACROSS[l]) as u16)
}

/// What an eye sees of the pages.
/// The pages wanted that there is room for, in the order they are baked in: the coarsest first, which stand in for all; then the nearest. Past `PAGES`, the finest are left
/// out first, the farthest of them: a coarser page stands in for a finer, and nothing for it. (By how near they are alone, a small moon's finest had pushed out those between:
/// its ground was in squares, read from a page here and worked out as the near land beside it; ticket 304.)
fn in_room(wanted: &mut Vec<(f64, Leaf)>) {
    if wanted.len() > PAGES {
        wanted.sort_unstable_by(|a, b| a.1.level.cmp(&b.1.level).then(a.0.total_cmp(&b.0)));
        wanted.truncate(PAGES);
    }
    wanted.sort_unstable_by(|a, b| (a.1.level != 0).cmp(&(b.1.level != 0)).then(a.0.total_cmp(&b.0)));
}

struct Look<'a> {
    eye: V3,
    radius: f64,
    sides: &'a [[f64; 4]],
    pixel: f64,
    levels: u8,
    /// Its lowest ground, and a piece's own lowest and highest, m (`Bounds`).
    lowest: f64,
    heights: &'a dyn Fn(Node) -> [f64; 2],
}
impl Look<'_> {
    /// A place and those finer within it, each if it is seen as near as its level's pages are wanted for, with how near it is.
    fn at(&self, leaf: Leaf, wanted: &mut Vec<(f64, Leaf)>) {
        let (face, l) = (usize::from(leaf.face), usize::from(leaf.level));
        let n = f64::from(ACROSS[l]);
        let corner = |a: f64, b: f64| face_way(face, (f64::from(leaf.i) + a) / n, (f64::from(leaf.j) + b) / n).map(|v| v * self.radius);
        let c = corner(0.5, 0.5);
        let off = |a: V3, b: V3| long([a[0] - b[0], a[1] - b[1], a[2] - b[2]]);
        let r = [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)].iter().fold(0.0f64, |r, (a, b)| r.max(off(c, corner(*a, *b))));
        let (far, d) = (long(self.eye), off(self.eye, c));
        // (Past the horizon, over its world's lowest ground, as far as its own highest could still be seen over it; or out of the eye's sides, its own ground.)
        let [low, high] = (self.heights)(leaf.node());
        let round = r * (1.0 + high.max(0.0) / self.radius) + 0.5 * (high - low);
        let stands = c.map(|v| v * (1.0 + 0.5 * (low + high) / self.radius));
        let over = self.radius + self.lowest.min(0.0);
        if far > over {
            let sees = (far * far - over * over).sqrt() + ((self.radius + high).powi(2) - over * over).max(0.0).sqrt();
            if off(self.eye, stands) - round > sees {
                return;
            }
        }
        if self.sides.iter().any(|s| dot([s[0], s[1], s[2]], stands) + s[3] < -round) {
            return;
        }
        // (How wide a pixel is at a place of it so far off, in its points, log 2, as the far land reads its pages by: the sphere's own ground, how far it is and how slant it
        // is seen there, whatever stands on it; farPages.wgsl `bakedGround`. Its points as its face's middle has them, less towards its edges and corners, as the cube's are:
        // their widest and narrowest of it, `by` -1 and 1. By its world's highest land, which a small moon has 35 km over its sea, all of it was a step from the eye.)
        let (s, t) = ((2.0 * f64::from(leaf.i) + 1.0) / n - 1.0, (2.0 * f64::from(leaf.j) + 1.0) / n - 1.0);
        let size = |x: f64, by: f64| {
            let [s, t] = [s, t].map(|v| (v.abs() + by / n).max(0.0));
            let point = self.radius * 2.0 / (n * f64::from(SIDE)) * (1.0 + s * s + t * t).powf(-0.75);
            let slant = ((far * far - self.radius * self.radius - x * x) / (2.0 * self.radius * x)).max(0.05);
            (x * self.pixel * 0.7 * (1.0 + 1.0 / (slant * slant)).sqrt() / point).log2()
        };
        let near = (d - r).max((far - self.radius).abs()).max(1.0);
        let (lo, hi) = WANTED[l];
        if size(d + r, 1.0) >= lo && size(near, -1.0) <= hi && wanted.len() < wanted.capacity() {
            wanted.push((near, leaf));
        }
        // (Its finer pages, if any of it is near enough for them: theirs are four times, then twice, as fine.)
        let (by, step) = match l {
            0 if self.levels > 1 => (4, 2.0),
            0 => return,
            _ if l + 1 < LEVELS => (2, 1.0),
            _ => return,
        };
        if size(near, -1.0) + step > WANTED[l + 1].1 {
            return;
        }
        for (a, b) in (0..by).flat_map(|b| (0..by).map(move |a| (a, b))) {
            self.at(Leaf { level: leaf.level + 1, face: leaf.face, i: leaf.i * by + a, j: leaf.j * by + b }, wanted);
        }
    }
}

/// The square at a place along and down a face, past its edges too: there, the next face's.
fn there_past(of: TileKey, [i, j]: [i64; 2]) -> TileKey {
    let n = level_size(of.level) / TILE;
    if [i, j].iter().all(|v| (0..i64::from(n)).contains(v)) {
        return TileKey { i: i as u32, j: j as u32, ..of };
    }
    let at = |v: f64| ((v * f64::from(n)).floor().max(0.0) as u32).min(n - 1);
    let (face, s, t) = way_face(unit(face_point(of.face as usize, (i as f64 + 0.5) / f64::from(n), (j as f64 + 0.5) / f64::from(n))));
    TileKey { level: of.level, face: face as u32, i: at(s), j: at(t) }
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

    /// A moon of 370 km whose land stands up to 35 km over its sea, seen from 25 km: few more pages wanted than there is room for, all round the eye, and the coarser all
    /// kept. Its highest land taken for all of it, 2,400 were in the view alone, and the finest pushed out those between (ticket 304). Past the room, the finest are left out.
    #[test]
    fn a_high_moon_s_pages_have_room() {
        let (radius, high) = (370e3, 25e3);
        let up = unit([0.3, 0.2, 1.0]);
        // (None out of its sides: all it has to its horizon, and land 35 km high everywhere.)
        let pixel = 2.0 * 30f64.to_radians().tan() / 900.0;
        let look = Look { eye: up.map(|v| v * (radius + high)), radius, sides: &[], pixel, levels: LEVELS as u8, lowest: 0.0, heights: &|_| [0.0, 35e3] };
        let mut wanted = Vec::with_capacity(ROOM);
        for (face, i, j) in (0..6u8).flat_map(|f| (0..36u16).map(move |k| (f, k % 6, k / 6))) {
            look.at(Leaf { level: 0, face, i, j }, &mut wanted);
        }
        // (Straight under the eye, a pixel of some 30 m: twice a point of the finest, as wide as the next's.)
        let of = |wanted: &[(f64, Leaf)]| [0, 1, 2, 3, 4, 5].map(|l| wanted.iter().filter(|w| w.1.level == l).count());
        let (all, were) = (wanted.len(), of(&wanted));
        assert!(all < 2 * PAGES && (1..5).all(|l| were[l] > 0), "{were:?}");
        in_room(&mut wanted);
        let kept = of(&wanted);
        assert!(wanted.len() == all.min(PAGES) && kept[..4] == were[..4], "{were:?} {kept:?}");
        assert!(wanted.iter().skip_while(|w| w.1.level == 0).is_sorted_by(|a, b| a.0 <= b.0));
        // (Twice the room, the finest the nearest of all: the coarser kept whole.)
        let mut many: Vec<(f64, Leaf)> = (0..2 * PAGES).map(|k| (k as f64, Leaf { level: if k < PAGES { 5 } else { 2 + (k % 3) as u8 }, face: 0, i: k as u16 % 48, j: 0 })).collect();
        in_room(&mut many);
        assert!(many.len() == PAGES && many.iter().all(|w| w.1.level < 5));
    }

    /// A page of another season that nobody wants is let go once the one it lies in is of this season, and not before; one wanted stays shown till it is baked again.
    #[test]
    fn a_page_of_another_season_goes_once_another_stands_in() {
        let coarse = Leaf { level: 2, face: 1, i: 10, j: 20 };
        let [left, wanted] = [0, 1].map(|n| Leaf { level: 3, face: 1, i: 20 + n, j: 40 });
        let lone = Leaf { level: 3, face: 1, i: 60, j: 40 };
        let mut a = Afar { beat: 9, ..Afar::default() };
        for (k, (leaf, seen)) in [(coarse, 9), (left, 3), (wanted, 9), (lone, 3)].into_iter().enumerate() {
            a.held[k] = Some(Held { leaf, seen, came: 0.0, season: 0, laid: false });
            (a.of[leaf.index()], a.table[leaf.index()]) = (k as u16 + 1, k as u32 + 1);
        }
        a.outlived();
        assert!(a.pages() == 4 && a.rows.is_empty(), "all of this season: all kept");
        a.anew();
        a.outlived();
        assert!(a.pages() == 4 && a.rows.is_empty(), "nothing of this season to stand in for any: all kept, shown as they were");
        a.held[0].as_mut().expect("the coarse one").season = a.season;
        a.outlived();
        assert!(a.held[1].is_none() && a.of[left.index()] == 0 && a.table[left.index()] == 0 && a.rows == [left.index()], "let go, and the card told");
        assert!(a.table[wanted.index()] == 3 && a.table[lone.index()] == 4, "the one wanted, and the one that nothing stands in for, as they were");
        let (leaf, page, _) = there(&a.table, face_way(1, 20.5 / 96.0, 40.5 / 96.0)).expect("what stands in");
        assert!(leaf == coarse && page == 0);
    }

    /// Each level's pages are the land's own pieces of a depth.
    #[test]
    fn a_page_is_a_piece() {
        for (across, depth) in ACROSS.iter().zip(DEPTHS) {
            assert_eq!(*across, crate::pieces::nodes::across(depth.into()));
        }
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
        assert_eq!([5, 4, 3, 2, 1, 0].map(|l| (ACROSS[5] / ACROSS[l]).ilog2()), [0, 1, 2, 3, 4, 6]);
        assert!(ACROSS.iter().all(|n| ACROSS[5].is_multiple_of(*n)));
        for said in [
            format!("const BAKED_BEGINS_: array<i32, 6> = array<i32, 6>({}, {}, {}, {}, {}, {});", BEGINS[5], BEGINS[4], BEGINS[3], BEGINS[2], BEGINS[1], BEGINS[0]),
            format!("const BAKED_FADES_: i32 = {PLACES};"),
            format!("const BAKED_PIXEL_: i32 = {PIXEL};"),
            "let finer: f32 = select(f32(level), 6.0, level == 5);".into(),
            format!("let n: f32 = {}.0 * exp2(-finer);", ACROSS[5]),
            format!("world_.R_ * 2.0 / ({}.0 * BAKED_SIDE_)", ACROSS[5]),
            format!("const BAKED_SIDE_: f32 = {SIDE}.0;"),
        ] {
            assert!(rules.contains(&said), "farPages.wgsl lacks: {said}");
        }
    }

    /// A world of any size asks for squares of the levels it has alone: a moon of a few km for none.
    #[test]
    fn a_page_asks_for_no_square_of_a_level_its_world_has_not() {
        for (km, has) in [(5.0, 0), (12.2, 0), (40.0, 1), (100.0, 2), (370.0, 3), (7600.0, 4)] {
            let (finest, mut asked) = (finest(km), 0);
            assert_eq!(finest, has, "{km} km");
            for level in 0..LEVELS as u8 {
                let leaf = Leaf { level, face: 2, i: 1, j: 3 };
                leaf.from(leaf.from_level(finest), km, |k| {
                    assert!((1..=finest).contains(&k.level), "{km} km, {leaf:?}: {k:?}");
                    asked += 1;
                });
            }
            assert_eq!(asked == 0, finest == 0, "{km} km: {asked}");
        }
    }

    /// Every place of a page, its map read aside as the shaders read it, is in one of the squares it asks for: by its face's edge too, at every level.
    #[test]
    fn a_page_s_squares_hold_all_its_map_is_read_in() {
        let (mut most, mut asked) = (0, 0);
        for (level, across) in ACROSS.iter().enumerate() {
            for (face, i, j) in (0..6u8).flat_map(|f| [(0, 0), (across / 2, across / 3), (across - 1, across / 5)].map(|(i, j)| (f, i as u16, j as u16))) {
                let leaf = Leaf { level: level as u8, face, i, j };
                let from = leaf.from_level(4);
                let mut keys = Vec::new();
                leaf.from(from, 7600.0, |k| {
                    if !keys.contains(&k) {
                        keys.push(k);
                    }
                });
                (most, asked) = (keys.len().max(most), asked + 1);
                let n = f64::from(level_size(from) / TILE);
                for (a, b) in (0..=64).flat_map(|a| (0..=64).map(move |b| (f64::from(a) / 64.0, f64::from(b) / 64.0))) {
                    let (f, s, t) = way_face(aside(face_way(face as usize, (f64::from(i) + a) / f64::from(*across), (f64::from(j) + b) / f64::from(*across)), 7600.0));
                    let of = |v: f64| ((v * n) as u32).min(n as u32 - 1);
                    let k = TileKey { level: from, face: f as u32, i: of(s), j: of(t) };
                    assert!(keys.contains(&k), "{leaf:?} at {a}, {b}: {k:?} not of {keys:?}");
                }
            }
        }
        // (All of any page's asked for at once, and what a beat may ask for has its room.)
        assert!(asked == 108 && 2 * most <= ASKS && ASKS <= crate::worlds::BAKED, "{most}");
        println!("{most} squares at the most");
    }
}
