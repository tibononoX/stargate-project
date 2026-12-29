//! The DHD used by hand, on foot (today's `dhdHand.ts`, its rules ported in `sim::dhd_use`): its key tapped beside it puts the camera over its
//! dial, the mouse freed to press its keys and its dome; held, the mouse is freed where one is and the view follows it a little; through his
//! eyes, a tap presses what is in the middle of the view. Reach is told from his feet. The address book opened and shut as today's: by its key,
//! anywhere; by itself over the dial; by the use key on the dome of a DHD wholly idle, through his eyes (`dhd_use::book_after`).
use sim::dhd_use::{self, Book, Does, Eye, Key, Near, Size, Spot, Use, Using};
use world::moment::At;

type V3 = [f64; 3];
/// Within so far of it (m, his feet to its foot), one is beside it and the camera stays over its dial (today's `BESIDE_DHD`).
const BESIDE: f64 = 2.5;

/// The pointer, as the window gives it: where it is (0 to 1 across and down the view) and the clicks since the last beat.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pointer {
    pub at: Option<[f64; 2]>,
    pub clicks: u32,
}

/// The eye's own axes on the chart, right, up and back, from its yaw, pitch and roll (today's camera: `sim::dhd_use::way_at`). Not the
/// moment's `Seen::axes`: those are the chart's own there, whichever way one looks.
pub fn view_axes(at: &world::moment::At) -> [[f64; 3]; 3] {
    let (sa, ca, s, c, sr, cr) = (at.yaw.sin(), at.yaw.cos(), at.pitch.sin(), at.pitch.cos(), at.roll.sin(), at.roll.cos());
    let (right, up) = ([ca, 0.0, -sa], [-sa * s, c, -ca * s]);
    let rolled = |a: f64, b: f64| -> [f64; 3] { core::array::from_fn(|k| a * right[k] + b * up[k]) };
    [rolled(cr, -sr), rolled(sr, cr), [sa * c, s, ca * c]]
}

#[derive(Default)]
pub struct Hand {
    used: Use,
    /// The camera over its dial, as last worked out, in the DHD's land's frame: where, its yaw and pitch (none: not over it).
    over: Option<([f64; 3], f64, f64)>,
    /// How far the view has turned after the mouse, the key held: its yaw and pitch, and how fast each goes.
    turned: [[f64; 2]; 2],
    pub pointer: Pointer,
    last: Option<f64>,
    book: Book,
    /// The part of it a press is for now: what the mouse is on, freed; through his eyes, what is in the middle of the view. It lights.
    pub on: Option<Spot>,
}

/// What a beat of it is told: the world's clock (ms); the use key; his feet on the chart (none: not on foot); seen through his eyes; the eye
/// drawn from, its focal (px a metre, a metre off) and the view's size, px.
pub struct Told {
    pub now: f64,
    pub key: Key,
    pub feet: Option<[f64; 3]>,
    pub eyes: bool,
    pub eye: Eye,
    pub focal: f64,
    pub size: Size,
    /// The DHD wholly idle (`dhd_use::idle`).
    pub idle: bool,
}

impl Hand {
    /// Whether the mouse is the DHD's now, or the book's: over its dial, its key held, the book open.
    pub fn frees_mouse(&self) -> bool {
        self.used.using != Using::No || self.book != Book::Shut
    }
    /// How it is used now.
    pub fn using(&self) -> Using {
        self.used.using
    }
    /// One left it (another world, no gate here): all let go, the book shut unless its own key opened it.
    pub fn leave(&mut self) {
        if self.used.using == Using::Dial {
            self.book = dhd_use::book_after(self.book, Does::Left);
        }
        self.book = dhd_use::book_after(self.book, Does::Away);
        (self.used, self.over, self.turned, self.pointer.clicks) = (dhd_use::UNUSED, None, [[0.0; 2]; 2], 0);
        self.on = None;
    }
    /// The address book: open or shut.
    pub fn book(&self) -> Book {
        self.book
    }
    /// Its key pressed: opened, or shut.
    pub fn book_key(&mut self) {
        self.book = dhd_use::book_after(self.book, Does::Key);
    }
    /// An address picked in it, or Esc: shut (today's Play in 3D shuts it once one is picked).
    pub fn shut_book(&mut self) {
        self.book = Book::Shut;
    }
    /// The camera over its dial, on the chart (`way`: a place of it to its up).
    pub fn over(&self, way: impl Fn([f64; 2]) -> [f64; 3]) -> Option<At> {
        self.over.map(|(at, yaw, pitch)| At { up: way([at[0], at[2]]), y: at[1], yaw, pitch, roll: 0.0 })
    }
    /// The view turned after the mouse, its key held: so much more yaw and pitch.
    pub fn turned(&self) -> [f64; 2] {
        [self.turned[0][0], self.turned[1][0]]
    }
    /// A beat: what its key asks, where the camera goes, what is pressed (`press`: the part pressed, to the gate's machine).
    pub fn beat(&mut self, t: &Told, high: f64, keys: &[forms::dhd::layout::DhdKey], mut press: impl FnMut(Spot)) {
        let place = forms::dhd::told::place_at(high);
        let near = t.feet.and_then(|[x, y, z]| {
            if forms::dhd::place::at_dhd(&place, [x, y - high, z]) {
                Some(Near::Reach)
            } else {
                ((x - place.x).hypot(z - place.z) < BESIDE).then_some(Near::Beside)
            }
        });
        let was_over = self.used.using == Using::Dial;
        self.used = dhd_use::used(self.used, t.now, t.key, near, t.eyes);
        let is_over = self.used.using == Using::Dial;
        if is_over != was_over {
            self.book = dhd_use::book_after(self.book, if is_over { Does::Over } else { Does::Left });
        }
        if near.is_none() {
            self.book = dhd_use::book_after(self.book, Does::Away);
        }
        let dt = self.last.map_or(0.0, |l| ((t.now - l) / 1000.0).clamp(0.0, 0.25));
        self.last = Some(t.now);
        let clicks = std::mem::take(&mut self.pointer.clicks);
        // (Through his eyes, tapped: what is in the middle of the view, if he reached it.)
        if self.used.taps && (self.used.there || near == Some(Near::Reach)) {
            let way = dhd_use::way_at(&t.eye, t.focal, t.size, t.size.w / 2.0, t.size.h / 2.0);
            let part = dhd_use::part_on([t.eye.x, t.eye.y, t.eye.z], way, &place, keys);
            if dhd_use::opens_book(self.used, part, t.idle, near == Some(Near::Reach)) {
                self.book = dhd_use::book_after(self.book, Does::Dhd);
            } else if let Some(part) = part {
                press(part);
            }
        }
        // (The mouse freed, over the dial or the key held: what it is on, pressed by a click.)
        let way = self.pointer.at.filter(|_| self.used.using != Using::No).map(|[x, y]| dhd_use::way_at(&t.eye, t.focal, t.size, x * t.size.w, y * t.size.h));
        let on = |way: V3| dhd_use::part_on([t.eye.x, t.eye.y, t.eye.z], way, &place, keys);
        self.on = match way {
            Some(way) => on(way),
            None if t.eyes && near == Some(Near::Reach) => on(dhd_use::way_at(&t.eye, t.focal, t.size, t.size.w / 2.0, t.size.h / 2.0)),
            None => None,
        };
        if let (true, Some(part)) = (way.is_some() && clicks > 0, self.on) {
            press(part);
        }
        self.over = (self.used.using == Using::Dial).then(|| over(&place, t));
        // (Held: the view a little after the mouse; let go, back to its own way.)
        let own = [t.eye.yaw - self.turned[0][0], t.eye.pitch - self.turned[1][0]];
        let goal = match way.filter(|_| dhd_use::follows(self.used, self.book != Book::Shut)) {
            Some(w) => dhd_use::aside_of(own[0], own[1], w).map(|a| a * dhd_use::STICKS_SHARE),
            None => [0.0; 2],
        };
        let k = 1.0 - (-dt / dhd_use::STICKS_TAKES).exp();
        for (t, g) in self.turned.iter_mut().zip(goal) {
            t[0] += (g - t[0]) * k;
        }
    }
}

/// The camera over the dial, as `over_dial` has it, drawn with the player's own width of view: as far back as makes the dial as big, and
/// turned to the middle of the view (ours has no lens moved off its middle).
fn over(place: &forms::dhd::place::DhdPlace, t: &Told) -> ([f64; 3], f64, f64) {
    let o = dhd_use::over_dial(place, t.size);
    let mid = forms::dhd::place::to_world(place, [0.0, 0.06, 0.0]);
    let back = (t.focal / o.focal).max(0.1);
    let at = [0, 1, 2].map(|k| mid[k] + ([o.eye.x, o.eye.y, o.eye.z][k] - mid[k]) * back);
    let way = dhd_use::way_at(&o.eye, o.focal, t.size, t.size.w / 2.0, t.size.h / 2.0);
    let [yaw, pitch] = dhd_use::aside_of(0.0, 0.0, way);
    (at, yaw, pitch)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn told(now: f64, pressed: bool, down: bool, feet: [f64; 3]) -> Told {
        let eye = Eye { x: feet[0], y: feet[1] + 1.68, z: feet[2] + 2.0, pitch: 0.3, yaw: 0.0, level: 0.5, roll: 0.0 };
        Told { now, key: Key { pressed, down }, feet: Some(feet), eyes: false, eye, focal: 900.0, size: Size { w: 1600.0, h: 900.0 }, idle: true }
    }

    #[test]
    fn tapped_beside_it_from_behind_the_camera_goes_over_its_dial_and_a_click_presses() {
        let [x, z, _] = forms::dhd::told::SPOT;
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(1, None));
        let mut h = Hand::default();
        let feet = [x + 0.9, 0.0, z];
        h.beat(&told(0.0, true, true, feet), 0.0, &keys, |_| {});
        h.beat(&told(50.0, false, false, feet), 0.0, &keys, |_| {});
        assert!(h.over.is_some() && h.frees_mouse(), "over the dial, the mouse freed");
        assert_eq!(h.book(), Book::Dial, "the address book opened by itself over the dial");
        // (A click somewhere over the dial: some part of it pressed, wherever the view puts it.)
        let mut pressed = 0;
        for i in 0..40 {
            for j in 0..24 {
                h.pointer = Pointer { at: Some([f64::from(i) / 40.0, f64::from(j) / 24.0]), clicks: 1 };
                let mut t = told(100.0, false, false, feet);
                let o = dhd_use::over_dial(&forms::dhd::told::place_at(0.0), t.size);
                (t.eye, t.focal) = (o.eye, o.focal);
                h.beat(&t, 0.0, &keys, |_| pressed += 1);
            }
        }
        assert!(pressed > 0, "a click on the dial presses");
        // (Its key again: the camera back.)
        h.beat(&told(200.0, true, true, feet), 0.0, &keys, |_| {});
        assert!(h.over.is_none() && !h.frees_mouse() && h.book() == Book::Shut, "the camera back, the book shut");
    }

    #[test]
    fn the_books_key_opens_it_anywhere_till_pressed_again_and_it_frees_the_mouse() {
        let mut h = Hand::default();
        h.book_key();
        assert!(h.book() == Book::Key && h.frees_mouse());
        h.leave();
        assert_eq!(h.book(), Book::Key, "opened by its key, it stays as one goes");
        h.book_key();
        assert!(h.book() == Book::Shut && !h.frees_mouse());
    }

    #[test]
    fn far_from_it_its_key_does_nothing() {
        let [x, z, _] = forms::dhd::told::SPOT;
        let keys = forms::dhd::layout::dhd_keys(&forms::dhd::layout::dhd_glyphs(1, None));
        let mut h = Hand::default();
        let feet = [x + 20.0, 0.0, z];
        h.beat(&told(0.0, true, true, feet), 0.0, &keys, |_| panic!("nothing pressed"));
        h.beat(&told(50.0, false, false, feet), 0.0, &keys, |_| panic!("nothing pressed"));
        assert!(h.over.is_none() && !h.frees_mouse());
    }
}

#[cfg(test)]
mod axes {
    use super::view_axes;
    use world::moment::At;

    fn at(yaw: f64, pitch: f64) -> At {
        At { up: [0.0, 1.0, 0.0], y: 1.7, yaw, pitch, roll: 0.0 }
    }

    #[test]
    fn the_eyes_axes_turn_with_it_as_todays_camera_has_them() {
        let size = sim::dhd_use::Size { w: 1600.0, h: 900.0 };
        for (yaw, pitch) in [(0.0, 0.0), (1.2, 0.3), (-2.5, -0.4), (3.0, 0.8)] {
            let [right, up, back] = view_axes(&at(yaw, pitch));
            let eye = sim::dhd_use::Eye { x: 0.0, y: 0.0, z: 0.0, pitch, yaw, level: 0.5, roll: 0.0 };
            let ahead = sim::dhd_use::way_at(&eye, 800.0, size, 800.0, 450.0);
            let aside = sim::dhd_use::way_at(&eye, 800.0, size, 1600.0, 450.0);
            let above = sim::dhd_use::way_at(&eye, 800.0, size, 800.0, 0.0);
            for k in 0..3 {
                assert!((ahead[k] + back[k]).abs() < 1e-9, "{yaw} {pitch}: back");
                assert!((aside[k] - ahead[k] - right[k]).abs() < 1e-9, "{yaw} {pitch}: right");
                assert!((above[k] - ahead[k] - 0.5625 * up[k]).abs() < 1e-9, "{yaw} {pitch}: up");
            }
        }
    }

    #[test]
    fn a_thing_parked_stays_where_it_is_as_the_eye_turns() {
        // (The jumper parked some 10 m off: turned to it, it is in the middle of the view; turned away, behind; turned a quarter, to the side.)
        let thing = [7.0, 0.0, -7.0];
        let seen = |yaw: f64| {
            let [right, up, back] = view_axes(&at(yaw, 0.0));
            let d = |a: [f64; 3]| a[0] * thing[0] + a[1] * thing[1] + a[2] * thing[2];
            (d(right), d(up), -d(back))
        };
        let facing = -std::f64::consts::FRAC_PI_4;
        let (x, _, ahead) = seen(facing);
        assert!(x.abs() < 1e-9 && ahead > 9.8, "faced: {x} {ahead}");
        let (_, _, ahead) = seen(facing + std::f64::consts::PI);
        assert!(ahead < -9.8, "turned away: {ahead}");
        let (x, _, _) = seen(facing + std::f64::consts::FRAC_PI_2);
        assert!(x > 9.8, "turned left, it is on the right: {x}");
    }
}
