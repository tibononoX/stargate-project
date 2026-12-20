//! The DHD as triangles (today's `dhd/mesh.ts`): its head (`head.rs`: the dish, the rim and its arms, the dial's two steps, a raised key for each
//! symbol, the pleated collar, the dome), then, upright under it, its base (`stand.rs`). Its colours, the engraved arcs, the symbols and the lights
//! are the shader's.
use std::f64::consts::PI;

use base::sums::{cos, sin};

use super::head::{BAND, collar, dish, key, rim};
use super::layout::{DIAL_LIP, DhdKey, HEAD, MAX_KEYS, Ring, Step, dial_height};
use super::shell::Shell;
use super::stand::{floor, pedestal};

pub use super::head::{ARM_END, RimAt, rim_at};
pub use super::shell::DHD_CORNER;
pub use super::stand::{LEAN, SHADE, STANDS, feet_at, upright};

/// What a triangle is part of: the dish, the rim and its arms, the dial under the keys, a key's top, its bevelled edge, the collar's pleats, the dome,
/// a leg, the core between the legs, the dish's underside, the ground (the base's shade on it alone), the toothed band round the dome.
pub struct Parts {
    pub dish: f64,
    pub rim: f64,
    pub dial: f64,
    pub key: f64,
    pub bevel: f64,
    pub collar: f64,
    pub dome: f64,
    pub leg: f64,
    pub core: f64,
    pub under: f64,
    pub floor: f64,
    pub band: f64,
}
pub const PART: Parts = Parts { dish: 0.0, rim: 1.0, dial: 2.0, key: 3.0, bevel: 4.0, collar: 5.0, dome: 6.0, leg: 7.0, core: 8.0, under: 9.0, floor: 10.0, band: 11.0 };

/// `dial`: which of its triangles' corners are the dial's (its keys, the collar, the dome: all its lights), from and to; `solid`: how many are all
/// but the ground's, which come last.
#[derive(Clone, Debug, PartialEq)]
pub struct DhdMesh {
    pub corners: Vec<f32>,
    pub triangles: Vec<u16>,
    pub dial: [usize; 2],
    pub solid: usize,
}

/// The dome: how high over where it goes into the band, and that place's height, m.
pub const DOME_RISE: f64 = 0.053;
pub const DOME_BASE: f64 = BAND[3] - 0.004;
/// The foot of the dial's outer wall, just under the dish: its radius, its height, m.
pub const DIAL_FOOT_R: f64 = HEAD.outer.r1 + 0.016;
pub const DIAL_FOOT_Y: f64 = -0.01;

/// One of the dial's steps: its top, its lip, its wall down to `foot`.
fn step(shell: &mut Shell, ring: Ring, foot: f64) {
    let Step { r0, r1, .. } = HEAD.of(ring);
    let profile = [[r0 - 0.012, dial_height(ring, r0 - 0.012)], [r1 + 0.004, dial_height(ring, r1 + 0.004) + DIAL_LIP], [r1 + 0.012, dial_height(ring, r1) - 0.004], [r1 + 0.016, foot]];
    shell.turned(&profile, PART.dial, false, 96);
}

/// The whole DHD with these keys: its head, then its base. (Today's keeps the one it made for a list of keys; here whoever asks keeps it.)
pub fn dhd_mesh(keys: &[DhdKey]) -> Result<DhdMesh, String> {
    if keys.len() > MAX_KEYS {
        return Err(format!("a DHD has {MAX_KEYS} keys at most"));
    }
    let mut shell = Shell::default();
    let (outer, inner) = (HEAD.outer, HEAD.inner);
    dish(&mut shell);
    let from = shell.triangles.len();
    step(&mut shell, Ring::Outer, DIAL_FOOT_Y);
    step(&mut shell, Ring::Inner, outer.y0 - 0.004);
    for (i, k) in keys.iter().enumerate() {
        key(&mut shell, k, i);
    }
    shell.turned(&[[0.1, inner.y0], [inner.r0, inner.y0]], PART.dial, false, 72);
    collar(&mut shell);
    // The dome: a low cap.
    let cap: Vec<[f64; 2]> = (0..13).map(|i| [sin((f64::from(i) / 12.0) * (PI / 2.0)) * HEAD.dome, DOME_BASE + cos((f64::from(i) / 12.0) * (PI / 2.0)) * DOME_RISE]).collect();
    shell.turned(&cap, PART.dome, true, 72);
    let dial = [from, shell.triangles.len()];
    rim(&mut shell);
    pedestal(&mut shell);
    let solid = shell.triangles.len();
    floor(&mut shell);
    Ok(DhdMesh { corners: shell.corners.iter().map(|v| *v as f32).collect(), triangles: shell.triangles.iter().map(|v| *v as u16).collect(), dial, solid })
}
