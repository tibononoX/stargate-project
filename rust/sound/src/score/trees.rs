//! The trees that stand near, each rustling from its own crown (docs/systems/the-lands-voices.md): one can be walked up to, and a gust seen to cross the land goes through it as it
//! gets there. What of the wide leaves they are is taken from those, so that a wood is as loud as it was.
use base::glam::Vec3;
use rules::environment::Season;

use super::{Hearing, How, Ticket, named};
use crate::blown::{self, Blown, Nature, Through};
use crate::dsp::smooth;
use crate::layers::{Layer, Voice};
use crate::made::{Drive, Gen};
use crate::place::{Around, Trees};
use crate::wind::{Spot, gust_at};

/// So many at once: the nearest.
const TREES: usize = 2;
/// m: a tree is looked for so near; it comes from the farther of these to the nearer; past the last it is the wood's again.
const NEAR: f32 = 16.0;
const COMES: (f32, f32) = (17.0, 9.0);
const GONE: f32 = 18.0;
/// m nearer another must be to take the place of one heard.
const NEARER: f32 = 2.5;
/// m over its ground, from which the ear tells no tree from another.
const HIGH: f32 = 40.0;
/// How wide a crown is and where its middle is, by how high its tree stands: in a wood; alone in the open, where it has leaves all round and farther down.
const WIDE: [f32; 2] = [0.36, 0.42];
const MIDDLE: [f32; 2] = [0.55, 0.5];
/// Of all a wood's leaves, so much is those of the trees near at the most.
const MOST: f32 = 0.6;
/// What a wood overhead adds up to against one square metre of leaves a metre off, by its crowns some 8 m up and the ground's own hush.
const A_WOOD: f32 = 12.7;
/// dB: a wood all round over its leaves' row (`beds::from_under`); a wide sound is let out so far under a point (6 dB, and what the way takes of it, which a tree near keeps); a tree near is told so much over its part, for its leaves are
/// heard one by one.
const WHOLE: f32 = 3.0;
const ROUND: f32 = 8.0;
const CRISP: f32 = 5.0;

/// A tree that is heard: its foot, its crown's middle (in the frame).
#[derive(Clone, Copy, Debug)]
struct Heard {
    ticket: Ticket,
    foot: Vec3,
    crown: Vec3,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Grove {
    near: [Option<Heard>; TREES],
    /// How much of the wide leaves is left beside them, dB.
    pub(super) less: f32,
}
impl Grove {
    /// Told in another frame.
    pub(super) fn moved(&mut self, to: impl Fn(Vec3) -> Vec3) {
        self.near.iter_mut().flatten().for_each(|t| (t.foot, t.crown) = (to(t.foot), to(t.crown)));
    }
}
/// The nearest trees that stand there, each once, m from the ear: the nearest of all, then the nearest to two places on its other side. None: they are still to come.
fn found(around: &dyn Around) -> Option<[Option<(Vec3, f32)>; 3]> {
    let mut all = [None; 3];
    match around.tree([0.0; 2], NEAR) {
        Trees::Later => return None,
        Trees::Tree(foot, high) => all[0] = Some((foot, high)),
        Trees::None | Trees::Untold => return Some(all),
    }
    let first = all[0].map_or(Vec3::Z, |t: (Vec3, f32)| Vec3::new(t.0.x, 0.0, t.0.z).normalize_or(Vec3::Z));
    for (k, turn) in [(1, 2.1f32), (2, -2.1)] {
        let to = base::glam::Quat::from_rotation_y(turn) * first * 7.0;
        if let Trees::Tree(foot, high) = around.tree([to.x, to.z], 8.0)
            && all.iter().flatten().all(|t| t.0.distance(foot) > 0.5)
        {
            all[k] = Some((foot, high));
        }
    }
    Some(all)
}
fn off(foot: Vec3) -> f32 {
    foot.x.hypot(foot.z)
}

impl Hearing {
    /// The trees near asked anew, with the ring: one come near begun, one left behind let go, each as loud as it is near.
    pub(super) fn call_trees(&mut self, around: &dyn Around, spot: &Spot, season: Option<Season>) {
        let blows = self.air.carries() && !self.air.under_water && spot.high < HIGH;
        let Some(all) = (if blows { found(around) } else { Some([None; 3]) }) else { return };
        let here = self.here;
        let mut was = std::mem::take(&mut self.grove.near);
        let held = |was: &[Option<Heard>; TREES], foot: Vec3| was.iter().position(|w| w.is_some_and(|w| w.foot.distance(here + foot) < 0.5));
        // (One heard is kept till another is well nearer.)
        let mut all = all.map(|t| t.filter(|t| off(t.0) < GONE).map(|t| (off(t.0) - if held(&was, t.0).is_some() { NEARER } else { 0.0 }, t)));
        all.sort_by(|a, b| a.map_or(f32::MAX, |t| t.0).total_cmp(&b.map_or(f32::MAX, |t| t.0)));
        let speed = self.crowns;
        let wood = self.spl("leaves") + 20.0 + 30.0 * speed.max(0.5).log10() + WHOLE;
        // (The leaves of each, as a part of a wood's, and where their middle is; as much of the wood is it.)
        let mut near: [Option<(Vec3, Vec3, f32)>; TREES] = std::array::from_fn(|k| {
            let (_, (foot, high)) = all[k]?;
            let comes = smooth(0.0, 1.0, (COMES.0 - off(foot)) / (COMES.0 - COMES.1));
            let alone = 1.0 - self.ring.map_or(0.0, |r| smooth(0.2, 0.6, r.nearest(foot.x, foot.z).trees));
            let [wide, middle] = [WIDE, MIDDLE].map(|[wood, open]| (wood + (open - wood) * alone) * high);
            Some((foot, foot + Vec3::Y * middle, comes.max(1e-3) * 10f32.powf(0.1 * CRISP) * std::f32::consts::PI * wide.powi(2) / A_WOOD))
        });
        // (On open land the wide leaves have no tree in them to be taken out; in a wood, those near are never more than the whole.)
        let woods = self.ring.map_or(0.0, |r| smooth(0.2, 0.6, r.here.trees));
        let part: f32 = near.iter().flatten().map(|(_, at, leaves)| leaves / at.length_squared().max(9.0)).sum();
        let held_to = 1.0 - woods * (1.0 - (MOST / part.max(1e-6)).min(1.0));
        near.iter_mut().flatten().for_each(|t| t.2 *= held_to);
        self.grove.less = 10.0 * (1.0 - woods * part.min(MOST)).log10();
        for (k, tree) in near.into_iter().enumerate() {
            let Some((foot, at, leaves)) = tree else { continue };
            let known = held(&was, foot).and_then(|w| was[w].take());
            let db = wood + 10.0 * leaves.log10() - ROUND - self.spl("a tree");
            let ticket = if let Some(t) = known.filter(|t| self.playing(t.ticket)) {
                self.louder(t.ticket, db);
                t.ticket
            } else {
                let Some((t, n)) = self.leaves_of(foot, season) else { continue };
                let made = Gen::Blown(Blown::new(n, self.nears.whole(), speed, crate::RATE));
                let row = named("a tree");
                self.start(row, Some(here + at), db, made, How { layer: Layer::Leaves, voice: Voice::Blown(t), ..How::of(row, true) })
            };
            self.grove.near[k] = Some(Heard { ticket, foot: here + foot, crown: here + at });
        }
        was.iter().flatten().for_each(|t| self.stop(t.ticket));
    }
    /// What a tree there rustles by: its place's own leaves, or, on open land, those of what grows alone there. None where nothing has a voice.
    fn leaves_of(&self, foot: Vec3, season: Option<Season>) -> Option<(Through, Nature)> {
        let r = self.ring.as_ref()?;
        let t = blown::at(r.nearest(foot.x, foot.z)).map(|t| t.0).or_else(|| blown::most(r))?;
        let t = blown::of_a_tree(t).in_season(season);
        Some((t, self.own.voice(t)?))
    }
    /// Each beat: the wind there now, its gusts as they get to each.
    pub(super) fn rustle(&mut self) {
        let grove = self.grove;
        for t in grove.near.iter().flatten() {
            let gust = gust_at(self.now, &self.wind, self.fronts, t.crown - self.here);
            self.drive(t.ticket, Drive { a: self.crowns, b: gust, ..Drive::default() });
        }
    }
    pub(super) fn off_trees(&mut self) {
        let was = std::mem::take(&mut self.grove);
        was.near.iter().flatten().for_each(|t| self.stop(t.ticket));
    }
}
