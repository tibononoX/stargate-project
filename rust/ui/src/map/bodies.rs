//! The Planet and Star system levels' bodies and lines as today's map draws them (web/src/tuner/camera/maps/glMap.ts `draw`, `mapLines`): each
//! body by today's program, a star, a black hole or a world, told its look (`looks.rs`), its axes as seen and the light on it, farthest first,
//! its colours then its depth; then the lines hidden by what stands in front of them (the habitable zone, the orbits with their trails, a pulsar's
//! beams and a magnetar's field), and the marks over everything (the small gate round the gate's world, a ring round what is picked or pointed at).
use egui::Pos2;
use packet::map::{Draw, Meets, Program, Told, Value};
use rules::bodies::{Role, SystemBodies};
use rules::collapsed::collapsed;
use rules::moons::AU_KM;
use rules::stars::StellarKind;

use super::laid::{self, Laid};
use super::looks::{Mode, StarLook, WorldLook};
use super::painted::{C3, LinePoint, ORANGE, PICKED, Ribbons, Spot, depth_of, gate_mark, ring_mark};
use super::view::{Seen, V, add, cross, length, scale, sub, unit};

/// What a body looks like: a star (or a black hole), a world; none, nothing the rules give to draw it by.
#[derive(Clone, Debug)]
pub enum Look {
    Star(StarLook),
    World(WorldLook),
    Bare,
}

const ORBIT: C3 = [0.56, 0.63, 0.76];
const ZONE: C3 = [0.36, 0.78, 0.6];
const MAX_BANDS: usize = 14;
const MAX_RINGLETS: usize = 8;

/// A frame of the system's map: the bodies as laid and seen (each where on the screen, how far ahead, its radius in points), how much each shows
/// (a moon fades into its planet), their looks, colours and lights, the gate's world, what is picked and pointed at, the habitable zone (its
/// two edges as drawn, from the middle), the camera's distance and what it looks at, the seconds (a pulsar's beams), the window's px a point.
pub struct Scene<'a> {
    pub b: &'a SystemBodies,
    pub up: &'a [Option<usize>],
    pub laid: &'a Laid,
    pub truth: f64,
    pub now: f64,
    pub seen: &'a Seen,
    pub shown: &'a [Option<(Pos2, f64, f32)>],
    pub show: &'a [f64],
    pub looks: &'a [Look],
    pub colours: &'a [C3],
    pub lights: &'a [(usize, C3)],
    pub gate: usize,
    pub picked: Option<usize>,
    pub hovered: Option<usize>,
    pub zone: Option<(V, [f64; 2])>,
    pub far: f64,
    pub target: V,
    pub seconds: f64,
    pub scale: f32,
    /// Each body's ground on a cube of the card's, if it has one there: the number its draw names it by (`cube`), how it lies on its ball, how much
    /// of it shows as it fades in.
    pub grounds: &'a [Option<(i32, [f64; 9], f64)>],
}

fn f(v: &[f64]) -> Value {
    Value::F(v.iter().map(|x| *x as f32).collect())
}

impl Scene<'_> {
    fn near(&self) -> f64 {
        self.far * 0.02
    }
    /// Where on the map (points from its corner), how far ahead; none behind the eye.
    fn at(&self, v: V) -> Option<(f64, f64, f64)> {
        let (p, ahead) = self.seen.point(v)?;
        let c = self.seen.r.min;
        Some((f64::from(p.x - c.x), f64::from(p.y - c.y), ahead))
    }
    fn spot(&self, i: usize) -> Option<(Spot, f64)> {
        let (p, ahead, r) = self.shown[i]?;
        let c = self.seen.r.min;
        Some((Spot { x: f64::from(p.x - c.x), y: f64::from(p.y - c.y), r: f64::from(r) }, ahead))
    }
    fn point(&self, v: V, colour: C3, alpha: f64, half: f64) -> LinePoint {
        match self.at(v) {
            Some((x, y, ahead)) => LinePoint { x, y, z: depth_of(ahead, self.near()), colour, alpha, half, ok: ahead > self.near() },
            None => LinePoint { x: 0.0, y: 0.0, z: 1.0, colour, alpha, half, ok: false },
        }
    }

    /// Everything of the frame, in its order.
    pub fn drawn(&self) -> Vec<Draw> {
        let mut out = Vec::new();
        let mut order: Vec<usize> = (0..self.b.bodies.len()).filter(|i| self.shown[*i].is_some()).collect();
        order.sort_by(|a, b| self.shown[*b].map_or(0.0, |s| s.1).total_cmp(&self.shown[*a].map_or(0.0, |s| s.1)));
        for i in order {
            self.body(i, &mut out);
        }
        let (scene, marks) = self.lines();
        out.extend(scene.drawn(self.seen, Meets::Hidden, self.scale, 1.0));
        out.extend(marks.drawn(self.seen, Meets::Over, self.scale, 1.0));
        out
    }

    /// A body: its colours, keeping no depth (its air and its rings let what is behind them show); then the depth of what is solid alone.
    fn body(&self, i: usize, out: &mut Vec<Draw>) {
        let (Some((s, ahead)), show) = (self.spot(i), self.show[i]) else { return };
        if ahead <= self.near() || show <= 0.01 {
            return;
        }
        let (program, reach) = match &self.looks[i] {
            Look::Star(l) if l.kind == StellarKind::BlackHole => (Program::Hole, 4.5),
            Look::Star(l) => (Program::Star, 1.0 + l.reach),
            Look::World(w) => (Program::World, (1.0 + 6.0 * w.height).max(w.rings.as_ref().map_or(0.0, |r| r.outer * 1.02))),
            Look::Bare => return,
        };
        let half = s.r * reach + 2.0;
        let r = self.seen.r;
        if s.x + half < 0.0 || s.x - half > f64::from(r.width()) || s.y + half < 0.0 || s.y - half > f64::from(r.height()) {
            return;
        }
        let x = &self.b.bodies[i];
        let (axis, facing) = (x.axis, x.facing(self.now));
        let [ax, ay, az] = [facing, cross(axis, facing), axis].map(|v| self.seen.turned(v));
        let mut told: Told = vec![
            ("u_quad", f(&[s.x, s.y, half, s.r])),
            ("u_lens", f(&[f64::from(r.width()) / 2.0, f64::from(r.height()) / 2.0, f64::from(r.width()), f64::from(r.height())])),
            ("u_depth", f(&[depth_of(ahead, self.near())])),
            ("u_zero", f(&[0.0])),
            ("u_px", f(&[1.0 / (s.r * f64::from(self.scale))])),
            ("u_show", f(&[show])),
            ("u_detail", f(&[((s.r - 4.0) / 9.0).clamp(0.0, 1.0)])),
            ("u_frame", f(&[ax[0], ay[0], az[0], ax[1], ay[1], az[1], ax[2], ay[2], az[2]])),
        ];
        match &self.looks[i] {
            Look::Star(l) if program == Program::Hole => {
                let [hot, mid, cool] = l.disc.unwrap_or([[0.9, 0.94, 1.0], [0.62, 0.7, 0.86], [0.0; 3]]);
                told.extend([("u_axis", f(&az)), ("u_hot", f(&hot)), ("u_mid", f(&mid)), ("u_cool", f(&cool))]);
                told.push(("u_disc", f(&[3.0, 11.0, l.seed, if l.disc.is_some() { 1.0 } else { 0.0 }])));
                told.push(("u_solid", f(&[0.0])));
            }
            Look::Star(l) => {
                told.extend([("u_core", f(&l.core)), ("u_limb", f(&l.limb)), ("u_glow", f(&[l.glow[0], l.glow[1], l.glow[2], l.shine])), ("u_reach", f(&[l.reach]))]);
                told.push(("u_face", f(&[l.spots, l.cells, l.bands, l.seed])));
                if let Some(o) = &l.oval {
                    let [waist, pole] = [(o.waist, o.broad), (o.pole, o.tall)].map(|(c, w)| f(&[c[0], c[1], c[2], w]));
                    told.extend([("u_waist", waist), ("u_pole", pole), ("u_power", f(&[o.power]))]);
                }
            }
            Look::World(w) => self.world(i, w, s.r, az, &mut told),
            Look::Bare => {}
        }
        let solid = show > 0.5;
        if solid {
            let mut depth = told.clone();
            let (name, value) = match program {
                Program::Hole => ("u_solid", f(&[1.0])),
                Program::Star => ("u_glow", f(&[0.0; 4])),
                _ => ("u_solidOnly", f(&[1.0])),
            };
            depth.retain(|(n, _)| *n != name);
            depth.push((name, value));
            out.push(Draw::Quad { program, meets: Meets::Body, told });
            out.push(Draw::Quad { program, meets: Meets::Solid, told: depth });
        } else {
            out.push(Draw::Quad { program, meets: Meets::Body, told });
        }
    }

    /// A world's numbers (glMap.ts `world`): its stars' ways and lights, its look, its rings, its pole, its planet's shadow on it.
    fn world(&self, i: usize, w: &WorldLook, r: f64, pole: V, told: &mut Told) {
        let at = self.laid.real[i];
        let (mut suns, mut lights) = (Vec::new(), Vec::new());
        for k in 0..2 {
            let l = self.lights.get(k);
            suns.extend(l.map_or([0.0, 0.0, 1.0], |l| self.seen.turned(unit(sub(self.laid.real[l.0], at)))));
            lights.extend(l.map_or([0.0; 3], |l| l.1));
        }
        told.extend([("u_sun", f(&suns)), ("u_light", f(&lights))]);
        told.push(("u_mode", Value::I(match w.mode {
            Mode::Ground => 0,
            Mode::Bands => 1,
            Mode::Haze => 2,
        })));
        told.extend([("u_ground", f(&w.ground)), ("u_second", f(&w.second)), ("u_sea", f(&w.sea)), ("u_cap", f(&w.cap)), ("u_cloud", f(&w.cloud))]);
        // (The seas lie under their threshold, the rest over theirs.)
        let seas = if w.seas > 0.0 { over_of(1.0 - w.seas) } else { 0.0 };
        told.push(("u_over", f(&[over_of(w.patches), seas, if w.clouds > 0.0 { over_of(w.clouds) } else { 1.0 }, if w.lava > 0.0 { over_of(w.lava) } else { 1.0 }])));
        let cap = |c: f64| if c >= 1.0 { 2.0 } else { c };
        told.push(("u_grain", f(&[w.grain, cap(w.caps[0]), cap(w.caps[1]), w.seed])));
        told.push(("u_craters", f(&[if r > 9.0 { w.craters } else { 0.0 }])));
        // (Earth's own land, how far round from Greenwich it faces, in turns, far below for another world; its ground, as the card has it on its
        // cube, in the place of its look as it fades in (glMap.ts: `u_cubed`, 1 once it has; the cube named by `cube`).)
        let ground = self.grounds.get(i).copied().flatten();
        told.extend([("u_mapped", f(&[w.earth.map_or(-10.0, |e| e / 360.0)])), ("u_cubed", f(&[ground.map_or(0.0, |g| g.2)])), ("u_solidOnly", f(&[0.0]))]);
        if let Some((key, frame, _)) = ground {
            told.extend([("u_groundFrame", f(&frame)), ("cube", Value::I(key))]);
        }
        told.push(("u_air", f(&[w.air[0], w.air[1], w.air[2], if w.height > 0.0 { w.height.max(0.55 / r) } else { 0.0 }])));
        let bands: Vec<f64> = w.bands.iter().take(MAX_BANDS).flat_map(|(from, c)| [c[0], c[1], c[2], *from]).collect();
        told.push(("u_bands", Value::I((bands.len() / 4) as i32)));
        if !bands.is_empty() {
            told.push(("u_band", f(&bands)));
        }
        let (spot, colour) = w.spot.map_or(([0.0, 0.1, 0.1, 0.0], [0.0; 3]), |([lat, h, wide], c)| ([lat, h, wide, 1.0], c));
        told.extend([("u_spot", f(&spot)), ("u_spotColor", f(&colour))]);
        match &w.rings {
            Some(rings) => {
                let span = rings.outer - rings.inner;
                let lets: Vec<f64> = rings.ringlets.iter().take(MAX_RINGLETS).flat_map(|l| [rings.inner + span * l[0], rings.inner + span * l[1], l[2], l[3]]).collect();
                told.push(("u_ringlets", Value::I((lets.len() / 4) as i32)));
                told.extend([("u_ringlet", f(&lets)), ("u_ringColor", f(&rings.colour))]);
            }
            None => told.push(("u_ringlets", Value::I(0))),
        }
        told.push(("u_pole", f(&pole)));
        // (Its planet's shadow, in true proportions; none on the gate's world's moons, nor on the gate's world.)
        let shadow = match self.up[i] {
            Some(p) if i != self.gate && p != self.gate => {
                let own = laid::radius_km(&self.b.bodies[i]) / AU_KM;
                let c = self.seen.turned(sub(self.laid.real[p], at));
                [c[0] / own, c[1] / own, c[2] / own, laid::radius_km(&self.b.bodies[p]) / AU_KM / own]
            }
            _ => [0.0; 4],
        };
        told.push(("u_shadow", f(&shadow)));
    }

    /// Every line of the frame: those hidden by what stands in front of them, then the marks over everything (glMap.ts `mapLines`).
    fn lines(&self) -> (Ribbons, Ribbons) {
        let (mut scene, mut marks) = (Ribbons::default(), Ribbons::default());
        let fine = if self.seen.r.width() < 520.0 { 0.5 } else { 0.62 };
        // (Where water could be liquid: a faint band between two fine lines.)
        if let Some((mid, [from, to])) = self.zone {
            let edge = |d: f64, alpha: f64| -> Vec<LinePoint> {
                (0..=120)
                    .map(|k| {
                        let a = f64::from(k) / 120.0 * std::f64::consts::TAU;
                        self.point(add(mid, [d * a.cos(), d * a.sin(), 0.0]), ZONE, alpha, 0.5)
                    })
                    .collect()
            };
            scene.band(&edge(from, 0.085), &edge(to, 0.085));
            scene.line(&edge(from, 0.32), false);
            scene.line(&edge(to, 0.32), false);
        }
        let home = self.up[self.gate];
        for (i, x) in self.b.bodies.iter().enumerate() {
            let Some(o) = &x.orbit else { continue };
            let star = x.role == Role::Star;
            if !o.hours.is_finite() || (star && self.show[i] < 1.0) || (self.show[i] <= 0.02 && self.up[i].is_some()) {
                continue;
            }
            let chosen = Some(i) == self.picked || Some(i) == self.hovered;
            // (The gate's world's way round, its giant's with it, in the game's orange.)
            let own = i == self.gate || Some(i) == home;
            let moon = self.up[i].is_some() && !star;
            let base = if star { 0.1 } else if moon { 0.2 } else { 0.23 } + if chosen { 0.22 } else { 0.0 };
            let look = Orbit {
                colour: if own { ORANGE } else { self.colours[i] },
                rest: if own { dim_orange() } else { ORBIT },
                base: if own { base + 0.06 } else { base },
                trail: if star { 0.2 } else if own { 0.75 } else { 0.5 },
                half: fine + if own { 0.18 } else { 0.0 },
            };
            let mut line = self.orbit_line(i, &look);
            if moon {
                line.iter_mut().for_each(|p| p.alpha *= self.show[i]);
            }
            scene.line(&line, false);
        }
        for (i, x) in self.b.bodies.iter().enumerate() {
            if let (Some(s), Look::Star(l)) = (&x.star, &self.looks[i]) {
                self.star_lines(i, s, l, &mut scene);
                if s.kind == StellarKind::BlackHole && collapsed(self.b.seed) {
                    self.gas_drawn(i, &mut scene);
                }
            }
        }
        // (The marks: a small gate round the gate's world, or round its giant while it is too small to see; a thin ring round what is picked or
        // pointed at.)
        let seen = if self.show[self.gate] > 0.5 { self.gate } else { home.unwrap_or(self.gate) };
        let small = self.seen.r.width() < 520.0;
        if self.gate_marked()
            && let Some((s, _)) = self.spot(seen)
        {
            gate_mark(&mut marks, s, small, 1.0);
        }
        for i in [self.hovered, self.picked].into_iter().flatten() {
            let Some((s, ahead)) = self.spot(i) else { continue };
            if i == seen || ahead <= self.near() {
                continue;
            }
            // (Gone once it is big: there is no mistaking it.)
            let picked = Some(i) == self.picked;
            let there = (if picked { (28.0 - s.r) / 10.0 } else { (52.0 - s.r) / 20.0 }).clamp(0.0, 1.0);
            if there > 0.0 {
                ring_mark(&mut marks, s, 4.5, PICKED, there * if picked { 0.85 } else { 0.5 }, 0.6);
            }
        }
        (scene, marks)
    }

    /// Whether the small gate is drawn round the gate's world (or its giant).
    pub fn gate_marked(&self) -> bool {
        let seen = if self.show[self.gate] > 0.5 { self.gate } else { self.up[self.gate].unwrap_or(self.gate) };
        self.spot(seen).is_some_and(|(s, a)| a > self.near() && s.r < 0.3 * f64::from(self.seen.r.width().min(self.seen.r.height())))
    }

    /// A body's orbit as a line: finest where the camera looks, its trail bright just behind the body and fading round, none of it over the body
    /// itself (glMap.ts `orbitLine`).
    fn orbit_line(&self, i: usize, look: &Orbit) -> Vec<LinePoint> {
        let middle = self.up[i].map_or([0.0; 3], |p| self.laid.at[p]);
        let Some(o) = &self.b.bodies[i].orbit else { return Vec::new() };
        let at = laid::angle_now(self.b, self.up, self.laid, i);
        // (Where the camera looks, round this orbit: its own body when it looks at the middle.)
        let target = sub(self.target, middle);
        let (x, y) = (super::view::dot(target, o.p), super::view::dot(target, o.q));
        let size = length(sub(self.laid.at[i], middle));
        let fine = if x.hypot(y) > size * 0.25 { y.atan2(x) } else { at };
        let px = self.seen.point(middle).map_or(1.0, |(_, ahead)| f64::from(self.seen.size(size, ahead)));
        let half = (px.max(1.0).sqrt() * 3.4).clamp(24.0, 110.0).round() as i32;
        let me = self.spot(i).map(|(s, _)| s);
        let w = f64::from(self.seen.r.width());
        let mut out = Vec::with_capacity(2 * half as usize + 1);
        for k in -half..=half {
            let t = f64::from(k) / f64::from(half);
            let a = fine + t.signum() * std::f64::consts::PI * t.abs().powf(1.7);
            let Some(v) = laid::orbit_point(self.b, self.up, self.laid, i, self.truth, a) else { continue };
            // (How far behind the body it is, round its orbit.)
            let behind = ((at - a) % std::f64::consts::TAU + std::f64::consts::TAU) % std::f64::consts::TAU;
            let trail = look.trail * (-behind / 0.85).exp();
            let share = if look.trail > 0.0 { trail / look.trail } else { 0.0 };
            let colour = if share < 0.02 { look.rest } else { [0, 1, 2].map(|c| look.rest[c] + (look.colour[c] - look.rest[c]) * share) };
            let mut p = self.point(v, colour, look.base + trail, look.half);
            let off = me.map_or(1e9, |m| (p.x - m.x).hypot(p.y - m.y) - m.r);
            p.alpha *= ((off - 0.5) / 4.0).clamp(0.0, 1.0);
            p.ok &= (p.x - w / 2.0).abs() < 60.0 * w;
            out.push(p);
        }
        out
    }

    /// The gas the show's black hole draws off the sun beside it (draw/shaders/stream.wgsl has it in the sky): a cone at the sun, then a long thin stream in clumps,
    /// orange, pink, violet, to its disc's rim.
    fn gas_drawn(&self, hole: usize, out: &mut Ribbons) {
        let Some(sun) = self.b.bodies.iter().position(|b| b.star.as_ref().is_some_and(|s| s.id == self.b.system.star.id)) else { return };
        let (from, to, wide) = (self.laid.at[sun], self.laid.at[hole], self.laid.size[sun]);
        let way = sub(to, from);
        // (Its disc is drawn eleven of the hole's own radii wide, its shadow two and six tenths.)
        let (long, rim) = (length(way), 0.8 * 11.0 / 2.598 * self.laid.size[hole]);
        let starts = 0.8 * wide;
        if long <= wide + rim {
            return;
        }
        // (A number a clump, softly from one to the next.)
        let number = |k: f64| ((k * 12.9898).sin() * 43_758.545).rem_euclid(1.0);
        let soft = |x: f64| {
            let (k, f) = (x.floor(), x - x.floor());
            number(k) + (number(k + 1.0) - number(k)) * f * f * (3.0 - 2.0 * f)
        };
        const TONES: [C3; 3] = [[1.0, 0.62, 0.26], [0.92, 0.6, 0.6], [0.6, 0.52, 0.98]];
        let line: Vec<LinePoint> = (0..=140)
            .map(|k| {
                let u = f64::from(k) / 140.0;
                let off = starts + (long - rim - starts) * u;
                let (a, b, share) = if u < 0.45 { (TONES[0], TONES[1], u / 0.45) } else { (TONES[1], TONES[2], ((u - 0.45) / 0.4).min(1.0)) };
                let colour = [0, 1, 2].map(|c| a[c] + (b[c] - a[c]) * share);
                let clump = soft(u * 13.0 - self.seconds * 0.05);
                // (It rises from the sun's ground: nothing of it over its face.)
                let rises = ((off - starts) / (0.9 * wide)).min(1.0);
                // (A smooth cone at the sun: its clumps show once it is a stream.)
                let calm = ((off / wide - 1.0) / 3.0).clamp(0.0, 1.0);
                let half = wide * (0.75 * (-off / (1.8 * wide)).exp() + 0.3 * (1.0 + (clump - 0.5) * calm));
                let v = add(from, scale(way, off / long));
                let px = self.at(v).map_or(1.0, |(_, _, ahead)| f64::from(self.seen.size(1.0, ahead)));
                self.point(v, colour, rises * rises * (0.5 + 0.35 * clump) * (1.0 - 0.3 * u), (half * px).max(1.2))
            })
            .collect();
        out.line(&line, true);
    }

    /// A pulsar's two beams, sweeping round; a magnetar's field, arched from pole to pole (glMap.ts `starLines`).
    fn star_lines(&self, i: usize, star: &rules::stars::Star, look: &StarLook, out: &mut Ribbons) {
        if !matches!(star.kind, StellarKind::Pulsar | StellarKind::Magnetar) {
            return;
        }
        let Some((_, ahead)) = self.spot(i) else { return };
        let at = self.laid.at[i];
        let axis = self.b.bodies[i].axis;
        let p = unit(cross([axis[1], axis[2], axis[0]], axis));
        let q = cross(axis, p);
        let per = f64::from(self.seen.size(1.0, ahead));
        let size = self.laid.size[i].max(4.0 / per);
        let place = |a: f64, b: f64, c: f64| add(add(add(at, scale(axis, a)), scale(p, b)), scale(q, c));
        if star.kind == StellarKind::Magnetar {
            for k in 0..12 {
                let turn = f64::from(k / 2) / 6.0 * std::f64::consts::TAU + look.seed;
                // (A dipole's line, from its surface to its surface: as far out as the square of the sine of the angle from its pole.)
                let wide = if k % 2 == 1 { 2.1 } else { 3.2 };
                let from = (1.0f64 / wide).sqrt().asin();
                let line: Vec<LinePoint> = (0..=32)
                    .map(|j| {
                        let a = from + (std::f64::consts::PI - 2.0 * from) * f64::from(j) / 32.0;
                        let r = size * wide * a.sin().powi(2);
                        self.point(place(r * a.cos(), r * a.sin() * turn.cos(), r * a.sin() * turn.sin()), [0.66, 0.6, 1.0], 0.4 * ((r / size - 1.0) * 3.0).min(1.0), 0.5)
                    })
                    .collect();
                out.line(&line, false);
            }
        }
        // (Its beams lean from its axis and sweep round with it, slowed: a real one turns in a blink.)
        let period = (star.spin.unwrap_or(1.0) * 20.0).clamp(2.4, 9.0);
        let a = (self.seconds % period) / period * std::f64::consts::TAU;
        let (lean, long) = (0.5f64, size * 22.0);
        let px = long * per;
        for side in [1.0, -1.0] {
            let line: Vec<LinePoint> = (0..=12)
                .map(|j| {
                    let t = f64::from(j) / 12.0;
                    let r = side * long * t;
                    self.point(place(r * lean.cos(), r * lean.sin() * a.cos(), r * lean.sin() * a.sin()), [0.66, 0.82, 1.0], 0.62 * (1.0 - t).powf(1.4), 1.5 + px * 0.075 * t)
                })
                .collect();
            out.line(&line, true);
        }
    }
}

/// An orbit's look: its colour near the body and far behind it, how bright at its least, its trail's brightness, its half width.
struct Orbit {
    colour: C3,
    rest: C3,
    base: f64,
    trail: f64,
    half: f64,
}
fn dim_orange() -> C3 {
    [0, 1, 2].map(|c| ORANGE[c] + (ORBIT[c] - ORANGE[c]) * 0.25)
}

/// The threshold a share of the noise (0 to 1) lies over (today's `overOf`: its spread, FS's fbm).
pub fn over_of(share: f64) -> f64 {
    if share <= 0.001 {
        return 2.0;
    }
    if share >= 0.999 {
        return -1.0;
    }
    // (The normal law's quantile, Acklam's middle, good to a hundredth where it is used.)
    let p = 1.0 - share;
    let q = if p < 0.5 { p } else { 1.0 - p };
    let t = (-2.0 * q.ln()).sqrt();
    let z = t - (2.30753 + 0.27061 * t) / (1.0 + 0.99229 * t + 0.04481 * t * t);
    0.5 + 0.123 * if p < 0.5 { -z } else { z }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn thresholds_as_today_s() {
        assert_eq!(over_of(0.0), 2.0);
        assert_eq!(over_of(1.0), -1.0);
        assert!((over_of(0.5) - 0.5).abs() < 0.01);
        assert!(over_of(0.2) > over_of(0.6));
    }
}
