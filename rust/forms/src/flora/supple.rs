//! How each thing that grows gives way to the wind (docs/plant-maker-plan/21-the-wind.md; the owner, 2026-12-23: "I want you to let the vegetation
//! react to wind (when appropriate)"): by what it is. Grass, reeds, palms and willows go with a breath, boughs' ends with a breeze, trunks hardly; a
//! cactus, a cushion, a mushroom, a mat, a stump never (docs/flora/03, "The wind"). What the card does with it: draw/shaders/sway.wgsl.
use super::herbs::Form as Small;
use super::shrubs::Form as Bush;
use crate::species::{Build, Form, Whole};

/// How far over its top goes for each metre of its height, how far a bough's end swings for each metre it reaches out, how far its twigs flutter, m, all
/// in a wind of 1 (a gale's 0.9, a light one's 0.2); how long one of its sways takes there and back, s.
pub type Supple = [f64; 4];
/// What never moves.
pub const STILL: Supple = [0.0; 4];

/// How long one sway takes of what stands so high, m: 1.5 s at 12 m, 2.7 s at 25 m, 4.5 s at 50 m (docs/flora/03 [F145]); a small one's its own.
fn sway(high: f64) -> f64 {
    (0.24 * high.max(0.0).powf(0.75)).max(0.8)
}

impl Whole {
    /// One of its trees `high` metres high; a dead one's bare boughs catch little.
    pub fn supple(&self, high: f64, dead: bool) -> Supple {
        let g = &self.genes;
        // (A slender trunk goes over farther than a stout one: 30 times as high as thick, as most are; a baobab's hardly.)
        let slim = (g.tall / (60.0 * g.foot.max(0.01))).clamp(0.25, 1.4);
        let [lean, bough, twig] = match (self.build, self.form) {
            (Build::Ribbed { .. }, _) => return STILL,
            // (Bamboo bows deepest of all.)
            (Build::Culms { .. }, _) => [0.11, 0.05, 0.05],
            // (A palm streams, its trunk bowing; a tree fern's fronds alone; stiff leaves on forks or on a stem hardly.)
            (_, Form::Palm) => [0.06 * slim, 0.1, 0.03],
            (_, Form::Fern) => [0.02, 0.09, 0.03],
            (Build::Plume { .. }, _) => [0.01, 0.03, 0.01],
            (Build::Spire { .. }, _) => [0.03 * slim, 0.035, 0.015],
            // (One that weeps hangs loose.)
            (Build::Crown, _) if g.rise_side < -0.05 => [0.045 * slim, 0.09, 0.05],
            (Build::Crown, _) if self.matter.leaf.needles.is_some() => [0.03 * slim, 0.035, 0.015],
            (Build::Crown, _) => [0.045 * slim, 0.055, 0.04],
        };
        let k = if dead { 0.3 } else { 1.0 };
        [k * lean, k * bough, k * twig, sway(high)]
    }
}
impl Small {
    /// One `high` metres high.
    pub fn supple(self, high: f64) -> Supple {
        let [lean, bough] = match self {
            Small::Lichen | Small::Cushion | Small::Moss | Small::Creeper | Small::Pads | Small::Candles | Small::Pencils | Small::Knees => return STILL,
            Small::Feather | Small::Tuft | Small::Cotton => [0.55, 0.2],
            Small::Reed | Small::Plume | Small::Bell | Small::Cup => [0.4, 0.15],
            Small::Daisy | Small::Umbel | Small::Globe | Small::Tussock | Small::Mops => [0.3, 0.15],
            Small::Rushes | Small::Clubs | Small::Spire | Small::Horsetail => [0.2, 0.08],
            Small::Vase | Small::OakFern | Small::Bracken => [0.14, 0.2],
            Small::Shuttlecock | Small::Tongue | Small::TallHerb | Small::Thistle | Small::Paddles | Small::Hearts | Small::Hummock => [0.1, 0.14],
            // (Thick or sword leaves: its mast alone sways, high over them.)
            Small::Rosette => [0.05, 0.0],
            Small::Swords => [0.1, 0.05],
        };
        [lean, bough, 0.0, sway(high)]
    }
}
impl Bush {
    /// One `high` metres high.
    pub fn supple(self, high: f64) -> Supple {
        let [lean, bough, twig] = match self {
            Bush::Mat | Bush::Krummholz | Bush::Cushion => return STILL,
            Bush::Broom | Bush::Tamarisk | Bush::TreeHeath | Bush::Osier => [0.09, 0.13, 0.025],
            Bush::Stool | Bush::Canes | Bush::Briar | Bush::Thicket | Bush::Raisin | Bush::Creosote | Bush::Elder | Bush::Mallee => [0.06, 0.1, 0.025],
            Bush::Saxaul | Bush::Lavender | Bush::Wands | Bush::Understorey | Bush::Melastome | Bush::Hibiscus | Bush::Tufts | Bush::DwarfBirch => [0.045, 0.08, 0.02],
            Bush::Hedge | Bush::Holly | Bush::Rosebay | Bush::Bilberry | Bush::Heather | Bush::GreyShrub | Bush::RockRose | Bush::Rosemary | Bush::Umbrella => {
                [0.025, 0.045, 0.012]
            }
            Bush::DwarfPine | Bush::Juniper | Bush::ThornBush | Bush::Mound | Bush::Manzanita | Bush::Sugarbush | Bush::Gorse | Bush::Hebe => [0.015, 0.03, 0.008],
        };
        [lean, bough, twig, sway(high)]
    }
}

#[cfg(test)]
mod tests {
    use super::super::{herbs, shrubs};
    use super::*;

    /// Each small plant and each bush within what a plant may do: its top over by less than its height in a gale, its boughs less than they reach out;
    /// what lies close, thick or hard never moves; a reed goes farther than a fern, a broom than a holly.
    #[test]
    fn each_gives_way_as_much_as_it_is_supple() {
        let small: Vec<(&str, Supple)> = herbs::FORMS.iter().map(|(n, f)| (*n, f.supple(0.5))).collect();
        let bushes: Vec<(&str, Supple)> = shrubs::FORMS.iter().map(|(n, f)| (*n, f.supple(1.5))).collect();
        for (name, s) in small.iter().chain(&bushes) {
            assert!(*s == STILL || (s[3] >= 0.8 && s[0] > 0.0 && s[0] < 0.6 && (0.0..0.25).contains(&s[1]) && (0.0..0.03).contains(&s[2])), "{name}: {s:?}");
        }
        assert_eq!((small.iter().filter(|s| s.1 == STILL).count(), bushes.iter().filter(|s| s.1 == STILL).count()), (8, 3));
        assert!(Small::Reed.supple(2.0)[0] > Small::Vase.supple(2.0)[0] && Bush::Broom.supple(1.5)[0] > Bush::Holly.supple(1.5)[0]);
    }
    /// A tall tree sways slowly, a low one fast, as they were measured to.
    #[test]
    fn a_tall_one_sways_slowly() {
        assert!((sway(12.0) - 1.55).abs() < 0.1 && (sway(25.0) - 2.7).abs() < 0.1 && (sway(50.0) - 4.5).abs() < 0.1 && sway(0.2) == 0.8);
    }
}
