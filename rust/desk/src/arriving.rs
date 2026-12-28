//! How soon the jumper is there, and how much of the most it may go it goes (docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md): for the
//! first tab's bar, the second's time, the mark of the place gone to. The time is worked out four times a second by the flight's own rules
//! (`sim::arrive`), counted down between.
use core::fmt::Write;

use sim::arrive::{OVER_PLACE, Route, Rules, To, time_left};
use sim::felt::Mode;
use sim::ship::{V3, limits_of};
use sim::space::Which;

use crate::bringing::Bringing;
use crate::displays::go::Of;
use crate::hud_painter::Words;
use crate::hud_places::{Here, Places};
use crate::piloting::Piloting;

/// How often it is worked out, s; how much of what is then found is taken at once, the rest by and by; past so much of a difference, all of it.
const EVERY: f64 = 0.25;
const TAKES: f64 = 0.4;
const ANEW: f64 = 0.2;
/// With no target kept it is told for what one goes at: within so much of the way one goes, radians.
const HEADS: f64 = 0.12;

/// What is gone to: which, where it is from the planet's middle, its radius, m (0: a place of the ground).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aim {
    pub of: Of,
    pub at: V3,
    pub radius: f64,
}
/// How soon it is somewhere: by its speed alone (hovering); else as the flight's rules have it, for the one place it was worked out for.
#[derive(Clone, Copy, Debug)]
pub enum Soon {
    Closing,
    Told(Option<(V3, f64)>),
}
#[derive(Default)]
pub struct Arriving {
    of: Option<Of>,
    /// The target kept, if any: not only what one goes at.
    pub target: Option<Aim>,
    /// The hand that brings the jumper to it.
    pub bringing: Bringing,
    left: Option<f64>,
    wait: f64,
    last: Option<web_time::Instant>,
}
impl Arriving {
    /// How long it still is to the target kept, s: none with none, or where one would not come there.
    pub fn left(&self) -> Option<f64> {
        self.left.filter(|_| self.target.is_some())
    }
    /// Where it is gone to, for the developer: how far, how long still, how far its nose is off the way straight there (right, up, degrees), what it says of
    /// bringing itself in.
    pub fn told(&self, p: &Piloting, radius: f64) -> Option<String> {
        let t = self.target?;
        let [at, _] = p.from_middle(radius);
        let to = [0, 1, 2].map(|k| t.at[k] - at[k]);
        let [port, up, nose] = p.ways().map(|w| w[0] * to[0] + w[1] * to[1] + w[2] * to[2]);
        let off = [(-port).atan2(nose), up.atan2(port.hypot(nose))].map(f64::to_degrees);
        let left = self.left.map_or("no time told".into(), |l| format!("{l:.1} s still"));
        let says = self.bringing.says().map_or(String::new(), |lost| format!(", {}", if lost { "no way in" } else { "bringing itself in" }));
        Some(format!("{:?}, {:.4e} m over it, {left}, its nose {:.0}° left of the way there, {:.0}° under it{says}", t.of, base::sums::length(to) - t.radius, off[0], off[1]))
    }
    /// The way from the planet's middle to the place of its own land gone to: none for another body.
    pub fn on(&self) -> Option<V3> {
        let t = self.target.filter(|t| !matches!(t.of, Of::Body(_)))?;
        let far = base::sums::length(t.at);
        Some(t.at.map(|v| v / far))
    }
    /// Another world's frame: a place of the last one is no target there.
    pub fn over(&mut self) {
        self.target = self.target.filter(|t| matches!(t.of, Of::Body(_)));
    }
    /// A frame on, for the target kept, or with none for what one goes at (`came`: where a target come to was, let go); the throttle there is, the
    /// planet's radius.
    pub fn step(&mut self, (kept, came): (Option<Aim>, Option<V3>), h: &Here<'_>, p: &Piloting, now: (f64, f64)) -> Soon {
        // (Brought in, it goes on there though the list has let it go: near it, or its world the jumper's own by now.)
        let still = |t: &Aim| came == Some(t.at) || matches!(t.of, Of::Body(id) if p.bodies().first().is_some_and(|b| b.id == Some(id)));
        // (In that world's own frame, it is its middle.)
        let held = self.target.filter(|t| self.bringing.has_it() && still(t)).map(|t| match p.bodies().first() {
            Some(b) if b.id.is_some_and(|id| t.of == Of::Body(id)) => Aim { at: b.at, ..t },
            _ => t,
        });
        self.target = kept.or(held);
        let at = web_time::Instant::now();
        let dt = self.last.replace(at).map_or(0.0, |was| (at - was).as_secs_f64());
        let by = self.bringing.by();
        if p.mode().folded() && by.is_none() {
            (self.of, self.left) = (None, None);
            return Soon::Closing;
        }
        self.left = self.left.map(|l| (l - dt).max(0.0));
        self.wait -= dt;
        let aim = self.target.or_else(|| heads(h));
        let of = aim.map(|a| a.of);
        if of != self.of {
            (self.of, self.left, self.wait) = (of, None, 0.0);
        }
        let Some(aim) = aim else { return Soon::Told(None) };
        if self.wait <= 0.0 {
            self.wait = EVERY;
            self.left = match (self.left, p.left_to(&aim, (by.unwrap_or(now.0), now.1))) {
                (Some(was), Some(now)) if (was / now.max(1.0) - 1.0).abs() < ANEW => Some(was + TAKES * (now - was)),
                (_, now) => now,
            };
        }
        Soon::Told(self.left.map(|l| (aim.at, l)))
    }
}
/// What one goes at: the gate, or in space one of the sky's bodies marked, the nearest to the way one goes, or whose disc that way meets.
fn heads(h: &Here<'_>) -> Option<Aim> {
    let way = h.going?;
    let off = |a: &Aim| {
        let e = h.from.way(a.at);
        let (far, along) = (base::sums::length(e), e[0] * way[0] + e[1] * way[1] + e[2] * way[2]);
        (along / (far * base::sums::length(way)).max(1e-9)).clamp(-1.0, 1.0).acos() - (a.radius / far.max(1.0)).min(1.0).asin()
    };
    let gate = h.gate.map(|at| Aim { of: Of::Gate, at, radius: 0.0 });
    let bodies = h.bodies.iter().filter(|b| h.space && b.key != Which::Home).filter_map(|b| Some(Aim { of: Of::Body(b.id?), at: b.at, radius: b.radius }));
    gate.into_iter().chain(bodies).map(|a| (off(&a), a)).filter(|a| a.0 < HEADS).min_by(|a, b| a.0.total_cmp(&b.0)).map(|a| a.1)
}

/// What the tabs read of its speed: of the most it may go here at full throttle, how much it goes, how much the throttle asks and where the throttle's
/// notch is (0 to 1; none: hovering); what says that most: in space who holds it back, else that most itself; how long to the target kept, s;
/// how far up it is to where one of flight and space mode gives way to the other (1: there), and how high that is over the sea, m, near it.
#[derive(Clone, Copy, Debug, Default)]
pub struct Read {
    pub goes: Option<f64>,
    pub asks: Option<[f64; 2]>,
    pub most: Words,
    pub left: Option<f64>,
    pub climb: Option<[f64; 2]>,
    /// What it says of bringing itself in, in the mode's place (true: a warning).
    pub brings: Option<bool>,
    /// Nothing keeps it off the ground: its mode in amber.
    pub free: bool,
    /// Precision mode: that in the place of space mode's name.
    pub fine: bool,
    /// How much less of its height's figures there is, 0 to 1: just told over another world (`hud::Heights`).
    pub less: f32,
}
/// From how far up to there that is said, and to how far: the end of its bar.
const CLIMBS: f64 = 0.25;
pub const CLIMB: f64 = 1.25;
impl Read {
    pub fn of(p: &Piloting, (throttle, radius): (f64, f64), places: &Places, arriving: &Arriving) -> Read {
        let mut read = Read { fine: p.flying.fine, left: arriving.left(), brings: arriving.bringing.says(), ..Read::default() };
        if let Some(here) = p.here().filter(|_| p.mode() != Mode::Hover) {
            let top = sim::flying::tops(here, p.flying.ship.flight()).0.top.max(1.0);
            read.climb = Some([(p.flying.ship.at[1] - here.sea) / top, top]).filter(|c| (CLIMBS..CLIMB).contains(&c[0]));
        }
        let Some(m) = p.most() else { return read };
        read.goes = Some((p.speed(radius) / m.most.max(1.0)).clamp(0.0, 1.0));
        read.asks = m.least.map(|l| [throttle.clamp(0.0, 1.0), sim::binds::NOTCH].map(|t| l + t * (1.0 - l)));
        let _ = match m.by {
            // (Its own world as the others: held back by the one it nears, the name was gone as that one's frame took it.)
            Some(Which::Home) => read.most.write_str(places.name_of(places.me as u32)),
            Some(by) => read.most.write_str(p.bodies().iter().find(|b| b.key == by).and_then(|b| b.id).map_or("", |i| places.name_of(i))),
            None if m.most < 999.5 => write!(read.most, "{:.0} m/s", m.most),
            None => write!(read.most, "{:.1} km/s", m.most / 1000.0),
        };
        read
    }
}
/// The most it may go at full throttle, m/s; how much of that it goes at none (none: hovering, no throttle); in space who holds it back.
struct Most {
    most: f64,
    least: Option<f64>,
    by: Option<Which>,
}

impl Piloting {
    /// Its own ways, to port, up and ahead, in the land's frame.
    fn ways(&self) -> [V3; 3] {
        if let Some(a) = &self.flying.aloft {
            return sim::views::ways_in(a.q);
        }
        let f = self.chart.frame(self.up);
        sim::views::ways_in(self.flying.ship.q).map(|w| [0, 1, 2].map(|k| f[0][k] * w[0] + f[1][k] * w[1] + f[2][k] * w[2]))
    }
    /// Where it is from its planet's middle, and how it goes there, m/s, its drive's part with it, in the land's frame.
    pub fn from_middle(&self, radius: f64) -> [V3; 2] {
        if let Some((a, v)) = self.flying.aloft.zip(self.flying.goes(self.spin())) {
            return [a.p, v];
        }
        let (up, v, f) = (self.up, self.goes(radius), self.chart.frame(self.up));
        [up.map(|c| c * (radius + self.flying.ship.at[1])), [0, 1, 2].map(|k| f[0][k] * v[0] + f[1][k] * v[1] + f[2][k] * v[2])]
    }
    /// Where it goes for it: over a body, or a place of the ground.
    pub(crate) fn to(&self, aim: &Aim, rules: &Rules) -> Option<To> {
        if let Of::Body(id) = aim.of {
            let b = self.bodies().iter().find(|b| b.id == Some(id))?;
            return Some(To { on: b.key, at: b.at, from_middle: rules.over(b.key), ground: false });
        }
        Some(To { on: Which::Home, at: aim.at, from_middle: base::sums::length(aim.at) + OVER_PLACE, ground: true })
    }
    /// What the way to a place is gone down by, at so much throttle: over the land as high as it is under it and there.
    pub(crate) fn rules(&self, aim: &Aim, (throttle, radius): (f64, f64)) -> Option<Rules<'_>> {
        let here = self.here()?;
        let at = self.from_middle(radius)[0];
        let over = |p: V3| base::sums::length(p) - radius - here.sea;
        let there = if matches!(aim.of, Of::Body(_)) { 0.0 } else { over(aim.at) };
        Some(Rules::of(here, self.bodies(), throttle, self.flying.ship.flight()).over_land((at, self.high.map_or(0.0, |h| over(at) - h)), (aim.at, there)))
    }
    /// How long the way to a place still is, s, at so much throttle.
    pub(crate) fn left_to(&self, aim: &Aim, (throttle, radius): (f64, f64)) -> Option<f64> {
        let rules = self.rules(aim, (throttle, radius))?;
        let to = self.to(aim, &rules)?;
        let [at, v] = self.from_middle(radius);
        let route = Route::told(at, &to, &rules);
        time_left(&route, v, &rules)
    }
    /// What its throttle is set to as it goes into flight mode, so that it goes on as fast as it hovered: none for a ship that has a least speed there, nor in space.
    pub(crate) fn goes_on(&self) -> f64 {
        let b = &self.flying.ship;
        let none = b.flight().least > 0.0 || !b.flies || self.flying.aloft.is_some();
        let ahead = world::map::ways::dot(sim::drive::nose_of(b.q), b.v).max(0.0);
        self.most().filter(|_| !none).map_or(0.0, |m| (ahead / m.most.max(1.0)).min(1.0))
    }
    /// The most it may go here.
    fn most(&self) -> Option<Most> {
        // (In orbit mode it goes for no speed: none to tell.)
        if self.mode() == Mode::Orbit {
            return None;
        }
        if let Some((most, by)) = self.flying.space {
            return Some(Most { most, least: Some(0.0), by });
        }
        let here = self.here()?;
        let over = self.high.unwrap_or(self.flying.ship.at[1]);
        if !self.flying.ship.flies {
            return Some(Most { most: limits_of(self.flying.ship.flight(), over, 0.0).0.forward, least: None, by: None });
        }
        let [least, most] = Rules::of(here, self.bodies(), 1.0, self.flying.ship.flight()).level(over);
        let most = self.flying.helped.map_or(most, |m| m.max(most));
        Some(Most { most, least: Some((least / most.max(1.0)).min(1.0)), by: None })
    }
}
