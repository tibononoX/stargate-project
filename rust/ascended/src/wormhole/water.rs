//! In through the gate's water and out of it, as the Wormhole Viewer shows them: how one is seen there (one's own eyes, from behind, an eye put anywhere and
//! flown by hand), the numbers of the lines one is drawn out into and of the place behind the water; where one is, is the clock's (`desk::wading`).
use desk::wading::{Asked, Stood, Way};
use desk::saved::Way as Goes;
use draw::through::Look;
use egui::{Key, Rect, Sense};
use sim::rig::View;
use sim::trip::Lines;

use super::Wormhole;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seen {
    Eyes,
    Behind,
    Put,
}
pub const SEEN: [(&str, Seen); 3] = [("One's own eyes", Seen::Eyes), ("From behind", Seen::Behind), ("An eye put anywhere", Seen::Put)];

/// Where an eye may be put, m: to the gate's side, over its ground, before its water (past it: below 0).
pub const PUT: [(&str, [f64; 2]); 3] = [("Aside", [-6.0, 6.0]), ("High", [0.1, 6.0]), ("Before the water", [-4.0, 8.0])];
/// A pixel the mouse is dragged, radians; no further down or up than this; how fast an eye is flown, m/s.
pub const TURN: f64 = 0.003;
const STEEP: f64 = 1.45;
const FLIES: f64 = 1.5;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Water {
    pub seen: Seen,
    /// Turned so far from straight ahead, to the left and down, radians.
    pub turned: [f64; 2],
    /// The eye put anywhere.
    pub eye: Stood,
    pub lines: Lines,
    pub look: Look,
}
impl Water {
    /// Seen by one's own eyes, by the numbers the game goes by.
    pub fn of(game: &Goes) -> Water {
        // (The eye put anywhere: aside of the water, looking at its middle.)
        Water { seen: Seen::Eyes, turned: [0.0; 2], eye: Stood { at: [2.6, 1.7, 1.6], yaw: 1.02, pitch: 0.0 }, lines: game.lines, look: game.look }
    }
    /// What is asked of the world: that way, so long since one set out.
    pub fn asked(&self, way: Way, s: f64) -> Asked {
        let view = if self.seen == Seen::Eyes { View::Eyes } else { View::Near };
        let put = self.seen == Seen::Put;
        Asked { way, s, view, turned: if put { [0.0; 2] } else { self.turned }, eye: put.then_some(self.eye), look: self.look }
    }
    /// Turned further, to the right and down, radians.
    pub fn turns(&mut self, [x, y]: [f64; 2]) {
        let [yaw, pitch] = if self.seen == Seen::Put { [&mut self.eye.yaw, &mut self.eye.pitch] } else { self.turned.each_mut() };
        *yaw = (*yaw - x + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        *pitch = (*pitch + y).clamp(-STEEP, STEEP);
    }
    /// The eye put anywhere moved so far to its right, up and ahead, m.
    fn flies(&mut self, [right, up, ahead]: [f64; 3]) {
        let Stood { at, yaw, pitch } = &mut self.eye;
        let ([sy, cy], [sp, cp]) = ([yaw.sin(), yaw.cos()], [pitch.sin(), pitch.cos()]);
        let by = [cy * right - sy * cp * ahead, up - sp * ahead, -sy * right - cy * cp * ahead];
        for k in 0..3 {
            at[k] = (at[k] + by[k]).clamp(PUT[k].1[0], PUT[k].1[1]);
        }
    }
    /// How far to the right and up it looks, degrees.
    pub fn way(&self) -> [f64; 2] {
        let [yaw, pitch] = if self.seen == Seen::Put { [self.eye.yaw, self.eye.pitch] } else { self.turned };
        [-yaw, -pitch].map(f64::to_degrees)
    }
}

/// The view's own hands on it, over the world by the gate: dragged, one looks round; an eye put anywhere is flown by the keys.
pub fn hands(ui: &egui::Ui, r: Rect, w: &mut Wormhole) {
    let held = ui.interact(r, ui.scope_id().with("the eye at the water"), Sense::drag());
    if !w.is_wet() {
        return;
    }
    let by = held.drag_delta();
    if by != egui::Vec2::ZERO {
        w.water.turns([by.x, by.y].map(|v| f64::from(v) * TURN));
    }
    if w.water.seen != Seen::Put || ui.ctx().egui_wants_keyboard_input() {
        return;
    }
    let (go, s) = ui.input(|i| {
        let of = |a: Key, b: Key| f64::from(u8::from(i.key_down(a))) - f64::from(u8::from(i.key_down(b)));
        ([of(Key::D, Key::A), of(Key::E, Key::Q), of(Key::W, Key::S)], f64::from(i.stable_dt).min(0.1) * if i.modifiers.shift { 3.0 } else { 1.0 })
    });
    if go != [0.0; 3] {
        w.water.flies(go.map(|v| v * FLIES * s));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Dragged to the right one looks to the right, and flown ahead one goes the way one looks; never out of where an eye may be put.
    #[test]
    fn an_eye_is_turned_and_flown() {
        let mut w = Water { seen: Seen::Put, eye: Stood { at: [0.0, 1.7, 3.0], yaw: 0.0, pitch: 0.0 }, ..Water::of(&desk::saved::WAY) };
        w.flies([0.0, 0.0, 1.0]);
        assert_eq!(w.eye.at, [0.0, 1.7, 2.0], "at the gate, that is ahead");
        w.turns([std::f64::consts::FRAC_PI_2, 0.0]);
        w.flies([0.0, 0.0, 1.0]);
        assert!((w.eye.at[0] - 1.0).abs() < 1e-9 && (w.eye.at[2] - 2.0).abs() < 1e-9 && (w.way()[0] - 90.0).abs() < 1e-9, "{:?}", w.eye);
        w.flies([-1.0, 0.0, 0.0]);
        assert!((w.eye.at[2] - 1.0).abs() < 1e-9, "its left is the gate's side now: {:?}", w.eye);
        w.flies([0.0, -50.0, 0.0]);
        w.turns([0.0, 9.0]);
        assert_eq!((w.eye.at[1], w.eye.pitch), (PUT[1].1[0], STEEP));
        assert_eq!((w.turned, w.asked(Way::In, 0.0).turned), ([0.0; 2], [0.0; 2]), "one's own look is left as it is");
        w.seen = Seen::Behind;
        assert_eq!((w.asked(Way::Out, 1.0).eye, w.asked(Way::Out, 1.0).view), (None, View::Near));
    }
}
