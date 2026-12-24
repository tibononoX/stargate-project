//! Fallen leaves in the viewer (docs/rust-plan/20-the-ground/12-fallen-leaves.md): how many lie under a wood, and how fresh, by the time of year; the world's
//! colours at another season than its own.
use base::num::Pad;
use world::given::Frame;
use world::sky::Sky;

/// What may have fallen on a ground, by its name and its file (`ascended/textures/on/`).
pub const FALLEN: [(&str, &str); 2] = [("Broad leaves", "leaves"), ("Needles", "needles")];
/// The seasons a year is told by, each a quarter after the one before it: the world's tones have them so (`world/src/sky/seasons.rs`).
pub const SEASONS: [&str; 4] = ["Summer", "Autumn", "Winter", "Spring"];

/// In the middle of each season, under a wood that hides the sky: how much of the ground was shed on, and how many of those leaves are fresh. Broad leaves fall
/// in autumn, lie brown through the winter, are half gone by spring; needles fall all the year.
const LIE: [[[f64; 2]; 4]; 2] = [[[0.14, 0.12], [1.0, 0.72], [0.8, 0.04], [0.42, 0.0]], [[0.5, 0.1], [0.62, 0.2], [0.6, 0.12], [0.5, 0.08]]];

/// At a time of year (0 the middle of summer, 0.25 of autumn), of `FALLEN`'s kind, under so much of a wood.
pub fn lie(kind: usize, season: f64, under: f64) -> [f64; 2] {
    let s = season.rem_euclid(1.0) * 4.0;
    let (a, u) = (s.floor() as usize % 4, s.fract());
    let of = &LIE[kind.min(1)];
    let [much, fresh] = core::array::from_fn(|i| of[a][i] * (1.0 - u) + of[(a + 1) % 4][i] * u);
    [much * under.clamp(0.0, 1.0), fresh]
}

/// A world's numbers with its lands' and its woods' colours as they are in that season, both its halves.
pub fn seasoned(sky: &Sky, numbers: &Frame, season: usize) -> Box<Frame> {
    let mut f = Box::new(*numbers);
    let phase = season as f64 / SEASONS.len() as f64;
    let mut now = Box::new([[0.0; 3]; world::numbers::covers::COVERS.len() * 6]);
    sky.tones.now(phase, &mut now);
    // (Its south half a year off: the same here, whichever a piece of ground is lit as.)
    let half = now.len() / 2;
    now.copy_within(..half, half);
    for (to, tone) in f.u_tones.iter_mut().zip(now.iter()) {
        *to = Pad { v: (*tone).into(), pad: 0.0 };
    }
    f
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Autumn is thick and fresh, winter brown, summer nearly bare; nothing lies where no wood stands; a year goes round.
    #[test]
    fn they_follow_the_year() {
        let [summer, autumn, winter, spring] = [0.0, 0.25, 0.5, 0.75].map(|s| lie(0, s, 1.0));
        assert!(autumn[0] > 0.9 && autumn[1] > 0.5, "{autumn:?}");
        assert!(winter[0] < autumn[0] && winter[1] < 0.1, "{winter:?}");
        assert!(spring[0] < winter[0] && summer[0] < 0.2, "{spring:?} {summer:?}");
        assert_eq!(lie(0, 0.25, 0.0)[0], 0.0);
        assert_eq!(lie(1, -0.75, 1.0), lie(1, 0.25, 1.0));
    }
}
