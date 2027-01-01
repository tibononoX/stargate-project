//! What is hard near the jumper, told to its flight (`sim::struck`; ticket 138): the trunks and the rocks about it and where it goes next
//! (`hud_stands::around`, a share a frame), the gate's ring and its DHD, in the chart's frame.
use forms::gate::layout::{BAND, RADIUS};
use sim::ship::V3;
use sim::struck::Hard;
use world::moment::Chart;

use crate::hud_stands::{Form, Near, SHARES, Stands, around};
use crate::kept_clear::{DHD, LOW, THICK};

/// Looked for this far round it, m, and as far as it goes in so long, s; so many a share at the most.
const ROUND: f64 = 16.0;
const AHEAD: f64 = 0.4;
const MOST: usize = 200;
/// A trunk thinner than this from its middle to its side, m, gives way; a rock no higher than this over its foot is ridden over.
const GIVES: f64 = 0.15;
const LEAST: f64 = 0.6;

/// The hard things near, by share, on the chart they were told on; how fast it last struck one, m/s; all it struck harder than leaves a mark, by how much, since it was made here.
#[derive(Default)]
pub struct Stops {
    near: [Vec<Hard>; SHARES],
    all: Vec<Hard>,
    share: usize,
    chart: Option<Chart>,
    pub struck: f64,
    pub blows: f64,
}
/// A thing as the hull meets it: a tree its trunk, up to its top; a rock itself; leaves and bushes nothing.
fn hard(s: &Stands) -> Option<Hard> {
    let foot = [s.at[0], s.foot, s.at[1]];
    match s.form {
        _ if !s.foot.is_finite() => None,
        Form::Crown { low, high, trunk, .. } => (trunk > GIVES).then_some(Hard::Post { foot, high: 0.5 * (low.max(0.0) + high), wide: trunk }),
        Form::Round { wide, high } if s.what == "ROCKS" => (high > LEAST).then_some(Hard::Rock { middle: foot, wide, high }),
        Form::Round { .. } => None,
        Form::Block { half, high, .. } => Some(Hard::Post { foot, high, wide: half[0].min(half[1]) }),
    }
}
impl Stops {
    /// It struck something so fast, m/s.
    pub(crate) fn strikes(&mut self, hit: f64) {
        self.struck = hit;
        self.blows += (hit - world::moment::ship_aged::SOFT).max(0.0);
    }
    /// A frame on: a share of them told anew round where it is (`at`, going `v`, `high` over the ground); none from so high up that nothing stands
    /// there. `gate`: how high its ring's middle and its DHD's foot are, on its own chart.
    pub fn told(&mut self, p: &world::worlds::Placed, chart: &Chart, forest: &crate::forest::Forest, (at, v, high): (V3, V3, f64), (gate, moored): (Option<(f64, Option<f64>)>, &crate::berths::Berths)) {
        if self.chart.as_ref() != Some(chart) || high > LOW {
            self.near.iter_mut().for_each(Vec::clear);
            self.chart = Some(*chart);
        }
        self.all.clear();
        if high > LOW {
            return;
        }
        self.share = (self.share + 1) % SHARES;
        let near = Near::of(p, chart, [at[0], at[2]], (ROUND + AHEAD * v[0].hypot(v[2]), self.share));
        let list = &mut self.near[self.share];
        list.clear();
        if list.capacity() < MOST {
            list.reserve(MOST);
        }
        around(forest, (([f64::INFINITY; 2], false), None), &near, &mut |s| {
            // (Only what is by its way: beside it, no farther aside than its hull reaches and may turn.)
            let d = [s.at[0] - at[0], s.at[1] - at[2]];
            let by = ((d[0] * v[0] + d[1] * v[2]) / (v[0] * v[0] + v[2] * v[2]).max(1e-9)).clamp(0.0, AHEAD);
            let off = (d[0] - by * v[0]).hypot(d[1] - by * v[2]);
            if list.len() < MOST && off < ROUND {
                list.extend(hard(&s));
            }
        });
        let most = SHARES * MOST + 2 + moored.many();
        if self.all.capacity() < most {
            self.all.reserve(most);
        }
        self.near.iter().for_each(|l| self.all.extend_from_slice(l));
        if let Some((middle, dhd)) = gate {
            let [x, z, _] = forms::dhd::told::SPOT;
            self.all.push(Hard::Ring { middle: [0.0, middle, 0.0], way: [0.0, 0.0, 1.0], radii: [BAND.opening * RADIUS, RADIUS], thick: THICK });
            self.all.extend(dhd.map(|y| Hard::Post { foot: [x, y, z], high: DHD[1], wide: DHD[0] }));
        }
        self.all.extend(moored.posts(at).map(|(foot, high, wide, hangs)| if hangs { Hard::Hung { foot, high, wide } } else { Hard::Post { foot, high, wide } }));
    }
    /// What is hard near it on this chart: none till told on it.
    /// (`in_water`: in the open gate's, its ring alone: what stands behind it is not met there.)
    pub fn on(&self, chart: &Chart, in_water: bool) -> &[Hard] {
        let all: &[Hard] = if self.chart.as_ref() == Some(chart) { &self.all } else { &[] };
        let ring = || all.iter().find(|h| matches!(h, Hard::Ring { .. })).map_or(&[] as &[Hard], core::slice::from_ref);
        if in_water { ring() } else { all }
    }
}
impl crate::flown::Flown {
    /// What the jumper may strike told anew, while it is awake.
    pub(crate) fn stops_told(&mut self) {
        let (chart, r) = (&self.over.under.chart, self.over.radius());
        let Some(p) = self.ship.as_mut().filter(|p| !p.flying.ship.asleep && p.flying.aloft.is_none()) else { return };
        let (at, v) = (p.flying.ship.at, p.goes(r));
        let gate = self.gated.as_ref().filter(|_| chart.at_gate).map(|g| (g.horizon.centre(), g.dhd_high));
        p.stops.told(self.over.place(), chart, &self.forest, (at, v, p.high.unwrap_or(at[1])), (gate, &self.berths));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A trunk and a rock are hard, a sapling, a low stone, a bush and leaves are not.
    #[test]
    fn what_is_hard_is_told() {
        let of = |form: Form, what: &'static str| hard(&Stands { at: [3.0, 4.0], foot: 1.0, form, what, drawn: true, tree: None });
        let tree = |trunk: f64| Form::Crown { low: 6.0, high: 18.0, wide: 4.0, trunk };
        assert_eq!(of(tree(0.4), "TREES"), Some(Hard::Post { foot: [3.0, 1.0, 4.0], high: 12.0, wide: 0.4 }));
        assert!(of(Form::Round { wide: 2.0, high: 1.5 }, "ROCKS").is_some());
        assert_eq!([of(tree(0.1), "TREES"), of(Form::Round { wide: 1.0, high: 0.4 }, "ROCKS"), of(Form::Round { wide: 2.0, high: 1.5 }, "BUSHES")], [None; 3]);
    }
}
