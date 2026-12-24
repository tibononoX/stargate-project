//! His flashlight, and the jumper's headlight in its stead while that is lit, as every program of the scene reads them in the block `Torch_`
//! (today's `web/src/tuner/camera/torch.ts`: `TORCH`, `lookOf`, `beamOf`, `easedBeam`, `torchNumbers`, `torchLightAt`, `torchPool`, `BEAM`,
//! `beamPool`, `BeamMeter`; the owner, 2026-12-13: "Add a flashlight to the player, toggle with Flashlight keybind, T by default"; 2026-12-14: "add a
//! keybind for headlights in flight, Make it T by default"). A lamp on his vest's right shoulder strap, as a soldier carries one: its beam where he
//! looks through his own eyes, where he faces from behind him (a little under where the view looks), easing after either. Its light the only one it
//! adds: on the land, the grass, the trees, the rocks, the gate, the DHD, him, each lit by its own colour, faint by day, a beam by night or in a cave.
//! No shadow of its own: the lamp is a hand's breadth from the eye. Their pools as the eye's meter takes them. To the bit, but for the last bits of
//! the sums the browser and `libm` work out apart.
use base::sums::{asin, cos, exp, log, sin, smooth};

use crate::aboard::lamps::Beam;

type V3 = [f64; 3];

/// The Sun's light at the Earth, lux: what the scene's light counts in.
pub const SUN_LUX: f64 = 127_000.0;
/// His flashlight's beam: a tactical light's, some 600 lumens (890 lux on what faces it 3 m off), its middle 4 to 10° wide, its spill to 28°, a
/// white LED's colour (some 5,500 K); nothing past 200 m (fading from half of it: at 100 m as much as a full moon); as soft within a metre.
pub const TORCH: Beam = Beam { candela: 8000.0, color: [1.0, 0.96, 0.9], hot: [10.0, 4.0], spill: [28.0, 12.0], spill_share: 0.3, reach: 200.0, soft: 1.0 };
/// Where it is on the average man standing straight (x to his left, y up, z ahead, m), on his upper chest's bone: his right shoulder strap.
pub const ON_BODY: V3 = [-0.12, 1.4, 0.16];
/// Through his own eyes, its beam crosses the view's middle so far ahead, m; from behind him, so many degrees under where the view looks; how long
/// it takes to follow the view, s (sticky, not rigid).
pub const AIM: f64 = 12.0;
pub const LOWER: f64 = 8.0;
pub const EASES: f64 = 0.06;

fn unit(v: V3) -> V3 {
    let n = base::sums::length(v);
    let n = if n == 0.0 { 1.0 } else { n };
    [v[0] / n, v[1] / n, v[2] / n]
}
/// The cosine of so many degrees.
fn cos_deg(deg: f64) -> f64 {
    cos(deg * core::f64::consts::PI / 180.0)
}

/// The way the eye looks, from its turn and how far down it looks (radians: pitch above 0 down).
pub fn look_of(yaw: f64, pitch: f64) -> V3 {
    [-sin(yaw) * cos(pitch), -sin(pitch), -cos(yaw) * cos(pitch)]
}
/// Which way the beam goes from the lamp `at`: through his own eyes (`eyes`), to the point `AIM` ahead of the eye (`eye`, turned by `yaw` and
/// `pitch`) in the middle of the view; from behind him, where he faces (`facing`: his way `[sin, cos]`), `LOWER` under where the view looks.
pub fn beam_of(at: V3, (eye, yaw, pitch): (V3, f64, f64), facing: f64, eyes: bool) -> V3 {
    let look = look_of(yaw, pitch);
    if eyes {
        return unit(core::array::from_fn(|k| eye[k] + look[k] * AIM - at[k]));
    }
    let pitch = asin((-look[1]).clamp(-1.0, 1.0)) + LOWER * core::f64::consts::PI / 180.0;
    unit([sin(facing) * cos(pitch), -sin(pitch), cos(facing) * cos(pitch)])
}
/// The beam eased towards where it is to go, over `dt` s.
pub fn eased_beam(was: Option<V3>, to: V3, dt: f64) -> V3 {
    let Some(was) = was else { return to };
    let k = 1.0 - exp(-dt / EASES);
    unit(core::array::from_fn(|i| was[i] + (to[i] - was[i]) * k))
}

/// The lamp now: where it is on the chart (m), the way its beam goes; how lit (1 on); its beam.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lit {
    pub at: V3,
    pub to: V3,
    pub seen: f64,
    pub lamp: Beam,
}
/// The block's numbers (`Torch_`: where the lamp is from the eye and its softening, 0 off; its beam's way and its reach; its light; its cones; its
/// spill's share), from the eye at `eye`, the eye as open as `open` (the sky's exposure times its adaptation: `Light::open`).
pub fn numbers(t: Option<&Lit>, eye: V3, open: f64) -> [f32; 20] {
    let mut out = [0.0f32; 20];
    let Some(t) = t.filter(|t| t.seen > 0.0) else { return out };
    let l = &t.lamp;
    // (Its candela as the scene's light: lux over the Sun's from the Earth, over pi, times the eye's opening, as the sun's and the sky's are.)
    let k = l.candela * t.seen * open / (core::f64::consts::PI * SUN_LUX);
    let rows: [f64; 17] = [
        t.at[0] - eye[0],
        t.at[1] - eye[1],
        t.at[2] - eye[2],
        l.soft,
        t.to[0],
        t.to[1],
        t.to[2],
        l.reach,
        l.color[0] * k,
        l.color[1] * k,
        l.color[2] * k,
        0.0,
        cos_deg(l.spill[0]),
        cos_deg(l.spill[1]),
        cos_deg(l.hot[0]),
        cos_deg(l.hot[1]),
        l.spill_share,
    ];
    for (o, v) in out.iter_mut().zip(rows) {
        *o = v as f32;
    }
    out
}
/// Its light at a place `rel` from the eye facing `n`, as the shaders' `torchOn` has it from the block's numbers (`wrap`: how much of it what faces
/// away still has): the tests'.
pub fn light_at(n32: &[f32; 20], rel: V3, n: V3, wrap: f64) -> V3 {
    let v = |k: usize| f64::from(n32[k]);
    if v(3) <= 0.0 {
        return [0.0; 3];
    }
    let d3 = [rel[0] - v(0), rel[1] - v(1), rel[2] - v(2)];
    let d2 = d3[0] * d3[0] + d3[1] * d3[1] + d3[2] * d3[2];
    let reach = v(7);
    if d2 >= reach * reach {
        return [0.0; 3];
    }
    let d = d2.sqrt();
    let l = d3.map(|c| c / d.max(1e-4));
    let a = l[0] * v(4) + l[1] * v(5) + l[2] * v(6);
    let cone = v(16) * smooth(v(12), v(13), a) + (1.0 - v(16)) * smooth(v(14), v(15), a);
    let faces = ((wrap - (n[0] * l[0] + n[1] * l[1] + n[2] * l[2])) / (1.0 + wrap)).clamp(0.0, 1.0);
    let k = cone * faces * (1.0 - smooth(0.5 * reach, reach, d)) * smooth(0.15, 0.4, d) / (d2 + v(3));
    [v(8) * k, v(9) * k, v(10) * k]
}

/// How far from the lamp its beam's middle meets the land (`ground`: its height on the chart), m: no farther than `AIM`.
pub fn meets(at: V3, to: V3, mut ground: impl FnMut(f64, f64) -> f64) -> f64 {
    let mut over = |d: f64| at[1] + to[1] * d - ground(at[0] + to[0] * d, at[2] + to[2] * d);
    let (mut last, mut was) = (0.0, over(0.0).max(0.0));
    while last < AIM {
        let d = f64::min(AIM, last * 1.25 + 0.25);
        let now = over(d);
        if now <= 0.0 {
            // (Between its last two steps, so that it never jumps as he turns.)
            return last + (d - last) * if was - now > 1e-6 { was / (was - now) } else { 1.0 };
        }
        (last, was) = (d, now);
    }
    AIM
}
/// How bright its light is in its beam's middle so far off, on what faces it, lux.
pub fn in_its_beam(lamp: &Beam, far: f64) -> f64 {
    lamp.candela / (far * far + lamp.soft)
}
/// How bright a lamp's light is where it lands (lux), as an eye settles to it: at once as it is lit, then in so many seconds, by how many times.
pub const SETTLES: f64 = 0.3;
pub fn settled(was: Option<f64>, lux: f64, dt: f64) -> f64 {
    was.map_or(lux, |was| exp(log(was) + (log(lux) - log(was)) * (1.0 - exp(-dt / SETTLES))))
}
/// What stands nearer in a beam than where it lands (a trunk before him as he looks far) is lit by so much more that an eye used to it there saw it
/// white: it is told dimmer, by so much of the way (in its log), as one's sight settles by what it looks at. The block's two numbers of it, from
/// `NEAR` on: its light where it lands (`lux`), as a share of its candela, and how much of the way. None by day, when all light is told alike
/// (`share`, how open the eye used to it is beside the eye as it is: 1), all of it from a tenth.
pub const NEARER: f64 = 0.5;
pub const NEAR: usize = 18;
pub fn nearer(lamp: &Beam, lux: f64, share: f64) -> [f32; 2] {
    let by = (-log(share.clamp(0.1, 1.0)) / log(10.0)).clamp(0.0, 1.0);
    [(lux / lamp.candela) as f32, (NEARER * by) as f32]
}
/// How bright the headlight's light is taken to be where it lands (`lands`), lux: over nothing near, as so far off, m; its nose by the ground, no brighter
/// than so far off, or parked it seemed out: told for the pool 5 m before it, which its pilot does not see under its nose, all he does see was dark
/// (that pool is `nearer`'s).
pub const HEAD_FAR: f64 = 200.0;
pub const HEAD_NEAR: f64 = 25.0;
pub fn head_lands(lamp: &Beam, lands: f64) -> f64 {
    lands.clamp(in_its_beam(lamp, HEAD_FAR), in_its_beam(lamp, HEAD_NEAR))
}
/// Where `numbers` leaves room for how many cd/m² more a thing lit by a 1 of it is than its picture says (`world::moment::Used`).
pub const BRIGHTER: usize = 17;

/// His flashlight's pool on the land before him, as the eye's meter takes it, a share of the Sun's light from the Earth by colour: its light where
/// its beam meets the view's middle (`far`), its middle's and its spill's, on half of the land in view. What the eye closes for, looking into it.
pub fn torch_pool(on: bool, lamp: &Beam, far: f64) -> V3 {
    let k = if on { lamp.candela * (0.5 + 0.5 * lamp.spill_share) / (far * far) / SUN_LUX * 0.5 } else { 0.0 };
    lamp.color.map(|c| c * k)
}

/// A lamp's pool far off (the headlight's), as the eye's meter takes it: its beam read all over, `RINGS` of rays (degrees off its middle) `ROUND`
/// ways each, each ray's light where it meets the land on as much of the view as it lights (`VIEW`, steradians), fading towards its reach as it is
/// drawn; `EACH` of them a frame, the others as last read; eased over `BEAM_EASES` s by how many times (`LEAST`: lux as good as none), at once as it
/// comes on (`FIRST` s). By two rays alone, as the jumper levelled, hovering, one met the land all at once and the whole night round it darkened.
pub const RINGS: [f64; 6] = [2.0, 5.0, 9.0, 14.0, 20.0, 26.0];
pub const EDGES: [f64; 7] = [0.0, 3.5, 7.0, 11.5, 17.0, 23.0, 30.0];
pub const ROUND: usize = 8;
pub const VIEW: f64 = 1.3;
pub const EACH: usize = 4;
pub const BEAM_EASES: f64 = 1.0;
pub const FIRST: f64 = 0.5;
pub const LEAST: f64 = 0.01;
const RAYS: usize = RINGS.len() * ROUND;

/// A ray from its middle (its way z, up y), one ring then another, so that a few of them already say how it lies; how much of the view it lights.
fn ray(n: usize) -> (V3, f64) {
    let (ring, k) = ((n * 5) % RINGS.len(), (n / RINGS.len() * 3) % ROUND);
    let pi = core::f64::consts::PI;
    let (off, round) = (RINGS[ring] * pi / 180.0, 2.0 * pi * (k as f64 + (ring % 2) as f64 / 2.0) / ROUND as f64);
    let share = 2.0 * pi * (cos_deg(EDGES[ring]) - cos_deg(EDGES[ring + 1])) / ROUND as f64 / VIEW;
    ([sin(off) * cos(round), sin(off) * sin(round), cos(off)], share)
}
/// One ray's light where it meets the land (`ground`: its height on the chart), lux times its share of the view; none where it meets none within
/// the lamp's reach.
fn ray_lux(lamp: &Beam, at: V3, to: V3, ground: &mut impl FnMut(f64, f64) -> f64, (r, share): (V3, f64)) -> f64 {
    let flat = base::sums::length([to[0], to[2]]);
    let flat = if flat == 0.0 { 1e-6 } else { flat };
    let right = [to[2] / flat, 0.0, -to[0] / flat];
    let up = [to[1] * right[2] - to[2] * right[1], to[2] * right[0] - to[0] * right[2], to[0] * right[1] - to[1] * right[0]];
    let way: V3 = core::array::from_fn(|i| right[i] * r[0] + up[i] * r[1] + to[i] * r[2]);
    let middle = r[2];
    let candela = lamp.candela
        * (lamp.spill_share * smooth(cos_deg(lamp.spill[0]), cos_deg(lamp.spill[1]), middle)
            + (1.0 - lamp.spill_share) * smooth(cos_deg(lamp.hot[0]), cos_deg(lamp.hot[1]), middle));
    let (mut last, mut d) = (1.0, 1.0);
    while d <= lamp.reach {
        if at[1] + way[1] * d <= ground(at[0] + way[0] * d, at[2] + way[2] * d) {
            // (Between its last two steps, so that it never jumps from one to the next as it turns.)
            let mut over = |t: f64| at[1] + way[1] * t - ground(at[0] + way[0] * t, at[2] + way[2] * t);
            let (a, b) = (over(last).max(0.0), over(d).min(0.0));
            let met = last + (d - last) * if a - b > 1e-6 { a / (a - b) } else { 1.0 };
            return candela * share * (1.0 - smooth(0.5 * lamp.reach, lamp.reach, met)) / (met * met + lamp.soft);
        }
        last = d;
        d *= 1.12;
    }
    0.0
}
/// So many lux of a lamp as a share of the Sun's light from the Earth, by colour.
pub fn as_sun(lamp: &Beam, lux: f64) -> V3 {
    lamp.color.map(|c| c * lux / SUN_LUX)
}
/// Its pool read all at once, as a share of the Sun's light from the Earth, by colour.
pub fn beam_pool(lamp: &Beam, at: V3, to: V3, mut ground: impl FnMut(f64, f64) -> f64) -> V3 {
    as_sun(lamp, (0..RAYS).map(|n| ray_lux(lamp, at, to, &mut ground, ray(n))).sum())
}
/// The same, a few rays a frame, eased.
#[derive(Clone, Debug)]
pub struct BeamMeter {
    read: [f64; RAYS],
    next: usize,
    lit: f64,
    lux: f64,
}
impl Default for BeamMeter {
    fn default() -> BeamMeter {
        BeamMeter { read: [-1.0; RAYS], next: 0, lit: 0.0, lux: 0.0 }
    }
}
impl BeamMeter {
    /// Its pool now, `dt` s after the last; `on`: whether it is lit at all.
    pub fn pool(&mut self, on: bool, lamp: &Beam, (at, to): (V3, V3), mut ground: impl FnMut(f64, f64) -> f64, dt: f64) -> V3 {
        if !on {
            *self = BeamMeter::default();
            return [0.0; 3];
        }
        for _ in 0..EACH {
            self.read[self.next] = ray_lux(lamp, at, to, &mut ground, ray(self.next));
            self.next = (self.next + 1) % RAYS;
        }
        // (Those not read yet, as the others on the whole.)
        let (mut sum, mut of, mut all) = (0.0, 0.0, 0.0);
        for (k, read) in self.read.iter().enumerate() {
            let share = ray(k).1;
            all += share;
            if *read >= 0.0 {
                (sum, of) = (sum + read, of + share);
            }
        }
        let now = sum * all / of;
        // (By how many times, as an eye takes it: from the ground just under it as it takes off, hundreds of times the light farther up, the night
        // would stay black for seconds.)
        let (from, to_) = (log(self.lux + LEAST), log(now + LEAST));
        let eases = if self.lit < FIRST { 0.1 } else { BEAM_EASES };
        self.lux = exp(from + (to_ - from) * (1.0 - exp(-dt / eases))) - LEAST;
        self.lit += dt;
        as_sun(lamp, self.lux)
    }
    /// All its rays read at once, if none is yet: a lamp just lit, told at once for where it lands.
    pub fn just_lit(&mut self, lamp: &Beam, (at, to): (V3, V3), mut ground: impl FnMut(f64, f64) -> f64) {
        if self.read.iter().all(|read| *read < 0.0) {
            self.read = core::array::from_fn(|k| ray_lux(lamp, at, to, &mut ground, ray(k)));
        }
    }
    /// How bright its light is where it lands, on what faces it, lux: its rays' on the whole, each counting by its light, so that what it lights most
    /// says it. None met the land: 0.
    pub fn lands(&self) -> f64 {
        let (mut sum, mut by) = (0.0, 0.0);
        for (k, read) in self.read.iter().enumerate().filter(|(_, read)| **read > 0.0) {
            (sum, by) = (sum + read, by + read * read / ray(k).1);
        }
        if sum > 0.0 { by / sum } else { 0.0 }
    }
}
