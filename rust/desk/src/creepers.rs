//! What creeps at a gate (docs/rust-plan/22-how-plants-look/08): its ground read once its squares are there, the plant grown on a job's thread, whole and as
//! the gate's first opening leaves it; the one or the other stood among its world's trees (`forest.rs`).
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use forms::climbers::creep::{Land, Where, crept};
use forms::mesh::packed::Packed;
use sim::vortex::own::roomiest;
use sim::vortex::{VORTEX_DEFAULTS, WHEN};
use world::worlds::{Placed, Squares};

use crate::card::Card;
use crate::forest::Shown;
use crate::gated::Gated;

/// Their places on the card, among the trees': whole, cut; past the world's own, before the Ascended Editor's (`ascended::stood::FIRST`).
const SLOTS: [usize; 2] = [382, 383];

#[derive(Default)]
pub struct Creepers {
    asked: Option<Asked<Option<[Packed; 2]>>>,
    /// Asked for once: there, or nothing grows there.
    done: bool,
    stands: Option<[Shown; 2]>,
    /// Whether the gate has opened since: for good.
    cut: bool,
}
/// What `--creepers` says: how much of it, and the seed its habit is drawn from.
pub(crate) fn told(value: &str) -> Option<(f64, Option<u32>)> {
    let (much, seed) = value.split_once(',').map_or((value, None), |(m, s)| (m, Some(s)));
    let much = much.parse().ok().filter(|v| (0.0..=1.0).contains(v))?;
    Some((much, seed.map(|s| s.parse()).transpose().ok()?))
}
impl Creepers {
    /// The one that stands now.
    fn shown(&self) -> Option<Shown> {
        self.stands.map(|s| s[usize::from(self.cut)])
    }
}

impl crate::flown::Flown {
    /// Whether what creeps at the gate one stands by is still to come.
    pub(crate) fn creepers_wait(&self) -> bool {
        self.over.under.chart.at_gate && self.gated.as_ref().is_some_and(|g| !g.creepers.done)
    }
    /// A frame of it: asked for, taken, cut as the gate opens; what stands of it now.
    pub(crate) fn creepers_beat(&self, (card, scene, pool): (&Card, &mut Scene, &Pool), place: &Placed, squares: &Squares, gated: &mut Option<Gated>) -> Option<Shown> {
        let g = gated.as_mut()?;
        if !self.over.under.chart.at_gate {
            return g.creepers.shown();
        }
        let vortex = g.dialled.as_ref().and_then(|d| d.moves).and_then(|m| m.wormhole);
        // (While its splash stands before it, or as soon as it is seen open with none.)
        let since = vortex.and_then(|w| w.vortex).map(|v| self.when.played - v.at);
        g.creepers.cut |= vortex.is_some() && since.is_none_or(|ms| ms > WHEN.full);
        if let (false, None) = (g.creepers.done, &g.creepers.asked) {
            g.creepers.asked = self.asked(pool, place, squares, g);
        }
        if let Some(asked) = &mut g.creepers.asked {
            match asked.take() {
                State::Waiting => {}
                State::Failed | State::Done(None) => (g.creepers.asked, g.creepers.done) = (None, true),
                State::Done(Some(both)) => {
                    (g.creepers.asked, g.creepers.done) = (None, true);
                    g.creepers.stands = Some(std::array::from_fn(|k| put((card, scene), &both[k], SLOTS[k])));
                }
            }
        }
        g.creepers.shown()
    }
    /// It asked for, once all its ground is there.
    fn asked(&self, pool: &Pool, place: &Placed, squares: &Squares, g: &mut Gated) -> Option<Asked<Option<[Packed; 2]>>> {
        let (ground, dhd_high) = (g.ground.as_mut()?, g.dhd_high?);
        let stands = ground.stands(place, squares)?;
        let high = Land::places().map(|at| ground.high_at(place, squares, at)).collect::<Option<Vec<f64>>>()?;
        let (gate, told, mapped, seed) = (g.horizon.centre(), self.creepers, place.mapped.clone(), place.mapped.facts.seed);
        Some(pool.ask(Need::Ahead, move |_| {
            let c = world::numbers::creeping::creeping(seed, (&stands.shares, stands.lives), &mapped.trees()?, told.map(|t| t.0))?;
            let splash = roomiest(&VORTEX_DEFAULTS);
            let at = Where { land: &Land { high }, gate, dhd: dhd_high, splash: [splash.length, splash.head] };
            Some(crept(told.and_then(|t| t.1).unwrap_or(seed), &c, &at).map(|m| m.packed()))
        }))
    }
}
/// One of them onto the card, standing where its ground was read.
fn put((card, scene): (&Card, &mut Scene), p: &Packed, slot: usize) -> Shown {
    let levels = [&p.full, &p.mid, &p.far].map(|l| (&l.corners[..], &l.index[..], l.twigs));
    scene.tree((&card.device, &card.queue), slot, levels, &crate::pool::numbers_of(p));
    Shown { slot, at: [0.0; 2], foot: 0.0, size: 1.0, turn: 0.0, centre: p.centre, radius: p.radius, lies: true, south: false }
}
