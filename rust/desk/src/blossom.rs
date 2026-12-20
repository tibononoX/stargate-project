//! The small blossoming trees' flowers: their world's colour, and how many of their leaves' places are flowers at a moment of their year (today's
//! `camera/treeYear.ts` `forestLooks`, `FLOWERS`).
use world::worlds::Placed;

/// Which of the kinds is the small blossoming tree (`world::numbers::kinds::Kind`).
pub const KIND: usize = 8;
/// How long it stands in flower, of its year: its flowers' middle, how wide, how many of its leaves' places are flowers at the most.
const FLOWERS: [f64; 3] = [0.02, 0.055, 0.5];

/// Its flowers' colour on a world.
pub fn colour(p: &Placed) -> [f32; 3] {
    world::numbers::own_forms::blooms_of(p.mapped.facts.seed)[3].map(|c| c as f32)
}
/// How many of its leaves' places are flowers at a moment of its year (0 its spring's equinox).
pub fn flowering(phase: f64) -> f32 {
    let off = ((((phase - FLOWERS[0] + 0.5) % 1.0) + 1.0) % 1.0 - 0.5).abs() / FLOWERS[1];
    (FLOWERS[2] * (1.0 - off * off).max(0.0)) as f32
}

#[cfg(test)]
mod tests {
    use super::flowering;

    /// A blossoming tree's flowers: half its leaves' places at the most, a fiftieth of its year after its spring's equinox; none a twentieth of a year
    /// either side, whichever year it is counted in.
    #[test]
    fn a_blossoming_tree_flowers_a_short_while() {
        assert!((flowering(0.02) - 0.5).abs() < 1e-6 && (flowering(1.02) - 0.5).abs() < 1e-6 && (flowering(-0.98) - 0.5).abs() < 1e-6);
        assert!(flowering(0.0) > 0.4 && flowering(0.99) > 0.3 && flowering(0.05) > 0.3);
        assert_eq!([flowering(0.08), flowering(0.96), flowering(0.5)], [0.0; 3]);
    }
}
