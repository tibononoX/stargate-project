//! What creeps at a gate (docs/rust-plan/22-how-plants-look/08): its ground read and the plant grown on a job's thread, once its squares are there, whole and as
//! the gate's first opening leaves it; the one or the other stood among its world's trees (`forest.rs`).
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use forms::climbers::creep::{Land, Season, Traces, Where, crept};
use forms::mesh::packed::Packed;
use crate::glowing::Glow;
use world::worlds::{Placed, Squares};

use crate::card::Card;
use crate::forest::Shown;
use crate::gated::Gated;

/// Their places on the card, among the trees': whole, cut; past the world's own, before the Ascended Editor's (`ascended::stood::FIRST`).
const SLOTS: [usize; 2] = [382, 383];

/// As it was grown: whole, cut; its colours and its year; whether its gate has the north's seasons; where it is on the metal; what of it glows by night.
type Grew = ([Packed; 2], Season, bool, Traces, Option<Glow>);
/// Its year as it was last told the card: when, by its own season; its two models' numbers.
struct Dressed {
    season: Season,
    north: bool,
    numbers: [crate::pool::Numbers; 2],
    told: Option<f64>,
}
impl Dressed {
    /// Its look at this moment of its year told again as the season goes on (`phase` the north's, the south's `later` more): nothing where it is green all year.
    fn told(&mut self, queue: &draw::writes::Queue, scene: &Scene, (phase, later): (f64, f64)) {
        let at = if self.north { phase } else { phase + later };
        if !self.season.falls() || self.told.is_some_and(|t| (t - at).abs() < 1e-3) {
            return;
        }
        self.told = Some(at);
        let (tone, leaves) = self.season.at(at);
        for (n, slot) in self.numbers.iter_mut().zip(SLOTS) {
            crate::pool::toned(n, 0, tone, leaves);
            scene.tree_told(queue, slot, n);
        }
    }
}

#[derive(Default)]
pub struct Creepers {
    asked: Option<Asked<Option<Grew>>>,
    /// Asked for once: there, or nothing grows there.
    done: bool,
    stands: Option<([Shown; 2], Dressed)>,
    /// What it leaves on the metal, once grown, and its green.
    pub(crate) leaves: Option<(Traces, [f64; 3])>,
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
        self.stands.as_ref().map(|s| s.0[usize::from(self.cut)])
    }
    /// Its gate drawn by another scene from now on (its world come back to by ship, a new card), that has none of it: asked for again, cut as it was.
    pub(crate) fn again(&mut self) {
        *self = Creepers { cut: self.cut, ..Default::default() };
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
        g.creepers.cut |= g.splashed(self.when.played);
        if let (false, None) = (g.creepers.done, &g.creepers.asked) {
            g.creepers.asked = self.asked(pool, place, squares, g);
        }
        if let Some(asked) = &mut g.creepers.asked {
            match asked.take() {
                State::Waiting => {}
                State::Failed | State::Done(None) => (g.creepers.asked, g.creepers.done) = (None, true),
                State::Done(Some((both, season, north, on, glow))) => {
                    let [a, b] = season.cols;
                    g.creepers.leaves = Some((on, std::array::from_fn(|k| (a[k] + b[k]) / 2.0)));
                    (g.creepers.asked, g.creepers.done) = (None, true);
                    let mut numbers = std::array::from_fn(|k| crate::pool::numbers_of(&both[k]));
                    numbers.iter_mut().for_each(|n| crate::pool::glowing(n, glow.as_ref()));
                    let shown = std::array::from_fn(|k| put((card, scene), (&both[k], &numbers[k]), SLOTS[k]));
                    g.creepers.stands = Some((shown, Dressed { season, north, numbers, told: None }));
                }
            }
        }
        if let Some((_, dressed)) = &mut g.creepers.stands {
            dressed.told(&card.queue, scene, (self.over.light.hour.season + 0.25, self.over.light.sky.tones.later()));
        }
        g.creepers.shown()
    }
    /// It asked for, once all its ground is there.
    fn asked(&self, pool: &Pool, place: &Placed, squares: &Squares, g: &mut Gated) -> Option<Asked<Option<Grew>>> {
        let (ground, dhd_high) = (g.ground.as_mut()?, g.dhd_high?);
        let stands = ground.stands(place, squares)?;
        let (gate, told, place) = (g.horizon.centre(), self.creepers, self.over.place().clone());
        Some(pool.ask(Need::Ahead, move |_| {
            let (mapped, seed) = (&place.mapped, place.mapped.facts.seed);
            let c = world::numbers::creeping::creeping(seed, (&stands.shares, stands.lives, stands.winter), &mapped.trees()?, told.map(|t| t.0))?;
            let high = world::moment::gate_foot::highs_apart(&place, Land::places())?;
            let at = Where { land: &Land { high }, gate, dhd: dhd_high, splash: crate::gated::splash() };
            let (both, on) = crept(told.and_then(|t| t.1).unwrap_or(seed), &c, &at);
            Some((both.map(|m| m.packed()), c.season, stands.north > 0.5, on, mapped.glows().and_then(|g| g.creeping())))
        }))
    }
}
/// One of them onto the card, standing where its ground was read.
fn put((card, scene): (&Card, &mut Scene), (p, numbers): (&Packed, &crate::pool::Numbers), slot: usize) -> Shown {
    let levels = [&p.full, &p.mid, &p.far].map(|l| (&l.corners[..], &l.index[..], l.twigs));
    scene.tree((&card.device, &card.queue), slot, levels, numbers);
    Shown { slot, at: [0.0; 2], foot: 0.0, size: 1.0, turn: 0.0, centre: p.centre, radius: p.radius, lies: true, south: false }
}
