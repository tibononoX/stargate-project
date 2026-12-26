//! Fallen leaves in the viewer (docs/rust-plan/20-the-ground/12-fallen-leaves.md): how many lie under a wood, and how fresh, by the time of year; the world's
//! colours at another season than its own.
use base::num::Pad;
use world::given::Frame;
use world::sky::Sky;

/// What may have fallen on a ground, by its name and its file (`ascended/textures/on/`).
pub const FALLEN: [(&str, &str); 2] = [("Broad leaves", "leaves"), ("Needles", "needles")];
/// The seasons a year is told by, each a quarter after the one before it: the world's tones have them so (`world/src/sky/seasons.rs`).
pub const SEASONS: [&str; 4] = ["Summer", "Autumn", "Winter", "Spring"];

pub use world::sky::shed::lie;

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
    // (As many as lie then, the same both sides too.)
    f.u_shed = world::sky::shed::halves(phase, 0.0).map(Into::into);
    f
}
