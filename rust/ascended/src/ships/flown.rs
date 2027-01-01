//! How a ship goes, flown on paper by the game's own rules (`sim::ship::flown`) over flat ground: how long it takes to a speed, how far to a stop.
use base::jobs::{Asked, Need, Pool, State};
use sim::craft::Craft;
use sim::ship::{Ask, Body, Flight, World, flown};

/// A beat of it, s; so long at the most to come to its speed and to stop, s; how high it flies in each mode, m, low down.
const DT: f64 = 1.0 / 120.0;
const MOST: f64 = 240.0;
const HIGH: [f64; 2] = [8.0, 30.0];
/// Its full speed: so much of its most.
const FULL: f64 = 0.95;

/// In flight mode: how hard it speeds up at the most, m/s²; to 100 m/s (none: it never comes to it) and to its full speed, s; how hard it slows at the most; to a stop,
/// s and m. Hovering, to its full speed, s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goes {
    pub hardest: f64,
    pub hundred: Option<f64>,
    pub full: f64,
    pub slows: f64,
    pub stops: [f64; 2],
    pub hover: f64,
}
/// One run at full throttle and then none: its speeds, how hard, where.
struct Run {
    speeds: Vec<f64>,
    hardest: f64,
    slows: f64,
    stops: [f64; 2],
}
fn run(of: Craft, f: &Flight, flies: bool) -> Run {
    let ground = |_: f64, _: f64| 0.0;
    let world = World::plain(9.81, &ground);
    let up = HIGH[usize::from(flies)];
    let mut b = Body { asleep: false, touching: false, drive: 1.0, ..Body::parked_as(of, [0.0, up, 0.0], 0.0) }.running(true).flight_mode(flies);
    b.pods.at = f64::from(u8::from(flies));
    // (Left to stop, and not lifted off the ground: a ship with a least speed is told as if it had none.)
    let f = Flight { avoids: false, least: 0.0, ..*f };
    let (full, none) = (Ask { throttle: 1.0, ..Ask::default() }, Ask::default());
    let mut r = Run { speeds: Vec::new(), hardest: 0.0, slows: 0.0, stops: [0.0; 2] };
    let mut held = 0;
    while r.speeds.len() < (MOST / DT) as usize && held < 240 {
        let was = b.v[2];
        b = flown(&b, &full, &world, DT, &f);
        r.hardest = r.hardest.max((b.v[2] - was) / DT);
        held = if b.v[2] - was < 1e-4 && was > 1.0 { held + 1 } else { 0 };
        r.speeds.push(b.v[2]);
    }
    let from = b.at[2];
    while b.v[2] > 0.5 && r.stops[0] < MOST {
        let was = b.v[2];
        b = flown(&b, &none, &world, DT, &f);
        r.slows = r.slows.max((was - b.v[2]) / DT);
        r.stops = [r.stops[0] + DT, b.at[2] - from];
    }
    r
}
/// So it goes by these numbers.
pub fn goes(of: Craft, f: &Flight) -> Goes {
    let [hover, fly] = [false, true].map(|flies| run(of, f, flies));
    let to = |r: &Run, speed: f64| r.speeds.iter().position(|v| *v >= speed).map(|k| (k + 1) as f64 * DT);
    let full = |r: &Run| to(r, FULL * r.speeds.last().copied().unwrap_or(0.0)).unwrap_or(0.0);
    Goes { hardest: fly.hardest, hundred: to(&fly, 100.0), full: full(&fly), slows: fly.slows, stops: fly.stops, hover: full(&hover) }
}

/// It worked out beside the window, once for each of a ship's numbers.
#[derive(Default)]
pub struct Flying {
    of: Option<(Craft, Flight)>,
    asked: Option<Asked<Goes>>,
    pub goes: Option<Goes>,
}
impl Flying {
    pub fn beat(&mut self, of: Craft, f: &Flight, pool: &Pool) {
        if self.of != Some((of, *f)) {
            // (By other numbers of the same ship: as it went, till it is flown again.)
            let (f, goes_still) = (*f, self.goes.filter(|_| self.of.is_some_and(|o| o.0 == of)));
            *self = Flying { of: Some((of, f)), asked: Some(pool.ask(Need::Ahead, move |_| goes(of, &f))), goes: goes_still };
        }
        if let Some(State::Done(g)) = self.asked.as_mut().map(Asked::take) {
            (self.goes, self.asked) = (Some(g), None);
        }
    }
}
