//! Pointing at the land with the cursor out, in flight (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, step 7; the mockup's
//! `meets` and its cursor): how far what it is on is, what covers it, how high it is; a click marks it as one's own. Where the glass's way meets the ground is looked for by a job
//! off the frame's thread, on the land's true heights: told a frame or two after the cursor went there. No frame waits, nor asks for memory.
use core::fmt::Write;
use std::sync::Arc;

use base::jobs::{At, Hand as Job, Need, Pool, Wanted};
use world::numbers::covers::Cover;
use world::worlds::Placed;

use super::hand::{Hand, Look, P2, Say};
use super::heights::Reads;
use super::small::V3;
use super::under::{distance_on, tall};
use crate::hud_land::cover_name;
use crate::hud_painter::{PALE, WHITE, Words};
use crate::hud_places::Here;

/// No farther than so far, m; no more steps than so many.
pub const FAR: f64 = 120_000.0;
pub const STEPS: usize = 400;
/// The same for who stands on the ground and looks level: nearly along it, half of so little as his eyes are high at each.
pub const STEPS_ON_FOOT: usize = 3000;
/// Its whole map's land is what is read so high over it, m: near it the ground itself.
const COARSE: f64 = 1_500.0;

/// Where the way met the ground: the way out from the planet's middle there, how high it is over the gate's ground, how far from the eye, m; what covers it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Met {
    pub way: V3,
    pub high: f64,
    pub far: f64,
    cover: Cover,
    sea: bool,
    wet: bool,
}
impl Met {
    fn covered(&self) -> &'static str {
        match (self.sea, self.wet) {
            (true, _) => "Sea",
            (_, true) => "Water",
            _ => cover_name(self.cover),
        }
    }
    /// What is there, in small letters, as a mark's fact is written.
    pub fn fact(&self) -> Words {
        small(self.covered())
    }
}
/// A name in small letters.
pub fn small(name: &str) -> Words {
    let mut w = Words::default();
    for c in name.chars() {
        let _ = w.write_char(c.to_ascii_lowercase());
    }
    w
}

/// A way looked along: from the eye (m from the planet's middle), a unit way.
pub type Ray = (V3, V3);
struct Room {
    reads: Reads,
    ask: Option<(Arc<Placed>, Ray)>,
    met: Option<Met>,
}
pub struct Point {
    job: Job<Room>,
    asked: bool,
    wanted: Option<Ray>,
    pub met: Option<Met>,
}
impl Default for Point {
    fn default() -> Point {
        Point { job: Job::new(Room { reads: Reads::default(), ask: None, met: None }, look), asked: false, wanted: None, met: None }
    }
}
impl Point {
    /// Whether it is on the land: the cursor there (window px), through the glass.
    pub fn at(&mut self, w: Option<P2>, n: &Here<'_>) {
        let g = n.glass;
        self.wanted = w.filter(|w| g.seen(*w)).map(|w| {
            let l = g.lens;
            let [x, y, z] = l.at(w);
            let e = [x, y, -z];
            let chart: V3 = core::array::from_fn(|c| (0..3).map(|k| l.axes[k][c] * e[k]).sum());
            let f = n.from.chart.frame(n.from.at.up);
            let way: V3 = core::array::from_fn(|c| (0..3).map(|k| f[k][c] * chart[k]).sum());
            let long = length(way);
            (n.from.at.up.map(|v| v * (n.from.radius + n.from.at.y)), way.map(|v| v / long))
        });
        if self.wanted.is_none() {
            self.met = None;
        }
    }
    /// A frame: what was met taken, the next asked for.
    pub fn beat(&mut self, pool: &Pool, place: &Arc<Placed>) {
        if self.asked {
            match self.job.take(|room| room.met) {
                At::Working => return,
                At::Done(met) => self.met = met.filter(|_| self.wanted.is_some()),
                At::Free | At::Failed => self.met = None,
            }
            self.asked = false;
        }
        if let Some(ray) = self.wanted {
            let place = place.clone();
            self.asked = self.job.ask(pool, Need::Ahead, move |room| (room.ask, room.met) = (Some((place, ray)), None));
        }
    }
    /// Its ring on the land where the cursor is, how far that is, what covers it and how high it is.
    pub fn lay(&self, h: &mut Hand<'_>, [x, y]: P2, sea: f64) {
        let Some(m) = &self.met else { return };
        let ring: [P2; 24] = core::array::from_fn(|k| {
            let (s, c) = (k as f64 / 24.0 * core::f64::consts::TAU).sin_cos();
            [x + 13.0 * c, y + 13.0 * 0.42 * s]
        });
        h.round(&ring, &Look::of(WHITE, 1.4).op(0.9));
        h.ring([x, y], 1.5, &Look::of(WHITE, 0.0), 1.0);
        let mut far = Words::default();
        distance_on(m.far, &mut far);
        h.word([x + 22.0, y + 1.0], far.as_str(), &Say::of(13.0, WHITE));
        let mut w = m.fact();
        if !m.sea {
            let _ = write!(w, " · ");
            tall(m.high - sea, &mut w);
        }
        h.word([x + 22.0, y + 15.0], w.as_str(), &Say::of(11.0, PALE));
    }
}

fn length(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}
/// The job: along the way in steps of about half as far as the ground is, till it is under it; then the place between the last two.
fn look(r: &mut Room, wanted: &Wanted<'_>) {
    let Some((place, ray)) = r.ask.take() else { return };
    r.met = met_along(&mut r.reads, &place, ray, (wanted, STEPS)).map(|(far, way, g)| Met { way, high: g.bed + g.water.max(0.0), far, cover: g.cover, sea: g.sea, wet: g.water > 0.0 });
}
/// Where a way looked along meets the ground: how far, the way there from the planet's middle, what is there. None: nowhere so near, or not to be read.
pub fn met_along(reads: &mut Reads, place: &Placed, (eye, way): Ray, (wanted, steps): (&Wanted<'_>, usize)) -> Option<(f64, V3, world::worlds::Here)> {
    let radius = place.globe.radius;
    let at = |t: f64| -> (V3, f64) {
        let p: V3 = core::array::from_fn(|k| eye[k] + way[k] * t);
        let l = length(p);
        (p.map(|v| v / l), l - radius)
    };
    let mut over = |t: f64| -> Option<f64> {
        let (d, high) = at(t);
        let coarse = high - place.high(d) - place.globe.land[0];
        if coarse > COARSE { Some(coarse - 0.5 * COARSE) } else { reads.at(place, d).map(|h| high - h.0) }
    };
    let t = met(&mut over, (&|| wanted.still(), steps))?;
    let (d, _) = at(t);
    reads.here(place, d).map(|g| (t, d, g))
}
/// How far along a way the ground is met, `over` how high the way is over it there; none: it is not, or it cannot be read.
fn met(over: &mut dyn FnMut(f64) -> Option<f64>, (still, steps): (&dyn Fn() -> bool, usize)) -> Option<f64> {
    let (mut was, mut t) = (0.0, 2.0);
    for _ in 0..steps {
        if t > FAR || !still() {
            return None;
        }
        let o = over(t)?;
        if o < 0.0 {
            let (mut a, mut b) = (was, t);
            for _ in 0..12 {
                let m = 0.5 * (a + b);
                if over(m)? < 0.0 { b = m } else { a = m }
            }
            return Some(b);
        }
        was = t;
        t += (0.45 * o).max(1.0 + 0.002 * t);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From a man's eyes, nearly level, the land is met some kilometres off.
    #[test]
    fn a_level_look_meets_the_land_far_off() {
        let level = |t: f64| Some(1.7 - 0.0004 * t);
        let t = met(&mut { level }, (&|| true, STEPS_ON_FOOT)).expect("met");
        assert!((t - 4_250.0).abs() < 2.0, "{t}");
    }
    /// A way that goes down meets flat land where it should; one over it goes on; a hill between is met first.
    #[test]
    fn the_land_is_met_where_the_way_goes() {
        let flat = |t: f64| Some(500.0 - 0.1 * t);
        let t = met(&mut { flat }, (&|| true, STEPS)).expect("met");
        assert!((t - 5_000.0).abs() < 2.0, "{t}");
        assert!(met(&mut |_| Some(300.0), (&|| true, STEPS)).is_none());
        let hill = |t: f64| Some(500.0 - 0.1 * t - 400.0 * (-((t - 2_500.0) / 400.0f64).powi(2)).exp());
        let t = met(&mut { hill }, (&|| true, STEPS)).expect("met");
        assert!(t < 2_600.0, "{t}");
        assert!(met(&mut { flat }, (&|| false, STEPS)).is_none(), "not wanted any more");
        assert_eq!(small("Taiga").as_str(), "taiga");
    }
}
