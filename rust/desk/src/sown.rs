//! The things of a world's own kinds (the plant maker's, docs/plant-maker-plan/08: its low cacti, `forms::flora::cacti`; its mushrooms,
//! `forms::flora::fungi`; its bushes, `forms::flora::shrubs`; its small plants, `forms::flora::herbs`), made with its rocks on the jobs' threads
//! (`quarry.rs`): each kind's model (a bush's, one a plant: `Own::plants`), its corners told once, put on the card as the kind its rules write it by
//! (`draw::sown`), drawn by their own programs (`draw::sown`); their numbers in their block (each one's ball, scale, how it is turned, its look far
//! off now) and their years in the trees' list, told again as the season goes on.
use std::collections::HashMap;

use base::bytemuck::Zeroable;
use base::num::{Pad, V2, V3, V4};
use draw::bound::made::{Painted, Tree};
use draw::scene::Scene;
use draw::sown::{AT, BLOWN, Kinds, LEVELS, MANY, MIDDLE, Turned};
use draw::stones::{Level, slot};
use draw::strewn::{Drawn, Model, Triangles};
pub use forms::flora::cacti::LowCactus;
use forms::flora::cacti::LowForm;
pub use forms::flora::fungi::Mushroom;
pub use forms::flora::herbs::Herb;
pub use forms::flora::remains::Remains;
pub use forms::flora::shrubs::Shrub;
use forms::flora::year::{Blooms, Look, LookNow};
use forms::flora::remains::Nest;
use forms::flora::shrubs::{GROWN, Marked, STANDS};
use forms::flora::supple::{STILL, Supple};
use forms::flora::{Plant, STRIDE};
use forms::things::{Ball, stone_of};

/// The first of the things' kinds shown apart, the Ascended Editor's (`Sown::show`): past any world's own.
pub const SHOWN: usize = AT + 16;

/// How far a prickly pear's pads stray from facing east and west, radians, one standard deviation (~: some twist of their own on top, in its model).
const PADS_SPREAD: f64 = 0.35;
/// How far a termites' blade strays from north and south: they build it by the sun, each within some ten degrees.
const BLADE_SPREAD: f64 = 0.12;

/// One of a world's own kinds, whichever maker's: what the card is told of it, asked alike.
#[derive(Clone, Debug, PartialEq)]
pub enum Own {
    Cactus(Box<LowCactus>),
    Mushroom(Box<Mushroom>),
    Bush(Box<Shrub>),
    Herb(Box<Herb>),
    Left(Box<Remains>),
}
/// What lies among a world's trees, by the sorts a viewer's boxes name (the Ascended Editor's: `Lying::leave_out`): its bushes, its small plants, its
/// mushrooms, its low cacti, its stones, and what is left on its ground (stumps, driftwood, uprooted and termites' mounds).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Lies {
    Bushes,
    SmallPlants,
    Mushrooms,
    Cacti,
    Stones,
    Wood,
}
/// Which of them are left out, in that order.
pub type Left = [bool; 6];
impl From<LowCactus> for Own {
    fn from(k: LowCactus) -> Own {
        Own::Cactus(Box::new(k))
    }
}
impl From<Mushroom> for Own {
    fn from(k: Mushroom) -> Own {
        Own::Mushroom(Box::new(k))
    }
}
impl From<Shrub> for Own {
    fn from(k: Shrub) -> Own {
        Own::Bush(Box::new(k))
    }
}
impl From<Herb> for Own {
    fn from(k: Herb) -> Own {
        Own::Herb(Box::new(k))
    }
}
impl From<Remains> for Own {
    fn from(k: Remains) -> Own {
        Own::Left(Box::new(k))
    }
}
/// How many points a side a thing's picture has (`draw::specks`): its model is drawn down to no less.
const PICTURED: f64 = 32.0;
impl Own {
    /// Its models: one; a bush's, its few plants, and the ball and the leaves' colour they have; a cholla's few.
    fn plants(&self) -> (Vec<Plant>, Option<(Ball, [f64; 3])>) {
        match self {
            Own::Cactus(k) => (k.plants(), None),
            Own::Mushroom(k) => (vec![k.made()], None),
            Own::Herb(k) => (vec![k.made()], None),
            Own::Left(k) => (k.plants(), None),
            Own::Bush(k) => {
                let made = k.made();
                (made.plants, Some((made.ball, made.mean)))
            }
        }
    }
    /// How many plants it is, each at two levels (`draw::stones::slot`); none: one model, its kind's.
    fn stands(&self) -> usize {
        match self {
            Own::Bush(_) => STANDS,
            Own::Left(_) => forms::flora::remains::EACH,
            Own::Cactus(k) if k.stands() > 1 => k.stands(),
            _ => 0,
        }
    }
    /// Whether one of its plants is one the wind has shaped.
    fn blown(&self, nth: usize) -> bool {
        matches!(self, Own::Bush(k) if nth == GROWN + 1 && matches!(k.ranges.marked, Marked::Blown(_)))
    }
    fn ball(&self) -> Ball {
        match self {
            Own::Cactus(k) => k.ball,
            Own::Mushroom(k) => k.ball,
            Own::Bush(k) => k.ball,
            Own::Herb(k) => k.ball,
            Own::Left(k) => k.ball,
        }
    }
    fn scale(&self) -> f64 {
        match self {
            Own::Cactus(k) => k.scale,
            Own::Mushroom(k) => k.scale,
            Own::Bush(k) => k.scale,
            Own::Herb(k) => k.scale,
            Own::Left(k) => k.scale,
        }
    }
    fn sized(&self) -> [f64; 2] {
        match self {
            Own::Cactus(k) => k.sized,
            Own::Mushroom(k) => k.sized,
            Own::Bush(k) => k.sized,
            Own::Herb(k) => k.sized,
            Own::Left(k) => k.sized,
        }
    }
    /// What its pictures far off are tinted from: a cactus's skin (its only leaves are its buds' cards), a cholla's through its spines, a mushroom's mean, a bush's leaves'.
    fn tint(&self) -> [f64; 3] {
        match self {
            Own::Cactus(k) => k.seen(),
            Own::Mushroom(k) => k.mean,
            Own::Bush(k) => k.mean,
            Own::Herb(k) => k.mean,
            Own::Left(k) => k.mean,
        }
    }
    /// Its year's look its pictures are painted in: most in flower.
    fn picture_look(&self, blooms: &Blooms) -> Look {
        match self {
            Own::Cactus(k) => k.picture_look(Some(blooms)),
            Own::Mushroom(k) => k.picture_look(),
            Own::Bush(k) => k.picture_look(),
            Own::Herb(k) => k.picture_look(),
            Own::Left(k) => k.picture_look(),
        }
    }
    fn look(&self, phase: f64, blooms: &Blooms) -> LookNow {
        match self {
            Own::Cactus(k) => k.look(phase, Some(blooms)),
            Own::Mushroom(k) => k.look(),
            Own::Bush(k) => k.look(phase),
            Own::Herb(k) => k.look(phase),
            Own::Left(k) => k.look(),
        }
    }
    fn lies(&self) -> Lies {
        match self {
            Own::Cactus(_) => Lies::Cacti,
            Own::Mushroom(_) => Lies::Mushrooms,
            Own::Bush(_) => Lies::Bushes,
            Own::Herb(_) => Lies::SmallPlants,
            Own::Left(_) => Lies::Wood,
        }
    }
    /// How many of it stand at `phase` of its year where there are winters; how many all year where there are none (0: every one, always).
    fn standing(&self, phase: f64) -> f64 {
        match self {
            Own::Cactus(_) | Own::Bush(_) | Own::Herb(_) | Own::Left(_) => 1.0,
            Own::Mushroom(k) => k.standing(phase),
        }
    }
    fn steady(&self) -> f64 {
        match self {
            Own::Cactus(_) | Own::Bush(_) | Own::Herb(_) | Own::Left(_) => 0.0,
            Own::Mushroom(k) => k.steady,
        }
    }
    /// How many pixels wide its model is still drawn, its picture from there on (what carpets the ground sooner, what is thin farther): its middle level
    /// is some hundreds of triangles, and the change is seen the less the smaller it comes (the owner, 2026-12-25: "do it for everything using impostors";
    /// docs/plant-maker-plan/26). None by a picture larger than its own 32 points; one of the big cells, few on the ground, to near half as wide as it was;
    /// at the lowest quality (`soon`) as wide as it was till then.
    fn reach(&self, soon: bool) -> f64 {
        let was = match self {
            Own::Bush(k) if k.low() => 48.0,
            Own::Cactus(_) | Own::Bush(_) | Own::Mushroom(_) | Own::Left(_) => 22.0,
            Own::Herb(k) => k.ranges.reach,
        };
        let kept = if !soon && was > PICTURED { PICTURED } else if soon || self.small() || matches!(self, Own::Left(_)) { was } else { 0.55 * was };
        // (A wide one is a picture sooner, before it is farther than anything near is looked for, `lying::REACH`, in a window as high as there are.)
        let widest = 2.0 * self.ball().radius * self.sized().iter().sum::<f64>();
        kept.max(widest * 1875.0 / (1.27 * 0.95 * crate::lying::REACH[usize::from(self.small())]))
    }
    /// As which of today's kinds the snow and the cold hide it (draw/shaders/sown/kinds.wgsl `sownAs`).
    fn follows(&self) -> u8 {
        match self {
            Own::Bush(k) if k.low() => 18,
            Own::Cactus(_) | Own::Bush(_) | Own::Left(_) => 22,
            Own::Mushroom(_) => 17,
            Own::Herb(k) => k.part,
        }
    }
    /// How it is turned, by how much it strays from that, radians.
    fn turned(&self) -> (Turned, f64) {
        match self {
            Own::Cactus(k) if k.form == LowForm::Barrel => (Turned::ToTheSun, forms::flora::cacti::LEAN_SPREAD),
            Own::Cactus(k) if k.form == LowForm::Pads => (Turned::EastWest, PADS_SPREAD),
            Own::Left(k) if k.nest == Some(Nest::Blade) => (Turned::EastWest, BLADE_SPREAD),
            Own::Left(k) if k.nest == Some(Nest::Spire) => (Turned::ToTheSun, forms::flora::cacti::LEAN_SPREAD),
            Own::Cactus(_) | Own::Mushroom(_) | Own::Bush(_) | Own::Herb(_) | Own::Left(_) => (Turned::Any, 0.0),
        }
    }
    /// Whether it stands in beds so close that its middle level is its model, as today's reeds were.
    fn beds(&self) -> bool {
        matches!(self, Own::Herb(k) if k.beds())
    }
    /// Whether it lies in the small things' cells, looked for no farther than they are.
    fn small(&self) -> bool {
        match self {
            Own::Cactus(_) => false,
            Own::Left(k) => k.form == forms::flora::remains::Form::SmallNest,
            Own::Mushroom(_) => true,
            Own::Bush(k) => k.low(),
            Own::Herb(k) => k.low(),
        }
    }
    /// Its colour far off now, before how many of it stand: a cactus's and a mushroom's in its tones, a bush's its twigs' too, its flowers', a small plant's its flowers' too.
    fn far(&self, now: &LookNow) -> [f64; 3] {
        match self {
            Own::Bush(k) => k.far(now),
            Own::Herb(k) => k.far(now),
            Own::Cactus(_) | Own::Mushroom(_) | Own::Left(_) => {
                let t = self.tint();
                core::array::from_fn(|c| t[c] * 0.5 * (now.tone_a[c] + now.tone_b[c]) * now.leaves)
            }
        }
    }
}
/// A world's own kinds, each with the things' kind its rules write it by: its low cacti, its mushrooms, its bushes, its small plants, what is left on its ground.
pub fn of_world(low: Vec<LowCactus>, fungi: Vec<Mushroom>, bushes: Vec<Shrub>, herbs: Vec<(usize, Herb)>, left: Vec<(usize, Remains)>) -> Vec<(usize, Own)> {
    let low = low.into_iter().enumerate().map(|(i, k)| (world::numbers::trees::LOW_AT + i, Own::from(k)));
    let fungi = world::numbers::fungi::KINDS.into_iter().zip(fungi.into_iter().map(Own::from));
    let bushes = world::numbers::bushes::KINDS.into_iter().zip(bushes.into_iter().map(Own::from));
    low.chain(fungi).chain(bushes).chain(herbs.into_iter().map(|(kind, k)| (kind, Own::from(k)))).chain(left.into_iter().map(|(kind, k)| (kind, Own::from(k)))).collect()
}

/// A kind's models for the card: each its corners, each told once, and which makes each corner of each triangle; a bush's plants', each in full then at its
/// middle level; its numbers in the trees' list; the ball and the leaves' colour a bush's plants have.
pub struct Made {
    models: Vec<(Vec<f32>, Vec<u32>)>,
    numbers: Tree,
    measured: Option<(Ball, [f64; 3])>,
}
/// Each of some kinds made, in full (what stands in closed beds at its middle level: `Own::beds`): on a job's thread, four low cacti some 10 ms.
pub fn made<'a>(kinds: impl IntoIterator<Item = &'a Own>) -> Vec<Made> {
    kinds.into_iter().take(MANY).map(of).collect()
}
/// One's model and its numbers: its skin its bark (mats 35 and 36 paint with it); its crown the whole of it, its bounds over its ground (only its
/// buds are leaves); a bush's leaf and its bark told as a tree's are (`pool::numbers_of`),
/// a small plant's leaf and head, a cholla's spines and wood as their own shaders read them (draw/shaders/herbs.wgsl, chollas.wgsl).
fn of(kind: &Own) -> Made {
    let (plants, measured) = kind.plants();
    let models = match &plants[..] {
        [p] => vec![told_once(if kind.beds() { &p.mid } else { &p.full })],
        all => all.iter().flat_map(|p| [told_once(&p.full), told_once(&p.mid)]).collect(),
    };
    let p = &plants[GROWN.min(plants.len() - 1)];
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for c in p.full.chunks_exact(STRIDE).filter(|c| c[1] >= 0.0) {
        for k in 0..3 {
            (lo[k], hi[k]) = (lo[k].min(f64::from(c[k])), hi[k].max(f64::from(c[k])));
        }
    }
    let none = [V4::new(1.0, 1.0, 1.0, 0.0); 2];
    let (leaf, bark) = match kind {
        Own::Bush(k) => k.painted(),
        Own::Herb(k) => k.painted(),
        Own::Cactus(k) => k.painted(),
        Own::Left(k) => k.painted(),
        Own::Mushroom(_) => ([0.0; 12], [0.0; 12]),
    };
    let part = |of: &[f64; 12], k: usize| four([of[4 * k], of[4 * k + 1], of[4 * k + 2], of[4 * k + 3]]);
    let numbers = Tree {
        u_barkA: part(&bark, 0),
        u_barkB: part(&bark, 1),
        u_barkC: part(&bark, 2),
        u_leafA: part(&leaf, 0),
        u_leafB: part(&leaf, 1),
        u_leafC: part(&leaf, 2),
        u_bark: three(p.bark),
        u_crown: three(core::array::from_fn(|k| 0.5 * (lo[k] + hi[k]))),
        u_crownSize: three(core::array::from_fn(|k| (0.5 * (hi[k] - lo[k])).max(0.03))),
        u_blooms: none,
        u_fruits: none,
        u_shares: [V4::new(1.0, 0.0, 0.0, 0.0); 2],
        u_toneAs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
        u_toneBs: [Pad { v: V3::from([1.0; 3]), pad: 0.0 }; 2],
        ..Tree::zeroed()
    };
    Made { models, numbers, measured }
}

/// A world's own kinds on the card: the kinds, their numbers in the trees' list, its flowers' colours, their block, when of its year they were told;
/// the kinds shown apart (the Ascended Editor's: `SHOWN` on), theirs; which of the world's own are left out.
pub struct Sown {
    kinds: Vec<(usize, Own)>,
    numbers: Vec<Tree>,
    shown: Vec<(usize, Own)>,
    shown_numbers: Vec<Tree>,
    blooms: Blooms,
    block: Box<Kinds>,
    told: Option<f64>,
    left: Left,
    /// The one of the world's own kinds shown where it is asked, whatever is left out.
    asked: Option<usize>,
    /// Whether they are pictures sooner (`sooner`).
    soon: bool,
}
impl Sown {
    /// Its world's flowers' colours given.
    pub fn new(blooms: Blooms) -> Sown {
        Sown { kinds: Vec::new(), numbers: Vec::new(), shown: Vec::new(), shown_numbers: Vec::new(), blooms, block: Box::new(Kinds::zeroed()), told: None, left: [false; 6], asked: None, soon: false }
    }
    /// The things' kinds they are.
    pub fn kinds(&self) -> impl Iterator<Item = usize> + Clone + '_ {
        self.kinds.iter().map(|k| k.0)
    }
    /// The things' kinds those shown apart are.
    pub fn shown_kinds(&self) -> core::ops::Range<usize> {
        SHOWN..SHOWN + self.shown.len()
    }
    /// Which sort the world's own kind is (none: not one of these).
    pub fn lies(&self, kind: usize) -> Option<Lies> {
        self.kinds.iter().find(|k| k.0 == kind).map(|k| k.1.lies())
    }
    /// Those of the world's own left out, near and far, told the card with the next beat; those shown apart never are.
    pub fn leave_out(&mut self, left: Left) {
        self.left = left;
        self.laid_out();
    }
    /// One of the world's own kinds shown where it is asked (the Ascended Editor's Model Viewer; none: none is): it keeps its ball though its sort is left out.
    pub fn ask(&mut self, kind: Option<usize>) {
        let kind = kind.filter(|k| self.lies(*k).is_some());
        if self.asked != kind {
            self.asked = kind;
            self.laid_out();
        }
    }
    /// Whether they are pictures sooner, as at the lowest quality (`Own::reach`), told the card with the next beat.
    pub fn sooner(&mut self, soon: bool) {
        if self.soon != soon {
            self.soon = soon;
            self.laid_out();
        }
    }
    /// Their block made again, but for the way the wind blows, which is the world's; told with the next beat.
    fn laid_out(&mut self) {
        let lee = self.block.lee;
        *self.block = Kinds { lee, ..block_of(self.kinds.iter().chain(&self.shown), (self.left, self.asked, self.soon)) };
        self.told = None;
    }
    fn get(&self, kind: usize) -> Option<&Own> {
        self.kinds.iter().chain(&self.shown).find(|k| k.0 == kind).map(|k| &k.1)
    }
    /// Its world's, their models given to the scene: their numbers into their block, told at once (the season's looks with the next beat).
    pub fn put(&mut self, queue: &wgpu::Queue, scene: &Scene, kinds: Vec<(usize, Own)>, made: &[Made]) {
        self.take(kinds, made);
        scene.sown_told(queue, &self.block);
        self.sway(queue, scene);
    }
    /// The kinds kept with their numbers, their block made.
    fn take(&mut self, kinds: Vec<(usize, Own)>, made: &[Made]) {
        self.kinds = measured(kinds, made);
        self.numbers = made.iter().take(self.kinds.len()).map(|m| m.numbers).collect();
        self.laid_out();
    }
    /// Kinds shown apart, past the world's own (the Ascended Editor's, any form whatever its world): their models onto the card as kinds
    /// `SHOWN` on, their numbers into their block; those shown before let go.
    pub fn show(&mut self, (device, queue): (&wgpu::Device, &wgpu::Queue), scene: &mut Scene, kinds: Vec<Own>, made: &[Made]) {
        modelled(device, self.keep_shown(kinds, made), made).into_iter().for_each(|(at, m)| scene.things.put(at, m));
        scene.sown_told(queue, &self.block);
        self.sway(queue, scene);
    }
    /// How each kind gives way to the wind, told; a number of none, or what never moves: still.
    fn sway(&self, queue: &wgpu::Queue, scene: &Scene) {
        for kind in (0..MANY).filter(|k| stone_of(*k).is_none()) {
            scene.supple_told(queue, draw::trees::PLANTS_AT + kind, self.supple(kind));
        }
    }
    /// How supple a kind is, one of its middling size.
    pub fn supple(&self, kind: usize) -> Supple {
        let ((centre, radius), [least, more]) = (self.ball(kind), self.sized(kind));
        let high = (centre[1] + radius) * (least + 0.5 * more);
        match self.get(kind) {
            Some(Own::Bush(k)) => k.form.supple(high),
            Some(Own::Herb(k)) => k.form.supple(high),
            _ => STILL,
        }
    }
    /// Those shown apart kept with their numbers, their block made again: the things' kinds they are put on the card as.
    fn keep_shown(&mut self, kinds: Vec<Own>, made: &[Made]) -> core::ops::Range<usize> {
        self.shown = measured((SHOWN..MANY).zip(kinds).collect(), made);
        self.shown_numbers = made.iter().take(self.shown.len()).map(|m| m.numbers).collect();
        self.laid_out();
        self.shown_kinds()
    }
    /// A kind's own numbers as its pictures are painted: as a plant's, in its year's look most in flower.
    pub fn painted(&self, kind: usize) -> Painted {
        let mut n = Painted::zeroed();
        n.which = kind as u32;
        let Some(k) = self.get(kind) else { return n };
        let l = k.picture_look(&self.blooms);
        let bit = |b: Option<([f64; 3], f64)>| b.map_or(V4::new(1.0, 1.0, 1.0, 0.0), |(c, share)| four([c[0], c[1], c[2], share]));
        (n.u_scale, n.u_meanLeaf, n.u_pair) = (k.scale() as f32, three(k.tint()), V2::new(6, 6));
        (n.u_toneA, n.u_toneB, n.u_leaves) = (three(l.tone[0]), three(l.tone[1]), l.leaves as f32);
        (n.u_bloom, n.u_fruit, n.u_buds) = (bit(l.bloom), bit(l.fruit), f32::from(u8::from(l.on_buds)));
        n
    }
    /// A kind's ball, what its pictures are filled by: none of a kind its world has not.
    pub fn ball(&self, kind: usize) -> ([f64; 3], f64) {
        self.get(kind).map_or(([0.0; 3], 0.0), |k| (k.ball().centre, k.ball().radius))
    }
    /// Each one's ball into those of all the things, by its kind; none of a kind of theirs neither its world nor what is shown has.
    pub fn balls_into(&self, balls: &mut Vec<Ball>) {
        balls.resize(MANY, Ball::NONE);
        for (kind, ball) in balls.iter_mut().enumerate().filter(|b| stone_of(b.0).is_none()) {
            let (centre, radius) = self.ball(kind);
            *ball = Ball { centre, radius };
        }
    }
    /// How big a kind is, m: its least, how much more at its most (`things::sized`).
    pub fn sized(&self, kind: usize) -> [f64; 2] {
        self.get(kind).map_or([0.0; 2], Own::sized)
    }
    /// Whether a kind lies in the small things' cells.
    pub fn small(&self, kind: usize) -> bool {
        self.get(kind).is_some_and(Own::small)
    }
    /// How many pixels wide a kind's model is still drawn.
    pub fn reach(&self, kind: usize) -> f64 {
        self.get(kind).map_or(22.0, |k| k.reach(self.soon))
    }
    /// How many plants a kind is; none: one model, its kind's own.
    pub fn stands(&self, kind: usize) -> usize {
        self.get(kind).map_or(0, Own::stands)
    }
    /// Which of its kind's plants one is, by a chance of its own, and what it adds to its kind as it is told.
    fn stand(&self, kind: usize, chance: f64) -> Option<(usize, f32)> {
        let k = self.get(kind).filter(|k| k.stands() > 0)?;
        let nth = ((chance * k.stands() as f64) as usize).min(k.stands() - 1);
        Some((nth, if k.blown(nth) { BLOWN } else { 0.0 }))
    }
    /// The models one is drawn by, seen so many pixels across, each with what it adds to its kind as it is told: its plant whole, its middle level, both
    /// while the one gives way to the other. None: a kind of one model.
    pub fn drawn(&self, kind: usize, chance: f64, px: f64) -> Option<[Option<(usize, f32)>; 2]> {
        let (nth, adds) = self.stand(kind, chance)?;
        // (A pixel more either way: the card works out its own.)
        Some([(px > LEVELS[0] - 1.0).then(|| (slot(kind, nth, Level::Full), adds)), (px < LEVELS[1] + 1.0).then(|| (slot(kind, nth, Level::Middle), adds + MIDDLE))])
    }
    /// The model one throws its shadow by, its plant's middle level, with what it adds to its kind.
    pub fn shaded(&self, kind: usize, chance: f64) -> Option<(usize, f32)> {
        self.stand(kind, chance).map(|(nth, adds)| (slot(kind, nth, Level::Middle), adds))
    }
    /// The model a kind's pictures are painted from.
    pub fn pictured(&self, kind: usize) -> usize {
        if self.stands(kind) > 0 { slot(kind, GROWN, Level::Full) } else { kind }
    }
    /// The way the wind always blows to where the eye is, on the chart, told where it has turned.
    pub fn blows(&mut self, queue: &wgpu::Queue, scene: &Scene, [x, z]: [f64; 2]) {
        let l = (x * x + z * z).sqrt();
        let lee = if l < 0.05 { [0.0; 4] } else { [(x / l) as f32, (z / l) as f32, 0.0, 0.0] };
        if (0..2).any(|k| (self.block.lee[k] - lee[k]).abs() > 0.02) {
            self.block.lee = lee;
            scene.sown_told(queue, &self.block);
        }
    }
    /// Whether a kind throws a shadow near though it is small: a fern, a reed, a small termites' mound.
    pub fn casts(&self, kind: usize) -> bool {
        match self.get(kind) {
            Some(Own::Herb(k)) => k.casts(),
            Some(Own::Left(k)) => k.form == forms::flora::remains::Form::SmallNest,
            _ => false,
        }
    }
    /// What stops a walker of a kind, its radius at its foot for a model a metre high: a barrel's body, a stump's trunk, a termites' mound's; none of the others, walked through as plants are.
    pub fn foot(&self, kind: usize) -> Option<f64> {
        match self.get(kind)? {
            Own::Cactus(k) if k.form == LowForm::Barrel => Some(0.5 * k.part * k.scale),
            Own::Left(k) => k.foot(),
            _ => None,
        }
    }
    /// Each kind's look at this moment of its year, the north's and the south's `later` more: told again as the season goes on.
    pub fn looks(&mut self, queue: &wgpu::Queue, scene: &Scene, (phase, later): (f64, f64)) {
        if (self.kinds.is_empty() && self.shown.is_empty()) || self.told.is_some_and(|t| (t - phase).abs() < 1e-4) {
            return;
        }
        self.told = Some(phase);
        let world = self.kinds.iter().zip(&mut self.numbers);
        for ((kind, k), n) in world.chain(self.shown.iter().zip(&mut self.shown_numbers)) {
            for (h, at) in [phase, phase + later].into_iter().enumerate() {
                let look = k.look(at, &self.blooms);
                year_told(n, h, &look);
                self.block.looks[2 * kind + h] = speck(k.far(&look), k.standing(at));
            }
            scene.sown_year_told(queue, *kind, n);
        }
        scene.sown_told(queue, &self.block);
    }
}

/// Some kinds' models on the card, each by the number it is given as: a kind's own, or each of its plants' at its two levels. On any thread that has the card.
pub(crate) fn modelled(device: &wgpu::Device, kinds: impl Iterator<Item = usize>, made: &[Made]) -> Vec<(usize, Model)> {
    let mut out = Vec::new();
    for (kind, m) in kinds.zip(made) {
        let several = m.models.len() > 1;
        for (i, (corners, triangles)) in m.models.iter().enumerate() {
            let at = if several { slot(kind, i / 2, if i % 2 == 0 { Level::Full } else { Level::Middle }) } else { kind };
            out.push((at, Model::of(device, corners, Triangles::Wide(triangles), Drawn::Sown)));
        }
    }
    out
}
/// As many kinds as are made, each bush with the ball and the leaves' colour its plants have.
fn measured(kinds: Vec<(usize, Own)>, made: &[Made]) -> Vec<(usize, Own)> {
    let mut kinds: Vec<(usize, Own)> = kinds.into_iter().take(made.len()).collect();
    for ((_, own), m) in kinds.iter_mut().zip(made) {
        if let (Own::Bush(k), Some((ball, mean))) = (own, m.measured) {
            (k.ball, k.mean) = (ball, mean);
        }
    }
    kinds
}

/// Their block, but for their looks: each one's ball, its scale, how it is turned and by how much it strays, how many stand all year
/// (none told for one shown apart: it is always there). A world's own kind left out has no ball, as one its world has not: none of it is drawn.
fn block_of<'a>(kinds: impl Iterator<Item = &'a (usize, Own)>, (left, asked, soon): (Left, Option<usize>, bool)) -> Kinds {
    let mut b = Kinds::zeroed();
    for (kind, k) in kinds.filter(|k| k.0 < MANY) {
        let (turned, spread) = k.turned();
        let (c, t) = (k.ball().centre, k.tint());
        let out = *kind < SHOWN && left[k.lies() as usize] && asked != Some(*kind);
        b.balls[*kind] = [c[0], c[1], c[2], if out { 0.0 } else { k.ball().radius }].map(|v| v as f32);
        b.own[*kind] = [k.scale() as f32, f32::from(turned as u8), spread as f32, if *kind < SHOWN { k.steady() as f32 } else { 0.0 }];
        b.ways[*kind] = [k.reach(soon) as f32, f32::from(k.follows()), f32::from(u8::from(k.stands() > 0)), 0.0];
        b.looks[2 * kind] = [t[0] as f32, t[1] as f32, t[2] as f32, 1.0];
        b.looks[2 * kind + 1] = b.looks[2 * kind];
    }
    b
}
fn three(v: [f64; 3]) -> V3<f32> {
    V3::from(v.map(|c| c as f32))
}
fn four(v: [f64; 4]) -> V4<f32> {
    V4::new(v[0] as f32, v[1] as f32, v[2] as f32, v[3] as f32)
}
/// A model's corners (`STRIDE` numbers each), each told once, and which makes each corner of each triangle.
fn told_once(mesh: &[f32]) -> (Vec<f32>, Vec<u32>) {
    let (mut corners, mut triangles, mut seen) = (Vec::new(), Vec::with_capacity(mesh.len() / STRIDE), HashMap::new());
    for c in mesh.chunks_exact(STRIDE) {
        let key: [u32; STRIDE] = core::array::from_fn(|k| c[k].to_bits());
        let next = (corners.len() / STRIDE) as u32;
        triangles.push(*seen.entry(key).or_insert_with(|| {
            corners.extend_from_slice(c);
            next
        }));
    }
    (corners, triangles)
}
/// A plant's look now in one half of the planet (`h`), as the trees' list holds it.
fn year_told(n: &mut Tree, h: usize, look: &LookNow) {
    n.u_toneAs[h] = Pad { v: three(look.tone_a), pad: 0.0 };
    n.u_toneBs[h] = Pad { v: three(look.tone_b), pad: 0.0 };
    n.u_shares[h] = V4::new(look.leaves as f32, 0.0, 0.0, 0.0);
    (n.u_blooms[h], n.u_fruits[h]) = (four(look.bloom), four(look.fruit));
    n.u_budsOf[h] = V4::new(look.buds as f32, 0.0, 0.0, 0.0);
}
/// A kind's picture's look far off: its colour now, how many stand.
fn speck(c: [f64; 3], standing: f64) -> [f32; 4] {
    [c[0] as f32, c[1] as f32, c[2] as f32, standing as f32]
}

#[cfg(test)]
mod tests {
    use super::*;
    use forms::flora::cacti::LOW_FORMS;
    use forms::flora::fungi::Form;
    use forms::place::{TreePlace, TreeWorld};

    const EARTH: TreeWorld = TreeWorld { gravity: 1.0, pressure: 1.0, mass: 29.0, oxygen: 0.21, co2: 420.0, star: 5778.0, sun: 1.0, harsh: 0.0 };
    const DESERT: TreePlace = TreePlace { warmth: [32.0, 24.0, 13.0, 22.0], rain: [0.2, 0.1, 0.15, 0.05], drying: 2.2, wind: 3.0, open: 0.9 };
    const WOOD: TreePlace = TreePlace { warmth: [17.0, 9.0, 1.0, 9.0], rain: [0.8, 0.8, 0.8, 0.8], drying: 0.6, wind: 3.0, open: 0.25 };

    /// Every number a rule writes for a thing is a stone's or one of a maker's: none left with nothing to draw it.
    #[test]
    fn every_number_is_a_stone_s_or_a_maker_s() {
        use world::numbers::{bushes, fungi, herbs, remains, trees};
        let left = forms::flora::remains::FORMS.map(|(_, f)| remains::kind_of(f));
        let plants: std::collections::BTreeSet<usize> = [&fungi::KINDS[..], &bushes::KINDS[..], &herbs::KINDS[..], &left[..]].concat().into_iter().collect();
        assert_eq!((trees::LOW_AT, forms::things::MANY), (draw::sown::AT, draw::sown::AT));
        assert!((0..draw::sown::AT).all(|k| plants.contains(&k) != forms::things::stone_of(k).is_some()), "{plants:?}");
    }

    /// A world's four low cacti, one of each form, as a hot desert's (forms/tests/cacti.rs); four of its mushrooms.
    fn four_low() -> Vec<LowCactus> {
        LOW_FORMS.iter().enumerate().map(|(k, (_, form))| LowCactus::of(*form, 3000 + k as u32, &DESERT, &EARTH)).collect()
    }
    fn four_fungi() -> Vec<Mushroom> {
        [Form::Agaric, Form::Bolete, Form::Parasol, Form::WoodTuft].map(|f| Mushroom::of(f, 9, &WOOD, &EARTH)).to_vec()
    }
    /// Eight of its bushes, tall and low.
    fn eight_bushes() -> Vec<Shrub> {
        use forms::flora::shrubs::Form as F;
        [F::Stool, F::Hedge, F::Holly, F::Bilberry, F::Heather, F::ThornBush, F::Broom, F::Understorey].map(|f| Shrub::of(f, 9, &WOOD, &EARTH)).to_vec()
    }
    /// What is left on a world's ground: a stump, driftwood, an uprooted mound, a termites' mound, a small one.
    fn five_left() -> Vec<(usize, Remains)> {
        use forms::flora::remains::{FORMS, Ground, Wood};
        let wood = Wood { thick: 0.4, bark: [0.3, 0.25, 0.2], under: [0.5, 0.42, 0.3] };
        let ground = Ground { savanna: Some(WOOD), wood: Some(wood), earth: [0.5, 0.3, 0.2], green: [0.28, 0.36, 0.15] };
        FORMS.into_iter().map(|(_, f)| (world::numbers::remains::kind_of(f), Remains::of(f, None, 7 + f as u32, &ground, &EARTH))).collect()
    }
    /// Four of its small plants: a fern, a daisy, a reed, bracken on the big cells.
    fn four_herbs() -> Vec<(usize, Herb)> {
        use forms::flora::herbs::{Form as F, Ground};
        let ground = Ground { place: WOOD, area: 1.0, turf: None };
        [(10, F::Vase), (14, F::Daisy), (38, F::Reed), (33, F::Bracken)].map(|(kind, f)| (kind, Herb::of(f, 9, &ground, &EARTH))).to_vec()
    }
    fn sown() -> Sown {
        Sown::new(forms::flora::year::BLOOMS.map(|b| b[0]))
    }

    /// A world puts its own kinds on the card as the kinds its rules write: its low cacti after today's 43, its mushrooms in today's mushroom's
    /// place and after the cacti, its bushes in today's six's and past the stones, its small plants each by its number; each its model in full (a bush its plants',
    /// whole and middle), its numbers in its block (its ball, its scale, how it is turned, whether it has a season), none for a kind it has not; every one
    /// a picture's layer.
    #[test]
    fn a_world_s_own_kinds_are_put_as_its_rules_write_them() {
        let kinds = of_world(four_low(), four_fungi(), eight_bushes(), four_herbs(), five_left());
        assert_eq!(kinds.iter().map(|k| k.0).collect::<Vec<_>>(), [43, 44, 45, 46, 17, 47, 48, 49, 0, 18, 22, 24, 34, 35, 56, 57, 10, 14, 38, 33, 9, 28, 32, 23, 58]);
        assert!(kinds.iter().all(|k| stone_of(k.0).is_none() && k.0 < crate::quarry::LAYERS && k.0 < SHOWN));
        let made = made(kinds.iter().map(|k| &k.1));
        let mut s = sown();
        s.take(kinds.clone(), &made);
        // (A bush's ball and its leaves' colour are its plants', known once they are made.)
        let kinds = measured(kinds, &made);
        for ((kind, k), m) in kinds.iter().zip(&made) {
            let plants = k.plants().0;
            let whole: Vec<&Vec<f32>> = match &plants[..] {
                [p] => vec![if k.beds() { &p.mid } else { &p.full }],
                all => all.iter().flat_map(|p| [&p.full, &p.mid]).collect(),
            };
            let several = matches!(k, Own::Left(_) | Own::Bush(_)) || matches!(k, Own::Cactus(k) if k.form == LowForm::Cholla);
            assert_eq!((s.stands(*kind), m.models.len()), if several { (STANDS, 2 * STANDS) } else { (0, 1) }, "{kind}: its plants");
            for ((corners, triangles), full) in m.models.iter().zip(whole) {
                assert_eq!(triangles.len(), full.len() / STRIDE, "{kind}: every corner of its model");
                assert!(corners.len() < full.len() && corners.len() % STRIDE == 0, "{kind}: its corners told once");
            }
            assert_eq!(s.ball(*kind), (k.ball().centre, k.ball().radius));
            assert_eq!(s.sized(*kind), k.sized());
            let p = s.painted(*kind);
            assert_eq!((p.which, p.u_scale, p.u_meanLeaf), (*kind as u32, k.scale() as f32, three(k.tint())));
            let (b, c) = (&s.block, k.ball().centre);
            assert_eq!(b.balls[*kind], [c[0] as f32, c[1] as f32, c[2] as f32, k.ball().radius as f32]);
            assert_eq!(b.own[*kind][..2], [k.scale() as f32, f32::from(k.turned().0 as u8)], "{kind}");
            assert_eq!(b.own[*kind][3] > 0.0, matches!(k, Own::Mushroom(_)), "{kind}: a mushroom alone has a season");
            let carpets = matches!(k, Own::Bush(k) if k.low());
            assert!((f64::from(b.ways[*kind][0]) - s.reach(*kind)).abs() < 1e-4, "{kind}: its model is listed as far as its picture comes in");
            assert!(!carpets || b.ways[*kind][0] >= 32.0 && b.ways[*kind][1] == 18.0, "{kind}: a low bush carpets its ground");
            // (Its picture there before its model is looked for no more, in a window 2160 points high.)
            let (most, cells) = (k.sized().iter().sum::<f64>(), crate::lying::REACH[usize::from(k.small())]);
            assert!(2.0 * k.ball().radius * most * 1875.0 / (1.27 * s.reach(*kind)) < cells, "{kind}: gone before its picture is there");
            assert!(!matches!(k, Own::Herb(h) if f32::from(h.part) != b.ways[*kind][1]), "{kind}: a small plant is hidden as its part was");
            let leaf = m.numbers.u_leafA.x > 0.0 || m.numbers.u_leafA.y > 0.0;
            assert_eq!(leaf, several || matches!(k, Own::Herb(_)), "{kind}: a bush and a small plant have a leaf of their own, a cholla its coat of spines, what is left its earth");
            let stops = matches!(k, Own::Cactus(k) if k.form == LowForm::Barrel) || matches!(kind, 9 | 23);
            assert_eq!(s.foot(*kind).is_some(), stops, "{kind}: a barrel, a stump, a termites' mound stop a walker, nothing else");
        }
        let has = |i: usize| kinds.iter().any(|k| k.0 == i);
        assert!((0..MANY).all(|i| has(i) == (s.block.balls[i][3] > 0.0)), "none of a kind it has not");
        // (At the lowest quality none is a model farther than at the others, on the card as here.)
        let far = kinds.iter().map(|k| s.reach(k.0)).collect::<Vec<_>>();
        s.sooner(true);
        assert!(kinds.iter().zip(far).all(|(k, was)| s.reach(k.0) >= was && s.block.ways[k.0][0] == s.reach(k.0) as f32));
        // (A world with none: its block empty, nothing drawn in their place.)
        s.take(Vec::new(), &[]);
        assert_eq!(*s.block, Kinds::zeroed());
        let mut balls = vec![Ball { centre: [0.0; 3], radius: 1.0 }; 3];
        s.balls_into(&mut balls);
        assert!(balls.len() == MANY && balls[0].radius == 0.0 && balls[1].radius == 1.0 && balls[23].radius == 0.0, "its own emptied, a stone's left");
    }

    /// A bush lying is drawn by one of its kind's plants, by its own chance: whole near, its middle level farther, both while the one gives way to the
    /// other; the one the wind has shaped told so; its shadow by its middle level. What has one model is drawn by it.
    #[test]
    fn a_bush_is_drawn_by_one_of_its_plants() {
        use forms::flora::shrubs::Form as F;
        let bushes = vec![Shrub::of(F::Krummholz, 9, &WOOD, &EARTH), Shrub::of(F::Hedge, 9, &WOOD, &EARTH)];
        assert!(matches!(bushes[0].ranges.marked, Marked::Blown(_)) && !matches!(bushes[1].ranges.marked, Marked::Blown(_)));
        let kinds = of_world(four_low()[..1].to_vec(), Vec::new(), bushes, Vec::new(), Vec::new());
        let made = made(kinds.iter().map(|k| &k.1));
        let mut s = sown();
        s.take(kinds, &made);
        for (kind, blown) in [(0, true), (18, false)] {
            for nth in 0..STANDS {
                let chance = (nth as f64 + 0.5) / STANDS as f64;
                let adds = if blown && nth == 2 { BLOWN } else { 0.0 };
                let (full, mid) = ((slot(kind, nth, Level::Full), adds), (slot(kind, nth, Level::Middle), adds + MIDDLE));
                assert_eq!(s.drawn(kind, chance, 400.0), Some([Some(full), None]));
                assert_eq!(s.drawn(kind, chance, 135.0), Some([Some(full), Some(mid)]));
                assert_eq!(s.drawn(kind, chance, 60.0), Some([None, Some(mid)]));
                assert_eq!(s.shaded(kind, chance), Some((mid.0, adds)));
            }
        }
        assert!(s.drawn(AT, 0.5, 60.0).is_none() && s.shaded(AT, 0.5).is_none() && s.stands(AT) == 0);
    }

    /// Kinds shown apart (the Ascended Editor's) lie past the world's own, from `SHOWN`, whatever the world has: each its ball and its numbers in
    /// its block's slot; the world's own kept as they were, and kept when the world's are put again.
    #[test]
    fn kinds_shown_apart_lie_past_the_world_s_own() {
        let kinds: Vec<Own> = four_low().into_iter().map(Own::from).collect();
        let made = made(&kinds);
        let own = |n: usize| of_world(four_low()[..n].to_vec(), Vec::new(), Vec::new(), Vec::new(), Vec::new());
        let mut s = sown();
        s.take(own(2), &made[..2]);
        assert_eq!(s.keep_shown(kinds.clone(), &made), SHOWN..SHOWN + 4);
        for (i, k) in kinds.iter().enumerate() {
            assert_eq!(s.ball(SHOWN + i), (k.ball().centre, k.ball().radius));
            assert_eq!(s.block.own[SHOWN + i][0], k.scale() as f32);
        }
        let mut balls = Vec::new();
        s.balls_into(&mut balls);
        assert!(balls[AT + 2..SHOWN].iter().all(|b| b.radius == 0.0) && balls[AT] == kinds[0].ball() && balls[SHOWN + 3] == kinds[3].ball());
        // (The world's own put again: those shown apart kept.)
        s.take(own(1), &made[..1]);
        assert_eq!((s.kinds().collect::<Vec<_>>(), s.shown_kinds()), (vec![AT], SHOWN..SHOWN + 4));
        assert_eq!(s.block.balls[SHOWN + 1][3], kinds[1].ball().radius as f32);
        assert_eq!(s.ball(AT + 1).1, 0.0, "none of a kind neither has");
    }

    /// A sort left out has no ball on the card, near or far, one shown apart keeps its own; back as they were once no longer left out; the wind the same all along.
    #[test]
    fn a_sort_left_out_is_none_of_it_on_the_card() {
        let own = || of_world(four_low(), four_fungi(), eight_bushes(), four_herbs(), five_left());
        let kinds: Vec<Own> = own().into_iter().map(|k| k.1).collect();
        let models = made(&kinds);
        let mut s = sown();
        s.take(own(), &models);
        let (at, apart) = (s.kinds().collect::<Vec<_>>(), s.keep_shown(kinds[..4].to_vec(), &models[..4]));
        let whole = s.block.balls;
        s.block.lee = [0.6, 0.8, 0.0, 0.0];
        for sort in [Lies::Bushes, Lies::SmallPlants, Lies::Mushrooms, Lies::Cacti, Lies::Wood] {
            let left: Left = core::array::from_fn(|k| k == sort as usize);
            s.leave_out(left);
            for kind in &at {
                assert_eq!(s.block.balls[*kind][3] == 0.0, s.lies(*kind) == Some(sort), "{sort:?}, kind {kind}");
            }
            assert!(apart.clone().all(|k| s.block.balls[k] == whole[k] && s.lies(k).is_none()), "those shown apart");
        }
        // (All left out, the one asked for is there alone.)
        s.leave_out([true; 6]);
        s.ask(Some(at[0]));
        assert!(at.iter().all(|k| (s.block.balls[*k] == whole[*k]) == (*k == at[0])), "the one asked for, alone");
        s.ask(None);
        s.leave_out([false; 6]);
        assert!(s.block.balls == whole && s.block.lee == [0.6, 0.8, 0.0, 0.0], "the wind blows as it did");
    }

    /// Far off a kind is its colour in its tones now: a cactus always there, a mushroom in its autumn alone.
    #[test]
    fn a_kind_far_off_is_its_colour_and_its_season_s() {
        let (cactus, agaric) = (Own::from(four_low().remove(0)), Own::from(four_fungi().remove(0)));
        for phase in [0.0, 0.3, 0.5, 0.9] {
            for k in [&cactus, &agaric] {
                let s = speck(k.far(&k.look(phase, &forms::flora::year::BLOOMS.map(|b| b[0]))), k.standing(phase));
                assert!((0..3).all(|c| (f64::from(s[c]) - k.tint()[c]).abs() < 1e-3), "{phase}: {s:?}");
            }
            assert_eq!(cactus.standing(phase), 1.0);
        }
        assert!(agaric.standing(0.5) == 1.0 && agaric.standing(0.0) == 0.0 && agaric.standing(0.9) == 0.0);
    }
}
