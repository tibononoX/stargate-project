//! What presses down what grows round the eye, each frame (docs/rust-plan/16-flying-better/10-what-a-ship-presses-down.md): the ships that stand or hover low, whichever they are, and the marks they left
//! where they lay (`sim::tracks`), told to the card (`draw::pressed`), the ships first, then the nearest of the marks.
use draw::pressed::{PRESSES, Press};
use draw::scene::Scene;
use sim::craft::Craft;
use sim::tracks::{Track, What};
use world::other_world::Which;

use crate::boarding::parked_of;

/// A ship higher than this over the ground, m, touches nothing that grows; one farther from the eye, m, is not looked under.
const HIGH: f64 = 5.0;
const FAR: f64 = 400.0;
/// The marks within so far of the eye, m, looked for so often, s, and as another is left.
const ROUND: f64 = 120.0;
const OFTEN: f64 = 1.0;
/// So many of them are looked at, the latest.
const LOOKED: usize = 64;

/// The marks of ships near the eye, the nearest first; what they were looked for by; how long ago, s.
#[derive(Default)]
pub(crate) struct Marks {
    each: Vec<(f64, Track, Craft)>,
    by: Option<(Which, u64)>,
    since: f64,
}
impl crate::flown::Flown {
    fn marks_near(&mut self, s: f64) {
        let which = self.over.place().mapped.facts.which;
        let (r, up) = (self.over.radius(), self.at.up);
        let tracks = self.tracks.on(&which);
        let by = Some((which, tracks.map_or(0, |t| t.left())));
        let m = &mut self.marks;
        m.since += s;
        if m.by == by && m.since < OFTEN {
            return;
        }
        (m.by, m.since) = (by, 0.0);
        m.each.clear();
        m.each.reserve_exact(LOOKED);
        let hull = |t: &Track| if let What::Hull(craft) = t.what { Some(craft) } else { None };
        let far = |t: &Track| (0..3).map(|k| ((t.way[k] - up[k]) * r).powi(2)).sum::<f64>();
        m.each.extend(tracks.into_iter().flat_map(|t| t.near(up, ROUND, r)).filter_map(|t| Some((far(t), *t, hull(t)?))).take(LOOKED));
        m.each.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
    }
    /// A beat: the tracks on the ground (`tracked.rs`), then all of these told.
    pub(crate) fn presses_beat(&mut self, scene: &mut Scene, queue: &draw::writes::Queue, s: f64) {
        self.tracks_beat(scene, queue, s);
        self.marks_near(s);
        let (eye, r, chart, now) = (self.eye_there(), self.over.radius(), &self.over.under.chart, self.when.time / 1000.0);
        let low = |p: &crate::piloting::Piloting| p.flying.aloft.is_none() && p.high.is_some_and(|h| h < HIGH);
        let ships = self.vessels().filter(|v| low(v.0)).filter_map(|(p, inside)| {
            let b = &p.flying.ship;
            // (Where the ground is under it as it stands: its middle is so high over that, along its own up.)
            let mut at = parked_of(b);
            at.at = [0, 1, 2].map(|k| b.at[k] - b.shape().stands * at.turn[3 + k]);
            let near = (at.at[0] - eye[0]).hypot(at.at[2] - eye[2]) < FAR;
            near.then(|| Press { kind: p.flying.ship.craft.number(), at: at.at, turn: at.turn, open: inside.map_or(0.0, |b| b.goes()[0][0]), left: None })
        });
        let marks = self.marks.each.iter().filter_map(|(_, m, craft)| {
            let left = m.left(now);
            let (at, ahead) = (chart.flat(m.way, r), chart.flat([0, 1, 2].map(|k| m.way[k] + f64::from(m.to[k]) / r), r));
            let [x, z] = [ahead[0] - at[0], ahead[1] - at[1]];
            let long = x.hypot(z).max(1e-9);
            let (x, z) = (x / long, z / long);
            (left > draw::tracked::NONE_LEFT).then_some(Press {
                kind: craft.number(),
                at: [at[0], 0.0, at[1]],
                turn: [z, 0.0, -x, 0.0, 1.0, 0.0, x, 0.0, z],
                open: 0.0,
                left: Some(left),
            })
        });
        scene.pressed(queue, ships.chain(marks).take(PRESSES));
    }
}
