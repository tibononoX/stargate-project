//! A key, a button or a stick picked for a slot of the controls by pressing or moving it; what is opened to be tuned.
use sim::binds::{Key, Press, Source, Way};

use crate::controls::{self, Bound, Slot};
use crate::settings::Settings;
use crate::stored::Stored;

/// How far an axis is moved from where it was when the wait began to be picked: a quarter of its whole way (-1 to 1), wherever it rested (a stick
/// in its middle, a throttle or a slider at an end). Half its way (1.0) was more than a stick goes from its middle to either end, so none was
/// ever taken but swept from end to end (the owner, 2026-12-22: "the axis of my virpil, while recognized in the device list, doesn't want to
/// bind in the control menus").
const PUSHED: f32 = 0.5;
/// Back near enough to where it rested.
const BACK: f32 = 0.25;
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
    /// The Controls page's parts opened (on foot, the camera, the sticks, flight, the displays): shut at first.
    pub parts: [bool; 5],
    /// What is searched for by name; the next key, button or stick pressed is searched for (`find`), and what was (`found`).
    pub search: String,
    pub find: bool,
    pub found: Option<Bound>,
    /// The controllers as they are held this frame.
    pub pads: Vec<crate::PadShown>,
    /// Whether one more may be picked, to be read whole (`Input::may_ask`).
    pub may_ask: bool,
    /// The devices opened on the devices' card, by their names: shut at first.
    pub devices: Vec<String>,
    /// What the player's keys are called.
    pub caps: controls::Caps,
    /// The mouse's moves summed while a slot waits.
    moved: [f64; 2],
    /// Where each device's axes were when the wait began (a throttle or pedals rest anywhere): an axis is picked as it leaves it.
    rest: Vec<(String, Vec<Option<f32>>)>,
    /// The axis just taken for a pair's one way, by its device's name: not taken for the other till it is back near where it rested.
    spent: Option<(String, usize)>,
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
            self.spent = None;
            return (false, false);
        }
        let button = pad.first().map(|(d, i)| Press::Button(d.as_deref().map(std::sync::Arc::from), *i));
        let key = pressed.first().copied();
        // (Where a key alone is asked, a controller's B or Menu is Esc: it was held there, with no way out but the keyboard's.)
        let keys_alone = self.slot.is_some_and(controls::keys_alone) && !self.find;
        let backs = keys_alone && pad.iter().any(|(device, k)| device.is_none() && [1, 9].contains(k));
        if backs || key.is_some_and(|k| k.code() == "Escape") {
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
        // (An axis moved: itself, or where a button is asked, pressed that way.)
        let went = self.moved_axis();
        let pushed = went.clone().and_then(|(s, way)| if let Source::Axis(d, i) = s { Some(Press::Axis(d, i, way)) } else { None });
        let stick = went.map(|w| w.0);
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
        // (The mouse turns the view by itself: no axis of it.)
        let mouse = mouse.filter(|_| !matches!(slot, Slot::Axis { axis, .. } if axis >= sim::binds::VIEW));
        let got = if controls::takes_axis(slot) {
            stick.or(mouse).map(Bound::Source)
        } else if key.is_some_and(|k| k.code() == "Delete") {
            None
        } else {
            key.map(|k| Bound::Press(Press::Key(k))).or(if controls::keys_alone(slot) { None } else { button.or(pushed).map(Bound::Press) })
        };
        let clears = key.is_some_and(|k| k.code() == "Delete") && !controls::keys_alone(slot) && !controls::takes_axis(slot);
        if got.is_none() && !clears {
            return (false, !pressed.is_empty());
        }
        if let Some(Bound::Press(Press::Axis(d, i, _))) = &got {
            let pad = self.pads.iter().find(|p| d.as_ref().map_or(p.standard, |d| **d == *p.name));
            self.spent = pad.map(|p| (p.name.clone(), *i));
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
    /// The axis of any device moved furthest from where it was when the wait began, once one is moved `PUSHED` from it (another moved a little
    /// with it, a stick's twist as it is pushed, is not taken); with no device, a standard pad's.
    fn moved_axis(&mut self) -> Option<(Source, Way)> {
        let mut found: Option<(f32, (Source, Way))> = None;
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
                // (Heard from for the first time: where it is now is where it rests; but a hat, which rests in its middle and is heard from only
                // once it is pressed.)
                let r = match rest.get(i).copied().flatten() {
                    Some(r) => r,
                    None => {
                        if rest.len() <= i {
                            rest.resize(i + 1, None);
                        }
                        let r = if i >= crate::HAT && !p.standard { 0.0 } else { *v };
                        rest[i] = Some(r);
                        r
                    }
                };
                if self.spent.as_ref().is_some_and(|(name, k)| *k == i && *name == p.name) {
                    if (v - r).abs() < BACK {
                        self.spent = None;
                    }
                    continue;
                }
                if (v - r).abs() >= PUSHED && found.as_ref().is_none_or(|f| (v - r).abs() > f.0) {
                    let of = Source::Axis(if p.standard { None } else { Some(std::sync::Arc::from(p.name.as_str())) }, i);
                    found = Some(((v - r).abs(), (of, Way::of(f64::from(r), f64::from(*v)))));
                }
            }
        }
        found.map(|f| f.1)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Where a button is asked, an axis moved is taken as pressed that way: a stick from its middle, a pedal off its end; it is kept, read back and named.
    #[test]
    fn an_axis_is_taken_where_a_button_is_asked() {
        let mut s = Settings::default();
        let slot = |s: &Settings| controls::get(&s.controls.controls(), Slot::Button { button: sim::binds::LIGHTS, index: 0 });
        for (rest, to, way, name) in [(0.0, 0.7, Way::Up, "VKB: Axis 3 (Z) +"), (0.0, -0.7, Way::Down, "VKB: Axis 3 (Z) -"), (-1.0, 0.1, Way::FromLow, "VKB: Axis 3 (Z)"), (1.0, 0.1, Way::FromHigh, "VKB: Axis 3 (Z)")] {
            let pad = |v: f32| vec![crate::PadShown { name: "VKB".into(), standard: false, axes: vec![None, None, Some(v)], buttons: vec![] }];
            let mut p = Pick { slot: Some(Slot::Button { button: sim::binds::LIGHTS, index: 0 }), pads: pad(rest), ..Pick::default() };
            p.take(&mut s, &[], &[], [0.0; 2]);
            assert!(p.taking());
            p.pads = pad(to);
            assert_eq!(p.take(&mut s, &[], &[], [0.0; 2]), (true, true));
            let bound = slot(&s).expect("bound");
            assert_eq!(bound, Bound::Press(Press::Axis(Some("VKB".into()), 2, way)));
            assert_eq!(controls::bound_name(&bound, &p.caps), name);
        }
        for (i, way, name) in [(0, Way::Up, "Left stick right"), (1, Way::Up, "Left stick down"), (3, Way::Down, "Right stick up")] {
            assert_eq!(controls::way_name(true, i, way), name);
        }
        assert_eq!(controls::way_name(false, crate::HAT + 1, Way::Up), "Hat 1 up");
    }
    /// A pair's two ways by one stick: pushed for the one and still held, it is not taken for the other; let back and pushed the other way, it is.
    #[test]
    fn a_pair_takes_both_ways_of_a_stick() {
        let mut s = Settings::default();
        let mut c = s.controls.controls();
        let slot = controls::add_keys(&mut c, 3);
        let Some(Slot::AxisKey { axis, bind, .. }) = slot else { panic!("a pair") };
        s.controls = Stored::from(&c);
        let mut p = Pick { slot, ..Pick::default() };
        let mut at = |p: &mut Pick, v: f32| {
            p.pads = vec![crate::PadShown { name: "VKB".into(), standard: false, axes: vec![Some(v)], buttons: vec![] }];
            p.take(&mut s, &[], &[], [0.0; 2]).0
        };
        assert_eq!([0.0, -0.8, -0.9, -0.6, -0.05, 0.02, 0.8].map(|v| at(&mut p, v)), [false, true, false, false, false, false, true]);
        let c = s.controls.controls();
        let way = |plus| controls::get(&c, Slot::AxisKey { axis, bind, plus });
        assert_eq!([way(false), way(true)], [Way::Down, Way::Up].map(|w| Some(Bound::Press(Press::Axis(Some("VKB".into()), 0, w)))));
    }
    /// A key on foot asked for with a controller in hand: its B lets it go, the key kept.
    #[test]
    fn a_controller_lets_go_of_a_key_asked_for() {
        let mut s = Settings::default();
        let was = s.clone();
        let mut p = Pick { slot: Some(Slot::Foot(0)), ..Pick::default() };
        assert_eq!(p.take(&mut s, &[], &[(None, 0)], [0.0; 2]), (false, false), "A is no key");
        assert!(p.taking());
        assert_eq!(p.take(&mut s, &[], &[(None, 1)], [0.0; 2]), (false, true));
        assert!(!p.taking() && s == was);
    }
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

    /// What a wait for an axis takes of the devices as they are shown, frame by frame: none, or the source picked.
    fn waited(frames: &[Vec<crate::PadShown>]) -> Option<Bound> {
        let mut s = Settings::default();
        let mut c = s.controls.controls();
        let mut p = Pick { slot: Some(controls::new_axis(&c, 3)), ..Pick::default() };
        for pads in frames {
            p.pads.clone_from(pads);
            p.take(&mut s, &[], &[], [0.0; 2]);
            if p.slot.is_none() {
                c = s.controls.controls();
                return controls::get(&c, controls::Slot::Axis { axis: 3, bind: c.binds.axes[3].len() - 1 });
            }
        }
        None
    }
    fn stick(axes: &[Option<f32>]) -> crate::PadShown {
        crate::PadShown { name: "VPC Stick MT-50CM3".into(), standard: false, axes: axes.to_vec(), buttons: vec![false; 40] }
    }
    fn its(i: usize) -> Option<Bound> {
        Some(Bound::Source(Source::Axis(Some("VPC Stick MT-50CM3".into()), i)))
    }

    /// A stick's axis pushed from its middle to an end binds (it did not: the owner, 2026-12-22, "the axis of my virpil ... doesn't want to bind
    /// in the control menus"), heard from before the wait or only as it is moved; one nudged does not.
    #[test]
    fn a_stick_pushed_from_its_middle_binds() {
        // (Heard from before: at its middle, then pushed right over.)
        assert_eq!(waited(&[vec![stick(&[Some(0.0), Some(0.0)])], vec![stick(&[Some(1.0), Some(0.0)])]]), its(0));
        // (Pushed only most of its way, as a stick whose end is short of 1.)
        assert_eq!(waited(&[vec![stick(&[Some(0.0), Some(0.0)])], vec![stick(&[Some(0.0), Some(-0.62)])]]), its(1));
        // (Never heard from till it moves, Windows telling it first a little off its middle.)
        assert_eq!(waited(&[vec![stick(&[None, None])], vec![stick(&[None, Some(0.04)])], vec![stick(&[None, Some(0.9)])]]), its(1));
        // (Nudged, and jittering round its middle: nothing.)
        assert_eq!(waited(&[vec![stick(&[Some(0.0), Some(0.0)])], vec![stick(&[Some(0.3), Some(-0.02)])], vec![stick(&[Some(-0.1), Some(0.03)])]]), None);
    }

    /// An axis resting at an end (a throttle, a slider) binds as it leaves it, not as the wait begins.
    #[test]
    fn an_axis_resting_at_an_end_binds_as_it_leaves_it() {
        let throttle = |v: f32| stick(&[Some(0.0), Some(0.0), Some(v)]);
        assert_eq!(waited(&[vec![throttle(-1.0)], vec![throttle(-1.0)], vec![throttle(-1.0)]]), None, "at rest");
        assert_eq!(waited(&[vec![throttle(1.0)], vec![throttle(0.4)]]), its(2), "pulled back from its top");
        assert_eq!(waited(&[vec![throttle(-1.0)], vec![throttle(-0.45)]]), its(2), "pushed from its foot");
    }

    /// An axis Windows names none of the usual (past X Y Z, their turns, a slider and a dial: the 12th of a HOTAS's), and a hat, bind as any.
    #[test]
    fn an_unnamed_axis_binds() {
        let mut rest = vec![None; crate::HAT + 2];
        rest[11] = Some(0.0);
        let mut moved = rest.clone();
        moved[11] = Some(-0.8);
        assert_eq!(waited(&[vec![stick(&rest)], vec![stick(&moved)]]), its(11));
        assert_eq!(controls::bound_name(&its(11).expect("bound"), &Default::default()), "VPC Stick MT-50CM3: Axis 12");
        let mut hat = rest.clone();
        hat[crate::HAT + 1] = Some(1.0);
        assert_eq!(waited(&[vec![stick(&rest)], vec![stick(&hat)]]), its(crate::HAT + 1));
    }

    /// Of many axes moved together (a stick pushed twists a little; a second device rests at an end), the one moved furthest binds; the devices'
    /// own names keep them apart.
    #[test]
    fn of_many_axes_the_one_moved_furthest_binds() {
        let rest: Vec<Option<f32>> = (0..20).map(|i| Some(if i % 3 == 0 { -1.0 } else { 0.0 })).collect();
        let mut moved = rest.clone();
        (moved[4], moved[5], moved[17]) = (Some(0.55), Some(0.95), Some(0.01));
        assert_eq!(waited(&[vec![stick(&rest)], vec![stick(&moved)]]), its(5));
        let throttle = |v: f32| crate::PadShown { name: "VPC Throttle MT-50CM2".into(), standard: false, axes: vec![Some(v); 8], buttons: vec![] };
        assert_eq!(
            waited(&[vec![stick(&rest), throttle(-1.0)], vec![stick(&rest), throttle(-1.0)], vec![stick(&rest), crate::PadShown { axes: vec![Some(-1.0), Some(-1.0), Some(0.2)], ..throttle(-1.0) }]]),
            Some(Bound::Source(Source::Axis(Some("VPC Throttle MT-50CM2".into()), 2)))
        );
    }
}
