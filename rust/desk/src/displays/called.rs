//! Which of the jumper's displays are out (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, steps 1, 2 and
//! 6): each has one value, from 0 put away to 1 out, that goes to where it is asked from where it is, so that one called half way back turns round there.
//! Its key tapped puts all away or brings the last ones back, one that tells of something wrong first; held, a ring comes, and a push towards a display
//! brings it out at once: let go to keep it, back to the middle to leave all as it was. The one on the left and the one on the right are never out together: one puts the other away (the
//! owner, 2027-01-01: "opening one closes the other"), for they share their keys; the middle one may be out with either. Pure.
use super::hand::{Icon, P2};

pub const DISPLAYS: [Icon; 3] = [Icon::Go, Icon::Ship, Icon::Under];
/// A display takes so long to come out or go, s; its solids so long to be formed; its key is held after so long, and the ring so long to come.
const OUT: f64 = 0.2;
const FORMED: f64 = 0.45;
const HELD: f64 = 0.2;
const RING: f64 = 0.1;
/// How far the ring is pushed before a display is meant, and at the most, px of the mouse.
const PUSHED: f64 = 20.0;
const FARTHEST: f64 = 60.0;

/// The one on the other side.
fn across(k: Icon) -> Option<Icon> {
    match k {
        Icon::Go => Some(Icon::Ship),
        Icon::Ship => Some(Icon::Go),
        Icon::Under => None,
    }
}
/// Goes from where it is to where it is asked, all the way in `long` s.
pub fn gone(v: f64, to: f64, dt: f64, long: f64) -> f64 {
    v + (to - v).clamp(-dt / long, dt / long)
}
/// Eases to where it is asked, most of the way in `long` s.
pub fn eased(v: f64, to: f64, dt: f64, long: f64) -> f64 {
    if (to - v).abs() < 1e-3 { to } else { v + (to - v) * (1.0 - (-dt / long).exp()) }
}

/// A display: how far out it is, where it goes, how formed its solids are.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Out {
    pub v: f64,
    pub to: f64,
    pub form: f64,
}
/// The ring: how far it has come, whether it is asked; the display pushed towards, how far it is pushed and where its knob is drawn; what was out as it
/// came, in which order, and which had the keys.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub v: f64,
    pub to: f64,
    pub way: Option<Icon>,
    push: P2,
    pub at: P2,
    pub was: [bool; 3],
    order: [Icon; 3],
    hand: Icon,
}
#[derive(Clone, Copy, Debug)]
pub struct Called {
    pub out: [Out; 3],
    /// The last called first.
    order: [Icon; 3],
    /// The one the arrows are for.
    pub hand: Icon,
    /// Those put away together last, the last called first, and how many.
    back: ([Icon; 3], usize),
    pub ring: Ring,
    /// Its key down for so long, s.
    held: Option<f64>,
    /// Which tell of something wrong.
    pub wrong: [bool; 3],
    /// Come out since it was last asked: what is made as one comes is made then.
    came: [bool; 3],
}
impl Default for Called {
    fn default() -> Called {
        Called {
            out: [Out::default(); 3],
            order: DISPLAYS,
            hand: Icon::Go,
            back: ([Icon::Go; 3], 1),
            ring: Ring { v: 0.0, to: 0.0, way: None, push: [0.0; 2], at: [0.0; 2], was: [false; 3], order: DISPLAYS, hand: Icon::Go },
            held: None,
            wrong: [false; 3],
            came: [false; 3],
        }
    }
}
impl Called {
    pub fn is_out(&self, k: Icon) -> bool {
        self.out[k as usize].to > 0.0
    }
    pub fn any(&self) -> bool {
        DISPLAYS.iter().any(|k| self.is_out(*k))
    }
    /// Whether the arrows are for a display now: one is out.
    pub fn takes_keys(&self) -> bool {
        self.is_out(self.hand)
    }
    pub fn ringing(&self) -> bool {
        self.ring.to > 0.0
    }
    /// Its key held, the ring not there yet, and one of the ways pressed: the ring at once, for that way.
    pub fn hurried(&mut self) {
        if self.held.is_some() && !self.ringing() {
            self.begins();
        }
    }
    /// The ring comes, all as it is now kept.
    fn begins(&mut self) {
        let was = DISPLAYS.map(|k| self.is_out(k));
        self.ring = Ring { v: self.ring.v, to: 1.0, way: None, push: [0.0; 2], at: [0.0; 2], was, order: self.order, hand: self.hand };
    }
    /// Whether it has come out anew since it was last asked.
    pub fn came(&mut self, k: Icon) -> bool {
        core::mem::take(&mut self.came[k as usize])
    }
    /// The one with something wrong that is not out: its key brings it first.
    pub fn first_wrong(&self) -> Option<Icon> {
        DISPLAYS.into_iter().find(|k| self.wrong[*k as usize] && !self.is_out(*k))
    }
    /// What its key, tapped with none out, brings back: the first of them, and how many.
    pub fn last(&self) -> (Icon, usize) {
        (self.back.0[0], self.back.1)
    }

    /// One called out.
    pub fn call(&mut self, k: Icon) {
        let o = &mut self.out[k as usize];
        o.to = 1.0;
        if o.v == 0.0 {
            o.form = 0.0;
            self.came[k as usize] = true;
        }
        let was = self.order;
        self.order[0] = k;
        for (n, o) in (1..).zip(was.into_iter().filter(|o| *o != k)) {
            self.order[n] = o;
        }
        self.hand = k;
        if let Some(o) = across(k) {
            self.out[o as usize].to = 0.0;
        }
    }
    /// One put away.
    pub fn away(&mut self, k: Icon) {
        self.out[k as usize].to = 0.0;
        if self.hand == k {
            self.hand = self.order.into_iter().find(|o| self.is_out(*o)).unwrap_or(k);
        }
        // (The last one put away by itself is what its key brings back.)
        if !self.any() {
            self.back = ([k; 3], 1);
        }
    }
    /// Its key tapped.
    fn tapped(&mut self) {
        if let Some(k) = self.first_wrong() {
            return self.call(k);
        }
        if self.any() {
            let mut n = 0;
            for k in self.order {
                if self.is_out(k) {
                    self.back.0[n] = k;
                    n += 1;
                }
            }
            self.back.1 = n;
            for o in &mut self.out {
                o.to = 0.0;
            }
            return;
        }
        let (back, n) = self.back;
        for k in back[..n].iter().rev() {
            self.call(*k);
        }
    }

    /// Its key down, or let go.
    pub fn key(&mut self, down: bool) {
        if down {
            self.held.get_or_insert(0.0);
            return;
        }
        let Some(_) = self.held.take() else { return };
        if !self.ringing() {
            return self.tapped();
        }
        self.settles();
    }
    /// The ring goes: what it was pushed towards stays out, or goes if it was out.
    fn settles(&mut self) {
        (self.held, self.ring.to) = (None, 0.0);
        if let Some(k) = self.ring.way.filter(|k| self.ring.was[*k as usize]) {
            self.away(k);
        }
    }
    /// One chosen outright, by a controller's stick pushed all but as far as it goes or by one of the ways: out at once and the ring gone, their key still held (the
    /// owner, 2026-12-26: "it should open it instantly and close that menu instead of waiting for you to release the menu wheel button").
    pub fn chosen(&mut self, p: P2) {
        self.pushed(p);
        if self.ringing() && self.ring.way.is_some() {
            self.settles();
        }
    }
    /// All let go: the window lost its keys, or the HUD is not up. The ring gone, what it brought gone with it.
    pub fn let_go(&mut self) {
        if self.ringing() {
            self.ring.push = [0.0; 2];
            self.towards(None);
            self.ring.to = 0.0;
        }
        self.held = None;
    }
    /// The ring pushed so much farther, px.
    pub fn push(&mut self, [x, y]: P2) {
        let p = [self.ring.push[0] + x, self.ring.push[1] + y];
        // (No farther than it goes: the way back is as long as the way out.)
        let k = (FARTHEST / p[0].hypot(p[1]).max(1e-9)).min(1.0);
        self.pushed([p[0] * k, p[1] * k]);
    }
    /// The ring pushed so far from its middle.
    pub fn pushed(&mut self, p: P2) {
        if !self.ringing() {
            return;
        }
        self.ring.push = p;
        let way = if p[0].hypot(p[1]) < PUSHED {
            None
        } else if p[0].abs() > p[1].abs() {
            Some(if p[0] < 0.0 { Icon::Go } else { Icon::Ship })
        } else {
            (p[1] > 0.0).then_some(Icon::Under)
        };
        if way != self.ring.way {
            self.towards(way);
        }
    }
    /// Pushed towards one, or to the middle: all as it was as the ring came, then that one out.
    fn towards(&mut self, way: Option<Icon>) {
        (self.ring.way, self.order, self.hand) = (way, self.ring.order, self.ring.hand);
        for k in DISPLAYS {
            self.out[k as usize].to = f64::from(u8::from(self.ring.was[k as usize]));
        }
        if let Some(k) = way.filter(|k| !self.ring.was[*k as usize]) {
            self.call(k);
        }
    }

    /// So long later, s.
    pub fn step(&mut self, dt: f64) {
        if let Some(t) = &mut self.held {
            *t += dt;
            if *t >= HELD && !self.ringing() {
                self.begins();
            }
        }
        for o in &mut self.out {
            o.v = gone(o.v, o.to, dt, OUT);
            o.form = if o.to > 0.0 { (o.form + dt / FORMED).min(1.0) } else { o.form.min(o.v * 1.4) };
        }
        self.ring.v = gone(self.ring.v, self.ring.to, dt, RING);
        self.ring.at = [0, 1].map(|k| eased(self.ring.at[k], self.ring.push[k], dt, 0.03));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn out(c: &Called) -> [bool; 3] {
        DISPLAYS.map(|k| c.is_out(k))
    }
    fn tap(c: &mut Called) {
        c.key(true);
        c.step(0.05);
        c.key(false);
    }

    /// Its key tapped brings the last ones back or puts all away; five times in a second, each turns back from where it is, without a jump.
    #[test]
    fn its_key_brings_them_back_and_turns_half_way() {
        let mut c = Called::default();
        tap(&mut c);
        assert_eq!((out(&c), c.hand), ([true, false, false], Icon::Go), "the first time, where to go");
        assert!(c.came(Icon::Go) && !c.came(Icon::Go), "told once that it came");
        let mut was = c.out[0].v;
        for k in 0..5 {
            for _ in 0..8 {
                c.step(1.0 / 60.0);
                assert!((c.out[0].v - was).abs() <= 1.0 / 60.0 / 0.2 + 1e-9, "no jump");
                was = c.out[0].v;
            }
            if k < 4 {
                c.key(true);
                c.key(false);
            }
        }
        assert_eq!(out(&c), [true, false, false], "tapped four times more: out again");
        for _ in 0..20 {
            c.step(1.0 / 60.0);
        }
        assert_eq!(c.out[0].v, 1.0, "all the way out in 0.2 s");
        c.call(Icon::Under);
        tap(&mut c);
        assert_eq!(out(&c), [false; 3]);
        tap(&mut c);
        assert_eq!((out(&c), c.hand), ([true, false, true], Icon::Under), "both back, the last called in hand");
    }

    /// The left one and the right one are never out together, whichever is called, by its key or by the ring; the keys go to the last called, or to the one left.
    #[test]
    fn one_side_puts_the_other_away() {
        let mut c = Called::default();
        c.call(Icon::Go);
        c.call(Icon::Ship);
        assert_eq!((out(&c), c.hand), ([false, true, false], Icon::Ship));
        c.call(Icon::Under);
        assert_eq!((out(&c), c.hand), ([false, true, true], Icon::Under));
        c.key(true);
        (0..20).for_each(|_| c.step(1.0 / 60.0));
        c.pushed([-40.0, 0.0]);
        assert_eq!(out(&c), [true, false, true], "looked at from the ring");
        c.pushed([0.0; 2]);
        c.key(false);
        assert_eq!((out(&c), c.hand), ([false, true, true], Icon::Under), "as it was");
        c.away(Icon::Under);
        assert_eq!((out(&c), c.hand), ([false, true, false], Icon::Ship));
    }

    /// Chosen by a stick or a way, one is out at once and the ring is gone, their key still held: let go later, nothing more; one that was out goes.
    #[test]
    fn one_chosen_is_out_at_once() {
        let mut c = Called::default();
        let hold = |c: &mut Called| {
            c.key(true);
            (0..20).for_each(|_| c.step(1.0 / 60.0));
        };
        hold(&mut c);
        c.chosen([0.0, -60.0]);
        assert!(c.ringing(), "none that way");
        c.chosen([60.0, 0.0]);
        assert_eq!((c.ringing(), out(&c)), (false, [false, true, false]));
        (0..60).for_each(|_| c.step(1.0 / 60.0));
        assert!(!c.ringing(), "still held: it does not come back");
        c.key(false);
        assert_eq!(out(&c), [false, true, false], "let go: nothing more");
        hold(&mut c);
        c.chosen([60.0, 0.0]);
        assert_eq!((c.ringing(), out(&c)), (false, [false; 3]), "it was out");
    }

    /// Held, the ring comes: pushed towards one it is out at once, back to the middle all is as it was; let go, it stays; one that was out, let go on, goes.
    #[test]
    fn the_ring_shows_one_and_keeps_it() {
        let held = |c: &mut Called| {
            c.key(true);
            for _ in 0..20 {
                c.step(1.0 / 60.0);
            }
            assert!(c.ringing() && c.ring.v == 1.0);
        };
        let mut c = Called::default();
        held(&mut c);
        c.push([10.0, 0.0]);
        assert_eq!(out(&c), [false; 3], "not pushed far enough to mean one");
        c.push([30.0, 0.0]);
        assert_eq!((c.ring.way, out(&c)), (Some(Icon::Ship), [false, true, false]), "to the right, the jumper's");
        c.push([-40.0, 30.0]);
        assert_eq!((c.ring.way, out(&c)), (Some(Icon::Under), [false, false, true]), "down, what is under it");
        c.push([0.0, -30.0]);
        assert_eq!(out(&c), [false; 3], "back to the middle, as it was");
        c.push([-30.0, 0.0]);
        c.key(false);
        assert_eq!((out(&c), c.ringing()), ([true, false, false], false), "let go, it stays");
        held(&mut c);
        assert_eq!(out(&c), [true, false, false], "the ring alone changes nothing");
        c.push([-30.0, 0.0]);
        c.key(false);
        assert_eq!(out(&c), [false; 3], "one that was out, chosen: put away");
        held(&mut c);
        c.push([0.0, 40.0]);
        c.let_go();
        assert_eq!((out(&c), c.ringing()), ([false; 3], false), "the window lost its keys: as it was");
        c.key(false);
        assert_eq!(out(&c), [false; 3]);
    }

    /// Something wrong: its key brings the display that tells of it first, over what is out.
    #[test]
    fn what_is_wrong_comes_first() {
        let mut c = Called::default();
        c.call(Icon::Go);
        c.wrong[Icon::Ship as usize] = true;
        tap(&mut c);
        assert_eq!((out(&c), c.hand), ([false, true, false], Icon::Ship));
        tap(&mut c);
        assert_eq!(out(&c), [false; 3], "told already: then it puts all away");
    }
}
