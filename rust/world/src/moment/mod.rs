//! A moment over a world, seen from a place: every number the shaders are given of it, the land's, the sky's, the light's.
mod cells;
pub mod gate_foot;
pub mod gate_worn;
pub mod ship_aged;
pub mod ship_worn;
mod light;
mod meadow;
pub use meadow::Blows;
mod place;
pub mod ran;
pub mod suns;
mod things;
pub mod trodden;
mod under;
pub mod waves;
mod woods;

use std::sync::Arc;

use base::bytemuck::{self, Zeroable};
use base::num::{Pad, V4};
use base::sums::smooth;
use packet::{Stood, eye};

use crate::given::{Frame, Lattices};
use crate::pieces::air_shade::AirShade;
use crate::pieces::shade::{By, Shade};
use crate::pieces::{Land, Seen};
use crate::sky::eye::Read;
use crate::sky::given::{AIR_TEXELS, planet_airs};
use crate::sky::light::SkyLight;
use crate::sky::{Eye, ORBIT_FROM, PLANETS, SunsTold};
use crate::worlds::{Placed, Squares};

pub use light::{CARRIED, LAMP_LOWEST, LAMP_SKY, Lamp, Light, USED, Used, When};
/// A room the eye is in, as its `Light` is told it.
pub use crate::sky::eye::Room;
pub use crate::sky::SHEET;
pub use woods::Woods;
pub use place::{At, Chart, LOOKS, moved_by};
pub use under::{Reach, Under};

/// The planet's own drawing shows from so high over the ground, m, and wholly.
const ALOFT: [f64; 2] = [500.0, 4500.0];

/// How one looks: on foot or flying; the tangent of half the window's width, and how many times as high as wide it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View {
    pub walks: bool,
    pub wide: f32,
    pub tall: f32,
    /// How many pixels wide.
    pub across: u32,
}
impl View {
    /// How wide its narrowest pixel is, a share of how far off what it sees is: one in its corners, square to its way.
    pub fn narrowest(&self) -> f64 {
        let [wide, tall, across] = [f64::from(self.wide), f64::from(self.tall), f64::from(self.across)];
        2.0 * wide / across / (1.0 + wide * wide * (1.0 + tall * tall))
    }
}
/// What the card has read back, as it comes: the sky's light on the land, once a world; the sky's picture's mean light, every few beats.
#[derive(Clone, Debug, Default)]
pub struct Back {
    pub light: Option<SkyLight>,
    pub read: Option<Read>,
    /// The ground's textures' means, once they are painted.
    pub ground: Option<[V4<f32>; LAYERS]>,
    /// How much of the sun's disc all that stands leaves seen, 0 to 1, once read (draw/src/sunseen.rs).
    pub sun_seen: Option<[f64; 3]>,
}
/// The ground's looks (draw/shaders/ground/looks.wgsl `LOOKS_`), two ways each; then its small stones' two sheets (stone_sheets.wgsl), its fallen leaves'
/// and needles', two each (leaf_sheets.wgsl), and the two that clear ice's cracks are read from (cracked.wgsl).
pub const LAYERS: usize = 64;
/// All a frame is given. `sky`: the sky's own pass's, which on foot is not the land's.
pub struct Moment {
    pub frame: Box<Frame>,
    pub sky: Box<Frame>,
    pub lattices: Lattices,
    /// How the window sees the pieces (packet::eye `see`).
    pub see: [f32; 16],
    /// The way to the middle of what is seen of the sun, in the land's frame, and its radius (radians): 0 where it is not looked for, far under the horizon.
    pub sun: [f32; 4],
    /// The sun's light through what stands before it: its colour as strong as it is laid, none while it is under the planet's edge (`Sky::shafts`).
    pub shafts: [f32; 3],
    /// Its suns, as the card draws them.
    pub faces: SunsTold,
    /// Where the eye stands, in the gate's land's frame: what the frame before is carried by.
    pub stood: Stood,
    /// How far the eye has adapted, 1 as by day; by how much the sky's picture's light is told then.
    pub adapt: f64,
    pub opened: f64,
    /// The other planets' airs, a row each.
    pub airs: [[V4<f32>; AIR_TEXELS]; PLANETS],
    /// The sea's waves: what makes them, what reads them.
    pub waves: (waves::Ask, waves::Told),
    /// The water simulated near the eye.
    pub ran: ran::Ask,
    /// From the eye to the picture of the land's shadow the far air asks, and how much of it shows (`AirShade`).
    pub air_sees: ([f32; 16], f32),
}
/// Whether a sun so high in the sky (a sine) may be seen, and so what stands before it is counted: over the edge of the world under the eye, which from so high
/// (radii) lies far under the level. (By the level alone, a sun between the two was seen and not counted: in orbit its glare came through the ships' walls, as
/// strong as it was last seen; the owner, 2026-12-29.)
fn looked_for(sine: f64, radius: f64, high: f64) -> bool {
    let edge = (1.0 - 1.0 / (1.0 + high.max(0.0)).powi(2)).max(0.0).sqrt();
    sine >= -edge - 2.0 * radius - 0.02
}
/// The woods' crowns as their trees' own pictures have them (`desk/src/crowns.rs`, read once the pool's are made); or a view of today's, where the
/// land alone is held to it.
pub struct Crowns(pub Box<Frame>);
impl Crowns {
    /// Into the frame: a share of them, over what it has (`CROWNS_COME`).
    fn give(&self, share: f32, f: &mut Frame) {
        let of = &self.0;
        if share < 1.0 {
            fn come<T: bytemuck::Pod>(to: &mut T, of: &T, share: f32) {
                let (to, of): (&mut [f32], &[f32]) = (bytemuck::cast_slice_mut(bytemuck::bytes_of_mut(to)), bytemuck::cast_slice(bytemuck::bytes_of(of)));
                to.iter_mut().zip(of).for_each(|(a, b)| *a += (b - *a) * share);
            }
            come(&mut f.u_crowns, &of.u_crowns, share);
            come(&mut f.u_crownWays, &of.u_crownWays, share);
            come(&mut f.u_coverCrowns, &of.u_coverCrowns, share);
            come(&mut f.u_coverBlooms, &of.u_coverBlooms, share);
            return come(&mut f.u_coverFirs, &of.u_coverFirs, share);
        }
        (f.u_crowns, f.u_crownWays, f.u_coverCrowns, f.u_coverBlooms, f.u_coverFirs) = (of.u_crowns, of.u_crownWays, of.u_coverCrowns, of.u_coverBlooms, of.u_coverFirs);
    }
}

/// A world as one is over it: what goes from a moment to the next.
pub struct Over {
    pub under: Under,
    pub light: Light,
    pub land: Land,
    pub shade: Shade,
    pub air_shade: AirShade,
    pub woods: Woods,
    pub back: Back,
    pub waves: waves::Waves,
    pub ran: ran::Ran,
    /// What its ground is painted of (`Mapped::stuff`).
    pub stuff: (i32, f32),
    /// Seconds told so far.
    clock: f64,
    /// The sun's maps of what stands on its land: where and when they are drawn.
    pub suns: suns::Suns,
}
impl Over {
    /// None: its system cannot say where it is. Some tenth of a second's work: aside.
    pub fn new(place: Arc<Placed>, land: Land) -> Option<Over> {
        Some(Over { light: Light::new(&place)?, stuff: place.mapped.stuff(), waves: waves::Waves::new(place.mapped.map.size), ran: ran::Ran::default(), under: Under::new(place), land, shade: Shade::default(), air_shade: AirShade::default(), woods: Woods::default(), back: Back::default(), clock: 0.0, suns: Default::default() })
    }
    pub fn place(&self) -> &Arc<Placed> {
        &self.under.place
    }
    pub fn radius(&self) -> f64 {
        self.under.radius()
    }
    /// As if `s` seconds had been told so far, whatever was waited for: a picture's. The sea's waves go by them, and so does what came at a second of them (a
    /// square come at a later one than now had less than none of itself in the land); the shadows it keeps are drawn again from where the eye is now.
    pub fn told_so_far(&mut self, s: f64) {
        self.under.came_by(s - self.clock);
        self.clock = s;
        self.waves.afresh(s);
        self.shaded_anew();
    }
    /// Its shadows, the land's own and those of what stands, drawn again at the next beat: the pictures they were in are gone (a lost card's).
    pub fn shaded_anew(&mut self) {
        self.shade = Shade::default();
        self.air_shade.anew();
        self.suns.again();
    }
    /// Its land and its shadows made again for the eye there is now, nothing left of what was seen before (a picture's: `Land::afresh`).
    pub fn afresh(&mut self) {
        self.land.afresh();
        self.shaded_anew();
    }
    /// The eye carried to the chart that is its own there (`Chart::follow`); the sun's maps of what stands moved onto it, not
    /// drawn again (the woods' shadows were gone for two beats each time, 2026-12-21).
    pub fn follow(&mut self, at: &mut At) {
        let r = self.radius();
        let was = self.under.chart.flat(at.up, r);
        if self.under.chart.follow(at, r) {
            let now = self.under.chart.flat(at.up, r);
            let by = [now[0] - was[0], now[1] - was[1]];
            self.suns.moved(by);
        }
    }
    /// Where the eye is, for its sky.
    fn eye(&self, at: &At, walks: bool) -> Eye {
        let high = (at.y - self.under.high).max(0.0);
        Eye { up: at.up, frame: self.under.chart.frame(at.up), y: at.y, high, aloft: (!walks).then(|| smooth(ALOFT[0], ALOFT[1], high)) }
    }
    /// What its pieces are chosen by.
    pub fn seen(&self, at: &At, v: &View) -> Seen {
        let (see, _) = sees(at, v.wide, v.tall);
        let row = |r: usize| [0, 1, 2].map(|c| f64::from(see[4 * c + r]));
        let sides = [(0, 1.0), (0, -1.0), (1, 1.0), (1, -1.0)].map(|(axis, sign)| {
            let (w, a) = (row(3), row(axis));
            [w[0] + sign * a[0], w[1] + sign * a[1], w[2] + sign * a[2], 0.0]
        });
        let pixel = 2.0 * f64::from(v.wide) / f64::from(v.across.max(1));
        Seen { up: at.up, high: at.y, ground: self.under.high, axes: self.under.chart.frame(at.up), sides, pixel }
    }

    /// Its sky, its light and its land at a time; its pieces have been chosen (`land.beat`).
    pub fn at(&mut self, at: &At, v: &View, squares: &Squares, when: &When, out: &mut Moment) {
        self.under.lean = self.place().clock().lean(when.time);
        self.under.storm = self.light.sky.weather.wind;
        self.under.read(at.up, squares);
        self.clock += when.since;
        let (eye, f) = (self.eye(at, v.walks), &mut *out.frame);
        let look = (!v.walks && at.y > ORBIT_FROM).then(|| at.in_sky());
        let here = (&self.under.here(at.up), self.under.high - self.place().globe.land[0]);
        let (light, seen) = self.light.give(&eye, look, here, &self.back, when, f);
        self.under.wet(here.0, at.y);
        self.under.time = when.played / 1000.0;
        self.under.give(at, v, eye.aloft, squares, self.clock, f);
        let water = at.y - if here.0.water > 0.0 { here.0.bed + here.0.water } else { self.under.sea().unwrap_or(self.under.high) };
        self.waves.beat(&self.under.place, (&self.under.chart, at.up, water), squares, (self.under.lean, self.under.storm), (when.time, when.since));
        out.waves = (self.waves.ask, self.waves.told);
        let (globe, pull) = (&self.under.place.globe, waves::Body::of(&self.under.place).pull);
        if self.under.reach.surf {
            self.ran.beat(&self.waves, (&self.under.chart, at.up), [water, at.y - globe.land[0]], self.under.deep > 0.0, [globe.radius, pull], when.since);
        } else {
            self.ran = ran::Ran::default();
        }
        out.ran = self.ran.ask;
        self.land.apart = self.waves.reach(water);
        self.woods.give((here.0, self.under.high), when.since, f);
        (f.u_paint_rock, f.u_paint_life) = self.stuff;
        // (Not there: said again each time. The frame is the last world's too, and by its word the near ground of one opened after it was painted from
        // textures still blank, black for good: ticket 171.)
        f.u_groundOn = 0.0;
        if let Some(means) = &self.back.ground {
            (f.u_groundMeans, f.u_groundOn) = (*means, 1.0);
        }
        let (see, way) = sees(at, v.wide, v.tall);
        let sun = &self.light.hour.sun;
        let [x, y, z] = sun.glare;
        out.shafts = self.light.sky.shafts(&self.light.hour, &eye).map(|c| c as f32);
        let looked = looked_for(y, sun.radius, at.y / self.radius());
        out.sun = if looked { [x as f32, y as f32, -z as f32, sun.radius as f32] } else { [0.0; 4] };
        // (Its glare and its rays are laid over what the water has let through: none from under it.)
        if self.under.deep > 0.0 {
            (out.shafts, out.sun, f.u_glare.w, f.u_sunsGlare) = ([0.0; 3], [0.0; 4], 0.0, bytemuck::Zeroable::zeroed());
        }
        (out.see, f.u_way) = (see, bytemuck::cast::<[f32; 12], [Pad; 3]>(way));
        let of_eye = self.seen(at, v);
        // (Its right, up and back as the land lies under it, told in the frame that stays.)
        let own = eye::axes(&packet::Eye { yaw: at.yaw as f32, pitch: at.pitch as f32, roll: at.roll as f32, at: [0.0; 3], wide: v.wide });
        let axes = own.map(|a| core::array::from_fn(|i| (0..3).map(|k| f64::from(a[k]) * of_eye.axes[k][i]).sum()));
        out.stood = Stood { at: at.up.map(|c| c * (self.radius() + at.y)), axes, wide: [v.wide, v.wide * v.tall] };
        self.land.give(&self.under.place, &of_eye, f, &mut out.lattices);
        // (The far air's own shade, by the star, while one flies; none where the hills' are left out.)
        let [x, y, z] = self.light.hour.sun.at;
        let flies = f.u_farAir.w > 0.5 && !self.light.no_hills && self.light.casts() && !self.light.sky.airless();
        out.air_sees = self.air_shade.beat(&mut self.land, &self.under.place, &of_eye, ([x, y, -z], flies, self.clock));
        if let Some(l) = light {
            let [x, z] = self.under.chart.flat(at.up, self.radius());
            let pixel = eye.high * f64::from(2.0 * v.wide / v.across as f32);
            let bright = l.direct.into_iter().fold(0.0, f64::max);
            let by = By { sun: l.from, bright, pixel, now: self.clock };
            let (see, shows) = self.shade.beat(&mut self.land, &self.under.place, &of_eye, &by);
            // (The hills' shadow left out, or a lamp's without shadows: none read.)
            let hills = !self.light.no_hills && self.light.casts();
            (f.u_landSee, f.u_landShaded) = (bytemuck::cast(see), if hills { shows } else { 0.0 });
            self.suns.beat(l.from, bright, [x, at.y, z], at.yaw, v.walks);
            self.suns.beat_beside(if l.soft { Default::default() } else { l.beside }, bright, [x, at.y, z], v.walks);
            self.suns.give(f, l.wide);
        }
        *out.sky = *out.frame;
        self.light.give_own(&eye, &seen, &mut out.sky);
        [out.adapt, out.opened] = self.light.open();
        out.airs = planet_airs(&self.light.hour.planets);
        out.faces = self.light.sky.give_faces(&self.light.hour, &eye, &seen, self.light.room);
        if let Some(l) = light {
            out.faces.lit_beside(&l, self.suns.beside_there(), look.and_then(|_| self.light.beside_out_there(eye.y)));
        }
    }
}
impl Moment {
    /// Its suns as they are looked for, its own and two others: the way to each as the land lies, its radius (0: none). The others where they are seen, or as the frame tells them.
    pub fn suns(&self) -> [[f32; 4]; 3] {
        let other = |i: usize| {
            if i as i32 >= self.frame.u_sunCount {
                return [0.0; 4];
            }
            let [x, y, z, _] = self.faces.sun[i + 1].seen;
            [x, y, -z, self.frame.u_suns[i].w]
        };
        [self.sun, other(0), other(1)]
    }
    /// Bodies of its sky left out of it, their lands drawn in their stead beside this world's by their own scenes (desk/src/beside.rs): `ks`,
    /// their places among the sky's planets (`Light::hour.planets`). From out in space every moon is drawn as the planets are (`Sky::planets`): its
    /// radius there is told below nought, which the sky passes over, and by which the land beside is laid in with its air round it
    /// (`pass/others.wgsl`). Its way, its air's row, its ground and its light stay where they are.
    pub fn apart(&mut self, ks: impl IntoIterator<Item = usize>) {
        for k in ks.into_iter().filter(|&k| k < PLANETS) {
            for f in [&mut *self.frame, &mut *self.sky] {
                f.u_planets[k].w = -f.u_planets[k].w.abs();
            }
        }
    }
}
impl Default for Moment {
    fn default() -> Moment {
        Moment {
            frame: Box::new(Frame::zeroed()),
            sky: Box::new(Frame::zeroed()),
            lattices: Lattices::zeroed(),
            see: [0.0; 16],
            sun: [0.0; 4],
            shafts: [0.0; 3],
            faces: SunsTold::default(),
            stood: Stood { at: [0.0; 3], axes: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], wide: [1.0; 2] },
            adapt: 1.0,
            opened: 1.0,
            airs: planet_airs(&[]),
            waves: Default::default(),
            ran: Default::default(),
            air_sees: ([0.0; 16], 0.0),
        }
    }
}
/// An eye's ways, as the packet has them.
fn sees(at: &At, wide: f32, tall: f32) -> ([f32; 16], [f32; 12]) {
    let e = packet::Eye { yaw: at.yaw as f32, pitch: at.pitch as f32, roll: at.roll as f32, at: [0.0; 3], wide };
    (eye::see(&e, tall), eye::way(&e, tall))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The body whose land is drawn beside is told apart in its sky, in both frames, its way kept; the others stay as they were.
    #[test]
    fn a_body_drawn_beside_is_left_out_of_the_sky() {
        let mut m = Moment::default();
        for f in [&mut *m.frame, &mut *m.sky] {
            for (k, at) in [[0.0, 1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]].into_iter().enumerate() {
                f.u_planets[k] = V4::new(at[0], at[1], at[2], 0.01);
            }
        }
        let was = m.frame.u_planets;
        m.apart([1]);
        for f in [&*m.frame, &*m.sky] {
            assert_eq!([f.u_planets[1].x, f.u_planets[1].y, f.u_planets[1].z, f.u_planets[1].w], [1.0, 0.0, 0.0, -0.01], "its radius below nought, its way kept");
            assert_eq!((f.u_planets[0], f.u_planets[2]), (was[0], was[2]), "the others as they were");
        }
    }

    /// On the ground a sun is looked for down to the horizon; 400 km over the Earth, down to its edge, 20 degrees under the level.
    #[test]
    fn a_sun_is_looked_for_down_to_the_worlds_edge() {
        let (radius, orbit) = (0.0047, 400.0 / 6371.0);
        let sine = |degrees: f64| degrees.to_radians().sin();
        assert!(looked_for(sine(-1.0), radius, 0.0) && !looked_for(sine(-3.0), radius, 0.0));
        assert!(looked_for(sine(-10.0), radius, orbit) && looked_for(sine(-19.0), radius, orbit) && !looked_for(sine(-24.0), radius, orbit));
    }
}
