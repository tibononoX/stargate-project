//! What stands near the eye outside the jumper, told to its way out (docs/rust-plan/16-flying-better/03-the-outside-camera.md, step 3): the trees, the rocks
//! and the gate about the two of them and where they go next (`hud_stands::around`, a share a frame), in the chart's frame, for `sim::clear`.
use forms::gate::layout::{BAND, RADIUS};
use sim::clear::{Clear, Solid};
use sim::ship::V3;
use world::moment::Chart;

use crate::hud_stands::{Form, Near, SHARES, Stands, around};

/// Lower than this over the ground, m, things may be in the way; past it nothing stands so high.
pub const LOW: f64 = 90.0;
/// As far round as the eye is off and so much more, m; along where it goes in so long, s; no farther than so far, m; so many of them at the most a share.
const MORE: f64 = 10.0;
const AHEAD: f64 = 0.65;
const REACH: f64 = 260.0;
const MOST: usize = 320;
/// How thick the gate's ring is, m; its DHD: how far it reaches round, how high, m.
pub(crate) const THICK: f64 = 0.7;
pub(crate) const DHD: [f64; 2] = [1.0, 1.4];

/// The things near, by share, and how far out the eye is.
#[derive(Default)]
pub struct Keeps {
    near: [Vec<Solid>; SHARES],
    all: Vec<Solid>,
    share: usize,
    chart: Option<Chart>,
    clear: Clear,
}
/// Where the jumper is and how it goes, m, m/s; how far off the eye is and how high it is over the ground, m.
#[derive(Clone, Copy, Debug)]
pub struct About {
    pub at: V3,
    pub v: V3,
    pub far: f64,
    pub high: f64,
}
impl About {
    /// Whether a thing may come between: near the way the two of them go, and not all of it lower than the eye may be.
    fn holds(&self, s: &Stands) -> bool {
        let (d, v) = ([s.at[0] - self.at[0], s.at[1] - self.at[2]], [self.v[0] * AHEAD, self.v[2] * AHEAD]);
        let along = ((d[0] * v[0] + d[1] * v[1]) / (v[0] * v[0] + v[1] * v[1]).max(1e-9)).clamp(0.0, 1.0);
        let off = (d[0] - along * v[0]).hypot(d[1] - along * v[1]);
        s.foot.is_finite() && off < self.far + MORE + s.form.reach() && s.foot + s.form.top() > self.at[1] + self.v[1].min(0.0) * AHEAD - self.far - MORE
    }
}
/// A thing as the eye's way meets it: a tree its trunk and its crown, a rock itself, what is built a post as wide as it reaches.
fn solids(s: &Stands, out: &mut Vec<Solid>) {
    let at = |y: f64| [s.at[0], s.foot + y, s.at[1]];
    match s.form {
        Form::Crown { low, high, wide, trunk } => {
            out.push(Solid::Stem { foot: at(0.0), high: low.max(0.0), wide: trunk });
            out.push(Solid::Crown { middle: at(0.5 * (low + high)), wide, high: 0.5 * (high - low) });
        }
        Form::Round { wide, high } => out.push(Solid::Crown { middle: at(0.0), wide, high }),
        Form::Block { half, high, .. } => out.push(Solid::Stem { foot: at(0.0), high, wide: half[0].hypot(half[1]) }),
    }
}
impl Keeps {
    /// A frame on: a share of what stands about them told anew; all of it let go past `LOW`. `gate`: how high its ring's middle and its DHD's foot are, on
    /// its own chart.
    pub fn told(&mut self, p: &world::worlds::Placed, chart: &Chart, forest: &crate::forest::Forest, a: &About, (gate, hull): (Option<(f64, Option<f64>)>, crate::stops::Hull<'_>)) {
        if self.chart.as_ref() != Some(chart) || a.high > LOW {
            self.near.iter_mut().for_each(Vec::clear);
            self.chart = Some(*chart);
        }
        self.all.clear();
        if a.high > LOW {
            return;
        }
        self.share = (self.share + 1) % SHARES;
        let near = Near::of(p, chart, [a.at[0], a.at[2]], ((a.far + MORE + AHEAD * a.v[0].hypot(a.v[2])).min(REACH), self.share));
        let list = &mut self.near[self.share];
        list.clear();
        if list.capacity() < MOST {
            list.reserve(MOST);
        }
        // (Not the gate's own room: it is told as it stands.)
        around(forest, ([f64::INFINITY; 2], false), &near, &mut |s| {
            if list.len() + 2 <= MOST && a.holds(&s) {
                solids(&s, list);
            }
        });
        let most = SHARES * MOST + 2 + hull.map_or(0, |h| h.0.posts.len());
        if self.all.capacity() < most {
            self.all.reserve(most);
        }
        self.near.iter().for_each(|l| self.all.extend_from_slice(l));
        if let Some((middle, dhd)) = gate {
            let [x, z, _] = forms::dhd::told::SPOT;
            self.all.push(Solid::Ring { middle: [0.0, middle, 0.0], way: [0.0, 0.0, 1.0], radii: [BAND.opening * RADIUS, RADIUS], thick: THICK });
            self.all.extend(dhd.map(|y| Solid::Stem { foot: [x, y, z], high: DHD[1], wide: DHD[0] }));
        }
        self.all.extend(crate::stops::posts(hull).map(|(foot, high, wide)| Solid::Stem { foot, high, wide }));
    }
    /// The eye kept clear of them, a beat on (`Clear::step`).
    pub fn kept(&mut self, from: V3, to: V3, v: V3, dt: f64) -> V3 {
        self.clear.step(from, to, v, &self.all, dt)
    }
}
impl crate::flown::Flown {
    /// What stands near the eye outside the jumper, told anew.
    pub(crate) fn outside_told(&mut self) {
        let (Some(c), Some(p)) = (&mut self.chased, &self.ship) else { return };
        let (chart, r) = (&self.over.under.chart, self.over.radius());
        let at = p.flying.ship.at;
        let gate = self.gated.as_ref().filter(|_| chart.at_gate).map(|g| (g.horizon.centre(), g.dhd_high));
        let hull = self.landed.here(self.over.place().mapped.facts.which).filter(|_| chart.at_gate).map(|h| (&**h.0, h.2));
        c.keeps.told(self.over.place(), chart, &self.forest, &About { at, v: p.goes(r), far: self.outside_far.0, high: p.high.unwrap_or(at[1]) }, (gate, hull));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree is told where the two of them are or go next, not one off their way, nor a low bush far under them.
    #[test]
    fn what_is_near_their_way_is_told() {
        let a = About { at: [0.0, 40.0, 0.0], v: [100.0, 0.0, 0.0], far: 22.0, high: 40.0 };
        let of = |at: [f64; 2], form: Form| a.holds(&Stands { at, foot: 0.0, form, what: "", drawn: true, tree: None });
        let tree = Form::Crown { low: 6.0, high: 18.0, wide: 4.0, trunk: 0.5 };
        assert!(of([0.0, 30.0], tree) && of([80.0, -30.0], tree));
        assert!(!of([-50.0, 0.0], tree) && !of([60.0, 40.0], tree) && !of([0.0, 0.0], Form::Round { wide: 2.0, high: 1.0 }));
    }
}
