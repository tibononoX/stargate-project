//! Which real steps are heard on which ground: one pair of mountain boots on eight of them (docs/systems/real-sounds.md); the others' are made (`treads.rs`).
use crate::foley::Ground;
use crate::treads::Act;

/// The recording a boot's act on a ground is, how much higher and faster it is played; none: made by rule.
pub fn recorded(on: Ground, act: Act) -> Option<(&'static str, f32)> {
    use Act::*;
    use Ground::*;
    let whole = |walk, run, land, scuff| {
        Some(match act {
            // (A walk's whole step, from its heel to its toes.)
            Heel | Ball | Push => (walk, 1.0),
            Run => (run, 1.0),
            Land => (land, 1.0),
            Scuff => (scuff, 1.0),
            Skid => (scuff, 0.8),
        })
    };
    // (Told at a walk alone: a run's is one, struck faster.)
    let walked = |walk, faster| match act {
        Heel | Ball | Push => Some((walk, 1.0)),
        Run => Some((walk, faster)),
        _ => None,
    };
    match on {
        Grass => whole("takes/steps/grass walk", "takes/steps/grass run", "takes/steps/grass land", "takes/steps/grass scuff"),
        Gravel => whole("takes/steps/gravel walk", "takes/steps/gravel run", "takes/steps/gravel land", "takes/steps/gravel scuff"),
        Rock => whole("takes/steps/rock walk", "takes/steps/rock run", "takes/steps/rock land", "takes/steps/rock scuff"),
        // (Laid, thicker, no loose bit on it.)
        Stone => recorded(Rock, act).map(|(name, pitch)| (name, 0.93 * pitch)),
        DampSand => whole("takes/steps/wet sand walk", "takes/steps/wet sand run", "takes/steps/wet sand land", "takes/steps/wet sand scuff"),
        Mud => match act {
            Run => Some(("takes/steps/mud run", 1.0)),
            Land => Some(("takes/steps/mud land", 1.0)),
            _ => walked("takes/steps/mud walk", 1.0),
        },
        Snow => walked("takes/steps/snow walk", 1.12),
        Litter => walked("takes/steps/litter walk", 1.15),
        Water => walked("takes/steps/water walk", 1.12),
        _ => None,
    }
}
/// The ground let go of, to jump.
pub fn leapt(on: Ground) -> Option<&'static str> {
    match on {
        Ground::Grass => Some("takes/steps/grass jump"),
        Ground::Gravel => Some("takes/steps/gravel jump"),
        Ground::Rock | Ground::Stone => Some("takes/steps/rock jump"),
        Ground::DampSand => Some("takes/steps/wet sand jump"),
        _ => None,
    }
}
/// A leg through tall grass.
pub const BRUSHED: &str = "takes/steps/tall grass";
