//! What the star map asks of the game's view (`packet::map`, drawn by `draw::map`), as today's: the space behind and its far stars, the lines as
//! ribbons and the marks (web/src/tuner/camera/maps/glMap.ts); the galaxy's stars and the systems on it (lib/glGalaxy.ts). Everything in points
//! from the map's own corner, as today's canvas has it in CSS pixels.
use std::sync::Arc;

use packet::map::{Draw, Meets, Program, Told, Value};
use rules::light::star_light::glow_color;
use rules::light::{V3, written};

use super::view::{Seen, V, dot, unit};

pub type C3 = [f64; 3];
pub const ORANGE: C3 = [231.0 / 255.0, 109.0 / 255.0, 46.0 / 255.0];
/// The mark of what is picked or pointed at; the colour of a route to it.
pub const PICKED: C3 = [0.92, 0.95, 1.0];

/// Today's seeded numbers (packages/shared random.ts `seededRandom`), each 0 to 1.
pub struct Random(u32);
impl Random {
    pub fn new(seed: u32, salt: u32) -> Random {
        Random(seed.wrapping_mul(0x9e37_79b1) ^ salt.wrapping_add(1).wrapping_mul(0x85eb_ca77))
    }
    pub fn next(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let mut t = self.0;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        f64::from(t ^ (t >> 14)) / 4_294_967_296.0
    }
}

/// A light's colour as a screen has it, its strongest full.
pub fn on_screen(light: V3) -> C3 {
    let top = light.into_iter().fold(f64::MIN_POSITIVE, f64::max);
    light.map(|v| written(v / top))
}
/// The coolest and the hottest star painted, K, and how many are worked out from one to the other.
const HEATS: (f64, f64, usize) = (2500.0, 20_000.0, 64);
/// The colours of the stars painted by their heat alone, the galaxy's and those far behind a system: a black body's, as the map's giants have it
/// (`star_light::glow_color`: what is seen of a galaxy is mostly them), worked out once for all: there are 57,000 of them.
struct Heats(Vec<C3>);
impl Heats {
    fn new() -> Heats {
        Heats((0..=HEATS.2).map(|i| on_screen(glow_color(HEATS.0 * (HEATS.1 / HEATS.0).powf(i as f64 / HEATS.2 as f64)))).collect())
    }
    fn colour(&self, kelvin: f64) -> C3 {
        let at = ((kelvin / HEATS.0).ln() / (HEATS.1 / HEATS.0).ln()).clamp(0.0, 1.0) * HEATS.2 as f64;
        let i = (at as usize).min(HEATS.2 - 1);
        let (a, b, k) = (self.0[i], self.0[i + 1], at - i as f64);
        [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * k)
    }
}
/// The light of the gas young stars set glowing, as a screen would have it (as light, not as written): hydrogen's red and its blues, nitrogen's red and
/// oxygen's green (4, 1 and 0.4, 1.6, 0.5 against hydrogen's second line, a little dust before them), by the eye's curves, the Sun's white.
const GAS: C3 = [1.0, 0.149, 0.746];
/// The heat of a cluster of young stars, seen through a little dust, K.
const CLUSTER: f64 = 15_000.0;
/// A young cluster's light: its stars', and that share of its gas's.
fn cluster_colour(gas: f64) -> C3 {
    let own = glow_color(CLUSTER);
    let top = own.into_iter().fold(1e-9, f64::max);
    on_screen([0, 1, 2].map(|c| own[c] / top * (1.0 - gas) + GAS[c] * gas))
}

// ------------------------------------------------------------------------------------------ the space behind

/// Today's far stars of a system's map (glMap.ts `STARS`).
const FAR: usize = 6000;

/// The far stars: their directions, sizes, colours: more of them along the band (glMap.ts `farStars`).
pub fn far_stars(seed: u32, band: V) -> Vec<f32> {
    let (mut random, heats) = (Random::new(seed, 950), Heats::new());
    let mut out = Vec::with_capacity(FAR * 8);
    for i in 0..FAR {
        let mut d = [0.0, 0.0, 1.0];
        for _ in 0..6 {
            let z = random.next() * 2.0 - 1.0;
            let a = random.next() * std::f64::consts::TAU;
            let s = (1.0 - z * z).sqrt();
            d = [s * a.cos(), s * a.sin(), z];
            if i % 5 < 2 || (-(dot(d, band).powi(2)) * 14.0).exp() > random.next() {
                break;
            }
        }
        // (Most are faint and fine, a few bright: the first drawn, a small map draws fewer.)
        let bright = if i < FAR / 25 { 0.25 + 0.75 * random.next().powi(2) } else { 0.0 };
        let c = heats.colour(2800.0 + 9000.0 * random.next().powi(2));
        let size = if bright > 0.0 { 1.0 + 1.1 * bright } else { 0.6 + 0.5 * random.next() };
        let alpha = if bright > 0.0 { 0.5 + 0.5 * bright } else { 0.14 + 0.42 * random.next().powf(1.5) };
        out.extend([d[0], d[1], d[2], size, c[0], c[1], c[2], alpha].map(|v| v as f32));
    }
    out
}
/// The faint band of far light across a system's sky (glMap.ts `bandOf`).
pub fn band_of(seed: u32) -> V {
    let a = Random::new(seed, 951).next() * std::f64::consts::TAU;
    unit([a.cos() * 0.75, a.sin() * 0.75, 0.66])
}

/// The map's lens, as today's programs are told it: its axes, where its middle is and how big it is (points from its corner).
pub fn lens(seen: &Seen) -> Told {
    let [right, up, back] = seen.axes();
    let r = seen.r;
    let v3 = |v: V| Value::F(v.map(|c| c as f32).to_vec());
    vec![
        ("u_right", v3(right)),
        ("u_up", v3(up)),
        ("u_back", v3(back)),
        ("u_lens", Value::F(vec![r.width() / 2.0, r.height() / 2.0, r.width(), r.height()])),
    ]
}

/// Space behind the map, nearly black, a little blue; `sky`, how much of the band of far light and the far stars show (0: none, as the galaxy's, whose
/// space is black: what light lies between its arms would be blue on it).
pub fn space(seen: &Seen, seed: u32, sky: f64, stars: Option<&Arc<Vec<f32>>>, scale: f32) -> Vec<Draw> {
    // (No band there, the program takes from everywhere the blue it would add in it: a band of no way is all round.)
    let (band, show) = if sky > 0.0 { (band_of(seed), sky) } else { ([0.0; 3], -1.0) };
    let mut told = lens(seen);
    told.push(("u_band", Value::F(band.map(|c| c as f32).to_vec())));
    told.push(("u_show", Value::F(vec![show as f32])));
    let mut out = vec![Draw::Quad { program: Program::Space, meets: Meets::Over, told }];
    if let (Some(stars), true) = (stars, sky > 0.0) {
        let mut told = lens(seen);
        told.push(("u_dpr", Value::F(vec![scale])));
        told.push(("u_show", Value::F(vec![sky as f32])));
        let room = f64::from(seen.r.width() * seen.r.height()) / 800_000.0;
        let count = (FAR as f64 * room.clamp(0.2, 1.0)).round() as u32;
        out.push(Draw::Points { program: Program::Points, told, id: Some(u64::from(seed) | 1 << 40), points: stars.clone(), count });
    }
    out
}

// ------------------------------------------------------------------------------------------ the lines

/// A point of a line: where (points from the map's corner), its depth (glMap.ts `depthOf`; -1: over everything), its colour, how opaque, its half
/// width; not `ok`, behind the eye: it breaks the line there.
#[derive(Clone, Copy, Debug)]
pub struct LinePoint {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub colour: C3,
    pub alpha: f64,
    pub half: f64,
    pub ok: bool,
}

/// Ribbons of triangles along lines of points (glMap.ts `Ribbons`).
#[derive(Default)]
pub struct Ribbons {
    pub corners: Vec<[f32; 10]>,
}
impl Ribbons {
    fn corner(&mut self, p: &LinePoint, [ex, ey]: [f64; 2], off: f64, half: f64, soft: f64) {
        self.corners.push([p.x + ex * off, p.y + ey * off, p.z, off, p.colour[0], p.colour[1], p.colour[2], p.alpha, half, soft].map(|v| v as f32));
    }
    /// A line through `points`, its ends left open; `soft`: a beam of light. Points not `ok` break it.
    pub fn line(&mut self, points: &[LinePoint], soft: bool) {
        let n = points.len();
        let (kind, past) = if soft { (1.0, 0.0) } else { (0.0, 1.0) };
        // (Square to the line at a point: between its two neighbours.)
        let edge = |i: usize| {
            let p = &points[i];
            let a = if i > 0 && points[i - 1].ok { &points[i - 1] } else { p };
            let b = if i + 1 < n && points[i + 1].ok { &points[i + 1] } else { p };
            let (dx, dy) = (b.x - a.x, b.y - a.y);
            let l = dx.hypot(dy);
            let l = if l == 0.0 { 1.0 } else { l };
            [-dy / l, dx / l]
        };
        let mut before: Option<[f64; 2]> = None;
        for i in 1..n {
            let (a, b) = (&points[i - 1], &points[i]);
            if !a.ok || !b.ok || (a.alpha <= 0.002 && b.alpha <= 0.002) {
                before = None;
                continue;
            }
            let ea = before.unwrap_or_else(|| edge(i - 1));
            let eb = edge(i);
            before = Some(eb);
            let (wa, wb) = (a.half + past, b.half + past);
            self.corner(a, ea, -wa, a.half, kind);
            self.corner(a, ea, wa, a.half, kind);
            self.corner(b, eb, -wb, b.half, kind);
            self.corner(b, eb, -wb, b.half, kind);
            self.corner(a, ea, wa, a.half, kind);
            self.corner(b, eb, wb, b.half, kind);
        }
    }
    /// A filled band between two lines of as many points, in one colour (glMap.ts `band`).
    pub fn band(&mut self, inner: &[LinePoint], outer: &[LinePoint]) {
        for i in 1..inner.len().min(outer.len()) {
            let quad = [&inner[i - 1], &outer[i - 1], &inner[i], &outer[i]];
            if quad.iter().all(|p| p.ok) {
                for k in [0, 1, 2, 2, 1, 3] {
                    self.corner(quad[k], [0.0, 0.0], 0.0, 9.0, 0.0);
                }
            }
        }
    }
    /// The lines drawn: hidden by what stands in front of them, or over everything.
    pub fn drawn(self, seen: &Seen, meets: Meets, scale: f32, show: f64) -> Option<Draw> {
        if self.corners.is_empty() {
            return None;
        }
        let r = seen.r;
        let told = vec![
            ("u_lens", Value::F(vec![r.width() / 2.0, r.height() / 2.0, r.width(), r.height()])),
            ("u_dpr", Value::F(vec![scale])),
            ("u_show", Value::F(vec![show as f32])),
        ];
        Some(Draw::Lines { meets, told, corners: self.corners })
    }
}

/// A depth as the programs take it, -1 near to 1 far, for one so far ahead with the nearest seen so near (glMap.ts `depthOf`).
pub fn depth_of(depth: f64, near: f64) -> f64 {
    1.0 - 2.0 * near / near.max(depth)
}

/// A spot on the map: where (points from its corner) and its radius.
#[derive(Clone, Copy, Debug)]
pub struct Spot {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

/// A thin ring round a body, `gap` off it; how big it is (glMap.ts `ringMark`).
pub fn ring_mark(marks: &mut Ribbons, s: Spot, gap: f64, colour: C3, alpha: f64, half: f64) -> f64 {
    let r = s.r + gap;
    let n = (24.0 + r).min(96.0).round() as usize;
    let points: Vec<LinePoint> = (0..=n)
        .map(|k| {
            let a = k as f64 / n as f64 * std::f64::consts::TAU;
            LinePoint { x: s.x + r * a.cos(), y: s.y + r * a.sin(), z: -1.0, colour, alpha, half, ok: true }
        })
        .collect();
    marks.line(&points, false);
    r
}

/// The small gate round where we are: a ring and its nine chevrons, pointing in, as the gate's (glMap.ts `gateMark`).
pub fn gate_mark(marks: &mut Ribbons, s: Spot, small: bool, show: f64) {
    let wide = if small { 2.6 } else { 3.4 } + 0.035 * s.r;
    let r = ring_mark(marks, s, if small { 3.6 } else { 4.6 } + 0.05 * s.r, ORANGE, 0.95 * show, if small { 0.65 } else { 0.8 });
    if s.r > 26.0 {
        ring_mark(marks, s, r - s.r + wide, ORANGE, 0.5 * show * ((s.r - 26.0) / 20.0).min(1.0), 0.5);
    }
    for k in 0..9 {
        let a = -std::f64::consts::FRAC_PI_2 + f64::from(k) * std::f64::consts::TAU / 9.0;
        let (tip, foot) = (r - 0.3 * wide, r + wide);
        let open = 0.72 * wide / foot;
        let at = |radius: f64, angle: f64| LinePoint { x: s.x + radius * angle.cos(), y: s.y + radius * angle.sin(), z: -1.0, colour: [1.0, 0.72, 0.5], alpha: 0.95 * show, half: 0.4 + 0.07 * wide, ok: true };
        marks.line(&[at(foot, a - open), at(tip, a)], false);
        marks.line(&[at(tip, a), at(foot, a + open)], false);
    }
}

// ------------------------------------------------------------------------------------------ the galaxy

/// Its radius, light years (lib/galaxy/system.ts `GALAXY_RADIUS`); how many stars it is drawn with, and each box of the next ones (glGalaxy.ts).
pub const GALAXY_RADIUS: f64 = 52_000.0;
pub const CLOUD: usize = 42_000;
pub const BOX: usize = 9000;
const RINGS: usize = 600;

/// The angle of the arms that far from the middle (lib/galaxy/system.ts `armAngle`).
fn arm_angle(r: f64) -> f64 {
    (r.max(4000.0) / 4000.0).ln() / 12.5f64.to_radians().tan()
}

/// The galaxy's stars, 8 numbers each: its place (light years), its size (px), its colour, how bright. In no order, so a small map draws the first
/// of them. One in five is young, in a cluster on an arm: blue, or pink by the gas it was born in (glGalaxy.ts `starCloud`; their colours our own).
pub fn star_cloud() -> Vec<f32> {
    let (mut random, heats) = (Random::new(7, 960), Heats::new());
    // (How far out from the centre that share of the stars is: the gate system's mass.)
    let mut within = vec![0.0; RINGS + 1];
    for i in 0..RINGS {
        let r = (i as f64 + 0.5) / RINGS as f64 * GALAXY_RADIUS;
        within[i + 1] = within[i] + ((-r / 11_000.0).exp() + 2.2 * (-(r / 3600.0).powi(2)).exp()) * r;
    }
    let all = within[RINGS];
    let radius = |random: &mut Random| {
        let want = random.next() * all;
        let (mut lo, mut hi) = (0, RINGS);
        while hi - lo > 1 {
            let m = (lo + hi) >> 1;
            if within[m] <= want {
                lo = m;
            } else {
                hi = m;
            }
        }
        (lo as f64 + random.next()) / RINGS as f64 * GALAXY_RADIUS
    };
    // (Somewhere round the centre at that distance, drawn to the arms by that much.)
    let angle = |random: &mut Random, r: f64, pull: f64| {
        let arm = arm_angle(r);
        loop {
            let a = random.next() * std::f64::consts::TAU;
            let ridge = 0.5 + 0.5 * (4.0 * (a - arm)).cos();
            if random.next() < 1.0 - pull + pull * ridge * ridge {
                return a;
            }
        }
    };
    let bell = |random: &mut Random| (-2.0 * (1.0 - random.next()).ln()).sqrt() * (std::f64::consts::TAU * random.next()).cos();
    let height = |random: &mut Random, scale: f64| 2.0 * scale * (1.99 * random.next() - 0.995).atanh();
    let clusters: Vec<([f64; 3], f64, C3)> = (0..330)
        .map(|_| {
            let mut r = 0.0;
            while r < 6500.0 {
                r = radius(&mut random);
            }
            let a = angle(&mut random, r, 0.97);
            let rose = random.next() < 0.3;
            let z = height(&mut random, 130.0);
            let wide = 130.0 + 420.0 * random.next().powi(2);
            let colour = cluster_colour(if rose { 0.72 + 0.24 * random.next() } else { 0.0 });
            ([r * a.cos(), r * a.sin(), z], wide, colour)
        })
        .collect();
    let mut out = Vec::with_capacity(CLOUD * 8);
    for _ in 0..CLOUD {
        let (place, colour, bright);
        if random.next() < 0.2 {
            let (c, wide, col) = clusters[(random.next() * clusters.len() as f64) as usize];
            place = [c[0] + bell(&mut random) * wide, c[1] + bell(&mut random) * wide, c[2] + bell(&mut random) * wide * 0.45];
            colour = col;
            bright = 0.2 + 0.62 * random.next().powf(2.4);
        } else {
            let r = radius(&mut random);
            let old = (-(r / 5200.0).powi(2)).exp();
            let a = angle(&mut random, r, 0.86 * (r / 11_000.0).min(1.0));
            let z = if old > 0.2 && random.next() < old { bell(&mut random) * 1500.0 * (-(r / 5200.0).powi(2)).exp() } else {
                let scale = if random.next() < 0.12 { 900.0 } else { 300.0 };
                height(&mut random, scale)
            };
            place = [r * a.cos(), r * a.sin(), z];
            colour = heats.colour(if old > random.next() { 3400.0 + 2200.0 * random.next() } else { 3600.0 + 8200.0 * random.next().powf(1.6) });
            bright = (0.14 + 0.66 * random.next().powi(4)) * (1.0 - 0.62 * old);
        }
        let size = if bright > 0.62 { 1.35 } else { 0.55 + 0.6 * random.next() };
        out.extend([place[0], place[1], place[2], size, colour[0], colour[1], colour[2], bright].map(|v| v as f32));
    }
    out
}

/// The next stars: places in a box 1 wide (glGalaxy.ts `boxStars`).
pub fn box_stars() -> Vec<f32> {
    let (mut random, heats) = (Random::new(8, 961), Heats::new());
    let mut out = Vec::with_capacity(BOX * 8);
    for _ in 0..BOX {
        let k = heats.colour(2900.0 + 8500.0 * random.next().powf(1.9));
        let bright = random.next().powi(5);
        let place = [random.next(), random.next(), random.next()];
        out.extend([place[0], place[1], place[2], 1.0 + 1.5 * bright, k[0], k[1], k[2], 0.6 + 0.4 * bright].map(|v| v as f32));
    }
    out
}

/// The boxes of next stars drawn at a camera's distance: how wide each is (light years), how much it shows, its level (glGalaxy.ts `boxesAt`).
pub fn boxes_at(distance: f64) -> Vec<(f64, f64, i32)> {
    // (Each four times as wide as the one before; from about as wide as the camera is far to hundreds of times.)
    let at = distance.ln() / 4f64.ln();
    let near = 1.0 - ((distance.ln() - 2500f64.ln()) / 5f64.ln()).clamp(0.0, 1.0);
    if near <= 0.0 {
        return Vec::new();
    }
    (0..5)
        .filter_map(|k| {
            let level = at.floor() as i32 + k;
            let off = f64::from(level) - at;
            let show = near * (off + 1.0).clamp(0.0, 1.0) * (4.0 - off).clamp(0.0, 1.0);
            (show > 0.01).then(|| (2.4 * 4f64.powi(level), show, level))
        })
        .collect()
}

/// A system known as it is marked: where (points), its sun's radius and the light round it, its colour, how opaque, a ring when its gate can't be
/// reached (glGalaxy.ts `Mark`).
pub struct Mark {
    pub x: f64,
    pub y: f64,
    pub r: f64,
    pub halo: f64,
    pub colour: C3,
    pub alpha: f64,
    pub hollow: bool,
}

/// The galaxy over the space behind (glGalaxy.ts `GalaxyLayer.draw`): its disc's glow, its stars, the next ones round what the camera looks at;
/// then `between` (the ways between its systems), then the systems known.
pub struct Galaxy<'a> {
    pub seen: &'a Seen,
    pub target: V,
    pub distance: f64,
    pub show: f64,
    pub scale: f32,
    pub cloud: &'a Arc<Vec<f32>>,
    pub boxed: &'a Arc<Vec<f32>>,
}
impl Galaxy<'_> {
    fn set(&self, eye: V) -> Told {
        let mut told = lens(self.seen);
        told.push(("u_eye", Value::F(eye.map(|c| c as f32).to_vec())));
        told.push(("u_f", Value::F(vec![self.seen.f() as f32])));
        told
    }
    pub fn drawn(&self, between: Option<Draw>, marks: &[Mark]) -> Vec<Draw> {
        let mut out = Vec::new();
        let (show, distance, target) = (self.show, self.distance, self.target);
        let r = self.seen.r;
        if show > 0.004 {
            // (From within it, the glow is only the stars' own.)
            let glow = show * ((distance / 900.0).ln() / 22f64.ln()).clamp(0.0, 1.0);
            if glow > 0.004 {
                let mut told = self.set(self.seen.eye());
                told.push(("u_show", Value::F(vec![(0.82 * glow) as f32])));
                out.push(Draw::Quad { program: Program::Disc, meets: Meets::Over, told });
            }
            // (Fewer stars on a small map, or they would run together.)
            let room = f64::from(r.width() * r.height()) / 900_000.0;
            let mut told = self.set(self.seen.eye());
            told.extend([("u_dpr", Value::F(vec![self.scale])), ("u_cell", Value::F(vec![0.0])), ("u_show", Value::F(vec![(show * (0.62 + 0.38 * room).min(1.0)) as f32]))]);
            let count = (CLOUD as f64 * (room * if distance < 60_000.0 { 60_000.0 / distance } else { 1.0 }).clamp(0.3, 1.0)).round() as u32;
            out.push(Draw::Points { program: Program::Stars, told, id: Some(1 << 41), points: self.cloud.clone(), count });
            let eye = super::view::sub(self.seen.eye(), target);
            // (As many of the next stars as there are there: few at the rim.)
            let thick = (1.9 * (-target[0].hypot(target[1]) / 34_000.0).exp()).clamp(0.3, 1.0);
            for (cell, shown, level) in boxes_at(distance) {
                // (Each box starts elsewhere in the list of stars: no two alike.)
                let from: Vec<f32> = (0..3)
                    .map(|i| {
                        let at = target[i] / cell + ((f64::from(level) * (i as f64 + 1.0) * 0.381966) % 1.0);
                        (at - at.floor()) as f32
                    })
                    .chain([target[2] as f32])
                    .collect();
                let mut told = self.set(eye);
                told.extend([("u_dpr", Value::F(vec![self.scale])), ("u_cell", Value::F(vec![cell as f32])), ("u_show", Value::F(vec![(show * shown * thick) as f32])), ("u_from", Value::F(from))]);
                out.push(Draw::Points { program: Program::Stars, told, id: Some(1 << 42), points: self.boxed.clone(), count: BOX as u32 });
            }
        }
        out.extend(between);
        if !marks.is_empty() {
            let points: Vec<f32> = marks
                .iter()
                .flat_map(|m| [m.x, m.y, m.r, m.halo, m.colour[0], m.colour[1], m.colour[2], m.alpha, if m.hollow { 1.0 } else { 0.0 }].map(|v| v as f32))
                .collect();
            let told = vec![("u_lens", Value::F(vec![r.width() / 2.0, r.height() / 2.0, r.width(), r.height()])), ("u_dpr", Value::F(vec![self.scale]))];
            out.push(Draw::Points { program: Program::Marks, told, id: None, points: Arc::new(points), count: marks.len() as u32 });
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn today_s_seeded_numbers() {
        // (packages/shared random.ts, seededRandom(7, 960) and seededRandom(1, 0): their first numbers, as node gives them.)
        let mut a = Random::new(7, 960);
        let first: Vec<f64> = (0..3).map(|_| a.next()).collect();
        let mut b = Random::new(1, 0);
        let again: Vec<f64> = (0..2).map(|_| b.next()).collect();
        for (x, y) in first.iter().chain(&again).zip(TODAY) {
            assert!((x - y).abs() < 1e-12, "{x} against today's {y}");
        }
    }
    const TODAY: [f64; 5] = [0.937_176_914_419_978_9, 0.566_728_329_518_81, 0.236_537_339_631_468_06, 0.573_945_807_525_888_1, 0.813_850_084_785_372];

    #[test]
    fn the_galaxy_s_stars_have_the_colours_their_heat_gives() {
        let heats = Heats::new();
        // (Read from the table as worked out; none darker than its light, none bluer than the hottest.)
        for t in [2800.0, 3400.0, 4300.0, 5778.0, 7000.0, 11_800.0] {
            let (read, own) = (heats.colour(t), on_screen(glow_color(t)));
            assert!((0..3).all(|c| (read[c] - own[c]).abs() < 0.006), "{t} K: {read:?} against {own:?}");
        }
        assert!(heats.colour(5778.0).iter().all(|c| *c > 0.985), "the Sun is white: {:?}", heats.colour(5778.0));
        for (stars, first) in [(star_cloud(), 5000), (box_stars(), BOX), (far_stars(1, band_of(1)), FAR)] {
            for s in stars.chunks(8).take(first) {
                assert!(s[4..7].iter().fold(0.0f32, |a, c| a.max(*c)) > 0.99 && s[4] > 0.54, "a light no star nor gas gives: {:?}", &s[4..7]);
            }
        }
    }

    #[test]
    fn the_galaxy_s_glow_is_its_stars_own_light() {
        let glow = include_str!("../../../draw/shaders/map/glow.wgsl");
        for (name, kelvin) in [("OLD", 4300.0), ("YOUNG", 7000.0)] {
            let told = glow.split(&format!("const {name} = vec3f(")).nth(1).and_then(|t| t.split(')').next()).expect("its colour");
            let told: Vec<f64> = told.split(',').map(|v| v.trim().parse().expect("a number")).collect();
            let own = on_screen(glow_color(kelvin));
            assert!((0..3).all(|c| (told[c] - own[c]).abs() < 0.003), "{name}: {told:?}, a star's of {kelvin} K is {own:?}");
        }
    }

    #[test]
    fn boxes_of_next_stars_only_near() {
        assert!(boxes_at(60_000.0).is_empty());
        let near = boxes_at(1000.0);
        assert!(!near.is_empty() && near.iter().all(|b| b.1 > 0.01 && b.1 <= 1.0));
    }
}
