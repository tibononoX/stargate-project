//! The Stargate's own light on its world: the numbers every program of the land, the trees, the things and the gate's own stone reads in the block
//! `Gate_` (today's `web/src/tuner/camera/lamps.ts` `gateNumbers`, from what `gateWorld.ts` `prepare` and `lampsNow` make of the gate's state), the
//! same light worked out at a place as the shader does (`gateLightAt`), and what the eye's meter takes of it where the eye is (`poolAt`). On the gate's
//! own chart: m, its foot at 0, its front towards +z. To the bit.
//!
//! The event horizon's flicker is no clock's and no chance's: today's reads it from the picture of the surface itself (`glow`, this module's
//! `Glow`), which the caller passes each frame.
use std::f64::consts::PI;

use base::sums::{cos, length, power, sin, smooth, sqrt};
use forms::gate::layout::RAISED;
use forms::gate::told::{Footing, centre_for};

use crate::horizon::HORIZON;
use crate::vortex::behind::{Lamp, Vortex, plume_lamp};
use crate::vortex::{Kind, Passage, SHUTS};

pub mod glow;
pub use glow::{DEFAULT_GLOW_COLOR, FLICKER_MAX, Glow};

/// How far the gate's light goes, m (none past it; faded out from 60 % of it).
pub const GLOWS: f64 = 100.0;
/// How bright the event horizon is, cd/m²; the kawoosh at its strongest; a lit chevron's lamp, cd.
pub const HORIZON_CD: f64 = 10_000.0;
pub const KAWOOSH_CD: f64 = HORIZON_CD;
pub const CHEVRON_CD: f64 = 150.0;
/// The points over the disc its light is summed from (a golden spiral); how soft it is close to one of them, m².
pub const GATE_POINTS: usize = 12;
const SOFT: f64 = 0.5;
/// The Sun's light at the Earth, lux: what the scene's light counts in.
pub const SUN_LUX: f64 = 127_000.0;
/// The most chevrons lit; the most patches of molten rock.
pub const MOST: usize = 9;
pub const MOST_LAVA: usize = 8;
/// Metres a unit of the gate art (today's `gateShine.ts` `UNIT`), and the event horizon's radius, m.
const UNIT: f64 = 6.7 / 756.0;
pub const HORIZON_RADIUS: f64 = HORIZON.r * UNIT;
/// The art's ground line on a planet, of its 800 (today's `mount.ts` `GROUND_LINE`).
const GROUND_LINE: f64 = (398.0 + 0.58 * 378.0) / 800.0;
/// How high a planet's platform is, and Earth's ramp at the ring, m (today's `mount.ts` `PLATFORM`, `sgcRamp.ts` `RAMP`).
const PLATFORM_HIGH: f64 = 1.02;
const RAMP_TOP: f64 = 0.42 * 3.35;
/// The chevrons' middles in the gate art (800 × 800): 1 to 8 in the order they lock, then the lock chevron at the top.
pub const CHEVRON_CENTERS: [[f64; 2]; MOST] =
    [[631.0, 123.0], [756.0, 335.0], [712.0, 579.0], [88.0, 579.0], [44.0, 335.0], [169.0, 123.0], [525.0, 737.0], [276.0, 737.0], [400.0, 36.0]];
/// A lit chevron's colour, and the kawoosh's (any brightness: each is made as bright as white).
const CHEVRON_LIGHT: [f64; 3] = [255.0, 140.0, 45.0];
const PLUME_COLOR: [f64; 3] = [0.42, 0.6, 1.1];
/// How much the event horizon's waves show on what it lights (today's `gateLighting.ts` `waves`; none saved over it).
pub const WAVES: f64 = 1.0;
/// The eye as open as `poolAt` counts by: the light as a share of the Sun's.
pub const POOL_OPEN: f64 = PI;

/// The gate as its light hangs on it, a frame: how many of the eight chevrons are lit and whether the top one is; whether a wormhole is there
/// (forming, open or closing: today's `!!passage`); the opening whose kawoosh shows (none: no opening, today's `clearOf`); the server's time, ms; what
/// it stands on; the surface's light now (none: nothing said of it yet, dark).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub lit: i32,
    pub lock: bool,
    pub horizon: bool,
    pub vortex: Option<Vortex>,
    pub ms: f64,
    pub footing: Footing,
    pub glow: Option<Glow>,
}

/// The gate's lamps now, on its chart (today's `GateLampsNow`): the disc's middle over its ground, how low it shows; the event horizon's strength
/// (0 to 1) and colour; the kawoosh; the first `count` of `chevrons`, each lit one's place; its waves' share.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LampsNow {
    pub centre: f64,
    pub low: f64,
    pub horizon: Option<Glow>,
    pub plume: Option<Lamp>,
    pub chevrons: [[f64; 3]; MOST],
    pub count: usize,
    pub waves: f64,
}

/// The block's numbers, by its fields' names (`gateOn_` ... `lavaAt_`), as the card takes them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Block {
    /// On, its waves' share, how low the disc shows, its middle's height.
    pub gate_on: [f32; 4],
    /// The disc's light by colour, its radius.
    pub gate_disc: [f32; 4],
    /// The kawoosh's middle (m out) and size.
    pub gate_plume: [f32; 4],
    pub gate_plume_light: [f32; 4],
    /// A chevron's light by colour, how many are lit.
    pub gate_chevrons: [f32; 4],
    /// Each one's place, and how far the event horizon's light drowns it (`drowned`).
    pub gate_lamps: [[f32; 4]; MOST],
    /// How many molten patches, how open the eye is.
    pub lava_on: [f32; 4],
    pub lava_at: [[f32; 4]; MOST_LAVA],
}
/// How many numbers the block is.
pub const NUMBERS: usize = 4 * (6 + MOST + MOST_LAVA);
impl Block {
    /// As it lies in the block (std140), in today's order.
    pub fn flat(&self) -> [f32; NUMBERS] {
        let mut out = [0.0; NUMBERS];
        let rows = [self.gate_on, self.gate_disc, self.gate_plume, self.gate_plume_light, self.gate_chevrons];
        let all = rows.iter().chain(&self.gate_lamps).chain([&self.lava_on]).chain(&self.lava_at);
        for (to, row) in out.chunks_exact_mut(4).zip(all) {
            to.copy_from_slice(row);
        }
        out
    }
}

/// How low the disc shows: what the ring stands on (today's `lowFor`).
fn low_for(footing: Footing) -> f64 {
    match footing {
        Footing::Ramp => PLATFORM_HIGH,
        Footing::Sgc => RAMP_TOP,
        _ => 0.0,
    }
}
/// A colour made as bright as white (its luminance 1).
fn unit(c: [f64; 3]) -> [f64; 3] {
    let l = f64::max(1e-6, 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]);
    c.map(|v| v / l)
}
fn narrow<const N: usize>(of: [f64; N]) -> [f32; N] {
    of.map(|v| v as f32)
}

/// Its lamps now; none while it is dark (today's `prepare`'s `gateLights` and `shineOf`, then `lampsNow`). Those of its chevrons in the ground or
/// in its platform light nothing.
pub fn lamps_now(g: &Lit) -> Option<LampsNow> {
    let first = g.lit.clamp(0, 8) as usize;
    if !g.horizon && first == 0 && !g.lock {
        return None;
    }
    let centre = centre_for(g.footing);
    let mut chevrons = [[0.0; 3]; MOST];
    let mut count = 0;
    for [x, y] in (0..first).chain(g.lock.then_some(8)).map(|i| CHEVRON_CENTERS[i]) {
        if g.footing == Footing::Floor || y < (GROUND_LINE + RAISED) * 800.0 {
            chevrons[count] = [(x - HORIZON.cx) * UNIT, centre - (y - HORIZON.cy) * UNIT, 0.12];
            count += 1;
        }
    }
    let horizon = g.horizon.then(|| Glow { level: f64::min(1.0, g.glow.map_or(0.0, |s| s.level) / FLICKER_MAX), color: g.glow.map_or(DEFAULT_GLOW_COLOR, |s| s.color) });
    let plume = if g.horizon { g.vortex.and_then(|v| plume_lamp(Some(&v), g.ms - v.at)) } else { None };
    Some(LampsNow { centre, low: low_for(g.footing), horizon, plume, chevrons, count, waves: WAVES })
}

/// The block's numbers (today's `gateNumbers`): the lamps' light in the scene's units, as open as the eye is (`open`: today's `eyeOpen`, the
/// exposure times the eye's adaptation), over pi and the Sun's lux. All of the gate's 0 while it is dark or not on this chart (`g` none). Then what
/// is molten round the eye (`lava`: where from it, how much, m²), and `open` again, which is there whatever the gate does.
pub fn numbers(g: Option<&LampsNow>, open: f64, lava: &[[f64; 4]]) -> Block {
    let mut out = Block { lava_on: narrow([f64::min(MOST_LAVA as f64, lava.len() as f64), open, 0.0, 0.0]), ..Block::default() };
    for (to, v) in out.lava_at.iter_mut().zip(lava) {
        *to = narrow(*v);
    }
    let Some(g) = g.filter(|g| g.horizon.is_some() || g.count > 0) else { return out };
    let k = open / (PI * SUN_LUX);
    out.gate_on = narrow([1.0, g.waves, g.low, g.centre]);
    let h = g.horizon.map_or([0.0; 3], |h| unit(h.color).map(|c| c * HORIZON_CD * h.level * k));
    out.gate_disc = narrow([h[0], h[1], h[2], HORIZON_RADIUS]);
    if let (Some(_), Some(p)) = (g.horizon, g.plume) {
        out.gate_plume = narrow([p.z, p.r, 0.0, 0.0]);
        let light = unit(PLUME_COLOR).map(|c| c * KAWOOSH_CD * p.power * k);
        out.gate_plume_light = narrow([light[0], light[1], light[2], 0.0]);
    }
    let c = unit(CHEVRON_LIGHT).map(|c| c * CHEVRON_CD * k);
    out.gate_chevrons = narrow([c[0], c[1], c[2], g.count as f64]);
    for (to, at) in out.gate_lamps.iter_mut().zip(&g.chevrons[..g.count]) {
        *to = narrow([at[0], at[1], at[2], 0.0]);
    }
    out
}

/// By how much the gate's lights are dimmed from today's (the owner, 2026-12-20: "much dimmer than the current webgl version"; "just dim it
/// overall", no rule of its own for the night): the event horizon's, the kawoosh's, a chevron's lamp. The one place they are tuned. Today's
/// horizon is 10,000 cd/m², a sunlit wall's, over 28 m²; here 300, a bright screen's; its kawoosh twice that; a chevron 1.5 cd, a candle's and a half (at 22 cd the seven still lit the whole glade by night, to an eye open in the dark).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dim {
    pub horizon: f32,
    pub kawoosh: f32,
    pub chevrons: f32,
}
pub const DIMMED: Dim = Dim { horizon: 0.03, kawoosh: 0.06, chevrons: 0.01 };
impl Block {
    /// Its lights dimmed so, their colours and places kept.
    pub fn dimmed(mut self, by: &Dim) -> Block {
        for (light, k) in [(&mut self.gate_disc, by.horizon), (&mut self.gate_plume_light, by.kawoosh), (&mut self.gate_chevrons, by.chevrons)] {
            for c in &mut light[..3] {
                *c *= k;
            }
        }
        self
    }
}

impl Block {
    /// As the card takes it: its disc and its kawoosh asked for as far as their light shows (`gateOn_`, 1.5 m at the least), its chevrons among the small lamps.
    pub fn as_far_as_it_shows(mut self) -> (Block, Vec<crate::lamps::Lamp>) {
        let by = |c: [f32; 4]| [0, 1, 2].map(|k| f64::from(c[k]));
        let [disc, ball] = [f64::from(self.gate_disc[3]), f64::from(self.gate_plume[1])].map(|r| PI * r * r);
        let far = crate::lamps::face_reach(by(self.gate_disc), disc).max(crate::lamps::face_reach(by(self.gate_plume_light), ball));
        if self.gate_on[0] > 0.5 {
            self.gate_on[0] = far.clamp(1.5, GLOWS) as f32;
        }
        let light = by(self.gate_chevrons);
        let lamps = self.gate_lamps[..self.gate_chevrons[3] as usize].iter().map(|at| {
            let shows = crate::lamps::reach(light);
            let far = shows * power(f64::min(1.0, BESIDE_IT / f64::max(shows, 1e-6)), f64::from(at[3]));
            crate::lamps::Lamp { at: by(*at), light, far }
        }).collect();
        (self, lamps)
    }
}

/// The light a screen's colour shows, as bright as `c` is told: a colour is painted by the screen's numbers (sRGB), which are no amounts of light. Taken for them,
/// as today's takes them, the water's blue and the chevrons' orange lit the land nearly white (the owner, 2026-12-25: "right now it's only white/pale").
pub fn as_light(c: [f64; 3]) -> [f64; 3] {
    let top = f64::max(f64::max(c[0], c[1]), c[2]);
    if top <= 0.0 {
        return [0.0; 3];
    }
    let light = c.map(|v| match v / top {
        v if v <= 0.04045 => v / 12.92,
        v => power((v + 0.055) / 1.055, 2.4),
    });
    let bright = |c: [f64; 3]| 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
    let k = bright(c) / bright(light);
    light.map(|v| v * k)
}
/// A lit chevron's light by colour, any brightness: its glass's as it is drawn, on the mean of a picture of it (2026-12-25).
const LAMP_LIGHT: [f64; 3] = [1.0, 0.385, 0.068];
/// How far from it a chevron lights by an open gate, m.
pub const BESIDE_IT: f64 = 2.5;
impl Block {
    /// Its lights in the colours of what gives them, each as bright as it was.
    pub fn in_their_colours(mut self) -> Block {
        for light in [&mut self.gate_disc, &mut self.gate_plume_light] {
            let its = as_light([0, 1, 2].map(|k| f64::from(light[k])));
            light[..3].copy_from_slice(&narrow(its));
        }
        let c = [0, 1, 2].map(|k| f64::from(self.gate_chevrons[k]));
        let bright = 0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2];
        self.gate_chevrons[..3].copy_from_slice(&narrow(unit(LAMP_LIGHT).map(|v| v * bright)));
        self
    }
    /// Its chevrons' light drowned in the event horizon's but beside them, as strong as that is (`level`: `Glow`'s). Each is told for an eye used to it alone, 1.5 cd by
    /// thousands: ten metres off, they lit a hull as strongly as the water did, and their orange over its blue was white.
    pub fn drowned(mut self, level: f64) -> Block {
        let much = smooth(0.0, 0.7, level) as f32;
        self.gate_lamps.iter_mut().for_each(|at| at[3] = much);
        self
    }
}

/// How far before the gate its light is read for the eye used to it, on level ground, m.
pub const READ_AT: f64 = 5.0;
impl Block {
    /// Its light on level ground `READ_AT` before it, by colour, in the units it was told in: the event horizon's and the kawoosh's, the chevrons'.
    pub fn on_the_ground(&self) -> [[f64; 3]; 2] {
        light_at(self, [0.0, 0.0, READ_AT], [0.0, 1.0, 0.0]).into()
    }
    /// How many cd/m² more a thing lit by a 1 of it is than its picture says (`world::moment::Used`), where the shaders read it.
    pub fn brighter(mut self, cd: f64) -> Block {
        self.gate_plume[2] = cd as f32;
        self
    }
}

/// The whole of it, from the gate's state: what the desk writes to `Gate_` each frame while the gate is on the chart drawn (else `numbers(None, ..)`).
pub fn block(g: &Lit, open: f64, lava: &[[f64; 4]]) -> Block {
    numbers(lamps_now(g).as_ref(), open, lava)
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// The disc's light at `at` facing `n`: each point of what shows of it as bright, both its faces; at most as much as a sky of it would give.
fn disc_on(b: &Block, at: [f64; 3], n: [f64; 3]) -> f64 {
    let [centre, low, r_disc] = [b.gate_on[3], b.gate_on[2], b.gate_disc[3]].map(f64::from);
    let mut e = 0.0;
    for i in 0..GATE_POINTS {
        let r = sqrt((i as f64 + 0.5) / GATE_POINTS as f64) * r_disc;
        let a = i as f64 * 2.39996;
        let p = [cos(a) * r, centre + sin(a) * r, 0.0];
        let shows = if p[1] >= low { 1.0 } else { 0.0 };
        let v = [p[0] - at[0], p[1] - at[1], p[2] - at[2]];
        let d2 = dot(v, v) + SOFT;
        e += (shows * f64::max(0.0, dot(n, v)) * v[2].abs()) / (d2 * d2);
    }
    f64::min(PI, (e * PI * r_disc * r_disc) / GATE_POINTS as f64)
}
/// The kawoosh's at `at` facing `n`, added to `blue`: a big soft ball, a little round what faces away, half of it hidden from behind the ring.
fn plume_on(b: &Block, at: [f64; 3], n: [f64; 3], blue: &mut [f64; 3]) {
    let [z, r] = [b.gate_plume[0], b.gate_plume[1]].map(f64::from);
    let v = [-at[0], f64::from(b.gate_on[3]) - at[1], z - at[2]];
    let d2 = dot(v, v);
    let faces = f64::max(0.0, (dot(n, v) / sqrt(d2 + 0.01) + 0.25) / 1.25);
    let r2 = r * r;
    for (c, to) in blue.iter_mut().enumerate() {
        *to += (f64::from(b.gate_plume_light[c]) * faces * PI * r2) / (r2 + d2) * if at[2] < 0.0 { 0.5 } else { 1.0 };
    }
}
/// The lit chevrons' at `at` facing `n`: each a small lamp, its candela over the square of the distance.
fn chevrons_on(b: &Block, at: [f64; 3], n: [f64; 3]) -> [f64; 3] {
    let mut orange = [0.0; 3];
    let lit = f64::from(b.gate_chevrons[3]);
    for (_, lamp) in b.gate_lamps.iter().enumerate().take_while(|(i, _)| (*i as f64) < lit) {
        let v = [f64::from(lamp[0]) - at[0], f64::from(lamp[1]) - at[1], f64::from(lamp[2]) - at[2]];
        let d2 = dot(v, v);
        let k = f64::max(0.0, dot(n, v) / sqrt(d2 + 0.01)) / (d2 + 0.05);
        for (c, to) in orange.iter_mut().enumerate() {
            *to += f64::from(b.gate_chevrons[c]) * k;
        }
    }
    orange
}

/// The gate's light at `at` facing `n` from the block's numbers, its blue (the event horizon's and the kawoosh's) and its orange (the chevrons'),
/// in the scene's light before the eye's curve; its waves and whoever walks left out (today's `gateLightAt`: the shader's `gateOn`).
pub fn light_at(b: &Block, at: [f64; 3], n: [f64; 3]) -> ([f64; 3], [f64; 3]) {
    let off = length(at);
    if f64::from(b.gate_on[0]) < 0.5 || off > GLOWS {
        return ([0.0; 3], [0.0; 3]);
    }
    let disc = disc_on(b, at, n);
    let mut blue = [0, 1, 2].map(|c| f64::from(b.gate_disc[c]) * disc);
    if f64::from(b.gate_plume[1]) > 0.0 {
        plume_on(b, at, n, &mut blue);
    }
    let fade = 1.0 - smooth(GLOWS * 0.6, GLOWS, off);
    (blue.map(|c| c * fade), chevrons_on(b, at, n))
}

/// The gate's light where the eye is, on what faces its disc's middle, on half of the land in view, as a share of the Sun's light, by colour: what
/// the eye's meter takes of it, the eye closing for it (today's `poolAt`). None unlit.
pub fn pool_at(g: &Lit, eye: [f64; 3]) -> [f64; 3] {
    let b = block(g, POOL_OPEN, &[]);
    let to = [-eye[0], centre_for(g.footing) - eye[1], -eye[2]];
    let l = match length(to) {
        0.0 => 1.0,
        l => l,
    };
    let (blue, orange) = light_at(&b, eye, to.map(|v| v / l));
    [0, 1, 2].map(|c| (blue[c] + orange[c]) * 0.5)
}

/// Whether the event horizon is drawn at all (today's `prepare`: its renderer is there): opening, open, or closing and not yet gone.
pub fn horizon_drawn(passage: Option<&Passage>, ms: f64) -> bool {
    passage.is_some_and(|p| p.kind == Kind::Opening || ms - p.at < SHUTS.gone)
}
/// Whether anything of the gate or its DHD shines by itself (today's `shines`: what its haze is made for): its event horizon; a chevron's lamp on
/// its way up or down (`levels`: `forms::gate::told::Lamps`); a key of the DHD (`keys`: four numbers a key, the first two its lights; `dome`: its
/// first two), as `forms::dhd::told::lights::DhdLights` holds them.
pub fn shines(passage: Option<&Passage>, ms: f64, levels: &[f64], keys: &[f32], dome: &[f32]) -> bool {
    horizon_drawn(passage, ms) || levels.iter().any(|v| *v > 0.0) || keys.iter().enumerate().any(|(i, v)| i % 4 < 2 && *v > 0.0) || dome.iter().take(2).any(|v| *v > 0.0)
}
