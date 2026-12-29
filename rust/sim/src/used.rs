//! What the use key acts on, on foot. Whoever makes a thing to be used gives its entry, if it is there to be used: what happens when the key is pressed (`Event`), what the key's hint
//! says of it, how far it is from his eyes. One press does one thing: the nearest of those he looks at; what is only within his reach, looked at or not, comes after them.
//! His hand goes to it (`Reaching`), and what happens happens as it arrives; at once where there is nothing to put a hand on, or it is out of his arm's reach.
//! To add one: its `Event`, its entry where the program gathers them (`Flown::to_use`), and what the event does.
use crate::aboard::{ShipPart, Spot as Boxed, through};
use crate::dhd_use::Spot;
use base::sums::length;
use forms::jumper::V3;

/// What happens: a part of the ship at hand is used (its hatch, its door, a place sat in); the DHD is, by the part of it he looks at (none: it is within his reach, that is all; its key held
/// frees the mouse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Ship(ShipPart),
    Dhd(Option<Spot>),
}
/// A thing to use: `says`: what its hint says (none: it shows none), its key held for it or pressed; `off`: how far from his eyes, m (none: not looked at, only within reach); `lit`: the box
/// of the ship at hand, in its own frame, that is lit as it is looked at (the DHD lights its own keys); `at`: where on the chart his look meets something of it to put a hand
/// on, and which hand.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub event: Event,
    pub says: Option<&'static str>,
    pub held: bool,
    pub off: Option<f64>,
    pub lit: Option<Boxed>,
    pub at: Option<(V3, Hand)>,
}
impl Entry {
    /// One that shows nothing, only within reach.
    pub fn of(event: Event) -> Entry {
        Entry { event, says: None, held: false, off: None, lit: None, at: None }
    }
}
/// A finger held out, on what is small; the flat of his hand, on the rest.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hand {
    Finger,
    Flat,
}
impl Hand {
    /// For a thing of a box so big: no side of it over a panel's, m.
    pub fn on(b: &Boxed) -> Hand {
        const SMALL: f64 = 0.4;
        if (0..3).all(|k| b.hi[k] - b.lo[k] < SMALL) { Hand::Finger } else { Hand::Flat }
    }
}
/// A hand put on something, where he is reckoned: his left (0) or his right, where, the way it goes there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Touch {
    pub side: usize,
    pub at: V3,
    pub way: V3,
    pub hand: Hand,
}
/// How long his hand takes to a thing, how long it stays, how long it takes back, s.
pub const OUT: f64 = 0.25;
pub const STAYS: f64 = 0.08;
pub const BACK: f64 = 0.25;
/// His hand on its way to a thing, on it, or back: since when, s; from where it was put out to before, and how far out; what happens as it arrives, till it has.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Reaching {
    on: Option<(Touch, f64)>,
    from: (Option<V3>, f64),
    then: Option<Event>,
}
impl Reaching {
    /// A press, with the hand to put out for it (none: nothing to put it on): what happens at once: what an earlier press still waited for, then this one if no hand goes.
    pub fn asks(&mut self, event: Event, touch: Option<Touch>) -> [Option<Event>; 2] {
        let before = self.then.take();
        let Some(touch) = touch else { return [before, Some(event)] };
        self.from = self.out().map_or((None, 0.0), |(t, share)| (Some(t.at), share));
        (self.on, self.then) = (Some((touch, 0.0)), Some(event));
        [before, None]
    }
    /// `dt` s on: what happens, his hand just there.
    pub fn beat(&mut self, dt: f64) -> Option<Event> {
        let (_, t) = self.on.as_mut()?;
        *t += dt;
        let t = *t;
        if t >= OUT + STAYS + BACK {
            self.on = None;
        }
        if t >= OUT { self.then.take() } else { None }
    }
    /// Which side his hand is out on, if one is.
    pub fn side(&self) -> Option<usize> {
        self.on.map(|o| o.0.side)
    }
    /// Where it is put out to, and how much of the way there it is, 0 to 1.
    pub fn out(&self) -> Option<(Touch, f64)> {
        let (touch, t) = self.on?;
        let eased = |t: f64| t.clamp(0.0, 1.0).powi(2) * (3.0 - 2.0 * t.clamp(0.0, 1.0));
        let (went, (from, share)) = (eased(t / OUT), self.from);
        // (From one key to the next: across, his hand not drawn back between them.)
        let at = from.map_or(touch.at, |f| [0, 1, 2].map(|k| f[k] + (touch.at[k] - f[k]) * went));
        let back = eased((t - OUT - STAYS) / BACK);
        Some((Touch { at, ..touch }, (share + (1.0 - share) * went) * (1.0 - back)))
    }
    /// Let go, nothing of it done.
    pub fn leave(&mut self) {
        *self = Reaching::default();
    }
}
/// What one looks at of things that are boxes: which, how far from his eyes his look meets it, its box.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Met<T> {
    pub what: T,
    pub off: f64,
    pub spot: Boxed,
}
/// The nearest of `things` a look comes to, all in one frame (`from`, `to` a unit way; `own`: his eyes) within `reach` m of his eyes; `clear`: whether nothing is before it, so far along.
/// (Not from within its box: in a doorway, on a ramp, what is looked at is elsewhere.)
pub fn looked<T: Copy>(things: impl IntoIterator<Item = (T, Boxed)>, (from, to, own): (V3, V3, V3), reach: f64, clear: impl Fn(T, f64) -> bool) -> Option<Met<T>> {
    let mut best: Option<(Met<T>, f64)> = None;
    for (what, spot) in things {
        let Some([at, _]) = through(from, to, &spot).filter(|h| h[0] > 0.0) else { continue };
        let off = length([0, 1, 2].map(|k| from[k] + to[k] * at - own[k]));
        if off <= reach && best.is_none_or(|b| at < b.1) && clear(what, at) {
            best = Some((Met { what, off, spot }, at));
        }
    }
    best.map(|b| b.0)
}
/// The one a press is for.
pub fn chosen(all: impl IntoIterator<Item = Entry>) -> Option<Entry> {
    all.into_iter().min_by(|a, b| a.off.unwrap_or(f64::INFINITY).total_cmp(&b.off.unwrap_or(f64::INFINITY)))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_press_is_for_the_nearest_looked_at_then_for_what_is_in_reach() {
        let ramp = Entry { says: Some("Lower the ramp"), off: Some(1.6), ..Entry::of(Event::Ship(ShipPart::Ramp)) };
        let key = Entry { off: Some(1.1), ..Entry::of(Event::Dhd(Some(Spot::Key(3)))) };
        let dhd = Entry::of(Event::Dhd(None));
        assert_eq!(chosen([]), None);
        assert_eq!(chosen([ramp, key]), Some(key));
        assert_eq!(chosen([dhd, ramp]), Some(ramp));
        assert_eq!(chosen([dhd]), Some(dhd));
    }
    fn touch(x: f64) -> Touch {
        Touch { side: 1, at: [x, 1.0, 0.5], way: [0.0, 0.0, 1.0], hand: Hand::Finger }
    }
    #[test]
    fn what_a_press_does_happens_once_as_his_hand_arrives() {
        let (mut r, key) = (Reaching::default(), Event::Dhd(Some(Spot::Key(3))));
        assert_eq!(r.asks(key, Some(touch(0.0))), [None, None]);
        let (mut done, mut most, mut last) = (Vec::new(), 0.0_f64, 0.0);
        for k in 1..=60 {
            if let Some(e) = r.beat(0.01) {
                done.push((e, k));
            }
            let share = r.out().map_or(0.0, |o| o.1);
            assert!((share - last).abs() < 0.08, "no jump of his hand: {last} {share}");
            (most, last) = (most.max(share), share);
        }
        assert!(done.len() == 1 && done[0].0 == key && (25..=26).contains(&done[0].1), "{done:?}");
        assert!(most > 0.999 && last == 0.0 && r.out().is_none(), "there, and back: {most} {last}");
        // (Nothing to put a hand on: at once.)
        assert_eq!(r.asks(key, None), [None, Some(key)]);
        assert!(r.out().is_none());
    }
    #[test]
    fn pressed_fast_no_press_is_lost_and_each_in_its_turn() {
        let (mut r, mut done) = (Reaching::default(), Vec::new());
        let mut hand = None;
        for k in 0..100 {
            if k % 10 == 0 && k < 70 {
                done.extend(r.asks(Event::Dhd(Some(Spot::Key(k / 10))), Some(touch(k as f64 / 200.0))).into_iter().flatten());
            }
            done.extend(r.beat(0.01));
            let now = r.out().map(|o| o.0.at[0]);
            if let (Some(a), Some(b)) = (hand, now) {
                assert!((b - a as f64).abs() < 0.02, "his hand goes from one to the next: {a} {b}");
            }
            hand = now;
        }
        assert_eq!(done, (0..7).map(|k| Event::Dhd(Some(Spot::Key(k)))).collect::<Vec<_>>());
    }
}
