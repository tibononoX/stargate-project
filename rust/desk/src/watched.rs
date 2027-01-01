//! What the developer's panel tells (F3, in a development build alone; docs/systems/screens.md, "The developer's panel"): made for whoever looks at a frame of
//! a recorded run later (the owner, 2026-12-24: "more contextual stuff for debugging purposes, when I'll record runs myself"). From the bottom up: where the
//! eye is, in a spot that is typed back (`spot`), the run's log and its second, the build; the frames; the world and its light; what one does; and at its
//! top, over the rest so that nothing under it moves, what has just happened.
use sim::clock::{day_ms, day_words};
use ui::DevLine::{Graph, Head, On, Row};
use world::other_world::Body;

use crate::flown::Flown;

pub mod doing;
mod ground;
use ground::{Looks, metres};

/// What the developer's panel is told apart from where one is: the frames' figures (the window's, every half second), how fast one goes.
#[derive(Default)]
pub struct Watch {
    pub frames: Vec<ui::DevLine>,
    /// What came up of late, told till it is old (`Happened`), and the player's marks in the run's log.
    happened: Happened,
    /// What is told of the ground under the feet and where one looks, asked off the frame's thread.
    pub looks: Looks,
    /// The program's build, and the run's log, as the panel names them.
    pub build: crate::built::Built,
    pub run: Option<(String, web_time::Instant)>,
    /// What screen is open over the game.
    pub open: Option<ui::Shown>,
    /// Where one was, m from the planet's middle, and when; how fast one went since, m/s.
    was: Option<([f64; 3], web_time::Instant)>,
    speed: f64,
    /// Its buttons that are on.
    pub lit: Vec<ui::Do>,
    /// In space, the nearest body by its number, and what it is called (asked for as it changes alone).
    near: Option<(u32, String)>,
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
        self.frames.clear();
        let flat = 1000.0 / 60.0;
        self.frames.push(Graph("Frames", format!("{frames:.0} a second, longest {:.1} ms", longest.as_secs_f64() * 1000.0), self.frame_ms.clone(), flat));
        self.frames.push(Row("Picture", format!("{w} x {h}")));
        let held = self.memory.held(card);
        let gb = |b: u64| b as f64 / (1u64 << 30) as f64;
        if let Some(ram) = held.ram {
            kept(&mut self.ram_gb, gb(ram[0]), TOLD_KEPT);
            self.frames.push(Graph("RAM", crate::memory::told(ram), self.ram_gb.clone(), 0.0));
        }
        if let Some(vram) = held.vram {
            kept(&mut self.vram_gb, gb(vram[0]), TOLD_KEPT);
            self.frames.push(Graph("VRAM", crate::memory::told(vram), self.vram_gb.clone(), 0.0));
        }
        if let Some(p) = passes.filter(|p| !p.is_empty()) {
            let all = p.iter().map(|p| p.1).sum::<f64>();
            kept(&mut self.card_ms, all, TOLD_KEPT);
            self.frames.push(Graph("Card's frame", format!("{all:.2} ms"), self.card_ms.clone(), flat));
            let mut most = p.to_vec();
            most.sort_by(|a, b| b.1.total_cmp(&a.1));
            self.frames.extend(most.into_iter().take(PARTS).map(|(name, ms)| Row(name, format!("{ms:.2} ms"))));
        }
        // (The processor's, a frame's mean: its work, what waits on the screen apart; then its parts that took most.)
        if self.cpu_frames > 0 {
            let n = f64::from(self.cpu_frames) * 1e6;
            let waits: f64 = self.cpu.iter().filter(|c| crate::telemetry::waits(c.0)).map(|c| c.1 as f64 / n).sum();
            let work: f64 = self.cpu.iter().map(|c| crate::telemetry::works(c.0) as f64 * c.1 as f64 / n).sum();
            self.frames.push(Graph("CPU's frame", format!("{work:.2} ms, then waits {waits:.2}"), self.work_ms.clone(), flat));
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

/// A frame's longest stretch that holds no other known one: what is told of a late frame.
fn longest(spans: &[base::profile::Span]) -> &'static str {
    let frame = || spans.iter().filter(|s| s.lane == base::profile::Lane::Frame && s.name != "drawn");
    frame().max_by_key(|s| s.took).map_or("nothing of the frame's own", |s| s.name)
}
fn secs(since: web_time::Instant) -> f64 {
    since.elapsed().as_secs_f64()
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
        out.extend(self.lit.iter().map(|d| On(*d)));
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
        let waits = doing::waits(f).filter(|_| !f.trip.going());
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
            (Some(p), true, _) => ship(f, p, out),
            (_, _, walks) => {
                out.push(Head(if walks { "ON FOOT" } else { "FREE FLIGHT" }));
                out.push(Row("Speed", speed(self.speed)));
                if walks {
                    out.push(Row("Seen from", format!("{:?}", f.walking.view).to_lowercase()));
                    out.extend(doing::use_key(f).map(|(key, does, off)| Row("Key", format!("{key}: {does}{}", off.map_or(String::new(), |m| format!(", {m:.1} m"))))));
                }
                self.looks.told(walks, out);
            }
        }
    }
    /// The world, its clock, its light, its gate; out in space, the nearest body in their place.
    fn world(&mut self, f: &Flown, (here, gate): ([f64; 2], [f64; 2]), out: &mut Vec<ui::DevLine>) {
        let facts = &f.over.place().mapped.facts;
        let hour = &f.over.light.hour;
        let (day, gated) = (day_ms(facts.env.day.minutes), facts.which.body == Body::Gate);
        let lasts = day_words(f.pace().speed(day), day).map_or(String::new(), |d| format!("a day in {d}"));
        let at = if gated { format!("{} at the gate", clock(hour.heavens.hour)) } else { String::new() };
        out.push(Row("Clock", [at, lasts].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ")));
        if in_space(f) {
            out.extend(self.nearest(f).map(|(name, over)| Row("Nearest", format!("{name}, {} over it", metres(over)))));
        } else {
            let sun = hour.sun.at[1].clamp(-1.0, 1.0).asin().to_degrees();
            out.push(Row("Light", format!("sun {:.0}\u{b0} {}, {}", sun.abs(), if sun < 0.0 { "under" } else { "up" }, hour.weather.word())));
            let sea = f.over.under.sea().map_or(String::new(), |s| format!(", {} over the sea", metres(f.at.y - s)));
            out.push(Row("Height", format!("{}{sea}", metres(f.high()))));
            if gated {
                let [a, b] = [here, gate].map(|p| p.map(f64::to_radians));
                let cos = a[0].sin() * b[0].sin() + a[0].cos() * b[0].cos() * (a[1] - b[1]).cos();
                let far = metres(cos.clamp(-1.0, 1.0).acos() * f.over.radius());
                out.push(Row("The gate", doing::gate(f).map_or(far.clone(), |is| format!("{far}, {is}"))));
            }
        }
        if f.levels_tinted() {
            out.push(Row("Levels", "grey none, green 1, yellow 2, orange 3, red 4".into()));
        }
        let facing = crate::whereabouts::heading(f, &f.at);
        let tall = f.at.pitch.to_degrees();
        let wide = 2.0 * f64::from(f.wide()).atan().to_degrees();
        out.push(Row("Facing", format!("{facing:.0}\u{b0}, {:.0}\u{b0} {}, {wide:.0}\u{b0} wide", tall.abs(), if tall > 0.0 { "down" } else { "up" })));
    }
    /// The nearest body of the sky, by its own size, and how high one is over it, m.
    fn nearest(&mut self, f: &Flown) -> Option<(String, f64)> {
        let eye = crate::commands::skies::at_of(f);
        let over = |b: &sim::space::Body| (0..3).map(|k| (b.at[k] - eye[k]).powi(2)).sum::<f64>().sqrt() - b.radius;
        let b = crate::commands::skies::bodies(f).iter().filter(|b| b.id.is_some()).min_by(|a, b| (over(a) / a.radius).total_cmp(&(over(b) / b.radius)))?;
        if self.near.as_ref().is_none_or(|n| Some(n.0) != b.id) {
            self.near = Some((b.id?, f.called(b.id?)?));
        }
        Some((self.near.as_ref()?.1.clone(), over(b)))
    }
}

/// At a ship's controls, or in another of its seats.
fn ship(f: &Flown, p: &crate::piloting::Piloting, out: &mut Vec<ui::DevLine>) {
    let b = &p.flying.ship;
    let r = f.over.radius();
    let fast = p.speed(r);
    out.push(Head("FLYING"));
    out.push(Row("Ship", format!("{}{}", f.craft().spec().name, if p.flying.aloft.is_some() { ", in space" } else { "" })));
    let sat = f.boarding.as_ref().and_then(|b| b.sitting.as_ref()).map(|s| s.place).filter(|k| *k != sim::seated::pilot_of(f.craft()));
    out.extend(sat.map(|k| Row("Sat in", crate::commands::named::seat(f.craft(), k))));
    out.push(Row("Power", if f.power.on { "on" } else { "off" }.into()));
    out.push(Row("Engine", format!("{}, {}, wound up {:.0} %", if b.on { "on" } else { "off" }, if p.flying.aloft.is_some() { "space" } else if b.flies { "flight" } else if p.flying.orbits { "orbit" } else { "hover" }, b.drive * 100.0)));
    out.push(Row("Speed", format!("{fast:.1} m/s, {:.0} km/h", fast * 3.6)));
    out.push(Row("Throttle", format!("{:.0} %", f.controls.throttle() * 100.0)));
    out.extend(f.hud.modes.arriving.told(p, r).map(|t| Row("Goes to", t)));
    out.extend(f.hud.modes.arriving.on().map(|way| {
        let place = f.over.place();
        let [lat, lon] = world::other_world::lat_lon_on_planet(place.mapped.facts.seed, place.globe.to_map(way)).map(f64::to_degrees);
        Row("Its place", format!("{lat:.4},{lon:.4}"))
    }));
    out.extend(p.high.map(|h| Row("Radar", metres(h.max(0.0)))));
    out.push(Row("Land's light", format!("{:.2}", f.moment.frame.u_groundLight.y)));
}
/// A time of day as a clock tells it.
fn clock(hour: f64) -> String {
    let m = (hour.rem_euclid(24.0) * 60.0) as u32 % 1440;
    format!("{:02}:{:02}", m / 60, m % 60)
}
/// Whether one is out in space, from where no weather is met and no gate walked to.
fn in_space(f: &Flown) -> bool {
    f.is_out() || f.ship.as_ref().is_some_and(|p| f.seated && p.flying.aloft.is_some()) || f.high() > crate::whereabouts::FREE_IN_SPACE
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn an_hour_is_told_as_a_clock_does() {
        assert_eq!([0.12, 7.95, 23.9999, 24.0, -1.5].map(clock), ["00:07", "07:57", "23:59", "00:00", "22:30"]);
    }

    #[test]
    fn a_far_height_is_told_short() {
        assert_eq!([12.34, 15_368.0, 193_514_860.0, 4.2e9].map(metres), ["12.3 m", "15.37 km", "193 514 km", "4.20 million km"]);
    }
}
