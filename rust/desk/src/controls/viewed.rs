//! Looking round, in a seat and from outside: free view, its key held or tapped, a controller's button of it clicked; the axes the player bound to turn the view
//! (`sim::binds::VIEW`); what still flies the ship meanwhile.
use sim::binds::{self, Now, Press, flight_past, look_of, view_of};
use sim::views::{LOOK_AHEAD, LOOK_TAP, Look};
use world::moment::LOOKS;

use super::{Controls, HEAD, Seen};

impl Controls {
    /// How far a pixel of the mouse, right and down, turns one's head to the right and up, radians, for who drives a copy by orders (`driven::over`).
    pub(crate) fn head_by(&self) -> [f64; 2] {
        let by = HEAD * self.speed;
        [by, if self.looks.invert { by } else { -by }]
    }
    /// Where the mouse stands as the ship's stick, right and down, 1 at its end; for the same.
    pub(crate) fn stick(&self) -> [f64; 2] {
        self.stick
    }
    /// Free view a beat on, its key `held` or not, the mouse `moved` or not, an axis bound to the view pushed (`turned`) or not: whether the mouse turns one's head now, or the view from outside.
    pub(super) fn looked(&mut self, seen: &Seen, held: bool, [moved, turned]: [bool; 2], dt: f64) -> bool {
        // (In a seat it is not flown from, free view always, its key not needed: one's head eases ahead from how one sat down till the mouse
        // first moves, then stays where it is turned. The owner, 2026-12-22: "seating on seats that can't fly the jumper ... should let you free
        // look at all time and by default (not having to hold Lalt for it)". Its key is the pilot's and the co-pilot's alone, as today's.)
        let aside = seen.seated && !seen.pilots;
        // (Up from a seat, one's head is ahead again for the next: turned in one it is not flown from, it stayed so at the controls, ticket 96.)
        if !seen.seated {
            self.look = LOOK_AHEAD;
        }
        // (Seen from outside, the same by a binding of its own turns the view round the jumper, from where that is; out there or back in, begun anew.)
        if core::mem::replace(&mut self.outside, seen.outside.is_some()) != seen.outside.is_some() {
            // (Its key held on: no tap of the new view, whenever it is let go.)
            self.look = Look { held: self.look.held.map(|_| LOOK_TAP), ..LOOK_AHEAD };
        }
        // (At the controls, out of free view: as an axis bound to the view is let go, one's head comes back ahead.)
        if seen.pilots && seen.outside.is_none() && !held && !self.look.free() {
            self.look.back = !turned;
        }
        self.look = self.look.step(seen.seated && !aside && held, dt, false);
        if aside && (moved || turned) {
            self.look.back = false;
        }
        let looking = aside || seen.seated && self.look.free();
        if !looking && seen.outside.is_some() {
            // (Let go, nothing is asked: the view comes back behind the ship, `chased.rs`.)
            self.look = LOOK_AHEAD;
        }
        looking
    }
    /// What still turns the jumper (its yaw, its nose, its roll) while the mouse, a controller's right stick and the arrows turn the view round it: a controller's
    /// left stick, a flight stick, other keys (`now` has no more than those of the devices). `listed`: a display out has the arrows.
    pub(super) fn turned_still(&mut self, now: &Now<'_>, listed: bool) -> [f64; 3] {
        let turns = flight_past(&self.binds, (&[], true), &Now { mouse: [0.0; 2], ..*now }, &mut self.ramps.clone(), 0.0, self.reversed);
        if !listed && look_of(&Now { pads: &[], ..*now }, &self.looks) != [0.0; 2] {
            (self.ramps[3], self.ramps[4]) = (0.0, 0.0);
            return [0.0, 0.0, turns[5]];
        }
        [turns[3], turns[4], turns[5]]
    }
    /// The view from outside turned round the jumper from where it is: by the mouse, by what looking round has in `now` (the arrows, the right stick).
    pub(super) fn turned_round(&mut self, at: [f64; 2], now: &Now<'_>, mouse: [f64; 2], dt: f64) {
        let ([left, rises], up) = (look_of(now, &self.looks), if self.looks.invert { -1.0 } else { 1.0 });
        let by = [mouse[0] * HEAD * self.speed - left * self.looks.turn.to_radians() * dt, (mouse[1] * HEAD * self.speed - rises * self.looks.turn_up.to_radians() * dt) * up];
        [self.look.yaw, self.look.pitch] = sim::outside::orbited(at, by);
    }
    /// How far the axes bound to the view turn it this beat, to the right and up, radians; `taken`, what is a display's now.
    pub(super) fn viewed(&self, now: &Now<'_>, taken: &[&[Vec<Press>]], seen: &Seen, dt: f64) -> [f64; 2] {
        let flying = seen.pilots && !self.cam && !self.look.free();
        let [right, up] = view_of(&self.binds, taken, now, flying);
        [right * self.looks.turn.to_radians() * dt, up * self.looks.turn_up.to_radians() * dt]
    }
    /// The view turned so much by them: round the ship from outside (`looking`: from where free view has just turned it), one's head in a seat, else the eye's own way.
    pub(super) fn turned_by(&mut self, [right, up]: [f64; 2], looking: bool, seen: &Seen, eye: [f64; 2]) -> [f64; 2] {
        if let Some(at) = seen.outside {
            let from = if looking && !seen.shows[2] { [self.look.yaw, self.look.pitch] } else { at };
            [self.look.yaw, self.look.pitch] = sim::outside::orbited(from, [right, -up]);
        } else if seen.seated {
            self.look = self.look.moved([right, -up], 1.0);
        } else {
            return [eye[0] - right, (eye[1] - up).clamp(-LOOKS, LOOKS)];
        }
        eye
    }
    /// Whether free view is asked: its binding held or tapped, `looked` tells which; a controller's button of it turns it on with a click, off with the next. From
    /// outside and from the seat each begins with none.
    pub(super) fn free_asked(&mut self, now: &Now<'_>, seen: &Seen) -> bool {
        let which = &self.binds.buttons[if seen.outside.is_some() { binds::ORBIT } else { binds::LOOK }];
        let held = |pads: bool| which.iter().any(|p| matches!(p, Press::Button(None, _)) == pads && binds::press_of(Some(p), now) > 0.5);
        let (key, button) = (held(false), held(true));
        let clicked = !core::mem::replace(&mut self.clicked, button) && button;
        self.cam &= seen.pilots && self.outside == seen.outside.is_some();
        if clicked && seen.pilots {
            self.cam = !self.cam;
            if !self.cam {
                // (Off however soon: no tap of a key.)
                self.look.held = self.look.held.map(|_| LOOK_TAP);
            }
        }
        key || self.cam
    }
}

#[cfg(test)]
mod tests {
    use sim::binds::{AxisBind, Key, Source, TUNING, Tuning, VIEW};
    use world::moment::At;

    use crate::controls::{Controls, Held, Seen};
    use crate::flown::Hands;

    /// An axis bound to the view (the owner, 2026-12-28) turns it as it is pushed, the ship flown on by the mouse and its keys: at the controls and from outside it comes
    /// back once let go, in free view it stays; however soon it is let go it never turns free view on; on foot it turns the eye.
    #[test]
    fn an_axis_bound_to_it_turns_the_view() {
        let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let pilot = Seen { walks: true, seated: true, pilots: true, on: true, flies: true, ..Seen::default() };
        let mut c = Controls::default();
        for k in 0..2 {
            c.binds.axes[VIEW + k].push(AxisBind::Axis(Source::Axis(Some("Stick".into()), k), Tuning { dead: 0.0, ..TUNING }));
        }
        let held = |axes: [f64; 2], keys: &[&str]| {
            let stick = crate::pads::Held { id: "Stick".into(), axes: axes.to_vec(), seen: vec![true; 2], ..Default::default() };
            Held { keys: keys.iter().map(|k| Key::of(k)).collect(), pads: vec![stick], wide: (1000, 1.0), ..Held::default() }
        };
        let read = |c: &mut Controls, h: &Held, mouse, seen| c.read(h, mouse, seen, &at, (&Hands::default(), 1.0), 0.01);
        let a = read(&mut c, &held([1.0, 0.5], &["KeyW"]), [40.0, 0.0], pilot);
        assert!((a.head[0] - 95f64.to_radians() * 0.01).abs() < 1e-9 && a.head[1] < 0.0 && a.fly[3] > 0.0 && a.fly[0] > 0.0, "{a:?}");
        let turned = a.head[0];
        let rest = held([0.0; 2], &[]);
        let ahead = (0..200).map(|_| read(&mut c, &rest, [0.0; 2], pilot).head).last();
        assert_eq!(ahead, Some([0.0; 2]), "let go: ahead again, and no free view");
        let outside = Seen { outside: Some([0.3, 0.0]), ..pilot };
        read(&mut c, &rest, [0.0; 2], outside);
        let a = read(&mut c, &held([1.0, 0.0], &[]), [40.0, 0.0], outside);
        assert!((a.head[0] - (0.3 - turned)).abs() < 1e-9 && a.fly[3] > 0.0, "round the ship from where it is: {a:?}");
        assert_eq!(read(&mut c, &rest, [0.0; 2], outside).head, [0.0; 2], "let go: nothing asked");
        // (Free view tapped on: it stays.)
        let mut c = Controls { binds: c.binds, ..Controls::default() };
        read(&mut c, &held([0.0; 2], &["AltLeft"]), [0.0; 2], pilot);
        read(&mut c, &rest, [0.0; 2], pilot);
        let head = read(&mut c, &held([1.0, 0.0], &[]), [0.0; 2], pilot).head;
        assert!(head[0] > 0.0 && (0..50).all(|_| read(&mut c, &rest, [0.0; 2], pilot).head == head));
        let a = read(&mut c, &held([1.0, 0.5], &[]), [0.0; 2], Seen { walks: true, ..Seen::default() });
        assert!((a.yaw + turned).abs() < 1e-9 && a.pitch < 0.0, "on foot: {} {}", a.yaw, a.pitch);
    }
}
