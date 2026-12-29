//! What the use key acts on, on foot. Whoever makes a thing to be used gives its entry, if it is there to be used: what happens when the key is pressed (`Event`), what the key's hint
//! says of it, how far it is from his eyes, what is outlined in the view meanwhile. One press does one thing, at once: the nearest of those he looks at; what is only within his reach, looked
//! at or not, comes after them.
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
/// What is outlined in the view: a part of the ship at hand, by the box it is looked at in, of the ship's own frame; a part of the DHD.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Outlined {
    Ship(ShipPart, Boxed),
    Dhd(Spot),
}
impl Outlined {
    /// Whether it is the same thing, moved on or not.
    pub fn same(&self, other: &Outlined) -> bool {
        match (self, other) {
            (Outlined::Ship(a, _), Outlined::Ship(b, _)) => a == b,
            (a, b) => a == b,
        }
    }
}
/// A thing to use: `says`: what its hint says (none: it shows none), its key held for it or pressed; `off`: how far from his eyes, m (none: not looked at, only within reach); `lined`: what is
/// outlined meanwhile.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub event: Event,
    pub says: Option<&'static str>,
    pub held: bool,
    pub off: Option<f64>,
    pub lined: Option<Outlined>,
}
impl Entry {
    /// One that shows nothing, only within reach.
    pub fn of(event: Event) -> Entry {
        Entry { event, says: None, held: false, off: None, lined: None }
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
    /// The nearest box his look comes to: none he stands in, none past his reach, none behind something.
    #[test]
    fn a_look_meets_the_nearest_box_that_is_clear() {
        let of = |z: f64| Boxed { lo: [-0.5, -0.5, z], hi: [0.5, 0.5, z + 0.2] };
        let (all, look) = ([(0, of(-0.1)), (1, of(1.5)), (2, of(1.0)), (3, of(3.0))], ([0.0; 3], [0.0, 0.0, 1.0], [0.0; 3]));
        let met = |clear: &dyn Fn(i32) -> bool| looked(all, look, 2.0, |k, _| clear(k)).map(|m| (m.what, m.off));
        assert_eq!(met(&|_| true), Some((2, 1.0)));
        assert_eq!(met(&|k| k != 2), Some((1, 1.5)));
        assert_eq!(met(&|k| k == 3), None);
        assert_eq!(looked(all, ([0.0; 3], [0.0, 1.0, 0.0], [0.0; 3]), 2.0, |_, _| true), None);
    }
}
