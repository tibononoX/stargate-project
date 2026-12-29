//! One destination, and the way to it (docs/rust-plan/31-the-maps/04-one-destination.md): a place at any depth, a system, a body, a spot of one, kept whole till one is there; from it
//! and from how one travels now, the few legs that lead there. Each leg is told in the form its place already has: the compass on foot, the ship's glass, the DHD's symbols. Never a
//! line laid on the land. Pure sums, none of them asking for memory: a frame at a ship's controls may ask.
use core::fmt::Write;

use crate::craft::ShipId;
use crate::places::{Place, Spot};

/// What a destination is, besides where: what it is shown by, and what it moves with.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum What {
    /// A place and no more.
    #[default]
    Spot,
    Gate,
    /// A ship: where that one stands now.
    Ship(ShipId),
    /// One of one's own marks, by its number: gone with it.
    Mark(u64),
    /// A sight of the land, by its kind's number in the map's list of them (`ui::map::sights::Kind`).
    Sight(u8),
}
/// Where one goes: one at a time, the player's.
#[derive(Clone, Debug, PartialEq)]
pub struct To {
    pub place: Place,
    pub what: What,
    pub name: Box<str>,
}
impl To {
    pub fn new(place: Place, what: What, name: &str) -> To {
        let name: String = name.chars().map(|c| if c.is_control() { ' ' } else { c }).collect();
        To { place, what, name: name.trim().into() }
    }
    /// Whether a mark, a ship, a place of the map is what one goes to: the same thing, wherever it was when it was told; a world has one gate; a place within a metre or so, as it is
    /// written to so many decimals and told by more than one.
    pub fn same(&self, other: &To) -> bool {
        let (a, b) = (&self.place, &other.place);
        let near = || match (&a.spot, &b.spot) {
            (Some(Spot::On { lat, lon, .. }), Some(Spot::On { lat: y, lon: x, .. })) => (lat - y).abs() < 1e-5 && (lon - x).abs() < 1e-5,
            (a, b) => a == b,
        };
        self.what == other.what
            && match self.what {
                What::Ship(_) | What::Mark(_) => true,
                What::Gate => (&a.system, &a.body) == (&b.system, &b.body),
                What::Spot | What::Sight(_) => (&a.system, &a.body) == (&b.system, &b.body) && near(),
            }
    }
    /// As it is kept, a line of the store's file; and none.
    pub fn line(to: Option<&To>) -> String {
        let Some(to) = to else { return "to nothing".into() };
        let mut t = format!("to {}\tname={}", to.place, to.name);
        let _ = match to.what {
            What::Spot => Ok(()),
            What::Gate => write!(t, "\tgate=yes"),
            What::Ship(id) => write!(t, "\tship={id}"),
            What::Mark(id) => write!(t, "\tmark={id:x}"),
            What::Sight(k) => write!(t, "\tsight={k}"),
        };
        t
    }
    /// And read: none, it is no such line.
    pub fn read(t: &str) -> Option<Option<To>> {
        let t = t.strip_prefix("to ")?;
        if t == "nothing" {
            return Some(None);
        }
        let mut parts = t.split('\t');
        let mut to = To::new(Place::read(parts.next()?)?, What::Spot, "");
        for part in parts {
            match part.split_once('=') {
                Some(("name", v)) => to.name = v.into(),
                Some(("gate", _)) => to.what = What::Gate,
                Some(("ship", v)) => to.what = ShipId::named(v).map_or(What::Spot, What::Ship),
                Some(("mark", v)) => to.what = u64::from_str_radix(v, 16).map_or(What::Spot, What::Mark),
                Some(("sight", v)) => to.what = v.parse().map_or(What::Spot, What::Sight),
                _ => {}
            }
        }
        Some(Some(to))
    }
}

/// How one travels now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum By {
    Foot,
    /// At a ship's controls or in a seat of it: whether it goes through a gate.
    Ship { gate: bool },
}
/// How the gate one is by leads to the destination's system.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Route {
    #[default]
    Known,
    /// No way back from there.
    OneWay,
    /// One's own point of origin is in its address.
    None,
    /// The gate there is gone.
    Gone,
    /// It has none, or its address is not known.
    NoAddress,
}
/// Where one is, as the way is worked out from it.
#[derive(Clone, Copy, Debug)]
pub struct From<'a> {
    pub seed: u32,
    /// Its body in its system (`Place::body`): the gate's own world, "".
    pub body: &'a str,
    pub by: By,
    /// Off that body, in space: it is somewhere to go to.
    pub space: bool,
    /// Close to the gate: nothing left to walk or fly to it. It is open to where one goes.
    pub by_gate: bool,
    pub open: bool,
    /// The nearest of one's ships that stands on this body.
    pub ship: Option<ShipId>,
    pub route: Route,
}
/// Whither a leg goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Goal {
    Gate,
    /// The ship to go on by.
    Ship,
    There,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Leg {
    Walk(Goal),
    /// Into a ship: that one, or whichever stands by the gate there.
    Board(Option<ShipId>),
    Fly(Goal),
    Dial,
    Through,
    /// A ship too big for a gate, from star to star.
    Jump,
}
/// Why there is no way.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum No {
    /// Another world of this system, on foot, and no ship here.
    Foot,
    Route,
    Gone,
    Address,
    /// The ship is too big for the gate, and none jumps yet.
    TooBig,
}
/// The legs from here, the one in hand the first; or why there are none. No leg and no reason: one is there.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Way {
    legs: [Option<Leg>; 6],
    pub no: Option<No>,
    /// No way back by the gate there.
    pub one_way: bool,
}
impl Way {
    fn of(legs: &[Option<Leg>]) -> Way {
        let mut w = Way::default();
        for (to, leg) in w.legs.iter_mut().zip(legs.iter().flatten()) {
            *to = Some(*leg);
        }
        w
    }
    fn none(no: No) -> Way {
        Way { no: Some(no), ..Way::default() }
    }
    pub fn legs(&self) -> impl Iterator<Item = Leg> + '_ {
        self.legs.iter().flatten().copied()
    }
    /// The one in hand.
    pub fn first(&self) -> Option<Leg> {
        self.legs[0]
    }
    /// Whether one is there: no leg left, and none wanting.
    pub fn there(&self) -> bool {
        self.legs[0].is_none() && self.no.is_none()
    }
    /// Whether an address is to be dialled at the gate of this world, now or once one is by it.
    pub fn dials(&self) -> bool {
        self.legs().any(|l| l == Leg::Dial)
    }
    /// What the compass or the glass points at now: the gate till one is through it, the ship one needs, then the place itself.
    pub fn goal(&self) -> Option<Goal> {
        match self.first()? {
            Leg::Walk(g) | Leg::Fly(g) => Some(g),
            Leg::Dial | Leg::Through => Some(Goal::Gate),
            Leg::Board(Some(_)) => Some(Goal::Ship),
            Leg::Board(None) | Leg::Jump => None,
        }
    }
}

/// The way there from here.
pub fn way(from: &From, to: &To) -> Way {
    let seed = match to.place.system {
        crate::places::System::Gate(seed) => Some(seed),
        crate::places::System::Star(_) => None,
    };
    if seed == Some(from.seed) {
        return within(from, to);
    }
    // (Another system: by the gate, or by a jump.)
    let route = if seed.is_none() { Route::NoAddress } else { from.route };
    if from.by == (By::Ship { gate: false }) {
        return Way { legs: [Some(Leg::Jump), None, None, None, None, None], no: Some(No::TooBig), one_way: false };
    }
    match route {
        Route::None => return Way::none(No::Route),
        Route::Gone => return Way::none(No::Gone),
        Route::NoAddress => return Way::none(No::Address),
        Route::Known | Route::OneWay => {}
    }
    let gated = from.body.is_empty() && !from.space;
    let foot = from.by == By::Foot;
    // (On foot on a world with no gate: a ship first, and one flies from then on.)
    let boards = foot && !gated;
    if boards && from.ship.is_none() {
        return Way::none(No::Foot);
    }
    let near = gated && from.by_gate;
    let to_gate = if boards || !foot { Leg::Fly(Goal::Gate) } else { Leg::Walk(Goal::Gate) };
    let flies = !foot || boards;
    let mut legs = [boards.then_some(Leg::Board(from.ship)), (!near).then_some(to_gate), (!from.open).then_some(Leg::Dial), Some(Leg::Through), None, None];
    // (Beyond it: the gate's own world, or its gate, is where one comes out.)
    let (body, spot) = (to.place.body.as_deref().unwrap_or(""), to.place.spot.is_some() && to.what != What::Gate);
    if !body.is_empty() {
        (legs[4], legs[5]) = ((!flies).then_some(Leg::Board(None)), Some(Leg::Fly(Goal::There)));
    } else if spot {
        legs[4] = Some(if flies { Leg::Fly(Goal::There) } else { Leg::Walk(Goal::There) });
    }
    Way { one_way: route == Route::OneWay, ..Way::of(&legs) }
}
/// Within the system one is in.
fn within(from: &From, to: &To) -> Way {
    let Some(body) = to.place.body.as_deref() else { return Way::default() };
    let foot = from.by == By::Foot;
    if body == from.body {
        let whole = to.place.spot.is_none() && to.what == What::Spot;
        return match (foot, whole && !from.space) {
            (_, true) => Way::default(),
            (true, _) => Way::of(&[Some(Leg::Walk(Goal::There))]),
            _ => Way::of(&[Some(Leg::Fly(Goal::There))]),
        };
    }
    match (foot, from.ship) {
        (true, None) => Way::none(No::Foot),
        (true, id) => Way::of(&[Some(Leg::Board(id)), Some(Leg::Fly(Goal::There))]),
        _ => Way::of(&[Some(Leg::Fly(Goal::There))]),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::craft::Craft;
    use crate::places::{Star, System};

    const OWN: ShipId = ShipId::own(3000, Craft::Jumper);
    const HERE: From = From { seed: 3000, body: "", by: By::Foot, space: false, by_gate: true, open: false, ship: Some(OWN), route: Route::Known };
    const JUMPER: By = By::Ship { gate: true };
    fn to(place: &str) -> To {
        To::new(Place::read(place).unwrap(), What::Spot, "there")
    }
    fn legs(from: From, place: &str) -> Vec<Leg> {
        way(&from, &to(place)).legs().collect()
    }

    /// A row each of the plan's table (part 4), "The whole table".
    #[test]
    fn the_table_of_the_ways() {
        use Goal::{Gate, There};
        use Leg::{Board, Dial, Fly, Jump, Through, Walk};
        let far = From { by_gate: false, ..HERE };
        // On foot, by the gate, then far from it: another system.
        assert_eq!(legs(HERE, "system 7"), [Dial, Through]);
        assert_eq!(legs(far, "system 7"), [Walk(Gate), Dial, Through]);
        // A spot of this world; another body of this system, with a ship here and with none.
        assert_eq!(legs(far, "3000 1.0N 2.0E"), [Walk(There)]);
        assert_eq!(legs(far, "3000,2"), [Board(Some(OWN)), Fly(There)]);
        assert_eq!(way(&From { ship: None, ..far }, &to("3000,2")), Way::none(No::Foot));
        // In a jumper: another system; a spot, another body here.
        let flown = From { by: JUMPER, by_gate: false, ..HERE };
        assert_eq!(legs(flown, "system 7"), [Fly(Gate), Dial, Through]);
        assert_eq!((legs(flown, "3000 1.0N 2.0E"), legs(flown, "3000,2 1.0N 2.0E")), (vec![Fly(There)], vec![Fly(There)]));
        // In a ship too big for the gate.
        let big = From { by: By::Ship { gate: false }, ..flown };
        let w = way(&big, &to("system 7"));
        assert_eq!((w.legs().collect::<Vec<_>>(), w.no), (vec![Jump], Some(No::TooBig)));
        assert_eq!(legs(big, "3000,2"), [Fly(There)]);
        // No gate there, no address; a gate gone; no route; no way back.
        let star = Place::system(System::Star(Star { kind: 1, cube: [0; 3], nth: 0, at: [0.0; 3] }));
        assert_eq!(way(&HERE, &To::new(star, What::Spot, "")).no, Some(No::Address));
        for (route, no) in [(Route::NoAddress, No::Address), (Route::Gone, No::Gone), (Route::None, No::Route)] {
            assert_eq!(way(&From { route, ..HERE }, &to("system 7")), Way::none(no));
        }
        let w = way(&From { route: Route::OneWay, ..HERE }, &to("system 7"));
        assert!(w.one_way && w.dials() && w.no.is_none());
    }

    /// A spot on another world is kept whole through the gate: leg by leg, down to nothing left.
    #[test]
    fn a_place_nested_deep_is_reached_leg_by_leg() {
        use Goal::{Gate, There};
        use Leg::{Board, Dial, Fly, Through, Walk};
        let place = "7 12.0N 5.0E";
        assert_eq!(legs(From { by_gate: false, ..HERE }, place), [Walk(Gate), Dial, Through, Walk(There)]);
        assert_eq!(legs(From { open: true, ..HERE }, place), [Through, Walk(There)]);
        assert_eq!(legs(From { seed: 7, ..HERE }, place), [Walk(There)]);
        assert_eq!(legs(From { seed: 7, by: JUMPER, ..HERE }, place), [Fly(There)]);
        // (On a moon there: a ship from the gate on. From a moon here: a ship to the gate, and through it.)
        assert_eq!(legs(HERE, "7,1"), [Dial, Through, Board(None), Fly(There)]);
        assert_eq!(legs(From { body: "1", by_gate: false, ..HERE }, place), [Board(Some(OWN)), Fly(Gate), Dial, Through, Fly(There)]);
        // (Its system alone, its gate, its gate's world: there as one steps out.)
        let gate = To::new(Place::world("7").unwrap().on(1.0, 2.0, 0.0), What::Gate, "The Stargate");
        assert_eq!(way(&HERE, &gate).legs().count(), 2);
        assert!(way(&From { seed: 7, ..HERE }, &to("system 7")).there() && way(&From { seed: 7, ..HERE }, &to("7")).there());
        // (A world gone round in space is still to be come down on.)
        assert_eq!(legs(From { by: JUMPER, space: true, ..HERE }, "3000"), [Fly(There)]);
        assert_eq!(way(&HERE, &to("system 7")).goal(), Some(Gate));
    }

    #[test]
    fn a_destination_is_written_and_read() {
        for what in [What::Spot, What::Gate, What::Ship(ShipId::own(42, Craft::Teltak)), What::Mark(0xfeed), What::Sight(10)] {
            let to = To::new(Place::world("3000,2").unwrap().on(1.5, -2.25, 0.0), what, "Lake\t3");
            assert_eq!((&*to.name, To::read(&To::line(Some(&to)))), ("Lake 3", Some(Some(to.clone()))));
        }
        assert_eq!((To::read(&To::line(None)), To::read("mark 1")), (Some(None), None));
        let spot = |lat| Place { spot: Some(Spot::On { lat, lon: 0.0, over: 0.0 }), ..Place::world("1").unwrap() };
        let same = |what, by: f64| To::new(spot(1.0), what, "").same(&To::new(spot(1.0 + by), what, ""));
        assert_eq!([What::Mark(3), What::Gate, What::Spot, What::Sight(2)].map(|w| same(w, 1.0)), [true, true, false, false]);
        assert!(same(What::Sight(2), 1e-7) && !To::new(spot(1.0), What::Gate, "").same(&To::new(Place::world("2").unwrap(), What::Gate, "")));
    }
}
