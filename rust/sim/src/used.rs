//! What the use key acts on, on foot. Whoever makes a thing to be used gives its entry, if it is there to be used: what happens when the key is pressed (`Event`), what the key's hint
//! says of it, how far it is from his eyes. One press does one thing: the nearest of those he looks at; what is only within his reach, looked at or not, comes after them.
//! To add one: its `Event`, its entry where the program gathers them (`Flown::to_use`), and what the event does.
use crate::aboard::ShipPart;
use crate::dhd_use::Spot;

/// What happens: a part of the ship at hand is used (its hatch, its door, a place sat in); the DHD is, by the part of it he looks at (none: it is within his reach, that is all; its key held
/// frees the mouse).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Event {
    Ship(ShipPart),
    Dhd(Option<Spot>),
}
/// A thing to use: `says`: what its hint says (none: it shows none); `off`: how far from his eyes, m (none: not looked at, only within reach).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub event: Event,
    pub says: Option<&'static str>,
    pub off: Option<f64>,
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
        let ramp = Entry { event: Event::Ship(ShipPart::Ramp), says: Some("Lower the ramp"), off: Some(1.6) };
        let key = Entry { event: Event::Dhd(Some(Spot::Key(3))), says: None, off: Some(1.1) };
        let dhd = Entry { event: Event::Dhd(None), says: None, off: None };
        assert_eq!(chosen([]), None);
        assert_eq!(chosen([ramp, key]), Some(key));
        assert_eq!(chosen([dhd, ramp]), Some(ramp));
        assert_eq!(chosen([dhd]), Some(dhd));
    }
}
