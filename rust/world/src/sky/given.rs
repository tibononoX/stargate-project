//! A sky into the numbers the shaders are given: each field of `Frame` that is its own.
use base::num::{Pad, V2, V3 as Three, V4};
use base::sums::{acos, asin, cos, exp, length, log2, smooth};
use rules::galaxy::{GALAXY_MOST, GalaxySky};
use rules::light::air::mist_at_eye;
use rules::light::{SUN_CD, V3, each, lum};
use rules::vec3::{dot3, sub3};
use std::f64::consts::PI;

use super::bodies::{NEAR_MOONS, PLANETS, SkyPlanet};
use super::hour::{BODIES_LIT, Giant, Hour, SUN_SIZE, in_sky};
use super::light::LandLight;
use super::seasons::Now;
use super::{Eye, Sky, star_light};
use crate::given::Frame;

/// So many moons, other suns, bands and ringlets at most.
const MOONS: usize = 4;
pub(super) const SUNS: usize = 2;
const GIANT_BANDS: usize = 12;
const RINGLETS: usize = 10;
/// The aurora's picture holds its light in billionths; it is drawn if its brightest is so much in the eye, before it is
/// shown stronger (`northern::STRONGER`).
const AURORA_STORE: f64 = 1e9;
const FAINT: f64 = 2e-5;
/// How strong the sun's light through what stands before it is laid (today's SHAFTS.strength, its detail at 100).
const SHAFTS: f64 = 2.2;
/// How much of its light is left through the air where its beams are some two thirds as strong as by day: a low sun's on the ground are as they were.
const FAINT_SHAFTS: f64 = 0.02;
/// The sun's glare in a camera, a share of an eye's.
const GLARE: f64 = 0.15;
/// How high an airless world's land is lit as its dust is: from so many of its radii to so many.
const DUST: [f64; 2] = [0.05, 0.5];
/// Seven a planet, a row each: `planet_airs`.
pub const AIR_TEXELS: usize = 7;

/// The air before the far land is a picture from so high over the ground, m; its heights, the lowest and the highest.
const AIR_FAR_FROM: f64 = 700.0;
const AIR_FAR: [f64; 2] = [-3000.0, 12_200.0];
/// The nearest and the farthest land that picture holds for an eye `y` m over the gate's ground.
fn air_reach(y: f64, radius: f64) -> [f64; 2] {
    let near = (y - AIR_FAR[1]).max(300.0);
    let past = |h: f64| (h.max(0.0) * (2.0 * radius + h.max(0.0))).sqrt();
    [near, (2.0 * near).max(past(y) + past(AIR_FAR[1]))]
}

fn three(v: V3) -> Three<f32> {
    Three::from(v.map(|c| c as f32))
}
fn pad(v: V3) -> Pad {
    Pad { v: three(v), pad: 0.0 }
}
fn four(v: V3, w: f64) -> V4<f32> {
    V4::new(v[0] as f32, v[1] as f32, v[2] as f32, w as f32)
}
fn fours(v: [f64; 4]) -> V4<f32> {
    V4::from(v.map(|c| c as f32))
}
fn two(a: f64, b: f64) -> V2<f32> {
    V2::new(a as f32, b as f32)
}

/// What else the sky is drawn by: how far the eye has adapted, 1 in the pictures of the sky itself, which are drawn for a day's eye; how far it had when the
/// sky's picture was drawn; how much brighter the stars (`eye::Wanted`); how much of its sun nothing hides, and of the others; where it looks (the sky's ways), out in space alone.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    pub adapt: f64,
    pub drawn_at: f64,
    pub stars: f64,
    pub suns_seen: [f64; 3],
    pub look: Option<V3>,
}
impl Seen {
    /// Out in space a sun's glare is in the eye while it is near where that looks.
    pub(super) fn glare_in_view(&self, way: V3) -> f64 {
        self.look.map_or(1.0, |look| {
            let n = length(way);
            let c = dot3(look, way) / if n == 0.0 { 1.0 } else { n };
            smooth(70.0, 50.0, (acos(c.min(1.0).max(-1.0)) * 180.0) / PI)
        })
    }
}

/// How much more of a glare the first of a sun has (`glares_by`), a share of a high one's; half of it by that much light.
const FIRST_GLARE: [f64; 2] = [0.04, 0.002];
/// What the air leaves of a sun's light, as an eye dazzled by it has it: past the edge ozone takes most of its red once, for a second or two, and it is bright enough by then
/// to be seen near white, a little blue, never cyan. A low sun, red or orange, as it is.
fn dazzles([r, g, b]: V3) -> V3 {
    let bright = lum([r, g, b]);
    [r.max(0.95 * bright * smooth(0.003, 0.02, bright)), g, b]
}
/// The same for its glare. `GLARE` is a high sun's, some hundred times under what an eye's own is, or nothing would be seen by day; the first of a sun after a night, a
/// thousandth of that, had none by it: a white disc stood on the rim with no glow round it, and the red and the orange were never seen. So the faint has more of its own,
/// always more as more comes; one well up, as it was.
fn glares_by(through: V3) -> V3 {
    let through = dazzles(through);
    let bright = lum(through);
    let more = 1.0 + FIRST_GLARE[0] * (1.0 - smooth(0.05, 0.4, bright)) / (bright + FIRST_GLARE[1]);
    through.map(|c| c * more)
}
impl Sky {
    /// All that a sky has of a `Frame`, as the land's passes read it; on foot the sky's own has `give_own` over it.
    pub fn give(&self, h: &Hour, eye: &Eye, seen: &Seen, f: &mut Frame) {
        self.give_eye(h, eye, seen, f);
        self.give_air(h, f);
        self.give_haze(h, eye, f);
        self.give_eclipse(h, f);
        self.give_suns(h, eye, seen, f);
        self.give_moons(h, eye, f);
        self.give_giant(self.giant_seen(h, eye), f);
        give_planets(&h.planets, f);
        f.u_umbra = three(h.umbra);
        // (From the land's ways to the system's, by columns: the stars stay still.)
        f.u_starTurn = h.heavens.axes.map(pad);
        f.u_starLight = star_light() as f32;
        f.u_stars = seen.stars as f32;
    }
    /// What the sky's own pass is given otherwise than the land's, on foot: the eye's height and how open it is. (Of its suns as they were, its star too as much
    /// as what is before it leaves.)
    pub fn give_own(&self, h: &Hour, eye: &Eye, seen: &Seen, f: &mut Frame) {
        if h.faces.is_empty() {
            f.u_star = three(h.star.map(|c| c * h.left()));
        }
        f.u_globe = self.globe(eye, eye.aloft.unwrap_or(0.0), self.exposure * seen.adapt);
        f.u_globe.w += if self.from_high { 2.0 + if self.tinted { 8.0 } else { 0.0 } } else { 0.0 };
    }
    fn globe(&self, eye: &Eye, space: f64, open: f64) -> V4<f32> {
        fours([space, eye.y / self.radius, open, smooth(15_000.0, 300_000.0, eye.high)])
    }
    fn give_eye(&self, h: &Hour, eye: &Eye, seen: &Seen, f: &mut Frame) {
        let (y, open) = (eye.y, self.exposure * seen.adapt);
        f.u_frame = eye.frame.map(pad);
        f.u_eyeTurn = f.u_frame;
        f.u_globe = eye.aloft.map_or(V4::new(0.0, 0.0, 0.0, 0.0), |space| self.globe(eye, space, open));
        // (Its fourth, 2 more: the look from high up as the plan's part 11 has it, where shaders are asked; none reads what it was.)
        f.u_globe.w += if self.from_high { 2.0 + if self.tinted { 8.0 } else { 0.0 } } else { 0.0 };
        f.u_adapted = two(seen.adapt, SUN_CD / open);
        f.u_eye = open as f32;
        f.u_skyHdr = two(1.0, seen.adapt / seen.drawn_at);
        // (The air before the far land, a picture of its own from so high up: the nearest and the farthest it holds; its light for the eye as it was then.)
        // (From high up, part 11, B6: while one flies, at any height, the land's air is that picture's.)
        let pictured = if self.from_high { eye.aloft.is_some() } else { eye.high >= AIR_FAR_FROM && eye.aloft.is_some_and(|a| a > 0.0) };
        let reach = if pictured { air_reach(y, self.radius).map(log2) } else { [0.0, 1.0] };
        let [open_then, is] = if pictured { [self.exposure * seen.drawn_at, 1.0] } else { [1.0, 0.0] };
        f.u_farAir = fours([reach[0], reach[1], 1.0 / open_then, is]);
        let law = self.dust.unwrap_or([0.0; 2]);
        let dusty = if self.dust.is_some() && eye.aloft.is_some() { smooth(DUST[0] * self.radius, DUST[1] * self.radius, y) } else { 0.0 };
        f.u_dust = three([law[0], law[1], dusty]);
        f.u_seen = two(h.sun.radius, if eye.aloft.is_some() { 1.0 - smooth(3000.0, 9000.0, eye.high) } else { 1.0 });
        (f.u_sunShows, f.u_skyShows) = ((1.0 - h.eclipsed) as f32, h.over_land() as f32);
        f.u_airs.w = smooth(5000.0, 16_000.0, eye.high) as f32;
    }
    fn give_air(&self, h: &Hour, f: &mut Frame) {
        let a = self.air_now();
        (f.u_airs.x, f.u_airs.y, f.u_airs.z) = (a.gas as f32, a.dust as f32, a.top as f32);
        f.u_airs2 = fours([a.haze, a.ozone[0], a.ozone[1], a.haze_g]);
        (f.u_gasScatters, f.u_gasTakes, f.u_ozoneTakes) = (three(a.gas_scatters), three(a.gas_takes), three(a.ozone_takes));
        (f.u_dustScatters, f.u_dustTakes, f.u_dustG) = (three(a.dust_scatters), three(a.dust_takes), three(a.dust_g));
        (f.u_hazeScatters, f.u_hazeTakes) = (three(a.haze_scatters), three(a.haze_takes));
        (f.u_star, f.u_manyOn) = (three(h.star), 1.0);
        (f.u_airglow, f.u_night, f.u_glowAt) = (three(self.glow.light), three(each(|c| self.night[c] * h.clear + h.under[c])), two(self.glow.at[0], self.glow.at[1]));
        f.u_sunAt = three(h.heavens.sun);
        for k in 0..BODIES_LIT {
            let b = h.lights.get(k);
            f.u_bodyLight[k] = b.map_or(V4::new(0.0, 0.0, 0.0, 0.0), |b| four(b.light, if b.bright { 2.0 } else { 1.0 }));
            f.u_bodyAt[k] = pad(b.map_or([0.0, 1.0, 0.0], |b| b.at));
        }
    }
    /// Its star as much as what is before it leaves its air, for all that is drawn alike: told to the sky's own pass alone, the air before the land and the clouds
    /// was lit as by day, ten thousand times what lit them, and woods stood drowned in blue under an eclipse. Its other lights are told a share of that: a
    /// second sun, a giant's crescent, still light its air; so is what comes straight from it to the land. And what is left once it is wholly hidden comes from all
    /// round, from the air outside the shadow: no glow round where it is.
    fn give_eclipse(&self, h: &Hour, f: &mut Frame) {
        if h.faces.is_empty() || h.eclipsed <= 0.0 {
            return;
        }
        let (more, straight) = (1.0 / h.left(), (1.0 - h.eclipsed) / h.left());
        f.u_star = three(h.star.map(|c| c * h.left()));
        (f.u_sunShows, f.u_skyShows) = (straight as f32, 1.0);
        for (k, b) in h.lights.iter().take(BODIES_LIT).enumerate() {
            f.u_bodyLight[k] = four(b.light.map(|c| c * more), if b.bright { 2.0 } else { 1.0 });
        }
        let a = self.air_now();
        f.u_dustG = three(a.dust_g.map(|g| g * straight));
        f.u_airs2.w = (a.haze_g * straight) as f32;
    }
    /// The air between the eye and the land, a metre; the weather's fog and dust in it.
    fn give_haze(&self, h: &Hour, eye: &Eye, f: &mut Frame) {
        let (a, r) = (self.air_now(), self.radius);
        f.u_hazeHigh = three([a.gas * r, a.dust * r, a.haze * r]);
        f.u_hazeGas = three(each(|i| (a.gas_takes[i] + a.ozone_takes[i] * (a.ozone[1] / a.gas) * exp(-a.ozone[0] / a.gas)) / r));
        let hazy = if self.hazy() { 1.0 / r } else { 0.0 };
        (f.u_hazeDust, f.u_hazeHaze) = (three(a.dust_takes.map(|c| c * hazy)), three(a.haze_takes.map(|c| c * hazy)));
        (f.u_hazeEye, f.u_mistEye) = (eye.y as f32, eye.y as f32);
        f.u_mist = fours(mist_at_eye(h.mist, eye.y));
    }
    fn give_suns(&self, h: &Hour, eye: &Eye, seen: &Seen, f: &mut Frame) {
        (f.u_sunway, f.u_glareWay) = (three(h.sun.at), three(h.sun.glare));
        f.u_sun = four(h.star, h.sun.light);
        let mist = mist_at_eye(h.mist, eye.y);
        let veiled = |sine: f64| exp(-(mist[0] * mist[1] + mist[2] * mist[3]) / sine.max(0.05));
        let k = self.exposure * seen.adapt * GLARE;
        // (By what is seen of each, as its disc: by its middle, one half risen had a red glare round a white edge.)
        let left_of = |sine: f64, radius: f64| {
            let (shows, through) = self.comes(asin(sine.clamp(-1.0, 1.0)), radius.max(1e-5), eye.y);
            (glares_by(through), self.glares_there(shows, eye.high))
        };
        f.u_sunCount = h.suns.len().min(SUNS) as i32;
        for (i, s) in h.suns.iter().take(SUNS).enumerate() {
            f.u_suns[i] = four(s.at, s.radius);
            f.u_sunsLight[i] = four(s.light, if s.behind { 1.0 } else { 0.0 });
            let (through, there) = left_of(s.at[1], s.radius);
            // (As they were, one gone behind another glared on.)
            let shows = if h.faces.is_empty() { 1.0 } else { (1.0 - h.hides[i + 1]) * self.over_edge(s.at[1], s.radius, eye.y) };
            let by = k * there * shows * (1.0 - h.before) * veiled(s.at[1]) * seen.suns_seen[i + 1] * seen.glare_in_view(s.at);
            f.u_sunsGlare[i] = four(h.cast[i + 1].glares(each(|c| through[c] * h.star[c] * s.light[c] * by)), 0.0);
        }
        let (through, there) = left_of(h.sun.at[1], h.sun.radius);
        // (Once it has set, none: it shone red through the ground at midnight.)
        let shows = if h.faces.is_empty() { 1.0 } else { self.over_edge(h.sun.at[1], h.sun.radius, eye.y) };
        let left = there * shows * (1.0 - h.before) * h.straight() * veiled(h.sun.at[1]) * seen.suns_seen[0] * seen.glare_in_view(h.sun.at);
        f.u_glare = four(h.cast[0].glares(each(|c| h.star[c] * through[c] * k * h.sun.light)), left);
    }
    /// The sun's light through what stands before it, as today's sunShafts.ts lays it: its colour through the air to the eye, its brightest 1, as much as
    /// the clouds, an eclipse and the mist leave of it, times today's strength (SHAFTS 2.2, its detail at 100); none while it is under the planet's edge.
    pub fn shafts(&self, h: &Hour, eye: &Eye) -> V3 {
        let (high, up) = ((eye.y / self.radius).max(0.0), h.sun.at[1]);
        if up <= -0.02 - (1.0 - 1.0 / (1.0 + high).powi(2)).max(0.0).sqrt() {
            return [0.0; 3];
        }
        let (shows, through) = self.comes(asin(dot3(eye.up, h.heavens.sun).clamp(-1.0, 1.0)), h.sun.radius.max(1e-5), eye.y);
        let through = dazzles(through);
        let lit = each(|c| through[c] * h.star[c] * h.cast[0].tone[c]);
        let most = lit.into_iter().fold(1e-9, f64::max);
        let mist = mist_at_eye(h.mist, eye.y);
        let left = (1.0 - h.before) * h.left() * exp(-(mist[0] * mist[1] + mist[2] * mist[3]) / up.max(0.05));
        // (As much as is seen of its disc, and as its light comes through: from orbit, a hundred thousandth of it, they were a pink cloud over the rim before the sun was there.)
        // (Out in orbit `left` tells of the edge too, and it is told twice on purpose: once, the first of a sun's beams laid pink over the blue of the rim.)
        let strong = self.glares_there(shows, eye.high) * shows * (1.0 - exp(-lum(through) / FAINT_SHAFTS));
        each(|c| lit[c] / most * SHAFTS * strong * left)
    }
    /// From the ground as the sky has them, those over the horizon; from high up where they are from the eye, but those drawn as planets are.
    fn give_moons(&self, h: &Hour, eye: &Eye, f: &mut Frame) {
        let at = self.off_the_gate(eye);
        let mut n = 0;
        let mut lit = [1f32; MOONS];
        for (i, m) in h.moons.iter().enumerate() {
            let (way, wide) = if eye.aloft.is_some() {
                let to = in_sky(&eye.frame, sub3(m.from_gate, at));
                let far = length(to);
                (to.map(|c| c / far), (m.radius / far).min(0.9999))
            } else {
                (m.at, SUN_SIZE * m.size)
            };
            let shown = if eye.aloft.is_some() { i < MOONS && !h.planets.iter().any(|p| p.own == Some(i)) } else { m.at[1] > -0.1 };
            if !shown || n == MOONS {
                continue;
            }
            f.u_moons[n] = four(way, wide);
            f.u_tints[n] = fours([0.87, 0.863 - 0.118 * m.tint, 0.839 - 0.29 * m.tint, m.albedo]);
            f.u_laws[n] = fours([m.law[0], m.law[1], 0.0, 0.0]);
            f.u_shine[n] = pad(each(|k| m.shine[k] * h.star[k]));
            lit[n] = m.lit as f32;
            n += 1;
        }
        if n > 0 {
            f.u_moonLit = V4::from(lit);
        }
        f.u_moonCount = n as i32;
        f.u_moonShows = (0.45 + 0.55 * h.night) as f32;
    }
    /// The eye from the gate's ground, the land's frame there, m.
    fn off_the_gate(&self, eye: &Eye) -> V3 {
        let r = self.radius + eye.y;
        [eye.up[0] * r, eye.up[1] * r - self.radius, eye.up[2] * r]
    }
    fn giant_seen(&self, h: &Hour, eye: &Eye) -> Option<Giant> {
        if eye.aloft.is_none() {
            return h.giant;
        }
        let (g, of) = h.heavens.giant.zip(self.system.giant.as_ref())?;
        let at = self.off_the_gate(eye);
        let to = sub3([g.at[0], g.at[1] - self.radius, g.at[2]], at);
        let far = length(to);
        let seen = |v: V3| in_sky(&eye.frame, v);
        let [x, y, z] = seen([-at[0], -self.radius - at[1], -at[2]]).map(|c| c / far);
        Some(Giant { at: seen(to).map(|c| c / far), wide: (of.radius / far).min(0.9999), axis: seen(g.axis), meridian: seen(g.meridian), home: [x, y, z, self.radius / far] })
    }
    fn give_giant(&self, giant: Option<Giant>, f: &mut Frame) {
        let Some((g, face)) = giant.zip(self.giant_face()) else {
            f.u_giant = V4::new(0.0, 0.0, 0.0, 0.0);
            return;
        };
        (f.u_giant, f.u_giantAxis, f.u_giantMeridian, f.u_giantHome) = (four(g.at, g.wide), three(g.axis), three(g.meridian), fours(g.home));
        let a = &face.air;
        (f.u_giantAir, f.u_giantHaze, f.u_giantAbsorb) = (fours([a.height, a.depth, a.rayleigh, a.g]), three(a.haze), three(a.absorb));
        f.u_bandCount = face.bands.len().min(GIANT_BANDS) as i32;
        for (to, b) in f.u_bands.iter_mut().zip(&face.bands) {
            *to = fours([b.top, b.albedo[0], b.albedo[1], b.albedo[2]]);
        }
        f.u_spot = face.spot.map_or(V4::new(0.0, 0.0, 0.0, 0.0), |s| fours([s.lat, s.lon, s.w, s.h]));
        if let Some(s) = &face.spot {
            f.u_spotAlbedo = three(s.albedo);
        }
        f.u_rings = V4::new(0.0, 0.0, 0.0, 0.0);
        if let Some(r) = &face.rings {
            f.u_rings = fours([r.inner, r.outer, r.ringlets.len().min(RINGLETS) as f64, 0.0]);
            f.u_ringAlbedo = three(r.albedo);
            for (to, l) in f.u_ringlets.iter_mut().zip(&r.ringlets) {
                *to = fours([l.from, l.to, l.opacity, l.shade]);
            }
        }
    }
    /// Its covers' colours in its season, and what of them the land and the planet from afar read.
    /// The northern lights: what their picture is drawn by, `time` its own and its flow, s; nothing the eye could see as open as it is, and none is drawn.
    pub fn give_aurora(&self, h: &Hour, eye: &Eye, open: f64, time: [f64; 2], f: &mut Frame) {
        f.u_auroraOn = V2::new(0.0, 0.0);
        let Some(a) = h.aurora.as_ref() else { return };
        let (now, km) = (&a.now, self.radius / 1000.0);
        if open * now.kr * lum(now.light.main) < FAINT {
            return;
        }
        f.u_auroraOn = two(super::northern::STRONGER / AURORA_STORE, if eye.y / 1000.0 > now.heights.floor { 1.0 } else { 0.0 });
        f.u_aurora_eye = three(eye.up.map(|c| c * (km + eye.y / 1000.0)));
        (f.u_aurora_pole, f.u_aurora_night) = (three(a.pole), three(a.night));
        let [from, to, shift] = [now.oval.equatorward, now.oval.poleward, now.oval.shift].map(|v| v * PI / 180.0);
        f.u_aurora_oval = fours([from, to, shift, km]);
        f.u_aurora_heights = fours([now.heights.floor, now.heights.base, now.heights.top, now.heights.k]);
        f.u_aurora_state = fours([now.activity, now.dance, now.kr, f64::from(now.seed % 997) * 1.37]);
        f.u_aurora_time = two(time[0], time[1]);
        let [main, top, low] = [now.light.main, now.light.top, now.light.low].map(|c| three(c.map(|v| v * AURORA_STORE)));
        (f.u_aurora_main, f.u_aurora_top, f.u_aurora_low, f.u_aurora_steps) = (main, top, low, 72);
    }
    pub fn give_seasons(&self, h: &Hour, now: &Now, f: &mut Frame) {
        for (to, tone) in f.u_tones.iter_mut().zip(now) {
            *to = Pad { v: Three::from(*tone), pad: 0.0 };
        }
        f.u_turned = self.tones.turned(now, h.season).map(V4::from);
        f.u_leaves = self.tones.leaves(now).map(|v| Pad { v: Three::from(v), pad: 0.0 });
        f.u_season = cos(2.0 * PI * h.season) as f32;
        f.u_shed = super::shed::halves(h.season, self.tones.later()).map(V4::from);
        f.u_grass = three(self.colors.grass);
        (f.u_rock, f.u_floor, f.u_snow) = (three(self.colors.rock), three(self.colors.floor), three([0.93, 0.95, 0.97]));
    }
}
/// The land's light round the eye, where the ground there reflects so much.
pub fn give_light(l: &LandLight, around: V3, f: &mut Frame) {
    (f.u_sunTo, f.u_direct, f.u_ambient) = (three(l.from), three(l.direct), three(l.ambient));
    (f.u_around, f.u_groundLight) = (three(around), three(l.off_the_ground(around)));
    let [fog, dust] = l.off_the_mist();
    (f.u_mistFog, f.u_mistDust) = (three(fog), three(dust));
}
/// The woods from afar where no tree's picture has been read: their crowns as they were first read, from four heights of the eye; firs', then broad leaves'.
pub fn give_first_crowns(f: &mut Frame) {
    const TONES: [[f32; 4]; 8] = [
        [0.185, 0.254, 0.128, 0.74],
        [0.187, 0.258, 0.13, 0.74],
        [0.19, 0.262, 0.132, 0.75],
        [0.194, 0.268, 0.135, 0.78],
        [0.295, 0.38, 0.223, 0.66],
        [0.292, 0.382, 0.217, 0.7],
        [0.284, 0.381, 0.205, 0.76],
        [0.278, 0.379, 0.195, 0.81],
    ];
    const WAYS: [[f32; 2]; 8] = [[0.17, 0.985], [0.09, 0.996], [-0.105, 0.994], [-0.21, 0.978], [0.164, 0.987], [0.13, 0.991], [0.08, 0.997], [0.04, 0.999]];
    f.u_crowns = TONES.map(V4::from);
    f.u_crownWays = WAYS.map(|w| V4::new(w[0], w[1], 0.0, 0.0));
    // (Each wooded cover's own, its broad leaves' first, the same: none has a flower, nor a fir of its own.)
    for (k, to) in f.u_coverCrowns.iter_mut().enumerate() {
        let [r, g, b, _] = TONES[(k + 4) % 8];
        *to = V4::new(r, g, b, 0.0);
    }
    f.u_coverBlooms = [V4::new(1.0, 1.0, 1.0, 0.0); 20];
    f.u_coverFirs = [V4::new(0.0, 0.0, 0.0, 0.0); 10];
}
/// The galaxy's turn round the system and the others it sees. None: the sky has no stars of its own.
pub fn give_galaxy(g: Option<&GalaxySky>, f: &mut Frame) {
    (f.u_starsMapped, f.u_galaxyCount) = (f32::from(u8::from(g.is_some())), 0);
    let Some(g) = g else { return };
    f.u_galaxyTurn = core::array::from_fn(|c| pad([g.turn[3 * c], g.turn[3 * c + 1], g.turn[3 * c + 2]]));
    f.u_galaxyCount = g.galaxies.len().min(GALAXY_MOST) as i32;
    for (k, s) in g.galaxies.iter().take(GALAXY_MOST).enumerate() {
        (f.u_galaxies[k], f.u_galaxyAxes[k], f.u_galaxyLight[k]) = (four(s.way, s.wide), four(s.axis, s.bulge), four(s.light, s.lumpy));
    }
}
fn give_planets(planets: &[SkyPlanet], f: &mut Frame) {
    f.u_planetCount = planets.len().min(PLANETS) as i32;
    f.u_near = planets.iter().take(PLANETS).position(|p| p.close.is_some()).map_or(-1, |k| k as i32);
    for (k, p) in planets.iter().take(PLANETS).enumerate() {
        f.u_planets[k] = four(p.at, p.wide);
        f.u_planetSun[k] = four(p.sun, if p.before { 1.0 } else { 0.0 });
        f.u_planetLight[k] = four(p.light, p.reach);
        // (Its ground's turn, once one is drawn on it.)
        let [x, y, z, w] = p.ground.map(|g| g.1).or(p.near).unwrap_or([0.0, 0.0, 0.0, 1.0]);
        f.u_planetTurn[k] = V4::new(x as f32, y as f32, z as f32, w as f32);
    }
    if let Some(c) = planets.iter().take(PLANETS).find_map(|p| p.close.as_ref()) {
        f.u_nearClose = three([c.relief, c.sun, c.many as f64]);
        for (k, m) in c.moons.iter().take(c.many.min(NEAR_MOONS)).enumerate() {
            (f.u_nearMoons[k], f.u_nearMoonLight[k]) = (four(m.at, m.radius), pad(m.light));
        }
        (f.u_nearGlow, f.u_nearGlowAt) = (three(c.glow), two(c.glow_at[0], c.glow_at[1]));
    }
}
/// The planets' airs, a row each, as a picture the sky reads: a height of 0 has none, of -1 is a plain ball.
pub fn planet_airs(planets: &[SkyPlanet]) -> [[V4<f32>; AIR_TEXELS]; PLANETS] {
    let mut out = [[V4::new(0.0, 0.0, 0.0, 0.0); AIR_TEXELS]; PLANETS];
    for (row, p) in out.iter_mut().zip(planets) {
        let none = [0.0; 3];
        let a = p.air.as_ref();
        *row = [
            four(a.map_or(none, |a| a.rayleigh), a.map_or(if p.lambert { -1.0 } else { 0.0 }, |a| a.height)),
            four(a.map_or(none, |a| a.mie), a.map_or(0.0, |a| a.g)),
            four(a.map_or(none, |a| a.takes), a.map_or(0.0, |a| a.clouds)),
            four(p.mean, a.map_or(0.0, |a| a.deck)),
            four(p.spread, p.ground.map_or(-1.0, |g| g.0 as f64)),
            four(p.shine, if p.near.is_some() { 1.0 } else { 0.0 }),
            four(p.shone, 0.0),
        ];
    }
    out
}
