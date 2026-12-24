//! How much a wood's leaves and needles lie on the ground, and how fresh, by the time of year (docs/rust-plan/20-the-ground/12-fallen-leaves.md): told to the
//! rules of land in `u_shed` (world/rules/shed.wgsl).

/// In the middle of summer, autumn, winter and spring, under a wood that hides the sky: how much of the ground was shed on, and how many of those leaves are
/// fresh. Broad leaves fall in autumn, lie brown through the winter, are half gone by spring; needles fall all the year.
const LIE: [[[f64; 2]; 4]; 2] = [[[0.14, 0.12], [1.0, 0.72], [0.8, 0.04], [0.42, 0.0]], [[0.5, 0.1], [0.62, 0.2], [0.6, 0.12], [0.5, 0.08]]];

/// At a time of year (0 the middle of summer, 0.25 of autumn), broad leaves (0) or needles (1), under so much of a wood.
pub fn lie(kind: usize, season: f64, under: f64) -> [f64; 2] {
    let s = season.rem_euclid(1.0) * 4.0;
    let (a, u) = (s.floor() as usize % 4, s.fract());
    let of = &LIE[kind.min(1)];
    let [much, fresh] = core::array::from_fn(|i| of[a][i] * (1.0 - u) + of[(a + 1) % 4][i] * u);
    [much * under.clamp(0.0, 1.0), fresh]
}

/// Both halves of a planet's: the north's at its season, the south's so much later in its year; broad leaves', then needles'.
pub fn halves(season: f64, later: f64) -> [[f32; 4]; 2] {
    [season, season + later].map(|s| {
        let ([a, b], [c, d]) = (lie(0, s, 1.0), lie(1, s, 1.0));
        [a, b, c, d].map(|v| v as f32)
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Autumn is thick and fresh, winter brown, summer nearly bare; nothing lies where no wood stands; a year goes round; the south is half a year off.
    #[test]
    fn they_follow_the_year() {
        let [summer, autumn, winter, spring] = [0.0, 0.25, 0.5, 0.75].map(|s| lie(0, s, 1.0));
        assert!(autumn[0] > 0.9 && autumn[1] > 0.5, "{autumn:?}");
        assert!(winter[0] < autumn[0] && winter[1] < 0.1, "{winter:?}");
        assert!(spring[0] < winter[0] && summer[0] < 0.2, "{spring:?} {summer:?}");
        assert_eq!(lie(0, 0.25, 0.0)[0], 0.0);
        assert_eq!(lie(1, -0.75, 1.0), lie(1, 0.25, 1.0));
        assert_eq!(halves(0.25, 0.5)[1], halves(0.75, 0.5)[0]);
    }
}
