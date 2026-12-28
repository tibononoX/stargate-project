//! A world's fields of flowers, as its rules lay them (world/rules/fields.wgsl; docs/plant-maker-plan/27-many-more-flowers.md): how much of its open ground they take, by
//! its seed; and which of its small plants stand in them, on which ground: what their colour from afar is told by (desk/src/sown.rs).
use base::stream::Stream;

use super::four;
use super::herbs::KINDS;
use crate::given::World_;

/// Its own draw's.
const HOW_MUCH: u32 = 6136;
/// From how much of their pattern on there is a field, by how many a world has: the fewest, the most (some 1 to 15 % of its open ground: a test).
const FROM: [f64; 2] = [0.745, 0.615];
/// How much more in a desert.
const DESERT: f64 = 0.05;
/// The four sorts of ground that have them, each by the covers of the rules' `fieldGround_`, the one whose flowers tell its colour first.
pub const GROUNDS: [&[usize]; 4] = [&[5], &[6, 7], &[2, 19], &[9, 18]];
/// The parts whose flowers stand in them, in their bands' order (herbPlaces.wgsl `fieldHere_`).
pub const PARTS: [usize; 4] = [14, 15, 16, 21];

/// How many fields a world has, 0 the fewest to 1: most have few.
pub fn rich(seed: u32) -> f64 {
    Stream::new(seed, HOW_MUCH).share().powf(1.4)
}
/// A block told of them; none where it has no small plants.
pub fn laid(w: &mut World_, seed: u32) {
    if w.herbMany_ > 0.0 {
        w.fields_ = four([(FROM[0] + (FROM[1] - FROM[0]) * rich(seed)) as f32, DESERT as f32, 0.0, 0.0]);
    }
}
/// Of each sort of ground the thing's kind that stands in each band, as the rules find it: its part's, else the next one's its cover has; none where it has no flower.
pub fn kinds(w: &World_) -> [[Option<usize>; 4]; 4] {
    let at = |cover: usize, part: usize| {
        let i = cover * KINDS.len() + KINDS.iter().position(|k| *k == part)?;
        let row = w.herbHere_[i / 4];
        Some([row.x, row.y, row.z, row.w][i % 4] as usize).filter(|k| *k > 0)
    };
    GROUNDS.map(|covers| core::array::from_fn(|n| covers.iter().find_map(|c| (0..4).find_map(|k| at(*c, PARTS[(n + k) % 4])))))
}
impl crate::worlds::Placed {
    /// `kinds`, for who holds a world alone.
    pub fn fielded(&self) -> [[Option<usize>; 4]; 4] {
        kinds(&self.numbers)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rules' covers and parts are these; some worlds have hardly any field, some many, most few.
    #[test]
    fn the_rules_fields_are_these() {
        let text = include_str!("../../rules/fields.wgsl");
        for (n, covers) in GROUNDS.iter().enumerate() {
            let said = covers.iter().map(|c| format!("cover == {c}")).collect::<Vec<_>>().join(" || ");
            assert!(text.contains(&format!("{n}, {said})")), "{n}: {said}");
        }
        assert!(include_str!("../../rules/herbPlaces.wgsl").contains("select(14 + n, 21, n == 3)") && PARTS == [14, 15, 16, 21]);
        let all: Vec<f64> = (0..1000).map(rich).collect();
        assert!(all.iter().filter(|r| **r < 0.3).count() > 350 && all.iter().any(|r| *r > 0.95) && all.iter().any(|r| *r < 0.01));
    }
}
