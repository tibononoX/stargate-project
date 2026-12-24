//! What the Texture Viewer is asked to show: a kind (or two that meet), under which light, from where, on what shape of ground; and all that its shaders are
//! told of it (`ascended/shaders/told.wgsl` `Told_`, and the game's own block of a frame's numbers, a world's with the piece's in their place).
use base::num::{V2, V3, V4};
use world::given::Frame;

use super::fallen::{SEASONS, lie};
use super::kinds::{BY_HAND, ICE, KINDS, LIGHTS, STONES, WORLDS};

/// How wide the eye sees from its middle up, as a tangent.
pub(super) const WIDE: f64 = 0.4663;
/// How light level ground is made for the eye, whatever its light is: by day at a good hour, as the game's own eye has it.
const LIGHT: f32 = 1.6;
/// How far a pixel of the mouse turns the eye, radians.
const TURN: f64 = 0.005;
/// The piece's least reach from its middle, m.
const REACH: f64 = 30.0;
/// The plain backdrop: the Nature Viewer's (`crate::bounded`), greyer, that it colours nothing by its side.
const BACKDROP: [f32; 4] = [0.62, 0.65, 0.68, 1.0];

/// Where the eye is: round the spot it looks at and how far down, radians; how far, m; the spot, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub round: f64,
    pub lift: f64,
    pub far: f64,
    pub at: [f64; 2],
}
impl Eye {
    pub const FAR: [f64; 2] = [0.25, 400.0];
    const LIFT: [f64; 2] = [0.03, 1.55];
    pub fn from(far: f64, down: f64) -> Eye {
        Eye { round: 0.0, lift: down.to_radians(), far, at: [0.0; 2] }
    }
    /// Where it is over the piece, m.
    pub fn stands(&self) -> [f64; 3] {
        let ((s, c), (up, along)) = (self.round.sin_cos(), self.lift.sin_cos());
        [self.at[0] + self.far * s * along, self.far * up, self.at[1] + self.far * c * along]
    }
    /// Where it looks, degrees to the right and up, and how much a pixel of the mouse, right and down, turns each.
    pub fn facing(&self) -> ([f64; 2], [f64; 2]) {
        ([-self.round, -self.lift].map(f64::to_degrees), [TURN, -TURN].map(f64::to_degrees))
    }
    pub fn turned(&mut self, [x, y]: [f64; 2]) {
        self.round = (self.round - TURN * x).rem_euclid(core::f64::consts::TAU);
        self.lift = (self.lift + TURN * y).clamp(Eye::LIFT[0], Eye::LIFT[1]);
    }
    /// The ground slid under the mouse, moved by so many heights of the view.
    pub fn slid(&mut self, [x, y]: [f64; 2]) {
        let (s, c) = self.round.sin_cos();
        let by = 2.0 * WIDE * self.far;
        let (x, y) = (x * by, y * by / self.lift.sin().max(0.2));
        self.at = [(self.at[0] - c * x - s * y).clamp(-150.0, 150.0), (self.at[1] + s * x - c * y).clamp(-150.0, 150.0)];
    }
    pub fn nearer(&mut self, by: f64) {
        self.far = (self.far * by).clamp(Eye::FAR[0], Eye::FAR[1]);
    }
    /// As far as it has come towards another in so long, s; the same once there.
    pub fn towards(self, to: Eye, since: f64) -> Eye {
        let k = 1.0 - (-12.0 * since).exp();
        let turn = (to.round - self.round + core::f64::consts::PI).rem_euclid(core::f64::consts::TAU) - core::f64::consts::PI;
        let step = |a: f64, b: f64| a + (b - a) * k;
        let now = Eye { round: self.round + turn * k, lift: step(self.lift, to.lift), far: self.far * (to.far / self.far).powf(k), at: [step(self.at[0], to.at[0]), step(self.at[1], to.at[1])] };
        let near = |a: f64, b: f64, of: f64| (a - b).abs() < 1e-3 * of;
        let there = turn.abs() < 1e-3 && near(now.lift, to.lift, 1.0) && near(now.far, to.far, to.far) && (0..2).all(|k| near(now.at[k], to.at[k], to.far));
        if there { to } else { now }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Look {
    pub kind: usize,
    /// The land whose colours it is in, at its number in `COVERS`; none: the kind's own (`Kind::cover`).
    pub land: Option<usize>,
    /// The stone it is painted of and coloured by, at its number in `STONES`; none: its world's own.
    pub stone: Option<usize>,
    /// The one it meets, and how wide their border is, m.
    pub meets: Option<usize>,
    pub border: f64,
    /// What is laid on it (`kinds::THINGS`); how many of its small ones and of its large, 0 to 1; how much deeper the ground lies over them, m.
    pub on: Option<usize>,
    pub much: [f64; 2],
    pub deep_in: f64,
    /// What fell on it (`fallen::FALLEN`); how much of a wood is over it, 0 to 1; the season it is in (`fallen::SEASONS`), none: its world's now, which is
    /// so far from the middle of its summer, years.
    pub fell: Option<usize>,
    pub under: f64,
    pub season: Option<usize>,
    pub now: f64,
    pub light: usize,
    /// The sun turned by hand: how high, from which side, degrees.
    pub sun: [f64; 2],
    pub shape: usize,
    /// What is shown (`kinds::SHOWN`); which of its sizes alone, all first; its hexagons' edges; a metre laid on it; grey in place of the world's colours;
    /// its relief in depth.
    pub shown: usize,
    pub size: usize,
    pub edges: bool,
    pub metre: bool,
    pub grey: bool,
    pub deep: bool,
    /// The ground as a climate's covers lay it, not a kind chosen: how warm its summer, how wide its year swings, degrees C, its rain, m a year (to hold the
    /// viewer against the game's own ground: `tests/textures.rs`).
    pub climate: Option<[f32; 3]>,
    pub eye: Eye,
}
impl Default for Look {
    fn default() -> Look {
        let (_, far, down) = super::kinds::FROM[1];
        let sun = LIGHTS[0].sun;
        Look { kind: 1, land: None, stone: None, meets: None, border: 1.0, on: None, much: [0.12, 0.1], deep_in: 0.0, fell: None, under: 1.0, season: None, now: 0.0, light: 0, sun, shape: 0, shown: 0, size: 0, edges: false, metre: false, grey: false, deep: true, climate: None, eye: Eye::from(far, down) }
    }
}

/// `Told_`, sixteen bytes a row.
pub type Told = [[f32; 4]; 12];

impl Look {
    /// How far the piece reaches from its middle, m: farther once the eye is so far that its edges would show.
    fn reach(&self) -> f64 {
        REACH.max(0.9 * self.eye.far)
    }
    /// Seen in a part of the picture (where it begins, its size, points); its colours by a scale of its tone (`proposed::SCALES`, from 1), or as the game has them.
    pub fn told(&self, part: [f32; 4], scaled: u8) -> Told {
        let e = &self.eye;
        let ((s, c), (up, along)) = (e.round.sin_cos(), e.lift.sin_cos());
        let back = [s * along, up, c * along];
        let eye = e.stands();
        let right = [c, 0.0, -s];
        let over = [-s * up, along, -c * up];
        let wide = WIDE * f64::from(part[2] / part[3]);
        let v = |a: [f64; 3], by: f64, w: f32| [(a[0] * by) as f32, (a[1] * by) as f32, (a[2] * by) as f32, w];
        let whole = |a: [i32; 4]| a.map(|n| f32::from_bits(n as u32));
        let (kind, meets) = (self.kind.min(KINDS.len() - 1), self.meets.unwrap_or(self.kind).min(KINDS.len() - 1));
        let paints = |k: usize| KINDS[k].paints as i32;
        let cover = |k: usize| self.land.map_or(KINDS[k].cover, |c| c as i32);
        let lit = LIGHTS.get(self.light);
        let [small, large] = self.much.map(|m| if self.on.is_some() { m as f32 } else { 0.0 });
        let season = self.season.map_or(self.now, |k| k as f64 / SEASONS.len() as f64);
        let [shed, fresh] = self.fell.map_or([0.0; 2], |k| lie(k, season, self.under)).map(|v| v as f32);
        let [warm, swing, rain] = self.climate.unwrap_or([18.0, 6.0, 0.6]);
        [
            v(eye, 1.0, f32::from(u8::from(self.metre))),
            v(right, wide, 0.0),
            v(over, WIDE, 0.0),
            v(back, -1.0, 0.0),
            part,
            whole([if self.climate.is_some() { -1 } else { paints(kind) }, paints(meets), self.shape as i32, self.shown as i32]),
            whole([cover(kind), cover(meets), self.size as i32 - 1, i32::from(self.edges)]),
            [self.border as f32, lit.map_or(0.0, |l| l.clouds), lit.map_or(1.0, |l| l.open), if self.light == WORLDS { 0.0 } else { LIGHT }],
            [self.reach() as f32, warm, swing, rain],
            BACKDROP,
            [small, large, f32::from(scaled.min(1)), self.deep_in as f32],
            [shed, fresh, f32::from(u8::from(self.fell == Some(1))), if kind == ICE || (meets == ICE && paints(kind) != paints(ICE)) { f32::from(scaled) } else { 0.0 }],
        ]
    }

    /// The way to its sun along the chart's axes; none: the world's own.
    fn sun(&self) -> Option<[f64; 3]> {
        let [high, round] = match self.light {
            WORLDS => return None,
            BY_HAND => self.sun,
            l => LIGHTS[l.min(LIGHTS.len() - 1)].sun,
        }
        .map(f64::to_radians);
        Some([round.sin() * high.cos(), high.sin(), round.cos() * high.cos()])
    }

    /// A world's numbers with the piece's in the place of its own: it lies 40 m over that world's sea at the middle of its chart, nothing round it, no moon
    /// nor weather over it, its near ground's rules at every distance.
    pub fn frame(&self, world: &Frame, means: Option<[V4<f32>; world::moment::LAYERS]>) -> Box<Frame> {
        let mut f = Box::new(*world);
        let chart = f.u_chart;
        f.u_up = chart[1].v;
        f.u_eyeTurn = chart;
        let [x, y, z] = self.eye.stands().map(|v| v as f32);
        let high = f.u_land.x + 40.0 + y;
        (f.u_eyeAt, f.u_eyeFrame) = (V3::new(x, high, z), chart);
        f.u_lift = V3::new(chart[1].v.x * high, chart[1].v.y * high, chart[1].v.z * high);
        if let Some([x, y, z]) = self.sun() {
            let at = |k: fn(V3<f32>) -> f32| (f64::from(k(chart[0].v)) * x + f64::from(k(chart[1].v)) * y + f64::from(k(chart[2].v)) * z) as f32;
            f.u_sunAt = V3::new(at(|v| v.x), at(|v| v.y), at(|v| v.z));
            f.u_sunTo = V3::new(x as f32, y as f32, z as f32);
            f.u_sunShows = 1.0;
            f.u_bodyLight.iter_mut().for_each(|b| b.w = 0.0);
        } else {
            let along = |v: V3<f32>| v.x * f.u_sunAt.x + v.y * f.u_sunAt.y + v.z * f.u_sunAt.z;
            f.u_sunTo = V3::new(along(chart[0].v), along(chart[1].v), along(chart[2].v));
        }
        f.u_globe = V4::new(0.0, 0.0, f.u_globe.z, if f.u_globe.w >= 1.5 { 2.0 } else { 0.0 });
        (f.u_shaded, f.u_landShaded, f.u_tintLevels, f.u_fireCount, f.u_zero) = (0.0, 0.0, 0.0, 0, 0);
        (f.u_mist, f.u_seaWaves.w, f.u_dust.z) = (V4::new(0.0, 0.0, 0.0, 0.0), 0.0, 0.0);
        f.u_albedo = f32::from(u8::from(self.shown == 1));
        (f.u_nearGround, f.u_grassReach) = (V2::new(1e5, 2e5), 1e5);
        f.u_gateAt = V2::new(1e5, 1e5);
        if !self.deep {
            f.u_parallax = 0.0;
        }
        f.u_groundOn = 1.0;
        if let Some(m) = means {
            f.u_groundMeans = m;
        }
        if let Some((_, stone)) = self.stone.and_then(|k| STONES.get(k)) {
            let c = rules::palette::rock_colors(*stone).rgb();
            f.u_rock = V3::new((c.r / 255.0) as f32, (c.g / 255.0) as f32, (c.b / 255.0) as f32);
        }
        if self.grey {
            let grey = V3::new(0.55, 0.55, 0.55);
            f.u_tones.iter_mut().for_each(|t| t.v = grey);
            (f.u_rock, f.u_floor, f.u_snow) = (grey, grey, grey);
        }
        f
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The middle of a part looks at the spot; its right is the eye's right; slid by the mouse, the ground follows it.
    #[test]
    fn the_eye_looks_at_its_spot() {
        let mut l = Look { eye: Eye { round: 0.7, lift: 0.6, far: 5.0, at: [1.0, -2.0] }, ..Look::default() };
        let t = l.told([0.0, 0.0, 800.0, 400.0], 0);
        let along = t[0][1] / -t[3][1];
        assert!((t[0][0] + along * t[3][0] - 1.0).abs() < 1e-5 && (t[0][2] + along * t[3][2] + 2.0).abs() < 1e-5, "{t:?}");
        assert!((along - 5.0).abs() < 1e-5);
        assert!((t[1][0] / t[2][1] - 2.0 * 0.7f32.cos() / 0.6f32.cos()).abs() < 1e-5, "twice as wide as it is high");
        let was = l.eye.at;
        l.eye.slid([0.1, 0.0]);
        let moved = (l.eye.at[0] - was[0]) * 0.7f64.cos() - (l.eye.at[1] - was[1]) * 0.7f64.sin();
        assert!(moved < 0.0, "the mouse to the right: the spot to the left");
    }

    #[test]
    fn it_comes_to_where_it_is_asked_and_rests() {
        let (mut now, to) = (Eye::from(300.0, 85.0), Eye { round: 6.2, ..Eye::from(0.6, 40.0) });
        for _ in 0..240 {
            now = now.towards(to, 1.0 / 60.0);
        }
        assert_eq!(now, to);
        assert!(Eye::from(1.0, 40.0).towards(to, 0.05).round < 0.0, "round the short way");
    }

    /// The sun's way is where its light says; the world's own is left as it was.
    #[test]
    fn its_sun_is_where_its_light_says() {
        let mut world = Box::new(<Frame as base::bytemuck::Zeroable>::zeroed());
        world.u_chart = [[0.0, 0.0, 1.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]].map(|v| V3::from(v).into());
        world.u_sunAt = V3::new(0.0, 0.6, 0.8);
        let f = Look::default().frame(&world, None);
        assert!((f.u_sunTo.y - 35.0f32.to_radians().sin()).abs() < 1e-6 && f.u_sunTo.z.abs() < 1e-6);
        assert!((f.u_sunAt.z - f.u_sunTo.x).abs() < 1e-6, "along the chart's first way");
        let own = Look { light: WORLDS, ..Look::default() }.frame(&world, None);
        assert_eq!((own.u_sunAt, own.u_sunTo), (world.u_sunAt, V3::new(0.8, 0.6, 0.0)));
    }
}
