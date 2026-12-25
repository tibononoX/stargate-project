//! What is under an eye: the ground it stands on or flies over, and the land's numbers that are the same whatever its piece.
use std::sync::Arc;

use base::bytemuck;
use base::num::{Pad, V2, V3 as Three, V4};
use rules::light::V3;

use super::View;
use super::place::{At, Chart};
use crate::given::Frame;
use crate::map::covers::QuickBiome as Q;
use crate::map::ways::{aside, face_way, way_face};
use crate::numbers::covers::Cover;
use crate::pieces::nodes::{GRID, LEAF, across};
use crate::sky::light::north_of;
use crate::tiles::{LEVELS, TileKey, finest};
use crate::worlds::{Ground, Here, NONE, Placed, Squares, reach_of};

/// How far what is drawn near reaches, as the player's graphics set it (High at first, today's numbers): where the ground's textures fade out, m;
/// its grass's and its woods' reach, m; its stones' depth, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Reach {
    pub near: [f32; 2],
    pub grass: f32,
    pub trees: f64,
    pub parallax: f32,
}
impl Default for Reach {
    fn default() -> Reach {
        Reach { near: [130.0, 235.0], grass: 750.0, trees: 6500.0, parallax: 10.0 }
    }
}
/// Under so high over the ground, m (a world without water: the second), the textures are laid wherever a pixel is under so wide there; over it, a little past
/// their reach.
const LOW: [f64; 2] = [700.0, 3000.0];
const LAID: f32 = 2.58;
/// So many squares may come in, each over so long, s.
const FADES: usize = 128;
const FADE: f64 = 0.6;
/// Nobody stands there: under all that is.
const NOWHERE: f32 = -9999.0;

/// How far from its middle the grass's own chart is laid anew, m.
const GRASS_ANEW: f64 = 6000.0;

/// No water's bed is drawn, nor walked on, deeper under its top than this, m (`made/pieces.wgsl` `DEEPEST_`): a point of the land keeps its water's depth
/// down to 256 m.
pub const DEEPEST: f64 = 250.0;

/// The covers with crowns of their own, in the order of their tables (`crowns.wgsl` `crownShare`): the others' are the broad woods'.
const CROWNED: [Cover; 10] = [
    Cover::Map(Q::Taiga),
    Cover::Map(Q::Woods),
    Cover::Map(Q::Savanna),
    Cover::Map(Q::Jungle),
    Cover::Map(Q::EvergreenForest),
    Cover::Map(Q::Mediterranean),
    Cover::Map(Q::HeathAndMoor),
    Cover::Map(Q::TemperateRainforest),
    Cover::SwampForest,
    Cover::GreenRibbon,
];
/// The `k`th of them from beside, its broad leaves, its firs and its flowers together, as `crownsHere` has them from over: their light's mean.
fn crowns_beside(k: usize, north: f32, f: &Frame) -> [f32; 4] {
    // (The south's, then the north's: so much of the north's.)
    let mean = |a: V4<f32>, b: V4<f32>| [a.x + (b.x - a.x) * north, a.y + (b.y - a.y) * north, a.z + (b.z - a.z) * north, a.w + (b.w - a.w) * north];
    let of = |g: usize| mean(f.u_coverCrowns[(k * 2 + g) * 4 + 80], f.u_coverCrowns[(k * 2 + g) * 4]);
    let (leaves, firs, bloom) = (of(0), of(1), mean(f.u_coverBlooms[k + 10], f.u_coverBlooms[k]));
    let share = f.u_coverFirs[k].x;
    let light = |i: usize| (1.0 - share) * leaves[i] * leaves[i] + share * firs[i] * firs[i];
    let c = |i: usize| (light(i) + (bloom[i] * bloom[i] - light(i)) * bloom[3]).max(0.0).sqrt();
    [c(0), c(1), c(2), share]
}

pub struct Under {
    pub place: Arc<Placed>,
    pub chart: Chart,
    /// How closed the crowns of the gate's wood are over its ground, 0 to 1 (`falls.wgsl` `shutOver_`).
    /// None until its squares are there: read once, as the eye first comes near.
    shut: Option<f32>,
    /// The crowns of the wood the eye is in, or was in last, seen from beside: their colour and how many are firs (`u_beside`).
    beside: Option<[f32; 4]>,
    /// The grass's own chart, which its patches and cells are laid on: kept while the chart is laid anew under the eye (every 1,500 m), so that what
    /// it made is not made again, nor its tufts drawn by other chances; laid anew once the eye is `GRASS_ANEW` from its middle. Then how far its
    /// places are moved onto the chart now, x and z, m, as the eye has it (`grass_by`, a step alone: the turn between the two, some millionths of
    /// a radian, moves its farthest cards, 750 m off, by some millimetres).
    pub grass: Chart,
    pub grass_by: [f64; 2],
    /// The ground under the eye, over the gate's, m: as last read.
    pub high: f64,
    /// How deep under its water's top the eye is, m; 0 over it, or where there is none (`wet`).
    pub deep: f64,
    reader: Ground,
    /// Each slot's square, since when.
    came: Vec<(Option<TileKey>, f64)>,
    /// Its rocks' paint, by its bedrock: worked out once.
    paint: super::things::Paint,
    /// The gate's own climate, which the grass reads.
    meadow: super::meadow::Meadow,
    /// What is played, s (`When::played`): what the wind in its grass goes by, so that a moment drawn again is the same.
    pub time: f64,
    pub reach: Reach,
}
/// The square the sea's waves come round in, m, and the time, s: sea.wgsl's `SEA_SIDE_`, `SEA_TIME_`.
const SEA_SIDE: f64 = 2048.0;
const SEA_TIME: f64 = 600.0;

impl Under {
    pub fn new(place: Arc<Placed>) -> Under {
        let reader = Ground::new(place.mapped.map.size);
        let paint = super::things::Paint::of(&place);
        Under {
            place,
            chart: Chart::default(),
            grass: Chart::default(),
            grass_by: [0.0; 2],
            shut: None,
            beside: None,
            high: 0.0,
            deep: 0.0,
            reader,
            came: vec![(None, 0.0); FADES],
            paint,
            meadow: Default::default(),
            time: 0.0,
            reach: Reach::default(),
        }
    }
    pub fn radius(&self) -> f64 {
        self.place.globe.radius
    }
    fn dry(&self) -> bool {
        self.place.mapped.map.kit.no_water > 0.5
    }
    fn or_sea(&self, h: f64) -> f64 {
        if self.dry() { h } else { h.max(self.place.globe.land[0]) }
    }
    /// The colour of the woods round the eye, from `here`'s cover and what each cover's crowns are now (`f`'s own, by its season): what its wet ground mirrors.
    /// From one wood to the next by and by, in some seconds (`since`: s since the last).
    pub fn crowns_round(&mut self, here: &Here, since: f64, f: &mut Frame) {
        let trees = here.cover.wooded() > 0.0;
        if trees || self.beside.is_none() {
            let k = CROWNED.iter().position(|c| *c == here.cover).unwrap_or(1);
            let to = crowns_beside(k, north_of(here.north) as f32, f);
            let by = (1.0 - (-since / 2.0).exp()) as f32;
            self.beside = Some(self.beside.map_or(to, |was| core::array::from_fn(|i| was[i] + (to[i] - was[i]) * by)));
        }
        f.u_beside = self.beside.unwrap_or_default().into();
    }
    /// The ground under the eye read again, if its squares are there; the grass's chart laid anew if the eye is far enough from its middle, and its
    /// climate read there.
    pub fn read(&mut self, way: V3, squares: &Squares) {
        self.grass_anew(way);
        let middle = self.grass.way([0.0, 0.0], self.radius());
        self.meadow.read(&mut self.reader, &self.place, squares, middle);
        let gate = [0.0, 1.0, 0.0];
        if self.shut.is_none() && way[1] > 0.0 && way[0].hypot(way[2]) * self.radius() < 500.0 && self.reader.hold(&self.place, gate, |k| squares.get(k)) {
            let cover = self.reader.here(&self.place, gate).cover;
            self.shut = Some((cover.wooded() * (1.0 - cover.open())) as f32);
        }
        if self.reader.hold(&self.place, way, |k| squares.get(k)) {
            self.high = self.or_sea(self.reader.bed(&self.place, way));
        }
    }
    /// What it is there, as last held.
    pub fn here(&self, way: V3) -> Here {
        self.reader.here(&self.place, way)
    }
    /// How deep the eye is, so high (m over the gate's ground) where the ground is `here`: from under water the land is drawn by its bed.
    pub fn wet(&mut self, here: &Here, y: f64) {
        self.deep = if here.water > 0.0 && !self.dry() { (here.bed + here.water - y).max(0.0) } else { 0.0 };
    }
    /// What one walks on: the land itself, under any water too, which holds nobody up (the owner, 2026-12-23: "have the player walk through the water for
    /// now, no collision with it, so that underwater land can be seen too"), as deep as it is drawn.
    pub fn bottom(&mut self, way: V3, squares: &Squares) -> Option<f64> {
        drawn_by(&mut self.reader, &self.place, way, squares, |r, p, d| r.bottom(p, d, DEEPEST))
    }
    /// The ground one lands on, on the very triangles its finest pieces are drawn by (their points some 2.4 m apart), or its sea; over the gate's ground, m.
    pub fn floor(&mut self, way: V3, squares: &Squares) -> Option<f64> {
        self.bed(way, squares).map(|h| self.or_sea(h))
    }
    /// Its sea's top over the gate's ground, m; none on a world without water.
    pub fn sea(&self) -> Option<f64> {
        (!self.dry()).then_some(self.place.globe.land[0])
    }
    /// The land there as its whole map has it, over the gate's ground, m: what is known of it where its squares are not at hand (from high up).
    pub fn coarse(&self, way: V3) -> f64 {
        self.place.high(way) + self.place.globe.land[0]
    }
    /// The grass's own chart laid anew where the land's is now, once the eye is `GRASS_ANEW` from its middle.
    fn grass_anew(&mut self, eye: V3) {
        if base::sums::length(self.grass.flat(eye, self.radius())) > GRASS_ANEW {
            self.grass = self.chart;
        }
    }
    /// The land itself there, under its sea where it has one: what a ship's legs come down on.
    pub fn bed(&mut self, way: V3, squares: &Squares) -> Option<f64> {
        drawn(&mut self.reader, &self.place, way, squares)
    }

    /// `now`: s, for what comes in by and by.
    pub fn give(&mut self, at: &At, v: &View, aloft: Option<f64>, squares: &Squares, now: f64, f: &mut Frame) {
        let (g, r, high) = (&self.place.globe, self.radius(), (at.y - self.high).max(0.0));
        g.give(f);
        g.look_from(f, at.up);
        let turn = self.chart.turn.map(|v| Pad { v: three(v), pad: 0.0 });
        (f.u_chart, f.u_origin) = (turn, turn);
        let [x, z] = self.chart.flat(at.up, r).map(|v| v as f32);
        (f.u_eyeAt, f.u_stands) = (Three { x, y: at.y as f32, z }, Three { x, y: NOWHERE, z });
        self.paint.give(&self.place, &self.chart, at, v, [x, z], f);
        let [x, z] = self.chart.flat(at.up, r);
        f.u_seaWaves = V4::new(x.rem_euclid(SEA_SIDE) as f32, z.rem_euclid(SEA_SIDE) as f32, now.rem_euclid(SEA_TIME) as f32, self.deep as f32);
        // (As `grass_anew`, which `read` asks first; here too for whoever gives without reading.)
        if base::sums::length(self.grass.flat(at.up, r)) > GRASS_ANEW {
            self.grass = self.chart;
        }
        let [gx, gz] = self.grass.flat(at.up, r);
        self.grass_by = [x - gx, z - gz];
        self.meadow.give(&self.place, self.time, self.grass_by, f);
        let [x, z] = self.chart.flat([0.0, 1.0, 0.0], r).map(|v| v as f32);
        f.u_gateAt = V2::new(x, z);
        f.u_shut = self.shut.unwrap_or_default();
        let o = self.reach;
        (f.u_finer, f.u_grassReach, f.u_nearGround, f.u_parallax) = (1.0, o.grass, V2::new(o.near[0], o.near[1]), o.parallax);
        let low = high < LOW[usize::from(self.dry())];
        f.u_nearTo = if low { LAID * v.across as f32 / (0.7 * 2.0 * v.wide) } else { 1.25 * o.near[1] };
        f.u_treesTo = if aloft.is_some() && high >= o.trees { 0.0 } else { o.trees as f32 };
        let km = r / 1000.0;
        f.u_mapFocus = three(aside(g.to_map(at.up), km).map(|c| c * (1.0 + at.y / r)));
        // (None of a level its world has not.)
        let had = finest(km) as usize;
        let reach: [f32; LEVELS as usize] = core::array::from_fn(|l| if l < had { (reach_of(l as u32 + 1, km) / NONE * squares.reach) as f32 } else { 0.0 });
        (f.u_levelReach, f.u_levelSeen) = (V4::from(reach), V4::new(1.0, 1.0, 1.0, 1.0));
        f.u_fade = bytemuck::cast(self.fades(squares, now));
    }
    /// When each square came moved by so many seconds, the clock being moved so (`Over::told_so_far`).
    pub(super) fn came_by(&mut self, s: f64) {
        self.came.iter_mut().for_each(|c| c.1 += s);
    }
    /// How far each slot's square has come in over the coarser one.
    fn fades(&mut self, squares: &Squares, now: f64) -> [f32; FADES] {
        for (slot, key, _) in squares.held() {
            if self.came[slot].0 != Some(key) {
                self.came[slot] = (Some(key), now);
            }
        }
        core::array::from_fn(|k| ((now - self.came[k].1) / FADE).min(1.0) as f32)
    }
}
/// The land itself at a way, over the gate's ground, m: on the very triangles its finest pieces are drawn by, by a reader of one's own. None: its squares
/// are not there yet.
pub(super) fn drawn(reader: &mut Ground, p: &Placed, way: V3, squares: &Squares) -> Option<f64> {
    drawn_by(reader, p, way, squares, Ground::bed)
}
fn drawn_by(reader: &mut Ground, p: &Placed, way: V3, squares: &Squares, bed: impl Fn(&Ground, &Placed, V3) -> f64) -> Option<f64> {
    if !reader.hold(p, way, |k| squares.get(k)) {
        return None;
    }
    let whole = f64::from(GRID * across(LEAF));
    let (face, s, t) = way_face(p.globe.to_map(way));
    let (x, y) = (s * whole, t * whole);
    let (i, j) = (x.floor(), y.floor());
    let at = |a: f64, b: f64| bed(reader, p, p.globe.from_map(face_way(face, (i + a) / whole, (j + b) / whole)));
    Some(on_triangles([x - i, y - j], at))
}
/// A height on a grid's two triangles a cell, as they are drawn: cut from its first corner to its last.
fn on_triangles([u, v]: [f64; 2], at: impl Fn(f64, f64) -> f64) -> f64 {
    let (first, last) = (at(0.0, 0.0), at(1.0, 1.0));
    if u >= v {
        let beside = at(1.0, 0.0);
        first + (beside - first) * u + (last - beside) * v
    } else {
        let under = at(0.0, 1.0);
        first + (last - under) * u + (under - first) * v
    }
}
fn three(v: V3) -> Three<f32> {
    Three::from(v.map(|c| c as f32))
}

#[cfg(test)]
mod tests {
    use super::{CROWNED, SEA_SIDE, SEA_TIME, crowns_beside, on_triangles};
    use crate::numbers::covers::COVERS;

    /// The covers whose crowns wet ground mirrors, in the order the card has them in; a wood of firs is as dark as its firs, and the south has its own season.
    #[test]
    fn the_woods_beside_are_those_the_card_has() {
        let text = include_str!("../../rules/made/crowns.wgsl");
        for (k, cover) in CROWNED.iter().enumerate() {
            let at = COVERS.iter().position(|c| c == cover).expect("a cover");
            assert!(text.contains(&format!("case {k}: {{ return cw{at}_; }}")), "{cover:?}");
            assert!(cover.wooded() > 0.0, "{cover:?} has trees");
        }
        let mut f: Box<crate::given::Frame> = Box::new(base::bytemuck::Zeroable::zeroed());
        crate::sky::given::give_first_crowns(&mut f);
        let leaves = crowns_beside(0, 1.0, &f);
        f.u_coverFirs[0].x = 1.0;
        let firs = crowns_beside(0, 1.0, &f);
        assert!((0..3).all(|c| firs[c] < leaves[c]) && (leaves[3], firs[3]) == (0.0, 1.0), "{leaves:?}, {firs:?}");
        f.u_coverCrowns[84].x = 1.0;
        assert!(crowns_beside(0, 0.0, &f)[0] > 0.99 && crowns_beside(0, 1.0, &f) == firs, "the south's own");
    }

    #[test]
    fn the_sea_s_waves_come_round_where_the_eye_does() {
        let text = include_str!("../../rules/sea.wgsl");
        for (name, value) in [("SEA_SIDE_", SEA_SIDE), ("SEA_TIME_", SEA_TIME)] {
            assert!(text.contains(&format!("const {name}: f32 = {value:.1};")), "{name}");
        }
    }

    #[test]
    fn the_waves_told_are_those_of_their_rule() {
        let text = include_str!("../../rules/sea.wgsl");
        let table = text.split("SEA_TOLD_: array<vec3f, 34> = array<vec3f, 34>(").nth(1).and_then(|t| t.split(';').next()).expect("the table");
        let told: Vec<f64> = table.split(|c: char| !c.is_ascii_digit() && c != '-' && c != '.').filter_map(|w| w.parse().ok()).collect();
        let round = core::f64::consts::TAU;
        let rule = (0..34).flat_map(|n| {
            let size = 90.0 * 2f64.powf(-0.5 * f64::from(n / 2));
            let way = 0.7 + 2.1 * ((f64::from(n) * 0.618_034 + 0.31).fract() - 0.5);
            let [x, y] = [way.cos(), way.sin()].map(|c| (c * SEA_SIDE / size).round());
            [x, y, ((9.81 * x.hypot(y) * round / SEA_SIDE).sqrt() * SEA_TIME / round).round()]
        });
        assert_eq!(told.chunks(4).flat_map(|w| w[1..].to_vec()).collect::<Vec<_>>(), rule.collect::<Vec<_>>());
    }

    #[test]
    fn a_floor_goes_through_its_points() {
        let at = |a: f64, b: f64| [[1.0, 4.0], [2.0, 9.0]][a as usize][b as usize];
        for (p, h) in [([0.0, 0.0], 1.0), ([1.0, 0.0], 2.0), ([0.0, 1.0], 4.0), ([1.0, 1.0], 9.0), ([0.5, 0.5], 5.0), ([0.5, 0.0], 1.5), ([0.0, 0.5], 2.5)] {
            assert_eq!(on_triangles(p, at), h, "{p:?}");
        }
    }
}
