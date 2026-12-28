//! What there is to use round one on foot, gathered each time it is asked: the ship at hand's part one looks at, the DHD (`sim::used`: the list, and which one a press is for). Its hint is
//! told by `hinted.rs`; the press is acted on by who made the entry: the ship's in `aboarding.rs`, the DHD's in `dhd_hand.rs`.
use sim::dhd_use::{Eye, Size, Spot, Using, part_on, way_at};
use sim::used::{Entry, Event, chosen};

use crate::flown::Flown;

impl Flown {
    /// What the use key is for now. None: not on foot, or nothing there.
    pub fn to_use(&self) -> Option<Entry> {
        if !self.walks || self.seated {
            return None;
        }
        chosen(self.ship_to_use().into_iter().chain(self.dhd_to_use()))
    }
    /// What the key's hint says of it.
    pub fn use_says(&self) -> Option<&'static str> {
        self.to_use()?.says
    }
    /// The DHD, within reach. (Its hint is not shown, as it never was. The camera over its dial, or its key held, the next press is its own, whatever else is there.)
    fn dhd_to_use(&self) -> Option<Entry> {
        let hand = &self.gated.as_ref()?.hand;
        if hand.using() != Using::No {
            return Some(Entry { event: Event::Dhd(None), says: None, off: Some(0.0) });
        }
        let part = self.dhd_aimed()?;
        // (From behind him it is not what is looked at that is pressed: the camera goes over its dial.)
        let off = part.filter(|_| !self.walking.behind()).and_then(|_| {
            let ([ex, ey, ez], place) = (self.looks().0, forms::dhd::told::place_at(self.gated.as_ref()?.dhd_high?));
            let [x, y, z] = forms::dhd::place::to_world(&place, [0.0, 0.06, 0.0]);
            Some(base::sums::length([x - ex, y - ey, z - ez]))
        });
        Some(Entry { event: Event::Dhd(part), says: None, off })
    }
    /// What of the DHD is in the middle of his view, one within its reach (none of it: none); none: he is not.
    pub(crate) fn dhd_aimed(&self) -> Option<Option<Spot>> {
        let g = self.gated.as_ref().filter(|_| self.over.under.chart.at_gate)?;
        let (dhd, high, [x, y, z]) = (g.dhd.as_ref()?, g.dhd_high?, self.walking.feet()?);
        let place = forms::dhd::told::place_at(high);
        if !forms::dhd::place::at_dhd(&place, [x, y - high, z]) {
            return None;
        }
        // (As it is read: the middle of the view it is drawn from.)
        let at = self.eye_on_foot().unwrap_or(self.at);
        let [ex, ez] = self.over.under.chart.flat(at.up, self.over.radius());
        let eye = Eye { x: ex, y: at.y, z: ez, pitch: at.pitch, yaw: at.yaw, level: 0.5, roll: at.roll };
        Some(part_on([eye.x, eye.y, eye.z], way_at(&eye, 1.0, Size { w: 2.0, h: 2.0 }, 1.0, 1.0), &place, &dhd.keys))
    }
}
