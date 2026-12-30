//! One of a world's own kinds, whichever maker's (its low cacti, its mushrooms, its bushes, its small plants, what is left on its ground, what creeps over
//! it): what the card is told of it, asked alike.
use draw::sown::Turned;
use forms::climbers::creep::patch::{self, Patch};
use forms::flora::Plant;
use forms::flora::cacti::{LowCactus, LowForm};
use forms::flora::fungi::Mushroom;
use forms::flora::herbs::Herb;
use forms::flora::remains::{Nest, Remains};
use forms::flora::shrubs::{GROWN, Marked, STANDS, Shrub};
use forms::flora::year::{Blooms, Look, LookNow};
use forms::year::Habit;
use forms::things::Ball;
use crate::glowing::{Glow, Glows};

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
    Creeper(Box<Patch>),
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
impl From<Patch> for Own {
    fn from(k: Patch) -> Own {
        Own::Creeper(Box::new(k))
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
    pub(super) fn plants(&self) -> (Vec<Plant>, Option<(Ball, [f64; 3])>) {
        match self {
            Own::Cactus(k) => (k.plants(), None),
            Own::Mushroom(k) => (vec![k.made()], None),
            Own::Herb(k) => (vec![k.made()], None),
            Own::Left(k) => (k.plants(), None),
            Own::Creeper(k) => (k.plants(), None),
            Own::Bush(k) => {
                let made = k.made();
                (made.plants, Some((made.ball, made.mean)))
            }
        }
    }
    /// How many plants it is, each at two levels (`draw::stones::slot`); none: one model, its kind's.
    pub(super) fn stands(&self) -> usize {
        match self {
            Own::Bush(_) => STANDS,
            Own::Left(_) => forms::flora::remains::EACH,
            Own::Creeper(_) => patch::EACH,
            Own::Cactus(k) if k.stands() > 1 => k.stands(),
            Own::Herb(k) if k.stemmed() && !k.beds() => 1,
            _ => 0,
        }
    }
    /// How many times nearer than the others' its whole model gives way to its middle one (`draw::sown::LEVELS`): a small plant's, whole from 75 pixels across.
    pub(super) fn nearer(&self) -> f64 {
        if matches!(self, Own::Herb(_)) { 2.0 } else { 1.0 }
    }
    /// Whether one of its plants is one the wind has shaped.
    pub(super) fn blown(&self, nth: usize) -> bool {
        matches!(self, Own::Bush(k) if nth == GROWN + 1 && matches!(k.ranges.marked, Marked::Blown(_)))
    }
    pub(super) fn ball(&self) -> Ball {
        match self {
            Own::Cactus(k) => k.ball,
            Own::Mushroom(k) => k.ball,
            Own::Bush(k) => k.ball,
            Own::Herb(k) => k.ball,
            Own::Left(k) => k.ball,
            Own::Creeper(k) => k.ball,
        }
    }
    pub(super) fn scale(&self) -> f64 {
        match self {
            Own::Cactus(k) => k.scale,
            Own::Mushroom(k) => k.scale,
            Own::Bush(k) => k.scale,
            Own::Herb(k) => k.scale,
            Own::Left(k) => k.scale,
            Own::Creeper(k) => k.scale,
        }
    }
    pub(super) fn sized(&self) -> [f64; 2] {
        match self {
            Own::Cactus(k) => k.sized,
            Own::Mushroom(k) => k.sized,
            Own::Bush(k) => k.sized,
            Own::Herb(k) => k.sized,
            Own::Left(k) => k.sized,
            Own::Creeper(_) => patch::SIZED,
        }
    }
    /// What its pictures far off are tinted from: a cactus's skin (its only leaves are its buds' cards), a cholla's through its spines, a mushroom's mean, a bush's leaves'.
    pub(super) fn tint(&self) -> [f64; 3] {
        match self {
            Own::Cactus(k) => k.seen(),
            Own::Mushroom(k) => k.mean,
            Own::Bush(k) => k.mean,
            Own::Herb(k) => k.mean,
            Own::Left(k) => k.mean,
            Own::Creeper(k) => k.mean,
        }
    }
    /// Its year's look its pictures are painted in: most in flower.
    pub(super) fn picture_look(&self, blooms: &Blooms) -> Look {
        match self {
            Own::Cactus(k) => k.picture_look(Some(blooms)),
            Own::Mushroom(k) => k.picture_look(),
            Own::Bush(k) => k.picture_look(),
            Own::Herb(k) => k.picture_look(),
            Own::Left(k) => k.picture_look(),
            Own::Creeper(k) => k.picture_look(),
        }
    }
    pub(super) fn look(&self, phase: f64, blooms: &Blooms) -> LookNow {
        match self {
            Own::Cactus(k) => k.look(phase, Some(blooms)),
            Own::Mushroom(k) => k.look(),
            Own::Bush(k) => k.look(phase),
            Own::Herb(k) => k.look(phase),
            Own::Left(k) => k.look(),
            Own::Creeper(k) => k.look(phase),
        }
    }
    /// How smooth a skin of wax its leaves have, 0 to 1 (what creeps as every climber's, in the shader).
    pub(super) fn waxed(&self) -> f64 {
        match self {
            Own::Bush(k) => k.leaf.waxed(k.habit == Habit::Keeps),
            Own::Herb(k) => k.form.waxed(),
            Own::Cactus(_) | Own::Mushroom(_) | Own::Left(_) | Own::Creeper(_) => 0.0,
        }
    }
    /// What of it glows by night on such a world, a kind of this number of the things'.
    pub(super) fn glow(&self, kind: usize, of: &Glows) -> Option<Glow> {
        use world::numbers::{bushes, fungi};
        let nth = |all: &[usize]| all.iter().position(|k| *k == kind).unwrap_or(0);
        match self {
            Own::Cactus(_) => None,
            Own::Mushroom(_) => of.mushroom(nth(&fungi::KINDS)),
            Own::Bush(_) => of.bush(nth(&bushes::KINDS)),
            Own::Herb(k) => of.small(kind, k.form),
            Own::Left(k) => of.left(k.form),
            Own::Creeper(_) => of.creeping(),
        }
    }
    pub(super) fn lies(&self) -> Lies {
        match self {
            Own::Cactus(_) => Lies::Cacti,
            Own::Mushroom(_) => Lies::Mushrooms,
            Own::Bush(_) => Lies::Bushes,
            Own::Herb(_) => Lies::SmallPlants,
            Own::Left(_) => Lies::Wood,
            Own::Creeper(_) => Lies::SmallPlants,
        }
    }
    /// How many of it stand at `phase` of its year where there are winters; how many all year where there are none (0: every one, always).
    pub(super) fn standing(&self, phase: f64) -> f64 {
        match self {
            Own::Cactus(_) | Own::Bush(_) | Own::Herb(_) | Own::Left(_) => 1.0,
            // (Bare, its runners alone are left to see from afar.)
            Own::Creeper(k) => 0.35 + 0.65 * k.look(phase).leaves,
            Own::Mushroom(k) => k.standing(phase),
        }
    }
    pub(super) fn steady(&self) -> f64 {
        match self {
            // (Always there, its flowers closing by night: draw/shaders/sown/opens.wgsl.)
            Own::Herb(k) if k.closes() => -1.0,
            Own::Cactus(_) | Own::Bush(_) | Own::Herb(_) | Own::Left(_) | Own::Creeper(_) => 0.0,
            Own::Mushroom(k) => k.steady,
        }
    }
    /// How many pixels wide its model is still drawn, its picture from there on (what carpets the ground sooner, what is thin farther): its middle level
    /// is some hundreds of triangles, and the change is seen the less the smaller it comes (the owner, 2026-12-25: "do it for everything using impostors";
    /// docs/plant-maker-plan/26). None by a picture larger than its own 32 points; one of the big cells, few on the ground, to near half as wide as it was;
    /// at the lowest quality (`soon`) as wide as it was till then.
    pub(super) fn reach(&self, soon: bool) -> f64 {
        let was = match self {
            Own::Bush(k) if k.low() => 48.0,
            Own::Cactus(_) | Own::Bush(_) | Own::Mushroom(_) | Own::Left(_) | Own::Creeper(_) => 22.0,
            Own::Herb(k) => k.ranges.reach,
        };
        let kept = if !soon && was > PICTURED { PICTURED } else if soon || self.small() || matches!(self, Own::Left(_)) { was } else { 0.55 * was };
        // (A wide one is a picture sooner, before it is farther than anything near is looked for, `lying::REACH`, in a window as high as there are.)
        let widest = 2.0 * self.ball().radius * self.sized().iter().sum::<f64>();
        kept.max(widest * 1875.0 / (1.27 * 0.95 * crate::lying::REACH[usize::from(self.small())]))
    }
    /// As which of today's kinds the snow and the cold hide it (draw/shaders/sown/kinds.wgsl `sownAs`).
    pub(super) fn follows(&self) -> u8 {
        match self {
            Own::Bush(k) if k.low() => 18,
            Own::Creeper(_) => 18,
            // (A cushion, a moss, a lichen: under the snow, as what carpets the ground, not a stone standing out of it.)
            Own::Herb(k) if k.heaped() => 18,
            Own::Cactus(_) | Own::Bush(_) | Own::Left(_) => 22,
            Own::Mushroom(_) => 17,
            Own::Herb(k) => k.part,
        }
    }
    /// How it is turned, by how much it strays from that, radians.
    pub(super) fn turned(&self) -> (Turned, f64) {
        match self {
            Own::Cactus(k) if k.form == LowForm::Barrel => (Turned::ToTheSun, forms::flora::cacti::LEAN_SPREAD),
            Own::Cactus(k) if k.form == LowForm::Pads => (Turned::EastWest, PADS_SPREAD),
            Own::Left(k) if k.nest == Some(Nest::Blade) => (Turned::EastWest, BLADE_SPREAD),
            Own::Left(k) if k.nest == Some(Nest::Spire) => (Turned::ToTheSun, forms::flora::cacti::LEAN_SPREAD),
            Own::Herb(k) if k.heaped() => (Turned::Lying, 0.0),
            Own::Cactus(_) | Own::Mushroom(_) | Own::Bush(_) | Own::Herb(_) | Own::Left(_) | Own::Creeper(_) => (Turned::Any, 0.0),
        }
    }
    /// Whether it stands in beds so close that its middle level is its model, as today's reeds were.
    pub(super) fn beds(&self) -> bool {
        matches!(self, Own::Herb(k) if k.beds())
    }
    /// Whether it lies in the small things' cells, looked for no farther than they are.
    pub(super) fn small(&self) -> bool {
        match self {
            Own::Cactus(_) => false,
            Own::Left(k) => k.form == forms::flora::remains::Form::SmallNest,
            Own::Mushroom(_) | Own::Creeper(_) => true,
            Own::Bush(k) => k.low(),
            Own::Herb(k) => k.low(),
        }
    }
    /// How much of that is its flowers', where they are of several sorts, and those sorts' colours.
    pub(super) fn bloomed(&self, now: &LookNow) -> (f64, [[f64; 3]; 4]) {
        if let Own::Herb(k) = self { k.bloomed(now) } else { (0.0, [[0.0; 3]; 4]) }
    }
    /// What a field of it is from afar now (world/rules/fieldsSeen.wgsl): its colour, how much of it.
    pub(super) fn field(&self, now: &LookNow) -> ([f64; 3], f64) {
        if let Own::Herb(k) = self { k.field(now) } else { ([0.0; 3], 0.0) }
    }
    /// Its colour far off now, before how many of it stand: a cactus's and a mushroom's in its tones, a bush's its twigs' too, its flowers', a small plant's its flowers' too.
    pub(super) fn far(&self, now: &LookNow) -> [f64; 3] {
        match self {
            Own::Bush(k) => k.far(now),
            Own::Herb(k) => k.far(now),
            Own::Creeper(k) => {
                let now = k.look_seen(now);
                core::array::from_fn(|c| k.mean[c] * now[c])
            }
            Own::Cactus(_) | Own::Mushroom(_) | Own::Left(_) => {
                let t = self.tint();
                core::array::from_fn(|c| t[c] * 0.5 * (now.tone_a[c] + now.tone_b[c]) * now.leaves)
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::Sown;
    use super::*;

    /// What creeps over its woods' ground, the last number there is: four patches at two levels, a picture's layer, there before its model is looked
    /// for no more.
    #[test]
    fn what_creeps_is_the_last_kind() {
        use forms::climbers::{Climber, Form, Leaf, Section};
        let cols = [[0.2, 0.32, 0.12], [0.14, 0.24, 0.1]];
        let its = Climber { form: Form::Ivy, seed: 5, girth: 0.02, many: 4.0, high: 0.8, long: 0.42, cover: 0.8, load: 0.4, leaf: Leaf::Lobed, section: Section::Round, hand: 1.0, falls: false, cols, wood: [0.3; 3] };
        let (kind, k) = (world::numbers::creeping::KIND, Own::from(Patch::of(5, its, forms::climbers::creep::Season::of(5, &its, None))));
        let made = super::super::made([&k]);
        let mut s = Sown::new(forms::flora::year::BLOOMS.map(|b| b[0]));
        s.take(vec![(kind, k)], &made);
        assert!(kind + 1 == draw::sown::MANY && kind < crate::quarry::LAYERS && s.small(kind) && !s.casts(kind));
        assert_eq!((s.stands(kind), made[0].models.len()), (4, 8));
        let most = 2.0 * s.ball(kind).1 * s.sized(kind).iter().sum::<f64>();
        assert!(most * 1875.0 / (1.27 * s.reach(kind)) < crate::lying::REACH[1]);
    }
}
