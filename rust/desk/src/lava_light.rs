//! The light of molten rock on whoever and whatever stands by it (ticket 154; today's `tuner/camera/lavaLight.ts`): a few patches of it near the eye, looked for
//! anew as the eye moves, each easing in and out as they change, so that nothing jumps. The land works its own out where it is (`made/firePaint.wgsl`).
use sim::gate_light::{LAVA_REACH, MOST_LAVA};
use world::moment::gate_foot::GateFoot;
use world::patch::fires::Molten;

/// How long a patch takes to come and to go, s; the eye moved so far, m, or so long after, s, they are looked for again; so high over the land none lights anything near.
const EASED: f64 = 0.9;
const AGAIN: (f64, f64) = (8.0, 2.0);
const TOO_HIGH: f64 = 300.0;
/// How high over the land its light comes from, m.
const OVER: f64 = 0.6;

struct Patch {
    of: Molten,
    /// Over the gate's ground, m, once its squares are there.
    high: Option<f64>,
    level: f64,
    on: bool,
}
#[derive(Default)]
pub struct LavaLight {
    patches: Vec<Patch>,
    found: Vec<Molten>,
    ground: Option<GateFoot>,
    looked: Option<([f64; 3], f64)>,
    clock: f64,
    /// From the eye, m, and how much of it, m².
    pub told: Vec<[f64; 4]>,
}
impl LavaLight {
    /// These found now: those that were there kept on, the others going.
    fn found(&mut self, first: bool) {
        for p in &mut self.patches {
            p.on = self.found.iter().any(|f| f.id == p.of.id);
        }
        self.come(if first { 1.0 } else { 0.0 });
    }
    /// Those not there yet, so bright, as there is room: no more than the card takes, those going among them, so that none is cut off while it still shines.
    fn come(&mut self, level: f64) {
        for f in &self.found {
            if self.patches.len() < MOST_LAVA && self.patches.iter().all(|p| p.of.id != f.id) {
                self.patches.push(Patch { of: *f, high: None, level, on: true });
            }
        }
    }
    fn eased(&mut self, since: f64) {
        for p in &mut self.patches {
            p.level = (p.level + if p.on { since } else { -since } / EASED).clamp(0.0, 1.0);
        }
        self.patches.retain(|p| p.on || p.level > 0.0);
        self.come(0.0);
    }
}

impl crate::flown::Flown {
    /// What is molten round the eye this beat (`LavaLight::told`): none on a world with no live fire, or high over it.
    pub(crate) fn lava_beat(&mut self) {
        let high = self.high();
        let place = self.over.place();
        let (l, up, since) = (&mut self.lava, self.at.up, self.when.since);
        l.told.clear();
        l.clock += since;
        let Some(squares) = self.made.squares().filter(|_| !place.globe.fires.is_empty() && high < TOO_HIGH) else {
            l.patches.clear();
            l.looked = None;
            return;
        };
        let radius = place.globe.radius;
        let moved = |from: [f64; 3]| radius * from.iter().zip(&up).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
        if l.looked.is_none_or(|(from, when)| moved(from) > AGAIN.0 || l.clock - when > AGAIN.1) {
            let first = l.looked.is_none();
            l.looked = Some((up, l.clock));
            place.globe.molten_round(up, &mut l.found);
            l.found(first);
        }
        if l.patches.is_empty() {
            return;
        }
        l.eased(since);
        let ground = l.ground.get_or_insert_with(|| GateFoot::new(place));
        let chart = &self.over.under.chart;
        let [ex, ez] = chart.flat(up, radius);
        for p in &mut l.patches {
            if p.high.is_none() {
                p.high = ground.high_under(place, squares, p.of.at);
            }
            let (Some(high), [x, z]) = (p.high, chart.flat(p.of.at, radius)) else { continue };
            l.told.push([x - ex, high + OVER - self.at.y, z - ez, p.of.wide * p.level]);
        }
        // (Past its reach the shaders have none of it.)
        l.told.retain(|p| p[0] * p[0] + p[1] * p[1] + p[2] * p[2] < LAVA_REACH * LAVA_REACH && p[3] > 0.0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_patch_of_lava_comes_and_goes_by_degrees() {
        let mut l = LavaLight::default();
        let lamp = |k| Molten { id: [0, k, 0], at: [0.0, 1.0, 0.0], wide: 256.0 };
        l.found = vec![lamp(1), lamp(4)];
        l.found(true);
        l.eased(0.016);
        assert!(l.patches.iter().all(|p| p.level == 1.0), "there from the first beat of a place");
        l.found = vec![lamp(4), lamp(7)];
        l.found(false);
        l.eased(0.45);
        let level = |l: &LavaLight, k| l.patches.iter().find(|p| p.of.id[1] == k).map(|p| p.level);
        assert_eq!((level(&l, 1), level(&l, 4), level(&l, 7)), (Some(0.5), Some(1.0), Some(0.5)));
        l.eased(0.5);
        assert_eq!((level(&l, 1), level(&l, 7)), (None, Some(1.0)), "gone, and all there");
        // Eight others at once: those there go first, none cut off, then they come.
        l.found = (20..28).map(lamp).collect();
        l.found(false);
        assert_eq!((l.patches.len(), level(&l, 4), level(&l, 7)), (MOST_LAVA, Some(1.0), Some(1.0)));
        l.eased(1.0);
        assert!(l.patches.len() == MOST_LAVA && l.patches.iter().all(|p| p.of.id[1] >= 20 && p.on));
    }
}
