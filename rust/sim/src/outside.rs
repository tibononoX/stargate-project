//! The view from outside the jumper as it flies (docs/rust-plan/16-flying-better/03-the-outside-camera.md): how far off it is, by its mode and by how much
//! its speed widens it (`felt`); which way it leans, to show where one goes; over its feet as it sets down. Beside the web game's following (`views`), which
//! stays as it is: this only tells it how far and how much more turned. Pure.
use base::sums::{atan2, length, tan};

use crate::felt::Mode;
use crate::ship::V3;

/// How far off the wheel sets it, m: the nearest, the farthest; how many times farther a notch; at first.
pub const WHEEL: [f64; 2] = [12.0, 90.0];
const NOTCH: f64 = 1.15;
pub const FAR: f64 = 22.0;
/// So many times as far hovering; how soon that is there as its mode changes, s.
const HOVERS: f64 = 0.7;
const MODE_TIME: f64 = 1.5;
/// So many times as much wider with its speed as from the seat (`Feeling::half_wider`): there the land close by says it, here only the view.
pub const WIDER: f64 = 2.0;
/// It leans to the way it goes so far at the most, from its first speed on, whole at the second, m/s; and towards where the stick asks to turn; radians.
const LEANS: f64 = 8.0 * RAD;
const LEANS_FROM: [f64; 2] = [20.0, 45.0];
const TURNS: f64 = 4.0 * RAD;
/// Going down it looks down by so much of how steeply, so far at the most, radians.
const DOWN: [f64; 2] = [0.4, 10.0 * RAD];
/// Hovering lower than this, m, it rises over the jumper to look at its feet, so far down, radians.
const LANDS: [f64; 2] = [15.0, 3.0];
const OVER_FEET: f64 = 26.0 * RAD;
const LEAN_TIME: f64 = 0.7;
const RAD: f64 = core::f64::consts::PI / 180.0;

/// So many notches of the wheel farther (away from one: nearer).
pub fn wheeled(far: f64, notches: f64) -> f64 {
    (far * base::sums::power(NOTCH, notches)).clamp(WHEEL[0], WHEEL[1])
}

/// How the jumper goes: its mode; how it goes in its own frame (to port, up, ahead), m/s, and how fast it sinks;
/// what the stick asks of its turning (to port, up), -1 to 1; how high it is over what is under it, m, where that is known.
#[derive(Clone, Copy, Debug)]
pub struct Going {
    pub mode: Mode,
    pub v: V3,
    pub sinks: f64,
    pub asks: [f64; 2],
    pub high: Option<f64>,
}
/// Eased on a spring damped just enough: where it is, its speed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Eased([f64; 2]);
impl Eased {
    fn to(&mut self, to: f64, time: f64, dt: f64) -> f64 {
        let [x, v] = self.0;
        let wn = 4.0 / time;
        let steps = (dt * 120.0).ceil().clamp(1.0, 12.0);
        let h = dt / steps;
        self.0 = (0..steps as u32).fold([x, v], |[x, v], _| {
            let v = v + (wn * wn * (to - x) - 2.0 * wn * v) * h;
            [x + v * h, v]
        });
        self.0[0]
    }
}
/// What it keeps from beat to beat.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outside {
    begun: bool,
    times: Eased,
    leans: [Eased; 2],
}
/// How it is now: how far off, m; how much farther round the jumper's up (to port) and down it looks, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub far: f64,
    pub turn: [f64; 2],
}
impl Outside {
    /// A beat on, `dt` s: `far`, what the wheel set; half the view's own width and how much wider it is now, radians; `comfort`, how much
    /// the view moves with it, 0 to 1.
    pub fn step(&mut self, g: &Going, far: f64, [half, wider]: [f64; 2], comfort: f64, dt: f64) -> Seen {
        let c = comfort.clamp(0.0, 1.0);
        let times = if g.mode == Mode::Hover { HOVERS } else { 1.0 };
        let speed = length(g.v);
        let share = ((speed - LEANS_FROM[0]) / (LEANS_FROM[1] - LEANS_FROM[0])).clamp(0.0, 1.0);
        let within = |v: f64, most: f64| v.clamp(-most, most);
        let (round, down) = (atan2(g.v[0], g.v[2]), atan2(-g.v[1], g.v[2].hypot(g.v[0])));
        let steep = atan2(g.sinks.max(0.0), (speed * speed - g.sinks * g.sinks).max(0.0).sqrt()) * share;
        let feet = match g.high {
            Some(h) if g.mode == Mode::Hover => OVER_FEET * ((LANDS[0] - h) / (LANDS[0] - LANDS[1])).clamp(0.0, 1.0),
            _ => 0.0,
        };
        let turn = [c * (within(round, LEANS) * share + g.asks[0] * TURNS), c * (within(down, LEANS) * share - g.asks[1] * TURNS + (DOWN[0] * steep).min(DOWN[1])) + feet];
        if !self.begun {
            (self.begun, self.times) = (true, Eased([times, 0.0]));
            self.leans = turn.map(|t| Eased([t, 0.0]));
        }
        let times = self.times.to(times, MODE_TIME, dt);
        let turn = [self.leans[0].to(turn[0], LEAN_TIME, dt), self.leans[1].to(turn[1], LEAN_TIME, dt)];
        // (Nearer as it widens, so that the jumper is as large on the window.)
        Seen { far: far * times * tan(half) / tan(half + wider), turn }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: f64 = 0.8;
    /// As it comes to be, going so, its view so much wider.
    fn rests(g: &Going, wider: f64, comfort: f64) -> Seen {
        let mut o = Outside::default();
        o.step(&Going { mode: Mode::Hover, v: [0.0; 3], sinks: 0.0, asks: [0.0; 2], high: None }, FAR, [HALF, 0.0], comfort, 0.01);
        (0..600).map(|_| o.step(g, FAR, [HALF, wider], comfort, 1.0 / 60.0)).last().unwrap_or(Seen { far: 0.0, turn: [0.0; 2] })
    }
    fn ahead(mode: Mode, speed: f64) -> Going {
        Going { mode, v: [0.0, 0.0, speed], sinks: 0.0, asks: [0.0; 2], high: None }
    }
    /// Nearer hovering than in flight; the jumper is as large on the window however much wider its speed makes the view.
    #[test]
    fn the_jumper_keeps_its_size() {
        let hover = rests(&ahead(Mode::Hover, 0.0), 0.0, 1.0);
        assert!((hover.far - HOVERS * FAR).abs() < 1e-6);
        let size = |wider: f64| 1.0 / (rests(&ahead(Mode::Flight, 1000.0), wider, 1.0).far * tan(HALF + wider));
        assert!((size(3.0 * RAD) / size(0.0) - 1.0).abs() < 1e-6 && (size(5.0 * RAD) * FAR * tan(HALF) - 1.0).abs() < 1e-6);
        let still = rests(&ahead(Mode::Flight, 1000.0), 0.0, 0.0);
        assert!((still.far - FAR).abs() < 1e-6 && still.turn == [0.0; 2], "at no comfort asked for, still: {still:?}");
    }
    /// It leans to where the jumper goes, and before it, to where the stick asks; never far; looks down as it comes down, and at its feet as it lands.
    #[test]
    fn it_looks_where_one_goes() {
        let slides = rests(&Going { v: [100.0, 0.0, 100.0], ..ahead(Mode::Flight, 140.0) }, 0.0, 1.0);
        assert!((slides.turn[0] - LEANS).abs() < 1e-6 && slides.turn[1].abs() < 1e-6, "{slides:?}");
        let asked = rests(&Going { asks: [-1.0, 0.0], ..ahead(Mode::Flight, 100.0) }, 0.0, 1.0);
        assert!((asked.turn[0] + TURNS).abs() < 1e-6);
        let dives = rests(&Going { sinks: 100.0, ..ahead(Mode::Flight, 140.0) }, 0.0, 1.0);
        assert!(dives.turn[1] > 0.9 * DOWN[1] && dives.turn[1] <= DOWN[1] + 1e-9, "{dives:?}");
        let lands = |high: f64| rests(&Going { high: Some(high), ..ahead(Mode::Hover, 0.0) }, 0.0, 0.0).turn[1];
        assert!(lands(40.0).abs() < 1e-9 && lands(9.0) > 10.0 * RAD && (lands(1.0) - OVER_FEET).abs() < 1e-6);
    }
    /// The wheel keeps to its two ends, and back to where it was by as many notches.
    #[test]
    fn the_wheel_goes_from_near_to_far() {
        assert!((wheeled(wheeled(FAR, 3.0), -3.0) - FAR).abs() < 1e-9);
        assert_eq!([wheeled(FAR, 90.0), wheeled(FAR, -90.0)], [WHEEL[1], WHEEL[0]]);
    }
}
