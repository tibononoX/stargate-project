//! A key, a button or a stick picked for a slot of the controls by pressing or moving it; or the list searched by pressing one.
use sim::binds::{Key, Press, Source};

use crate::controls::{self, Bound, Slot};
use crate::settings::Settings;
use crate::stored::Stored;

/// How far a stick is pushed to be picked, of its way.
const PUSHED: f32 = 0.6;
/// How far the mouse is moved to be picked, px.
const MOVED: f64 = 60.0;

#[derive(Clone, Debug, Default)]
pub struct Pick {
    /// The slot that takes what is pressed next.
    pub slot: Option<Slot>,
    /// What is pressed next is searched for.
    pub find: bool,
    /// What was pressed to search for.
    pub found: Option<Bound>,
    /// What is searched for by name.
    pub search: String,
    /// The axis's bind whose tuning is open: its axis, its place.
    pub open: Option<(usize, usize)>,
    /// The controllers as they are held this frame.
    pub pads: Vec<crate::PadShown>,
    /// The mouse's moves summed while a slot waits.
    moved: [f64; 2],
}

impl Pick {
    pub fn taking(&self) -> bool {
        self.slot.is_some() || self.find
    }

    /// What was pressed this frame, taken by what waits for it. Gives whether the settings changed, and whether what was pressed was its own.
    pub fn take(&mut self, s: &mut Settings, pressed: &[Key], pad: &[usize], sticks: [f32; 4], moved: [f64; 2]) -> (bool, bool) {
        if !self.taking() {
            self.moved = [0.0; 2];
            return (false, false);
        }
        let key = pressed.first().copied();
        if key.is_some_and(|k| k.code() == "Escape") {
            (self.slot, self.find) = (None, false);
            return (false, true);
        }
        let stick = sticks.iter().position(|v| v.abs() > PUSHED);
        self.moved = [self.moved[0] + moved[0].abs(), self.moved[1] + moved[1].abs()];
        let mouse = if self.moved[0].max(self.moved[1]) > MOVED { Some(if self.moved[0] > self.moved[1] { Source::MouseX } else { Source::MouseY }) } else { None };
        if self.find {
            let found =
                key.map(|k| Bound::Press(Press::Key(k))).or(pad.first().map(|b| Bound::Press(Press::Button(None, *b)))).or(stick.map(|i| Bound::Source(Source::Axis(None, i))));
            let any = found.is_some();
            if any {
                (self.found, self.find) = (found, false);
            }
            return (false, any || !pressed.is_empty());
        }
        let Some(slot) = self.slot else { return (false, false) };
        let got = if controls::takes_axis(slot) {
            stick.map(|i| Bound::Source(Source::Axis(None, i))).or(mouse.map(Bound::Source))
        } else if key.is_some_and(|k| k.code() == "Delete") {
            None
        } else {
            key.map(|k| Bound::Press(Press::Key(k))).or(if controls::keys_alone(slot) { None } else { pad.first().map(|b| Bound::Press(Press::Button(None, *b))) })
        };
        let clears = key.is_some_and(|k| k.code() == "Delete") && !controls::keys_alone(slot) && !controls::takes_axis(slot);
        if got.is_none() && !clears {
            return (false, !pressed.is_empty());
        }
        let mut c = s.controls.controls();
        controls::set(&mut c, slot, got);
        // (A pair's minus way bound, its plus way is asked for next, if it has none.)
        self.slot = match slot {
            Slot::AxisKey { axis, bind, plus: false } if controls::get(&c, Slot::AxisKey { axis, bind, plus: true }).is_none() => Some(Slot::AxisKey { axis, bind, plus: true }),
            _ => None,
        };
        s.controls = Stored::from(&c);
        (true, true)
    }
}
