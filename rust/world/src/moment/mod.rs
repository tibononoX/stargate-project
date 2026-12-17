//! A moment over a world, seen from a place: every number the shaders are given of it, the land's, the sky's, the light's.
mod place;

use std::sync::Arc;

use base::bytemuck::{self, Zeroable};
use base::num::{Pad, V2, V3 as Three, V4};
use base::sums::smooth;
use packet::eye;
use rules::galaxy::GalaxySky;
use rules::light::V3;
use rules::light::air::air_mass_table;
use rules::weather::WeatherKind;

use crate::given::{Frame, Lattices};
use crate::map::ways::{aside, face_way, way_face};
use crate::numbers::covers::COVERS;
use crate::pieces::nodes::{GRID, LEAF, across};
use crate::pieces::shade::{By, Shade};
use crate::pieces::{Land, Seen};
use crate::sky::eye::{Opened, Read, Round};
use crate::sky::given::{AIR_TEXELS, Seen as Opening, give_first_crowns, give_galaxy, give_light, planet_airs};
use crate::sky::light::{SkyLight, land_around};
use crate::sky::seasons::Now;
use crate::sky::{Eye, Hour, ORBIT_FROM, PLANETS, Sky};
use crate::tiles::{LEVELS, TileKey};
use crate::worlds::{Ground, NONE, Placed, Squares, reach_of};

pub use place::{At, Chart, LOOKS};

/// What today's options are told as, till there are some: how near the ground's textures are read, m; its grass's and its woods' reach; its stones' depth.
const NEAR_GROUND: [f32; 2] = [130.0, 235.0];
/// Under so high over the ground, m (a world without water: the second), they are laid wherever a pixel is under so wide there; over it, a little past their reach.
const LOW: [f64; 2] = [700.0, 3000.0];
const LAID: f32 = 2.58;
const GRASS: f32 = 750.0;
const TREES: f64 = 6500.0;
const PARALLAX: f32 = 10.0;
/// The planet's own drawing shows from so high over the ground, m, and wholly.
const ALOFT: [f64; 2] = [500.0, 4500.0];
/// So many squares may come in, each over so long, s.
const FADES: usize = 128;
const FADE: f64 = 0.6;
/// Nobody stands there: under all that is.
const NOWHERE: f32 = -9999.0;

/// How one looks: on foot or flying; the tangent of half the window's width, and how many times as high as wide it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub walks: bool,
    pub wide: f32,
    pub tall: f32,
    /// How many pixels wide.
    pub across: u32,
}
/// What the card has read back, as it comes: the sky's light on the land, once a world; the sky's picture's mean light, every few beats.
#[derive(Clone, Debug, Default)]
pub struct Back {
    pub light: Option<SkyLight>,
    pub read: Option<Read>,
    /// The ground's textures' means, once they are painted.
    pub ground: Option<[V4<f32>; LAYERS]>,
}
/// Eleven materials of the ground, two ways each.
pub const LAYERS: usize = 22;
/// All a frame is given. `sky`: the sky's own pass's, which on foot is not the land's.
pub struct Moment {
    pub frame: Box<Frame>,
    pub sky: Box<Frame>,
    pub lattices: Lattices,
    /// How the window sees the pieces (packet::eye `see`).
    pub see: [f32; 16],
    /// How far the eye has adapted, 1 as by day; by how much the sky's picture's light is told then.
    pub adapt: f64,
    pub opened: f64,
    /// The other planets' airs, a row each.
    pub airs: [[V4<f32>; AIR_TEXELS]; PLANETS],
}
/// The woods' crowns as their trees' own pictures have them: till trees are drawn here, read from a view of today's, to hold the rest to it.
pub struct Crowns(pub Box<Frame>);
impl Crowns {
    fn give(&self, f: &mut Frame) {
        let of = &self.0;
        (f.u_crowns, f.u_crownWays, f.u_coverCrowns, f.u_coverBlooms, f.u_coverFirs) = (of.u_crowns, of.u_crownWays, of.u_coverCrowns, of.u_coverBlooms, of.u_coverFirs);
    }
}
/// A world as one is over it: what goes from a moment to the next.
pub struct Over {
    pub place: Arc<Placed>,
    pub sky: Sky,
    pub galaxy: Option<Arc<GalaxySky>>,
    pub chart: Chart,
    pub hour: Hour,
    pub back: Back,
    pub land: Land,
    pub crowns: Option<Crowns>,
    pub shade: Shade,
    /// Seconds told so far; the northern lights' own time and their flow, or where they are held.
    clock: f64,
    /// Each slot's square, since when.
    came: Vec<(Option<TileKey>, f64)>,
    lights: [f64; 2],
    pub still: Option<[f64; 2]>,
    /// The star's light through its air, by its height and the place's: what the card reads.
    pub through: Vec<V4<f32>>,
    opened: Opened,
    stars: f64,
    tones: Box<Now>,
    ground: Ground,
    /// The ground under the eye, over the gate's, m: as last read.
    pub under: f64,
    around: V3,
}

impl Over {
    /// None: its system cannot say where it is. Some tenth of a second's work: aside.
    pub fn new(place: Arc<Placed>, galaxy: Option<Arc<GalaxySky>>, land: Land) -> Option<Over> {
        let sky = Sky::new(&place)?;
        let size = place.mapped.map.size;
        Some(Over {
            galaxy,
            chart: Chart::default(),
            hour: Hour::default(),
            back: Back::default(),
            land,
            crowns: None,
            shade: Shade::default(),
            clock: 0.0,
            came: vec![(None, 0.0); FADES],
            lights: [0.0; 2],
            still: None,
            through: air_mass_table(&sky.air),
            opened: Opened::default(),
            stars: 1.0,
            tones: Box::new([[0.0; 3]; 2 * COVERS.len() * 3]),
            ground: Ground::new(size),
            under: 0.0,
            around: [0.2; 3],
            place,
            sky,
        })
    }
    pub fn radius(&self) -> f64 {
        self.place.globe.radius
    }
    /// The eye carried to the chart that is its own there (`Chart::follow`).
    pub fn follow(&mut self, at: &mut At) {
        let r = self.radius();
        if self.chart.follow(at, r) {
            self.shade.moved();
        }
    }
    /// The ground under a way, over the gate's, m: none where its squares are not there yet.
    pub fn ground(&mut self, way: V3, squares: &Squares) -> Option<f64> {
        let p = &*self.place;
        self.ground.hold(p, way, |k| squares.get(k)).then(|| self.ground.bed(p, way).max(if self.dry() { f64::MIN } else { p.globe.land[0] }))
    }
    /// The ground one stands on, on the very triangles its finest pieces are drawn by (their points some 2.4 m apart), or its sea.
    pub fn floor(&mut self, way: V3, squares: &Squares) -> Option<f64> {
        let p = &*self.place;
        if !self.ground.hold(p, way, |k| squares.get(k)) {
            return None;
        }
        let whole = f64::from(GRID * across(LEAF));
        let (face, s, t) = way_face(p.globe.to_map(way));
        let (x, y) = (s * whole, t * whole);
        let (i, j) = (x.floor(), y.floor());
        let at = |a: f64, b: f64| self.ground.bed(p, p.globe.from_map(face_way(face, (i + a) / whole, (j + b) / whole)));
        let (u, v, first, last) = (x - i, y - j, at(0.0, 0.0), at(1.0, 1.0));
        let h = if u >= v {
            let beside = at(1.0, 0.0);
            first + (beside - first) * u + (last - beside) * v
        } else {
            let under = at(0.0, 1.0);
            first + (last - under) * u + (under - first) * v
        };
        Some(if self.dry() { h } else { h.max(p.globe.land[0]) })
    }
    fn dry(&self) -> bool {
        self.place.mapped.map.kit.no_water > 0.5
    }
    /// Where the eye is, for its sky.
    pub fn eye(&self, at: &At, walks: bool) -> Eye {
        let high = (at.y - self.under).max(0.0);
        Eye { up: at.up, frame: self.chart.frame(at.up), y: at.y, high, aloft: (!walks).then(|| smooth(ALOFT[0], ALOFT[1], high)) }
    }
    /// What its pieces are chosen by.
    pub fn seen(&self, at: &At, v: &View) -> Seen {
        let axes = self.chart.frame(at.up);
        let see = eye::see(&looks(at, v), v.tall);
        let row = |r: usize| [0, 1, 2].map(|c| f64::from(see[4 * c + r]));
        let sides = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)].map(|(axis, sign)| {
            let (w, a) = (row(3), row(axis));
            [w[0] + sign * a[0], w[1] + sign * a[1], w[2] + sign * a[2], 0.0]
        });
        Seen { up: at.up, high: at.y, ground: self.under, axes, sides }
    }

    /// Its sky, its light and its land at a time (the server's ms), `s` seconds after the last moment told; its pieces have been chosen (`land.beat`).
    pub fn at(&mut self, at: &At, v: &View, squares: &Squares, time: f64, s: f64, forced: Option<WeatherKind>, out: &mut Moment) {
        if let Some(y) = self.ground(at.up, squares) {
            self.under = y;
        }
        let eye = self.eye(at, v.walks);
        self.sky.at(time, forced, &eye, &mut self.hour);
        self.sky.tones.now(self.hour.season, &mut self.tones);
        self.look_round(at);
        let none = SkyLight { values: Vec::new(), top: 1.0 };
        let mut sun = [0.0, 1.0, 0.0];
        let table = self.back.light.as_ref();
        // (Out in space a sun is in the eye by where that looks.)
        let look = (!v.walks && at.y > ORBIT_FROM).then(|| at.in_sky());
        if let Some(t) = table {
            let round = Round { reflects: rules::light::lum(self.around), lamps: [0.0; 3], sun_seen: 1.0, look, room: None };
            let want = self.sky.wanted(&self.hour, &eye, t, self.back.read, &round);
            self.opened = self.opened.settled(want.open, None, s);
            self.stars = want.stars;
        }
        let adapt = self.opened.adapt;
        let seen = Opening { adapt, drawn_at: adapt, stars: self.stars, sun_seen: 1.0, look };
        let f = &mut *out.frame;
        self.sky.give(&self.hour, &eye, &seen, f);
        // (It flows up to three times as fast as it breaks up.)
        self.lights[0] += s;
        self.lights[1] += s.min(0.25) * (1.0 + 2.0 * self.hour.aurora.as_ref().map_or(0.0, |a| a.now.dance));
        self.sky.give_aurora(&self.hour, &eye, self.sky.exposure * adapt, self.still.unwrap_or(self.lights), f);
        self.sky.give_seasons(&self.hour, &self.tones, f);
        give_galaxy(self.galaxy.as_deref(), f);
        match &self.crowns {
            Some(c) => c.give(f),
            None => give_first_crowns(f),
        }
        if let Some(t) = table.or(Some(&none)).filter(|t| !t.values.is_empty()) {
            let light = self.sky.land_light(&self.hour, &eye, t, self.under - self.place.globe.land[0], self.sky.exposure * adapt);
            give_light(&light, self.around, f);
            sun = light.from;
        }
        self.give_land(at, v, &eye, squares, f);
        let of_eye = self.seen(at, v);
        self.land.give(&self.place, &of_eye, f, &mut out.lattices);
        self.clock += s;
        let [x, z] = self.chart.flat(at.up, self.radius());
        let (d, pixel) = (f.u_direct, eye.high * f64::from(2.0 * v.wide / v.across as f32));
        let by = By { sun, bright: f64::from(d.x.max(d.y).max(d.z)), eye: [x, at.y, z], ground: self.under, pixel, now: self.clock };
        let (see, shows) = self.shade.beat(&mut self.land, &self.place, &of_eye, &by);
        (f.u_landSee, f.u_landShaded) = (bytemuck::cast(see), shows);
        *out.sky = *out.frame;
        self.sky.give_own(&self.hour, &eye, &seen, &mut out.sky);
        out.see = eye::see(&looks(at, v), v.tall);
        (out.adapt, out.opened) = (adapt, self.sky.exposure * adapt);
        out.airs = planet_airs(&self.hour.planets);
    }
    /// What the ground under the eye gives back of its light.
    fn look_round(&mut self, at: &At) {
        let h = self.ground.here(&self.place, at.up);
        let mut shares = [0.0; 32];
        if let Some(k) = COVERS.iter().position(|c| *c == h.cover) {
            shares[k] = 1.0;
        }
        self.around = land_around(&shares, f64::from(h.half), h.cover.wooded(), &self.tones, &self.sky.colors);
    }
    /// The land's numbers that are the same whatever its piece.
    fn give_land(&mut self, at: &At, v: &View, eye: &Eye, squares: &Squares, f: &mut Frame) {
        let (g, r) = (&self.place.globe, self.radius());
        g.give(f);
        g.look_from(f, at.up);
        let turn = self.chart.turn.map(|v| Pad { v: three(v), pad: 0.0 });
        (f.u_chart, f.u_origin) = (turn, turn);
        let [x, z] = self.chart.flat(at.up, r).map(|v| v as f32);
        (f.u_eyeAt, f.u_stands) = (Three { x, y: at.y as f32, z }, Three { x, y: NOWHERE, z });
        let [x, z] = self.chart.flat([0.0, 1.0, 0.0], r).map(|v| v as f32);
        f.u_gateAt = V2::new(x, z);
        f.u_way = bytemuck::cast::<[f32; 12], [Pad; 3]>(eye::way(&looks(at, v), v.tall));
        (f.u_finer, f.u_grassReach, f.u_nearGround, f.u_parallax) = (1.0, GRASS, V2::new(NEAR_GROUND[0], NEAR_GROUND[1]), PARALLAX);
        let low = eye.high < LOW[usize::from(self.dry())];
        f.u_nearTo = if low { LAID * v.across as f32 / (0.7 * 2.0 * v.wide) } else { 1.25 * NEAR_GROUND[1] };
        f.u_treesTo = if eye.aloft.is_some() && eye.high >= TREES { 0.0 } else { TREES as f32 };
        if let Some(means) = &self.back.ground {
            (f.u_groundMeans, f.u_groundOn) = (*means, 1.0);
        }
        // (A finer square comes in over the coarser one, not at once.)
        for (slot, key, _) in squares.held() {
            if self.came[slot].0 != Some(key) {
                self.came[slot] = (Some(key), self.clock);
            }
        }
        let mut fades = [0f32; FADES];
        for (to, (_, since)) in fades.iter_mut().zip(&self.came) {
            *to = ((self.clock - since) / FADE).min(1.0) as f32;
        }
        f.u_fade = bytemuck::cast(fades);
        let km = r / 1000.0;
        let focus = aside(g.to_map(at.up), km).map(|c| c * (1.0 + at.y / r));
        f.u_mapFocus = three(focus);
        let reach: [f32; LEVELS as usize] = core::array::from_fn(|l| (reach_of(l as u32 + 1, km) / NONE * squares.reach) as f32);
        (f.u_levelReach, f.u_levelSeen) = (V4::from(reach), V4::new(1.0, 1.0, 1.0, 1.0));
    }
}
impl Default for Moment {
    fn default() -> Moment {
        Moment { frame: Box::new(Frame::zeroed()), sky: Box::new(Frame::zeroed()), lattices: Lattices::zeroed(), see: [0.0; 16], adapt: 1.0, opened: 1.0, airs: planet_airs(&[]) }
    }
}
fn looks(at: &At, v: &View) -> packet::Eye {
    packet::Eye { yaw: at.yaw as f32, pitch: at.pitch as f32, at: [0.0; 3], wide: v.wide }
}
fn three(v: V3) -> Three<f32> {
    Three::from(v.map(|c| c as f32))
}
