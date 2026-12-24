//! What the developer's panel tells (F3, in a development build alone; docs/systems/screens.md, "The developer's panel"): made for whoever looks at a frame of
//! a recorded run later (the owner, 2026-12-24: "more contextual stuff for debugging purposes, when I'll record runs myself"). From the bottom up: where the
//! eye is, in a spot that is typed back (`spot`), the run's log and its second, the build; the frames; the world and its light; what one does; and at its
//! top, over the rest so that nothing under it moves, what has just happened.
use std::sync::Arc;

use base::jobs::{At, Hand, Need, Pool, Wanted};
use sim::clock::{day_ms, day_words};
use ui::DevLine::{Head, Row};
use world::other_world::Body;
use world::worlds::Placed;
use world::worlds::ground::Here;

use crate::displays::heights::Reads;
use crate::displays::point::{Ray, met_along};
use crate::flown::Flown;
use crate::hud_land::cover_name;

/// What the developer's panel is told apart from where one is: the frames' figures (the window's, every half second), how fast one goes.
#[derive(Default)]
pub struct Watch {
    pub frames: Vec<ui::DevLine>,
    /// What came up of late, told till it is old (`Happened`), and the player's marks in the run's log.
    happened: Happened,
    /// What is told of the ground under the feet and where one looks, asked off the frame's thread.
    looks: Looks,
    /// The program's build, and the run's log, as the panel names them.
    pub build: crate::built::Built,
    pub run: Option<(String, web_time::Instant)>,
    /// What screen is open over the game.
    pub open: Option<ui::Shown>,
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
/// How many of the card's passes, and of the processor's parts, are told: those that took most (all of them: F8, and the run's log).
const PARTS: usize = 3;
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
        use ui::DevLine::Graph;
        self.frames.clear();
        self.frames.push(Row("Frames", format!("{frames:.0} a second, longest {:.1} ms, {w} x {h}", longest.as_secs_f64() * 1000.0)));
        self.frames.push(Graph(self.frame_ms.clone(), 1000.0 / 60.0));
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
            self.frames.extend(most.into_iter().take(PARTS).map(|(name, ms)| Row(name, format!("{ms:.2} ms"))));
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
            self.frames.extend(parts.into_iter().take(PARTS).map(|(name, ms)| Row(name, format!("{ms:.2} ms"))));
            self.cpu.clear();
            self.cpu_frames = 0;
        }
    }
}

/// How long what came up is told, s; how long the world waits for something before that is told, s (a piece or two come at every step).
const TOLD_FOR: f64 = 8.0;
const WAITS: f64 = 1.0;
/// What came up of late: each with the run's second it came at.
#[derive(Default)]
struct Happened {
    /// A frame that took long, ms, and what ran in it most; something said (a fault of a shader, the card lost); a mark of the player's.
    late: Option<(f64, String)>,
    said: Option<(f64, String)>,
    mark: Option<(f64, u32)>,
    /// The trip one is on, how long it has lasted and how long its world took to be there, s; the last one, once out of it.
    trip: Option<(f64, Option<f64>)>,
    came: Option<(f64, String)>,
    marks: u32,
    /// Since when something is waited for.
    waits: Option<web_time::Instant>,
}

/// The ground under one, and what is met where one looks.
#[derive(Clone, Copy, Default)]
struct Met {
    under: Option<Here>,
    /// How far, m; what is there; its latitude and longitude, degrees.
    looks: Option<(f64, Here, [f64; 2])>,
}
#[derive(Default)]
struct Room {
    reads: Reads,
    ask: Option<(Arc<Placed>, Ray)>,
    met: Met,
}
/// Both, read by a job four times a second while the panel is open.
struct Looks {
    job: Hand<Room>,
    asked: bool,
    when: Option<web_time::Instant>,
    met: Met,
}
impl Default for Looks {
    fn default() -> Looks {
        Looks { job: Hand::new(Room::default(), read), asked: false, when: None, met: Met::default() }
    }
}
fn read(r: &mut Room, wanted: &Wanted<'_>) {
    let Some((place, (eye, way))) = r.ask.take() else { return };
    let length = eye.iter().map(|v| v * v).sum::<f64>().sqrt();
    r.met.under = r.reads.here(&place, eye.map(|v| v / length));
    r.met.looks = met_along(&mut r.reads, &place, (eye, way), wanted).map(|(far, d, here)| {
        let on = world::other_world::lat_lon_on_planet(place.mapped.facts.seed, place.globe.to_map(d)).map(f64::to_degrees);
        (far, here, on)
    });
}

/// A frame's longest stretch that holds no other known one: what is told of a late frame.
fn longest(spans: &[base::profile::Span]) -> &'static str {
    let frame = || spans.iter().filter(|s| s.lane == base::profile::Lane::Frame && s.name != "drawn");
    frame().max_by_key(|s| s.took).map_or("nothing of the frame's own", |s| s.name)
}
fn secs(since: web_time::Instant) -> f64 {
    since.elapsed().as_secs_f64()
}
fn metres(v: f64) -> String {
    if v.abs() < 10_000.0 { format!("{v:.1} m") } else { format!("{:.2} km", v / 1000.0) }
}
/// The ground there in few words: its cover, how steep, whether under water.
fn ground_said(g: &Here) -> String {
    let what = if g.sea { "sea" } else { cover_name(g.cover) };
    let wet = if g.water > 0.0 { format!(", {:.1} m of water", g.water) } else { String::new() };
    let more = [(g.cliff, "cliff"), (g.scree, "scree")].into_iter().find(|m| m.0 > 0.5).map_or(String::new(), |m| format!(", {}", m.1));
    format!("{what}, {:.0}\u{b0} steep{wet}{more}", f64::from(g.slope).atan().to_degrees())
}

impl Watch {
    /// The run's second now; 0 with no log.
    fn second(&self) -> f64 {
        self.run.as_ref().map_or(0.0, |r| secs(r.1))
    }
    /// A frame that took long (`took`, ns) and what ran in it.
    pub fn late(&mut self, took: u64, spans: &[base::profile::Span]) {
        self.happened.late = Some((self.second(), format!("{:.0} ms: {}", took as f64 / 1e6, longest(spans))));
    }
    /// Something said that whoever looks must know of.
    pub fn said(&mut self, what: &str) {
        let first: String = what.lines().next().unwrap_or("").chars().take(90).collect();
        self.happened.said = Some((self.second(), first));
    }
    /// A mark left by the player (F12): its number.
    pub fn marked(&mut self) -> u32 {
        self.happened.marks += 1;
        self.happened.mark = Some((self.second(), self.happened.marks));
        self.happened.marks
    }
    /// A frame, the panel open: the ground under one and where one looks, taken once read, asked again.
    pub fn looks(&mut self, f: &Flown, pool: &Pool) {
        let l = &mut self.looks;
        if l.asked {
            match l.job.take(|room| room.met) {
                At::Working => return,
                At::Done(met) => l.met = met,
                At::Free | At::Failed => l.met = Met::default(),
            }
            l.asked = false;
        }
        // (Not from so high that no ground is read, nor in the tunnel.)
        if f.trip.covers() || f.loading().is_some() || f.high() > crate::displays::point::FAR {
            l.met = Met::default();
        } else if l.when.is_none_or(|w| secs(w) >= 0.25) {
            let r = f.over.radius();
            let frame = world::sky::frame_at(f.at.up);
            let l3 = [-f.at.yaw.sin() * f.at.pitch.cos(), -f.at.pitch.sin(), -f.at.yaw.cos() * f.at.pitch.cos()];
            let way = core::array::from_fn(|i| (0..3).map(|k| frame[k][i] * l3[k]).sum());
            let ray = (f.at.up.map(|v| v * (r + f.at.y)), way);
            let place = f.over.place().clone();
            l.when = Some(web_time::Instant::now());
            l.asked = l.job.ask(pool, Need::Ahead, move |room| (room.ask, room.met) = (Some((place, ray)), Met::default()));
        }
    }

    /// All its lines (the clock's own and the buttons come under them).
    pub fn lines(&mut self, f: &Flown, (here, gate): ([f64; 2], [f64; 2])) -> Vec<ui::DevLine> {
        self.goes(f);
        let mut out = Vec::with_capacity(40);
        self.happened(f, &mut out);
        self.does(f, &mut out);
        out.push(Head("WORLD"));
        self.world(f, (here, gate), &mut out);
        out.push(Head("FRAMES"));
        out.extend(self.frames.iter().cloned());
        out.push(Head("TO COME BACK"));
        out.extend(Some(self.build.told()).filter(|b| !b.is_empty()).map(|b| Row("Build", b)));
        if let Some((name, began)) = &self.run {
            out.push(Row("Run", format!("{name}  {:.1} s", secs(*began))));
        }
        let [place, rest] = crate::spot::Spot::of(f).told();
        out.push(Row("Spot", place));
        out.push(Row("", rest));
        out
    }
    /// How fast one goes, from where one was a quarter of a second ago.
    fn goes(&mut self, f: &Flown) {
        let at = f.at.up.map(|c| c * (f.over.radius() + f.at.y));
        let now = web_time::Instant::now();
        match self.was {
            Some((was, when)) if now.duration_since(when).as_secs_f64() >= 0.25 => {
                let d = (0..3).map(|i| (at[i] - was[i]).powi(2)).sum::<f64>().sqrt();
                self.speed = d / now.duration_since(when).as_secs_f64();
                self.was = Some((at, now));
            }
            None => self.was = Some((at, now)),
            Some(_) => {}
        }
    }
    /// What has just happened, or goes on: none of it, no line.
    fn happened(&mut self, f: &Flown, out: &mut Vec<ui::DevLine>) {
        let second = self.second();
        let h = &mut self.happened;
        let waits = waits(f);
        h.waits = waits.as_ref().and(h.waits.or_else(|| Some(web_time::Instant::now())));
        // (Nothing is drawn over the tunnel, the owner's word: a trip is told as one comes out of it.)
        match f.trip.told() {
            Some((lasts, there)) => h.trip = Some((lasts, there.map(|t| lasts - t))),
            None if !f.trip.covers() => {
                if let Some((lasts, made)) = h.trip.take() {
                    h.came = Some((second, format!("out of the wormhole after {lasts:.1} s, this world made after {:.1} s of it", made.unwrap_or(lasts))));
                }
            }
            None => {}
        }
        let old = |at: f64| second - at > TOLD_FOR;
        h.came.take_if(|c| old(c.0));
        h.late.take_if(|l| old(l.0));
        h.said.take_if(|s| old(s.0));
        h.mark.take_if(|m| old(m.0));
        let from = out.len();
        out.extend(h.mark.map(|(at, n)| Row("Mark", format!("{n}, at {at:.1} s"))));
        out.extend(h.came.as_ref().map(|c| Row("Came", c.1.clone())));
        out.extend(h.said.as_ref().map(|(at, what)| Row("Said", format!("{what}, at {at:.1} s"))));
        out.extend(h.late.as_ref().map(|(at, what)| Row("Late frame", format!("{what}, at {at:.1} s"))));
        out.extend(waits.filter(|_| h.waits.is_some_and(|w| secs(w) > WAITS)).map(|w| Row("Waits for", w)));
        if out.len() > from {
            out.insert(from, Head("NOW"));
        }
    }
    /// What one does.
    fn does(&self, f: &Flown, out: &mut Vec<ui::DevLine>) {
        let speed = |v: f64| format!("{v:.1} m/s, {:.0} km/h", v * 3.6);
        if let Some(open) = self.open {
            out.extend([Head("A SCREEN OPEN"), Row("Which", crate::resume::shown_named(open))]);
        }
        match (&f.ship, f.seated, f.walks) {
            (Some(p), true, _) => jumper(f, p, out),
            (_, _, walks) => {
                out.push(Head(if walks { "ON FOOT" } else { "FREE FLIGHT" }));
                out.push(Row("Speed", speed(self.speed)));
                if walks {
                    out.push(Row("Seen from", format!("{:?}", f.walking.view).to_lowercase()));
                    out.extend(use_key(f).map(|(key, does)| Row("Key", format!("{key}: {does}"))));
                }
                out.extend(self.looks.met.under.map(|g| Row(if walks { "Stands on" } else { "Under it" }, ground_said(&g))));
                out.extend(self.looks.met.looks.map(|(far, g, [lat, lon])| Row("Looks at", format!("{}, {}, at {lat:.5} {lon:.5}", metres(far), ground_said(&g)))));
            }
        }
    }
    /// The world, its clock, its light, its gate.
    fn world(&self, f: &Flown, (here, gate): ([f64; 2], [f64; 2]), out: &mut Vec<ui::DevLine>) {
        let facts = &f.over.place().mapped.facts;
        let hour = &f.over.light.hour;
        let day = day_ms(facts.env.day.minutes);
        let lasts = day_words(f.pace().speed(day), day).map_or(String::new(), |d| format!(", a day in {d}"));
        out.push(Row("Clock", format!("hour {:.2} at the gate{lasts}", hour.heavens.hour)));
        let sun = hour.sun.at[1].clamp(-1.0, 1.0).asin().to_degrees();
        let weather = hour.weather.as_ref().map_or(String::new(), |w| format!(", {}", format!("{:?}", w.kind).to_lowercase()));
        out.push(Row("Light", format!("sun {:.0}\u{b0} {}{weather}", sun.abs(), if sun < 0.0 { "under" } else { "up" })));
        let sea = f.over.under.sea().map_or(String::new(), |s| format!(", {} over the sea", metres(f.at.y - s)));
        out.push(Row("Height", format!("{}{sea}", metres(f.high()))));
        if facts.which.body == Body::Gate {
            let [a, b] = [here, gate].map(|p| p.map(f64::to_radians));
            let cos = a[0].sin() * b[0].sin() + a[0].cos() * b[0].cos() * (a[1] - b[1]).cos();
            let far = metres(cos.clamp(-1.0, 1.0).acos() * f.over.radius());
            out.push(Row("The gate", gate_is(f).map_or(far.clone(), |is| format!("{far}, {is}"))));
        }
        let facing = crate::whereabouts::heading(f, &f.at);
        let tall = f.at.pitch.to_degrees();
        let wide = 2.0 * f64::from(f.wide()).atan().to_degrees();
        out.push(Row("Facing", format!("{facing:.0}\u{b0}, {:.0}\u{b0} {}, {wide:.0}\u{b0} wide", tall.abs(), if tall > 0.0 { "down" } else { "up" })));
    }
}

/// At the jumper's controls, or in another of its seats.
fn jumper(f: &Flown, p: &crate::piloting::Piloting, out: &mut Vec<ui::DevLine>) {
    let b = &p.flying.ship;
    let fast = (b.v[0] * b.v[0] + b.v[1] * b.v[1] + b.v[2] * b.v[2]).sqrt();
    out.push(Head(if p.flying.aloft.is_some() { "THE JUMPER, IN SPACE" } else { "THE JUMPER" }));
    out.extend(seat(f).map(|s| Row("Sat in", s)));
    out.push(Row("Power", if f.power.on { "on" } else { "off" }.into()));
    out.push(Row("Engine", format!("{}, {}", if b.on { "on" } else { "off" }, if b.flies { "flight" } else { "hover" })));
    out.push(Row("Speed", format!("{fast:.1} m/s, {:.0} km/h", fast * 3.6)));
    out.push(Row("Throttle", format!("{:.0} %", b.drive * 100.0)));
    out.push(Row("Radar", p.high.map_or("none".into(), |h| metres(h.max(0.0)))));
    let g = f.moment.frame.u_groundLight;
    out.push(Row("Land's light", format!("{:.2}, a display's pane {:.1} times as dark over it", g.y, crate::hud::over_land([g.x, g.y, g.z]))));
}

// What a driven copy is told of the same things (`driven::round`), in a build that has it: the panel's always has.
#[cfg(feature = "driven")]
mod said {
    use crate::driven::{over, round};
    use crate::flown::Flown;
    pub fn waits(f: &Flown) -> Option<String> {
        over::waits(f).filter(|_| !f.trip.going())
    }
    pub fn use_key(f: &Flown) -> Option<(String, String)> {
        round::use_key(f).map(|(key, does, off)| (key, does + &off.map_or(String::new(), |m| format!(", {m:.1} m"))))
    }
    pub fn gate_is(f: &Flown) -> Option<String> {
        round::gate(f)
    }
    pub fn seat(f: &Flown) -> Option<String> {
        let k = f.boarding.as_ref()?.sitting.as_ref()?.place;
        (k != sim::seated::pilot()).then(|| round::seat(k))
    }
}
#[cfg(not(feature = "driven"))]
mod said {
    use crate::flown::Flown;
    pub fn waits(_: &Flown) -> Option<String> {
        None
    }
    pub fn use_key(_: &Flown) -> Option<(String, String)> {
        None
    }
    pub fn gate_is(_: &Flown) -> Option<String> {
        None
    }
    pub fn seat(_: &Flown) -> Option<String> {
        None
    }
}
use said::{gate_is, seat, use_key, waits};
