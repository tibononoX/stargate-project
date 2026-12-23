//! Where one is, for the screens: the world, its hour, the coordinates or in space; for the star map, its planet's chart, its system's seed and
//! the body whose pull holds one, the scene's moment, the level that fits; the developer's lines.
use sim::clock::{day_hours, day_ms, day_words};
use world::other_world::{Body, Which, lat_lon_on_planet};

use crate::flown::Flown;

/// What lays the gate's world's ground on its ball in the star map (`Placed::ground_frame`).
pub fn ground_frame(p: &world::worlds::Placed) -> [f64; 9] {
    p.ground_frame()
}

/// The level of the star map that fits where one is (`ui::MapLevel::fitting`).
pub fn fits(f: &Flown) -> ui::MapLevel {
    ui::MapLevel::fitting(f.walks, f.high(), f.over.radius())
}

/// Where one is, its world, its system, as the screens tell them; `on` the world last named in its system, and the body the rules call it.
pub fn here_of(here_is: &mut ui::Here, on: &mut Option<(Which, Option<String>)>, f: &Flown, (dev, size): (Option<&mut Watch>, [u32; 2])) {
    let place = f.over.place();
    let facts = &place.mapped.facts;
    let seed = facts.seed;
    let here = lat_lon_on_planet(seed, place.globe.to_map(f.at.up)).map(f64::to_degrees);
    let gate = lat_lon_on_planet(seed, place.gate.place.up).map(f64::to_degrees);
    let heavens = &f.over.light.hour.heavens;
    let in_space = f.ship.as_ref().is_some_and(|s| s.flying.aloft.is_some());
    here_is.world = match facts.which.body {
        Body::Gate => format!("World {seed}"),
        _ => format!("World {seed}, {}", facts.body.id),
    };
    // (The hour at the gate, and as far again as one is east of it.)
    here_is.hour = Some((heavens.hour + (here[1] - gate[1]) / 15.0).rem_euclid(24.0));
    here_is.on = (!in_space).then_some([here[0], here[1], f.high()]);
    let chart = ui::Chart {
        radius: f.over.radius() / 1000.0,
        day: day_hours(facts.env.day.minutes),
        gravity: facts.body.mass / (facts.body.radius * facts.body.radius),
        gate: Some(gate),
        here: (!in_space).then_some(here),
        high: f.high(),
        ground: (facts.which.body == Body::Gate).then(|| ground_frame(f.over.place())),
    };
    // (Its body as the system's map names it: made once a world.)
    let which = facts.which;
    if on.as_ref().is_none_or(|(w, _)| *w != which) {
        let bodies = rules::bodies::system_bodies(&facts.system, &facts.home, which.seed);
        let id = match which.body {
            Body::Gate => Some(bodies.gate().id.clone()),
            Body::Planet(i) => facts.system.planets.get(usize::from(i)).map(|p| p.id.clone()),
            Body::Moon(m) => m.of(&bodies).map(|b| b.id.clone()),
        };
        *on = Some((which, id));
    }
    let book = here_is.map.as_mut().and_then(|m| m.book.take());
    let gate_world = format!("World {}", which.seed);
    here_is.map = Some(ui::Map { world: gate_world, seed: which.seed, on: on.as_ref().and_then(|o| o.1.clone()), now: f.now(), chart: Some(chart), book, seen: ground_seen(f, size), grounds: Vec::new() });
    here_is.dev = dev.map(|w| dev_lines(f, w, (here, gate)));
}

/// What the developer's panel is told apart from where one is: the frames' figures (the window's, every half second), how fast one goes.
#[derive(Default)]
pub struct Watch {
    pub frames: Vec<ui::DevLine>,
    /// Where one was, m from the planet's middle, and when; how fast one went since, m/s.
    was: Option<([f64; 3], web_time::Instant)>,
    speed: f64,
    /// The processor's frames since last told: each part's time, ns, summed (the whole frame's under `""`); how many frames.
    cpu: Vec<(&'static str, u64)>,
    cpu_frames: u32,
    /// The graphs' last values, oldest first: each frame's time and the processor's work in it, ms; every half second, the card's frame, ms,
    /// and the memory held, GB.
    frame_ms: Vec<f32>,
    work_ms: Vec<f32>,
    card_ms: Vec<f32>,
    ram_gb: Vec<f32>,
    vram_gb: Vec<f32>,
    /// What tells the memory held.
    pub memory: crate::memory::Memory,
}

/// How many values a graph keeps: a frame's, some 4 s at 60 frames a second; a half second's, 30 s.
const FRAMES_KEPT: usize = 240;
const TOLD_KEPT: usize = 60;
fn kept(v: &mut Vec<f32>, value: f64, room: usize) {
    if v.len() >= room {
        v.drain(..=v.len() - room);
    }
    v.push(value as f32);
}
impl Watch {
    /// A frame's times on the processor (`spans`, what ran in it; `whole`, from its start to the next's, ns), summed till they are told.
    pub fn cpu_add(&mut self, spans: &[base::profile::Span], whole: u64) {
        let mut add = |name: &'static str, took: u64| match self.cpu.iter_mut().find(|c| c.0 == name) {
            Some(c) => c.1 += took,
            None => self.cpu.push((name, took)),
        };
        add("", whole);
        let mut work = 0;
        for s in spans.iter().filter(|s| s.lane == base::profile::Lane::Frame) {
            add(s.name, s.took);
            work += crate::telemetry::works(s.name) * s.took as i64;
        }
        self.cpu_frames += 1;
        kept(&mut self.frame_ms, whole as f64 / 1e6, FRAMES_KEPT);
        kept(&mut self.work_ms, work.max(0) as f64 / 1e6, FRAMES_KEPT);
    }
    /// The frames' figures: how many a second and the longest; the card and the picture's size; the card's time for the last frame read
    /// (`passes`, each pass's, ms) and its passes that took most.
    pub fn frames_told(&mut self, (card, [w, h]): (&str, [u32; 2]), passes: Option<&[(&'static str, f64)]>, (frames, longest): (f64, std::time::Duration)) {
        use ui::DevLine::{Graph, Row};
        self.frames.clear();
        self.frames.push(Row("Frames", format!("{frames:.0} a second, longest {:.1} ms", longest.as_secs_f64() * 1000.0)));
        self.frames.push(Graph(self.frame_ms.clone(), 1000.0 / 60.0));
        self.frames.push(Row("Card", format!("{card}, {w} x {h}")));
        let held = self.memory.held(card);
        let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
        if let Some(ram) = held.ram {
            self.frames.push(Row("RAM", crate::memory::told(ram)));
            kept(&mut self.ram_gb, gb(ram[0]), TOLD_KEPT);
            self.frames.push(Graph(self.ram_gb.clone(), 0.0));
        }
        if let Some(vram) = held.vram {
            self.frames.push(Row("VRAM", crate::memory::told(vram)));
            kept(&mut self.vram_gb, gb(vram[0]), TOLD_KEPT);
            self.frames.push(Graph(self.vram_gb.clone(), 0.0));
        }
        if let Some(p) = passes.filter(|p| !p.is_empty()) {
            let all = p.iter().map(|p| p.1).sum::<f64>();
            self.frames.push(Row("Card's frame", format!("{all:.2} ms")));
            kept(&mut self.card_ms, all, TOLD_KEPT);
            self.frames.push(Graph(self.card_ms.clone(), 1000.0 / 60.0));
            let mut most = p.to_vec();
            most.sort_by(|a, b| b.1.total_cmp(&a.1));
            self.frames.extend(most.into_iter().take(5).map(|(name, ms)| Row(name, format!("{ms:.2} ms"))));
        }
        // (The processor's, a frame's mean: its work, what waits on the screen apart; then its parts that took most.)
        if self.cpu_frames > 0 {
            let n = f64::from(self.cpu_frames) * 1e6;
            let of = |name: &str| self.cpu.iter().find(|c| c.0 == name).map_or(0.0, |c| c.1 as f64 / n);
            let waits: f64 = self.cpu.iter().filter(|c| crate::telemetry::waits(c.0)).map(|c| c.1 as f64 / n).sum();
            let work: f64 = self.cpu.iter().map(|c| crate::telemetry::works(c.0) as f64 * c.1 as f64 / n).sum();
            self.frames.push(Row("CPU's frame", format!("{work:.2} ms, waiting {waits:.2} ms, in all {:.2}", of(""))));
            self.frames.push(Graph(self.work_ms.clone(), 1000.0 / 60.0));
            let mut parts: Vec<_> = self.cpu.iter().filter(|c| !matches!(c.0, "" | "drawn")).map(|c| (c.0, c.1 as f64 / n)).collect();
            parts.sort_by(|a, b| b.1.total_cmp(&a.1));
            self.frames.extend(parts.into_iter().take(6).map(|(name, ms)| Row(name, format!("{ms:.2} ms"))));
            self.cpu.clear();
            self.cpu_frames = 0;
        }
    }
}

/// The developer's panel's figures, as today's in the view's corner: the frames; the world and where one is on it; then what one does, on foot,
/// in the jumper or flying free; the camera.
fn dev_lines(f: &Flown, w: &mut Watch, (here, gate): ([f64; 2], [f64; 2])) -> Vec<ui::DevLine> {
    use ui::DevLine::{Head, Row};
    let place = f.over.place();
    let facts = &place.mapped.facts;
    let r = f.over.radius();
    // (How fast, from where one was a quarter of a second ago.)
    let at = f.at.up.map(|c| c * (r + f.at.y));
    let now = web_time::Instant::now();
    match w.was {
        Some((was, when)) if now.duration_since(when).as_secs_f64() >= 0.25 => {
            let d = (0..3).map(|i| (at[i] - was[i]).powi(2)).sum::<f64>().sqrt();
            w.speed = d / now.duration_since(when).as_secs_f64();
            w.was = Some((at, now));
        }
        None => w.was = Some((at, now)),
        Some(_) => {}
    }
    let speed = |v: f64| format!("{v:.1} m/s, {:.0} km/h", v * 3.6);
    let m = |v: f64| if v.abs() < 10_000.0 { format!("{v:.1} m") } else { format!("{:.2} km", v / 1000.0) };
    let mut out = Vec::with_capacity(24);
    out.push(Head("FRAMES"));
    out.extend(w.frames.iter().cloned());
    out.push(Head("WORLD"));
    out.push(Row("World", format!("{}, {:?}", facts.seed, facts.which.body)));
    out.push(Row("Where", format!("{:.3}° {:.3}°", here[0], here[1])));
    let day = day_ms(facts.env.day.minutes);
    let lasts = day_words(f.pace().speed(day), day).map_or(String::new(), |d| format!(", a day in {d}"));
    out.push(Row("Clock", format!("hour {:.2} at the gate{lasts}", f.over.light.hour.heavens.hour)));
    if facts.which.body == Body::Gate {
        let [a, b] = [here, gate].map(|p| p.map(f64::to_radians));
        let cos = a[0].sin() * b[0].sin() + a[0].cos() * b[0].cos() * (a[1] - b[1]).cos();
        out.push(Row("The gate", m(cos.clamp(-1.0, 1.0).acos() * r)));
    }
    let sea = f.over.under.sea().map_or(String::new(), |s| format!(", the sea {}", m(f.at.y - s)));
    out.push(Row("Ground", format!("{} under{sea}", m(f.high()))));
    match (&f.ship, f.seated, f.walks) {
        (Some(p), true, _) => {
            let b = &p.flying.ship;
            out.push(Head("THE JUMPER"));
            out.push(Row("Power", format!("{}, {}", if b.on { "on" } else { "off" }, if b.flies { "flight" } else { "hover" })));
            out.push(Row("Speed", speed((b.v[0] * b.v[0] + b.v[1] * b.v[1] + b.v[2] * b.v[2]).sqrt())));
            out.push(Row("Throttle", format!("{:.0} %", b.drive * 100.0)));
            out.push(Row("Radar", p.high.map_or("none".into(), |h| m(h.max(0.0)))));
            out.push(Row("Land's light", format!("{:.2}, a display's pane {:.1} times as dark over it", f.moment.frame.u_groundLight.y, crate::hud::over_land(f.moment.frame.u_groundLight))));
            out.push(Row("Sky's light", format!("{:.2}, a display's pane {:.1} times as dark over it", f.moment.frame.u_ambient.y, crate::hud::over_sky(f.moment.frame.u_ambient))));
            if p.flying.aloft.is_some() {
                out.push(Row("Space", "out of the land's frame".into()));
            }
        }
        (_, _, true) => {
            out.push(Head("ON FOOT"));
            out.push(Row("Speed", speed(w.speed)));
            out.push(Row("View", format!("{:?}", f.walking.view)));
        }
        _ => {
            out.push(Head("FREE FLIGHT"));
            out.push(Row("Speed", speed(w.speed)));
        }
    }
    out.push(Head("CAMERA"));
    out.push(Row("Facing", format!("{:.0}°, {:.0}° {}", (-f.at.yaw.to_degrees()).rem_euclid(360.0), f.at.pitch.to_degrees().abs(), if f.at.pitch > 0.0 { "down" } else { "up" })));
    out.push(Row("Width", format!("{:.0}°", 2.0 * f64::from(f.wide()).atan().to_degrees())));
    out
}

/// The ground's view as the game drew it: where the gate is on the window (today's mapLevels.ts `onScreen`, px), the view moved off him, how high
/// he is over the sea. None: not up at the map.
fn ground_seen(f: &Flown, size: [u32; 2]) -> Option<ui::ground::Seen> {
    let (e, _, gate) = f.walking.map_eye?;
    let focal = f64::from(size[0]) / (2.0 * f64::from(f.wide()));
    let (w, h) = (f64::from(size[0]), f64::from(size[1]));
    let [sy, cy, sp, cp] = [e.yaw.sin(), e.yaw.cos(), e.pitch.sin(), e.pitch.cos()];
    let d: [f64; 3] = core::array::from_fn(|i| gate[i] - e.at[i]);
    let dot = |a: [f64; 3]| d[0] * a[0] + d[1] * a[1] + d[2] * a[2];
    let z = dot([-sy * cp, -sp, -cy * cp]);
    let gate = (z > 0.1).then(|| [(w / 2.0 + focal * dot([cy, 0.0, -sy]) / z) as f32, (h / 2.0 - focal * dot([-sy * sp, cp, -cy * sp]) / z) as f32]);
    let feet = f.walking.feet().map_or(f.at.y, |p| p[1]);
    Some(ui::ground::Seen { gate, panned: f.walking.is_panned(), sea: f.over.under.sea().map(|s| feet - s) })
}

/// The compass on foot: where the view looks, degrees from the north, and the gate's way and how far along the ground (today's mapLevels.ts
/// `lookAt`, `bearingOf`, `wayTowards`; the planet turns about the map's up).
pub fn compass_of(f: &Flown) -> Option<ui::ground::Compass> {
    let at = f.walking.drawn.filter(|_| f.walks && !f.seated)?;
    let place = f.over.place();
    let frame = world::sky::frame_at(at.up);
    let l = [-at.yaw.sin() * at.pitch.cos(), -at.pitch.sin(), -at.yaw.cos() * at.pitch.cos()];
    let looks: [f64; 3] = core::array::from_fn(|i| frame[0][i] * l[0] + frame[1][i] * l[1] + frame[2][i] * l[2]);
    let way = unit(place.globe.to_map(at.up));
    let gate = unit(place.gate.place.up);
    let axis = [0.0, 1.0, 0.0];
    let heading = bearing_of(way, place.globe.to_map(looks), axis);
    let along: [f64; 3] = core::array::from_fn(|i| gate[i] - way[i] * dot3(way, gate));
    let distance = f.over.radius() * length3(cross3(way, gate)).atan2(dot3(way, gate));
    Some(ui::ground::Compass { heading, gate: Some((bearing_of(way, along, axis), distance)) })
}
fn dot3(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross3(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn length3(a: [f64; 3]) -> f64 {
    dot3(a, a).sqrt()
}
fn unit(a: [f64; 3]) -> [f64; 3] {
    let l = length3(a);
    if l == 0.0 { a } else { a.map(|v| v / l) }
}
/// How far round from the north a direction goes along the ground at `way`, degrees, 0 to 360, 90 the east (mapLevels.ts `bearingOf`, `northAt`).
fn bearing_of(way: [f64; 3], dir: [f64; 3], axis: [f64; 3]) -> f64 {
    let k = dot3(way, axis);
    let n: [f64; 3] = core::array::from_fn(|i| axis[i] - way[i] * k);
    // (At a pole every way is south, or north: one picked.)
    let n = if length3(n) < 1e-9 { unit(cross3(way, [1.0, 0.0, 0.0])) } else { unit(n) };
    let e = cross3(n, way);
    (dot3(dir, e).atan2(dot3(dir, n)).to_degrees() + 360.0) % 360.0
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bearings_as_today_s() {
        // (On the equator, under the planet's turning about y: the north up the axis, the east the way it turns.)
        let way = [1.0, 0.0, 0.0];
        let axis = [0.0, 1.0, 0.0];
        assert!((bearing_of(way, [0.0, 1.0, 0.0], axis) - 0.0).abs() < 1e-9);
        assert!((bearing_of(way, cross3([0.0, 1.0, 0.0], way), axis) - 90.0).abs() < 1e-9);
        assert!((bearing_of(way, [0.0, -1.0, 0.0], axis) - 180.0).abs() < 1e-9);
    }
}
