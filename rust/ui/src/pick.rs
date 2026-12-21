//! A key, a button or a stick picked for a slot of the controls by pressing or moving it; what is opened to be tuned.
use sim::binds::{Key, Press, Source};

use crate::controls::{self, Bound, Slot};
use crate::settings::Settings;
use crate::stored::Stored;

/// How far an axis is moved from where it was when the wait began to be picked, of its whole way (-1 to 1).
const PUSHED: f32 = 1.0;
/// How far the mouse is moved to be picked, px.
const MOVED: f64 = 60.0;

/// What is opened below its line on the Controls page: an axis's bind (its axis, its place), to tune it; a stick on foot (0 the right across, 1 up
/// and down, 2 the left).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Open {
    Bind(usize, usize),
    Stick(usize),
}

#[derive(Clone, Debug, Default)]
pub struct Pick {
    /// The slot that takes what is pressed next.
    pub slot: Option<Slot>,
    /// What is opened, to tune it.
    pub open: Option<Open>,
    /// The Controls page's parts opened (on foot, the camera, the sticks, flight): shut at first.
    pub parts: [bool; 4],
    /// What is searched for by name; the next key, button or stick pressed is searched for (`find`), and what was (`found`).
    pub search: String,
    pub find: bool,
    pub found: Option<Bound>,
    /// The controllers as they are held this frame.
    pub pads: Vec<crate::PadShown>,
    /// The devices opened on the devices' card, by their names: shut at first.
    pub devices: Vec<String>,
    /// The mouse's moves summed while a slot waits.
    moved: [f64; 2],
    /// Where each device's axes were when the wait began (a throttle or pedals rest anywhere): an axis is picked as it leaves it.
    rest: Vec<(String, Vec<Option<f32>>)>,
}

impl Pick {
    pub fn taking(&self) -> bool {
        self.slot.is_some() || self.find
    }

    /// What was pressed this frame, taken by what waits for it. Gives whether the settings changed, and whether what was pressed was its own.
    pub fn take(&mut self, s: &mut Settings, pressed: &[Key], pad: &[(Option<String>, usize)], moved: [f64; 2]) -> (bool, bool) {
        if !self.taking() {
            self.moved = [0.0; 2];
            self.rest.clear();
            return (false, false);
        }
        let button = pad.first().map(|(d, i)| Press::Button(d.as_deref().map(std::sync::Arc::from), *i));
        let key = pressed.first().copied();
        if key.is_some_and(|k| k.code() == "Escape") {
            // (A pair just added and left with nothing is taken off again.)
            if self.find {
                self.find = false;
                return (false, true);
            }
            let mut c = s.controls.controls();
            let empty = match self.slot {
                Some(Slot::AxisKey { axis, bind, .. }) => [false, true].iter().all(|plus| controls::get(&c, Slot::AxisKey { axis, bind, plus: *plus }).is_none()).then_some((axis, bind)),
                _ => None,
            };
            self.slot = None;
            if let Some((axis, bind)) = empty {
                controls::drop_bind(&mut c, axis, bind);
                s.controls = Stored::from(&c);
                return (true, true);
            }
            return (false, true);
        }
        let stick = self.moved_axis();
        self.moved = [self.moved[0] + moved[0].abs(), self.moved[1] + moved[1].abs()];
        let mouse = if self.moved[0].max(self.moved[1]) > MOVED { Some(if self.moved[0] > self.moved[1] { Source::MouseX } else { Source::MouseY }) } else { None };
        if self.find {
            let found = key.map(|k| Bound::Press(Press::Key(k))).or(button.map(Bound::Press)).or(stick.map(Bound::Source));
            let any = found.is_some();
            if any {
                (self.found, self.find) = (found, false);
                self.search.clear();
            }
            return (false, any || !pressed.is_empty());
        }
        let Some(slot) = self.slot else { return (false, false) };
        let got = if controls::takes_axis(slot) {
            stick.or(mouse).map(Bound::Source)
        } else if key.is_some_and(|k| k.code() == "Delete") {
            None
        } else {
            key.map(|k| Bound::Press(Press::Key(k))).or(if controls::keys_alone(slot) { None } else { button.map(Bound::Press) })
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

impl Pick {
    /// The first axis of any device moved well away from where it was when the wait began; with no device, a standard pad's.
    fn moved_axis(&mut self) -> Option<Source> {
        let mut found = None;
        for p in &self.pads {
            let k = match self.rest.iter().position(|r| r.0 == p.name) {
                Some(k) => k,
                None => {
                    self.rest.push((p.name.clone(), p.axes.clone()));
                    continue;
                }
            };
            let rest = &mut self.rest[k].1;
            for (i, v) in p.axes.iter().enumerate() {
                let Some(v) = v else { continue };
                match rest.get(i).copied().flatten() {
                    Some(r) if (v - r).abs() > PUSHED && found.is_none() => {
                        found = Some(Source::Axis(if p.standard { None } else { Some(std::sync::Arc::from(p.name.as_str())) }, i));
                    }
                    Some(_) => {}
                    // (Heard from for the first time: where it is now is where it rests.)
                    None => {
                        if rest.len() <= i {
                            rest.resize(i + 1, None);
                        }
                        rest[i] = Some(*v);
                    }
                }
            }
        }
        found
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_is_pressed_is_found() {
        let mut s = Settings::default();
        let mut p = Pick { find: true, search: "yaw".into(), ..Pick::default() };
        assert!(p.taking(), "waiting for something pressed");
        assert_eq!(p.take(&mut s, &[], &[], [0.0; 2]), (false, false), "nothing yet");
        let (changed, taken) = p.take(&mut s, &[Key::of("KeyQ")], &[], [0.0; 2]);
        assert!(!changed && taken, "found, nothing changed");
        assert_eq!(p.found, Some(Bound::Press(Press::Key(Key::of("KeyQ")))));
        assert!(!p.find && p.search.is_empty(), "the words searched for give way to it");
        // (A button of a stick that is no standard pad, past its 32nd: found as that device's.)
        p.find = true;
        p.take(&mut s, &[], &[(Some("Virpil 3344:8196".into()), 63)], [0.0; 2]);
        assert_eq!(p.found, Some(Bound::Press(Press::Button(Some("Virpil 3344:8196".into()), 63))));
        // (A throttle resting at its end is not taken for moved; pushed half its way, it is: as that device's axis.)
        let throttle = |v: f32| crate::PadShown { name: "Virpil 3344:8196".into(), standard: false, axes: vec![None, None, Some(v)], buttons: vec![] };
        p.find = true;
        p.pads = vec![throttle(-1.0)];
        p.take(&mut s, &[], &[], [0.0; 2]);
        p.take(&mut s, &[], &[], [0.0; 2]);
        assert!(p.find, "a throttle at rest is not moved");
        p.pads = vec![throttle(0.2)];
        p.take(&mut s, &[], &[], [0.0; 2]);
        assert_eq!(p.found, Some(Bound::Source(Source::Axis(Some("Virpil 3344:8196".into()), 2))));
        // (Esc: nothing found, the search let go of.)
        p.find = true;
        assert_eq!(p.take(&mut s, &[Key::of("Escape")], &[], [0.0; 2]), (false, true));
        assert!(!p.find);
    }
}
