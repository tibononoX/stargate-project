//! What there is to use round one on foot, gathered each time it is asked: the ship at hand's part one looks at, the DHD (`sim::used`: the list, and which one a press is for). Its hint is
//! told by `hinted.rs`; it lights while the key would do something to it (a ship's part in the ship's block, the DHD's keys by its own lights); pressed, his hand goes to it, and what the
//! press does happens as it arrives, done by who made the entry: the ship's in `aboarding.rs`, the DHD's in `stands.rs`.
use sim::aboard::{ShipPart, Spot as Boxed};
use sim::dhd_use::{Eye, How, Size, Spot, Using, What, dhd_hint, idle, part_on, pressed_at, way_at};
use sim::used::{Entry, Event, Hand, Reaching, chosen};

use crate::flown::Flown;
use crate::walking::Walking;

/// How long a thing takes to light as it is looked at, and to go out, s.
const LIGHTS: f64 = 0.12;
const GOES_OUT: f64 = 0.2;

/// His hand's business with what he uses, and what is lit of the ship at hand.
#[derive(Default)]
pub struct Used {
    pub(crate) reaching: Reaching,
    /// What his hand has come to that another than who beats it does: the DHD's part pressed by the next frame, the ship's by the next beat.
    late: Option<Event>,
    /// What of the ship is lit, and how much, 0 to 1.
    lit: Option<(Boxed, f64)>,
    /// Whether a press now would be the DHD's.
    pub(crate) dials: bool,
}
impl Used {
    /// What of the ship at hand is lit, as its block has it: its box, from its lowest corner to its highest, how much after the first.
    pub(crate) fn told(&self) -> [[f32; 4]; 2] {
        let Some((b, much)) = self.lit else { return [[0.0; 4]; 2] };
        let of = |p: [f64; 3], w: f64| [p[0], p[1], p[2], w].map(|v| v as f32);
        [of(b.lo, much * much * (3.0 - 2.0 * much)), of(b.hi, 0.0)]
    }
    /// A thing pressed: his hand put out to where his look meets it (`at`, on the chart; `eye`: his eyes there), if it comes there; what happens at once.
    pub(crate) fn reaches_for(&mut self, walking: &Walking, eye: [f64; 3], event: Event, at: Option<([f64; 3], Hand)>) -> [Option<Event>; 2] {
        let touch = at.and_then(|(p, hand)| {
            let way = [0, 1, 2].map(|k| p[k] - eye[k]);
            let far = base::sums::length(way).max(1e-6);
            walking.touches((p, hand), way.map(|v| v / far), self.reaching.side())
        });
        self.reaching.asks(event, touch)
    }
    /// Of what happens, the ship's; the DHD's is kept for the frame that presses it.
    pub(crate) fn ships(&mut self, of: [Option<Event>; 3]) -> [Option<ShipPart>; 4] {
        let late = if let Some(Event::Ship(part)) = self.late { Some(part) } else { None };
        self.late = self.late.filter(|_| late.is_none());
        let [a, b, c] = of.map(|e| match e? {
            Event::Ship(part) => Some(part),
            e => {
                self.late = Some(e);
                None
            }
        });
        [late, a, b, c]
    }
    /// The DHD's, the ship's kept for the next beat: what was late, then a part pressed now (`eye`: his; `at`: where on the chart), once his hand is there.
    pub(crate) fn dhds(&mut self, walking: &Walking, eye: [f64; 3], pressed: Option<(Spot, Option<[f64; 3]>)>) -> [Option<Spot>; 3] {
        let late = if let Some(Event::Dhd(part)) = self.late { part } else { None };
        self.late = self.late.filter(|e| !matches!(e, Event::Dhd(_)));
        let now = pressed.map_or([None; 2], |(part, at)| self.reaches_for(walking, eye, Event::Dhd(Some(part)), at.map(|at| (at, dhd_hand(part)))));
        let [a, b] = now.map(|e| match e? {
            Event::Dhd(part) => part,
            e => {
                self.late = Some(e);
                None
            }
        });
        [late, a, b]
    }
    /// `dt` s on, `now` looked at: what was lit goes out before another lights.
    fn lights(&mut self, now: Option<Boxed>, dt: f64) {
        self.lit = match (self.lit, now) {
            (Some((was, much)), Some(b)) if was == b => Some((b, (much + dt / LIGHTS).min(1.0))),
            (Some((was, much)), _) if much > dt / GOES_OUT => Some((was, much - dt / GOES_OUT)),
            (_, now) => now.map(|b| (b, 0.0)),
        };
    }
}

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
    /// A beat of it, before anything is used: what is looked at lights, his head turns to it, his hand goes on; what happens as it arrives.
    pub(crate) fn hand_goes(&mut self, dt: f64) -> Option<Event> {
        let to = self.to_use();
        self.used.lights(to.and_then(|e| e.lit), dt);
        self.used.dials = to.is_some_and(|e| matches!(e.event, Event::Dhd(_)));
        if !self.walks || self.seated {
            self.used.reaching.leave();
            self.used.late = None;
        }
        let done = self.used.reaching.beat(dt);
        let heeds = to.filter(|_| self.walking.behind()).and_then(|e| e.at).map(|a| a.0);
        self.walking.hand_told(self.used.reaching.out(), heeds);
        done
    }
    /// The DHD, within reach: what a press does there, as its hint says it. (The camera over its dial, or its key held, the next press is its own, whatever else is there.)
    fn dhd_to_use(&self) -> Option<Entry> {
        let g = self.gated.as_ref()?;
        let bare = Entry::of(Event::Dhd(None));
        match g.hand.using() {
            Using::No => {}
            Using::Dial => return Some(Entry { says: Some("Step back"), off: Some(0.0), ..bare }),
            Using::Held => return Some(Entry { off: Some(0.0), ..bare }),
        }
        let (part, eyes) = (self.dhd_aimed()?, !self.walking.behind());
        let place = forms::dhd::told::place_at(g.dhd_high?);
        let far = |[x, y, z]: [f64; 3]| {
            let [ex, ey, ez] = self.looks().0;
            base::sums::length([x - ex, y - ey, z - ez])
        };
        // (From behind him it is not what is looked at that is pressed: the camera goes over its dial.)
        let off = part.filter(|_| eyes).map(|_| far(forms::dhd::place::to_world(&place, [0.0, 0.06, 0.0])));
        let rests = g.dialled.as_ref().is_none_or(|d| idle(d.machine.gate(d.here).as_ref()));
        let hint = dhd_hint(eyes, rests, part);
        let says = match hint.what {
            What::UseDhd => "Use the DHD",
            What::AddressBook => "Open the address book",
            What::RedButton => "Press the red button",
            What::Symbol => "Press the symbol",
            What::Mouse => "Free the mouse",
        };
        let at = g.dhd.as_ref().zip(part).and_then(|(d, part)| Some((pressed_at(part, &place, &d.keys)?, dhd_hand(part))));
        Some(Entry { event: Event::Dhd(part), says: Some(says), held: hint.how == How::Hold, off, lit: None, at })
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
/// A finger on its keys, the flat of his hand on its dome.
pub(crate) fn dhd_hand(part: Spot) -> Hand {
    if part == Spot::Dome { Hand::Flat } else { Hand::Finger }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_thing_lights_as_it_is_looked_at_and_out_before_another() {
        let of = |x: f64| Boxed { lo: [x, 0.0, 0.0], hi: [x + 1.0, 1.0, 1.0] };
        let (mut u, dt) = (Used::default(), 0.02);
        let much = |u: &Used| u.told()[0][3];
        (0..20).for_each(|_| u.lights(Some(of(0.0)), dt));
        assert!(much(&u) == 1.0 && u.told()[1][0] == 1.0);
        u.lights(Some(of(5.0)), dt);
        assert!(u.told()[0][0] == 0.0 && much(&u) < 1.0, "the first goes out");
        (0..30).for_each(|_| u.lights(Some(of(5.0)), dt));
        assert!(u.told()[0][0] == 5.0 && much(&u) == 1.0);
        (0..30).for_each(|_| u.lights(None, dt));
        assert_eq!(u.told(), [[0.0; 4]; 2]);
    }
}
