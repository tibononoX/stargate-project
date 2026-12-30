//! The jumper's HUD as one sees the jumper from outside (docs/rust-plan/16-flying-better/03-the-outside-camera.md, step 4; the owner, 2026-12-24: "You'll
//! need to make a version of the HUD for external view as well, toggleable one"): the same as on its windshield, laid on the window itself. Its rail is
//! a level line along the window's foot, its two tabs where they are from the seat, the heading told between them under the jumper; its displays at the
//! window's sides, what is under it beneath the jumper: that is never covered. On or off by a key of its own, kept with the player's settings.
use core::cell::Cell;

use crate::displays::hand::{Icon, P2};
use crate::hud_edge::Rail;
use crate::hud_lens::{Lens, Pane};

/// A metre of the glass, points, as the pilot's eye has it before him; how far over the window's edge the glass's foot is here, points.
const METRE: f64 = 540.0;
const FOOT: f64 = 26.0;
/// So much smaller there, a HUD that stands as a sheet of light in its cockpit, and so much of its plates and of their lines (the owner, 2026-12-28: "external HUD is too big and not
/// discreet enough").
pub const SMALLER: f64 = 0.66;
pub const FAINTER: [f64; 2] = [0.5, 0.6];
/// How far its line goes either side of the window's middle, m.
const HALF: f64 = 0.92;
/// The window it is laid out for, points: smaller where a window has no such room.
const ROOM: [f64; 2] = [1583.0, 850.0];
/// The corner the keys' hints are in, points: nothing is docked there.
const HINTS: [f64; 2] = [270.0, 200.0];

pub struct Outside {
    /// Whether it is shown, as the player has it; its key pressed since the screens last looked, which keep the choice.
    pub on: bool,
    pub turned: Cell<bool>,
    pub(crate) rail: Rail,
    /// The glass's outline this frame: the window, over its foot.
    pub(crate) edge: [[f32; 2]; 4],
}
impl Default for Outside {
    fn default() -> Outside {
        Outside { on: true, turned: Cell::new(false), rail: Rail::foot(HALF), edge: [[0.0; 2]; 4] }
    }
}
impl Outside {
    /// How many pixels a point of it is: `own`, as from the seat, where all of it has its room; else what the window has room for.
    pub fn unit(size: [f64; 2], own: f64) -> f64 {
        let fits = (size[0] / ROOM[0]).min(size[1] / ROOM[1]);
        if (fits - own).abs() < 0.03 * own { own } else { fits }
    }
    /// The window as a pane a metre before the eye, reckoned from the middle of its foot; its outline kept.
    pub(crate) fn pane(&mut self, lens: &Lens, unit: f64) -> Pane {
        let metre = METRE * unit;
        let (half, high) = ((0.5 * lens.size[0] / metre) as f32, ((lens.size[1] - FOOT * unit) / metre) as f32);
        self.edge = [[half, 0.0], [half, high], [-half, high], [-half, 0.0]];
        Pane { origin: [0.0, (FOOT * unit - 0.5 * lens.size[1]) / lens.focal, 1.0], across: [-metre / lens.focal, 0.0, 0.0], up: [0.0, metre / lens.focal, 0.0] }
    }
    /// The corner of the window (px) the keys' hints are in.
    pub(crate) fn hints([w, h]: [f64; 2], unit: f64) -> [f64; 4] {
        [w - HINTS[0] * unit, h - HINTS[1] * unit, w, h]
    }
}
/// How far a display of the mockup's picture is moved on the window, points: where to go and the jumper to its sides, what is under it down to its foot.
pub fn moved(k: Icon) -> P2 {
    match k {
        Icon::Go => [-90.0, 30.0],
        Icon::Ship => [40.0, 0.0],
        Icon::Under => [0.0, 154.0],
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::displays::sheet::Sheet;
    use crate::hud::POINTS;
    use world::moment::At;

    /// On any window, however wide the view: its line is level, as far over the window's foot, all of it on the window; what is under the jumper leaves it
    /// where its line is; the outline is the window's, over the foot.
    #[test]
    fn it_is_laid_on_the_window_s_foot() {
        for (size, half) in [([1584.0, 861.0], 45.75f64), ([1920.0, 1080.0], 48.0), ([3440.0, 1440.0], 45.75), ([1280.0, 1024.0], 30.0)] {
            let mut o = Outside::default();
            let lens = Lens::of([0.0; 3], &At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.3, pitch: -0.2, roll: 0.1 }, 0.5 * size[0] / half.to_radians().tan(), size);
            let u = Outside::unit(size, lens.focal / POINTS);
            let pane = o.pane(&lens, u);
            let on = |q: [f64; 2]| lens.on_window(pane.at(q)).expect("before the eye");
            for q in &o.rail.points {
                let [x, y] = on(*q);
                assert!((y - (size[1] - FOOT * u)).abs() < 1e-6 && (0.0..size[0]).contains(&x), "{size:?}: {x} {y}");
            }
            let sheet = Sheet::flat(&lens, u);
            let [x, y] = sheet.on([792.0, 676.0 + moved(Icon::Under)[1]]).expect("on it");
            assert!((x - 0.5 * size[0]).abs() < 1e-6 && (y - (size[1] - (FOOT + 5.0) * u)).abs() < 1e-6, "{size:?}: {x} {y}");
            let back = sheet.point([x, y]).expect("on it");
            assert!((back[0] - 792.0).abs() < 1e-6 && (back[1] - 830.0).abs() < 1e-6);
            let [left, top] = on(o.edge[1].map(f64::from));
            assert!(left.abs() < 1e-3 * size[0] && top.abs() < 1e-3 * size[1], "{left} {top}");
        }
    }
}
