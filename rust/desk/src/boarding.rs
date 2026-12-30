//! A ship as one walks to it, aboard it and sits down in it: what is solid in it and what one looks at, its hatch and its door, its lamps (`Inside`: the jumper's by rules of its own,
//! `cabin.rs`; any other's as its `craft::Rooms` tells them, `roomed.rs`); sat down in a seat over `SIT` seconds, then flying it from a pilot's; up from it, standing where one sat.
mod cabin;
mod roomed;

use forms::jumper::solid::Floor;
use forms::jumper::told::{Look, Parked};
use sim::aboard::groups::{Lit, Set};
use sim::aboard::in_view::Gaze;
use sim::aboard::lamps::{InCabin, flown_on};
use sim::aboard::used::{ShipPart, Twice};
use sim::aboard::{REACH, Spot};
use sim::craft::Craft;
use sim::foot::Solid;
use sim::seated::{Seat, Stood};
use sim::ship::{Body, V3, Way, matrix_of};
use sim::used::{Entry, Event, Met, Outlined};

/// Sitting down: so far set into it (0 to 1), how he stood, where, which place; his eyes in its own frame as he will be set down: the view from the seat is from them; and where they
/// are as he stands and then, where he is reckoned: the view goes down with him.
pub struct Sitting {
    pub t: f64,
    pub from: Stood,
    pub seat: Seat,
    pub place: usize,
    pub eye: Option<[f64; 3]>,
    pub heads: Option<[V3; 2]>,
}
/// Who is by it or in it: where one's feet are on the chart (none: no number), whether one sits where it is flown from; what its player has set of it.
pub struct Who {
    pub feet: V3,
    pub flies: bool,
    pub set: Set,
    /// The air outside it; none: under water.
    pub out: Option<sim::airs::Gas>,
}
impl Who {
    pub const NOBODY: Who = Who { feet: [f64::NAN; 3], flies: false, set: Set::FIRST, out: None };
}
/// How a door or a seat of a ship is outlined, in its own frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Lined<'a> {
    /// What of it lies in a box.
    Within(Spot),
    /// A seat: what lies in a box, and in an outline of it from its side (fore of a place, over it); from what height over that it narrows, and how much a metre.
    Side(Spot, [f64; 2], &'a [[f64; 2]], [f64; 2]),
    /// The jumper's ramp: a box as it is drawn shut (`ramp::on_rear`), its outline there; turned down so far, radians.
    Ramp(Spot, &'a [[f64; 2]], f64),
    /// A way through: its own outline, open or shut.
    Through([V3; 6]),
}
impl Lined<'_> {
    /// What stands in a box: not the floor it stands on.
    fn within(Spot { mut lo, hi }: Spot) -> Self {
        lo[1] += 0.07;
        Lined::Within(Spot { lo, hi })
    }
}
/// A panel, or a ball: no side of it so long, m.
fn is_small(s: &Spot) -> bool {
    (0..3).all(|k| s.hi[k] - s.lo[k] < 0.45)
}
/// Where a ship stands, one's eyes and the way they look.
pub type Looks = (Parked, V3, V3);
/// A post of a hull as what flies by keeps off it: where it stands in the ship's own frame, x and z, how high it is and how wide, m.
pub type Post = ([f64; 2], f64, f64);

/// What is in a ship: all that play asks of it, whichever it is. Its hatch is `ShipPart::Ramp`, the door between its rooms `ShipPart::Door`.
pub trait Inside: Send {
    fn craft(&self) -> Craft;
    /// `dt` s on: its hatch and its door on their way, its lamps as asked, what one walks on in it as they are (`ground`: the land's height on the chart).
    fn beat(&mut self, b: &Body, who: &Who, ground: &mut dyn FnMut(f64, f64) -> f64, dt: f64);
    /// How far its hatch and its door are on their way, 0 to 1, each with where it goes.
    fn goes(&self) -> [[f64; 2]; 2];
    fn hood_goes(&self) -> [f64; 2] {
        [0.0; 2]
    }
    /// What of it is heard: how fast its ramp goes, how far down it is; its lamps asked for lit, overhead aft and fore, at its sides, its dashboard's.
    fn sounds(&self) -> (Way, [bool; 4]) {
        Default::default()
    }
    /// More of it: its landing gear, with what slides aside with it; its other door.
    fn others_heard(&self) -> [Way; 2] {
        Default::default()
    }
    /// What of it one looks at, within `reach` m of one's eyes, and how far from them.
    fn looked(&self, looks: Looks, reach: f64) -> Option<Met<ShipPart>>;
    /// How a part of it is outlined as it is looked at (`spot`, the box it is looked at in): its doors and its seats, nothing else (the owner, 2026-12-29: "keep outlines for stuff like
    /// doors and seats for now").
    fn lined(&self, part: ShipPart, spot: Spot) -> Option<Lined<'_>>;
    /// Where a part of it is looked at, in its own frame; whether he stands where it would close on him.
    fn spot(&self, part: ShipPart) -> Option<Spot>;
    fn in_its_way(&self, _part: ShipPart, _parked: &Parked, _him: V3) -> bool {
        false
    }
    /// Its hatch asked the other way: open off the ground, only the second time (`waits` after the first); its door.
    fn ramp(&mut self, b: &Body);
    fn door(&mut self);
    /// The hood over what it is started by, where it has one, sent the other way.
    fn hood(&mut self) {}
    /// Its landing gear, where it has one that goes in: sent the other way, or `warns` of why not; how far out it is and where it goes.
    fn gear(&mut self) {}
    fn gear_goes(&self) -> Option<[f64; 2]> {
        None
    }
    fn waits(&self) -> bool;
    /// What it says meanwhile: in the air, where there is none, where there is too little, and what asking again does.
    fn confirms(&self) -> [&'static str; 4];
    /// What keeps its hatch from opening, or its landing gear where it is, just asked for it.
    fn warns(&self) -> Option<&'static str> {
        None
    }
    /// Whether nothing of it is in the way of its pods, or its wings; asked out of it.
    fn clears_pods(&self) -> bool {
        true
    }
    fn shuts(&mut self) {}
    /// What the use key would do to a part of it, by where it was last sent (ticket 94).
    fn says(&self, part: ShipPart) -> &'static str;
    /// How it is shown now, but for its lamps.
    fn look(&self, b: &Body) -> Look;
    /// How lit each group of its lights is (`craft::Plan::groups`), whatever its player has them at: now, and those asked for lit.
    fn lamps(&self) -> [Lit; 2];
    /// What an eye there takes in it, its lights as they are dimmed, so far flown.
    fn seen(&self, p: &Parked, lit: &Lit, eye: &Gaze, flown: f64) -> InCabin;
    /// What of its floors one walks on, in its own frame.
    fn floors(&self) -> &[Floor];
    /// What of it one stands on and bumps into round his feet (`reach` m; none: as far as he may go in a beat), added to those lists: its floors only where it is square to the chart, ...
    fn near(&self, p: &Parked, feet: V3, reach: Option<f64>, solids: &mut Vec<Solid>, blocks: &mut Vec<Solid>);
    /// ... else its floor under a place, his feet so high; none there: -∞.
    fn floor_at(&self, p: &Parked, at: V3) -> f64;
    /// How far a camera can go back from a place along a way before it meets it, at most `far` (ticket 134: it went through its hull).
    fn room(&self, p: &Parked, from: V3, way: V3, far: f64) -> f64;
    /// Its hull as posts, for what flies by.
    fn posts(&self) -> &[Post];
    /// Which of its rooms one whose feet are there stands in.
    fn which_room(&self, p: &Parked, feet: V3) -> Option<&'static str>;
    fn copied(&self) -> Box<dyn Inside>;
}
/// A ship's, made from its model: by a thread of the jobs as the run begins (the jumper's takes some 0.7 s).
pub fn inside_of(craft: Craft) -> Box<dyn Inside> {
    craft.rooms().map_or_else(cabin::made, |r| roomed::made(craft, r))
}

/// What one walks on near it now: floors and steps, what one bumps into; where it stands for that, and his feet.
pub struct ShipGround {
    pub solids: Vec<Solid>,
    pub blocks: Vec<Solid>,
    parked: Parked,
    feet: V3,
}
/// The ship as who walks near it or in it meets it, where he is reckoned (`sim::aboard::within`): that, and what stops a camera behind him.
pub struct ShipMet<'a> {
    pub ground: &'a ShipGround,
    inside: &'a dyn Inside,
}
impl ShipMet<'_> {
    pub fn floor(&self, x: f64, z: f64) -> f64 {
        self.inside.floor_at(&self.ground.parked, [x, self.ground.feet[1], z])
    }
    pub fn room(&self, from: [f64; 3], way: [f64; 3], far: f64) -> f64 {
        self.inside.room(&self.ground.parked, from, way, far)
    }
}
/// What the use key asks that is not the ship's inside's own to do: to sit in one of its places (its number); its engine started, or stopped.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Asks {
    Sits(usize),
    Starts,
}
pub struct Boarding {
    pub inside: Box<dyn Inside>,
    pub sitting: Option<Sitting>,
    /// How far its cockpit's lamps are down for the view out: all the way once it is off the ground, whatever its mode (the owner, 2026-12-28: "Dim them"), unless its player has them stay.
    pub flown: f64,
    /// Its rooms' air.
    pub airs: sim::airs::Held,
    /// The air outside it (`Who::out`).
    pub out: Option<sim::airs::Gas>,
    /// Its hatch (0) or its door (1), asked for where it would leave a room without air: it waits to be asked again.
    sure: (usize, Twice),
    ground: ShipGround,
}
/// Where it stands, as what one walks on in it reckons: the foot of its own frame, turned as it is.
pub fn parked_of(b: &Body) -> Parked {
    Parked { at: sim::views::foot_of(b), turn: matrix_of(b.q) }
}
/// What is in a craft, made ahead once: as many of that craft as there are, each with its own, as it is first parked.
pub struct Readied {
    craft: Craft,
    asked: Option<base::jobs::Asked<Box<dyn Inside>>>,
    made: Option<Box<dyn Inside>>,
}
impl Readied {
    /// Asked of the jobs as a world is made.
    pub fn of(pool: &base::jobs::Pool, craft: Craft) -> Readied {
        Readied { craft, asked: Some(pool.ask(base::jobs::Need::Ahead, move |_| inside_of(craft))), made: None }
    }
    /// One of them, once that is made: none while it is being made; made here if it could not be there.
    pub fn one(&mut self) -> Option<Box<dyn Inside>> {
        self.look();
        if self.asked.is_some() {
            return None;
        }
        Some(self.made.get_or_insert_with(|| inside_of(self.craft)).copied())
    }
    /// Waited for, by whoever waits for all of a world.
    pub fn wait(&mut self) {
        self.look();
        while self.asked.is_some() {
            std::thread::sleep(std::time::Duration::from_millis(1));
            self.look();
        }
    }
    fn look(&mut self) {
        match self.asked.as_mut().map(base::jobs::Asked::take) {
            Some(base::jobs::State::Done(s)) => (self.made, self.asked) = (Some(s), None),
            Some(base::jobs::State::Failed) => self.asked = None,
            Some(base::jobs::State::Waiting) | None => {}
        }
    }
}
impl From<Craft> for Boarding {
    fn from(craft: Craft) -> Boarding {
        Boarding::with(inside_of(craft))
    }
}
impl core::ops::Deref for Boarding {
    type Target = dyn Inside;
    fn deref(&self) -> &(dyn Inside + 'static) {
        &*self.inside
    }
}
impl core::ops::DerefMut for Boarding {
    fn deref_mut(&mut self) -> &mut (dyn Inside + 'static) {
        &mut *self.inside
    }
}
impl Boarding {
    /// As it is parked, what one walks on in it made already.
    pub fn with(inside: Box<dyn Inside>) -> Boarding {
        let ground = ShipGround { solids: Vec::new(), blocks: Vec::new(), parked: Parked { at: [0.0; 3], turn: [0.0; 9] }, feet: [0.0; 3] };
        Boarding { inside, sitting: None, flown: 0.0, airs: Default::default(), out: None, sure: Default::default(), ground }
    }
    /// What is in it, and its cockpit's lamps, `dt` s on.
    pub fn beats(&mut self, b: &Body, who: &Who, ground: &mut dyn FnMut(f64, f64) -> f64, dt: f64) {
        self.inside.beat(b, who, ground, dt);
        self.airs_on(who, dt);
        let still = self.sure.1.waits() && self.empties(self.sure.0).contains(&true);
        self.sure.1 = self.sure.1.beat(still, dt);
        self.flown = flown_on(self.flown, who.set.dims && (!b.touching || b.on && b.flies), dt);
    }
    /// What one walks on near his feet, it standing so (`parked`: as it is; for who is aboard, as he is reckoned), its floors only where that is square
    /// to the chart.
    pub fn ground(&mut self, parked: Parked, feet: V3) -> ShipMet<'_> {
        let g = &mut self.ground;
        g.solids.clear();
        g.blocks.clear();
        self.inside.near(&parked, feet, None, &mut g.solids, &mut g.blocks);
        (g.parked, g.feet) = (parked, feet);
        ShipMet { ground: &self.ground, inside: &*self.inside }
    }
    /// What of it is there to be used, one looking so: its part looked at, within reach.
    pub fn to_use(&self, looks: Looks) -> Option<Entry> {
        let Met { what: part, off, spot } = self.looked(looks, REACH)?;
        let says = self.warning().filter(|w| w.0 == part).map_or_else(|| self.says(part), |w| w.2);
        Some(Entry { says: Some(says), off: Some(off), lined: self.lined(part, spot).map(|_| Outlined { part, spot }), ..Entry::of(Event::Ship(part)) })
    }
    /// A part of it used: what is left to do of it (`Asks`), else the hatch, the door or the hood sent the other way.
    pub fn uses(&mut self, part: ShipPart, b: &Body) -> Option<Asks> {
        match part {
            ShipPart::Place(k) => return Some(Asks::Sits(k)),
            ShipPart::Starter => return Some(Asks::Starts),
            ShipPart::Hood => self.hood(),
            ShipPart::Ramp => self.sends(0, b),
            ShipPart::Door => self.sends(1, b),
        }
        None
    }
    /// Its hatch (0) or its door (1) asked the other way, at once or, where it would leave a room without air, once it is asked again. (Off the ground its hatch asks twice by itself.)
    pub fn sends(&mut self, k: usize, b: &Body) {
        let opens = self.inside.goes()[k][1] <= 0.0;
        let asks = opens && (k == 1 || b.touching) && self.empties(k).contains(&true);
        let (twice, goes) = (if self.sure.0 == k { self.sure.1 } else { Twice::default() }).asked(opens, asks);
        self.sure = (k, twice);
        match (goes, k) {
            (false, _) => {}
            (true, 0) => self.inside.ramp(b),
            (true, _) => self.inside.door(),
        }
    }
    /// Which of the two waits to be asked again.
    pub fn waiting(&self) -> Option<usize> {
        if self.inside.waits() { Some(0) } else { self.sure.1.waits().then_some(self.sure.0) }
    }
    /// That one, what is said of it meanwhile, and what asking again does.
    pub fn warning(&self) -> Option<(ShipPart, &'static str, &'static str)> {
        let [flying, airless, thin, sure] = self.confirms();
        Some(match (self.waiting()?, self.out.map(|a| a.hpa())) {
            (0, Some(p)) if p <= crate::piloting::NO_AIR => (ShipPart::Ramp, airless, sure),
            (0, Some(p)) if sim::airs::thin(p) >= 1.0 => (ShipPart::Ramp, thin, sure),
            (0, _) => (ShipPart::Ramp, flying, sure),
            _ => (ShipPart::Door, "It would let the air out. Press again to open the door", "Confirm: open the door"),
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::aboard::groups::{GROUPS, Held};
    use sim::craft::ALL;

    /// A line goes round every ship's doors and seats, and round nothing else: no panel that works a door, no hood, no ball (the owner, 2026-12-29).
    #[test]
    fn doors_and_seats_alone_are_outlined() {
        let small = Spot { lo: [0.0; 3], hi: [0.2; 3] };
        for craft in ALL {
            let g = Boarding::from(craft);
            let lined = |part| g.spot(part).is_some_and(|spot| g.lined(part, spot).is_some());
            assert!(lined(ShipPart::Ramp) && lined(ShipPart::Door), "{craft:?}: its ways in");
            assert!((0..craft.seats().len()).all(|k| lined(ShipPart::Place(k))), "{craft:?}: its seats");
            assert!([ShipPart::Hood, ShipPart::Starter].iter().all(|p| g.lined(*p, small).is_none()), "{craft:?}: what starts it");
            assert!(craft.rooms().is_none() || [ShipPart::Ramp, ShipPart::Door].iter().all(|p| g.lined(*p, small).is_none()), "{craft:?}: its doors' panels");
        }
    }
    /// A ship with rooms of its own is dark until it is powered, from its pilot's seat or by its engine started; its lamps come up with that and go out some seconds after it (the owner,
    /// 2026-12-28); its hood lets the green ball's light out.
    #[test]
    fn rooms_are_lit_by_their_ship_s_power_alone() {
        for craft in ALL.into_iter().filter(|c| c.rooms().is_some()) {
            let (mut g, mut b) = (Boarding::from(craft), Body::parked_as(craft, [0.0, 10.0, 0.0], 0.0));
            let on = |g: &mut Boarding, b: &Body, flies: bool, s: f64| (0..(s * 120.0) as usize).for_each(|_| g.beat(b, &Who { flies, ..Who::NOBODY }, &mut |_, _| 0.0, 1.0 / 120.0));
            let all = |l: f64| [l; GROUPS];
            on(&mut g, &b, false, 1.0);
            assert_eq!(g.lamps(), [all(0.0); 2], "nobody in it");
            on(&mut g, &b, true, 0.5);
            let [now, soon] = g.lamps();
            assert!(now[0] > 0.0 && now[0] < soon[0], "on their way up");
            on(&mut g, &b, true, 2.0);
            assert_eq!(g.lamps(), [soon; 2], "its pilot sat");
            on(&mut g, &b, false, 7.0);
            assert_eq!(g.lamps(), [all(0.0); 2], "left");
            b.on = true;
            on(&mut g, &b, false, 9.0);
            assert_eq!((g.lamps(), g.look(&b).hood), ([soon; 2], 0.0), "its engine on, its hood shut");
            let off = Who { flies: true, set: Set { power: Held::Off, ..Set::FIRST }, ..Who::NOBODY };
            (0..240).for_each(|_| g.beat(&b, &off, &mut |_, _| 0.0, 1.0 / 120.0));
            assert_eq!(g.lamps(), [all(0.0); 2], "held off by its player");
            g.hood();
            on(&mut g, &b, false, 2.0);
            assert_eq!(g.look(&b).hood, 1.0, "its hood open");
        }
    }
    /// What would leave a room without air is asked for twice, in every ship: its hatch on the ground too, where there is none outside; the door between its rooms, with the void behind it. At once where
    /// there is air on both sides.
    #[test]
    fn what_would_empty_a_room_is_asked_for_twice() {
        for craft in ALL {
            let (mut g, b) = (Boarding::from(craft), Body::parked_as(craft, [0.0, 10.0, 0.0], 0.0));
            let on = |g: &mut Boarding, out: sim::airs::Gas, s: f64| (0..(s * 60.0) as usize).for_each(|_| g.beats(&b, &Who { out: Some(out), ..Who::NOBODY }, &mut |_, _| 0.0, 1.0 / 60.0));
            let shut = |g: &Boarding, k: usize| g.goes()[k][1] == 0.0;
            on(&mut g, sim::airs::KEPT, 0.1);
            if !shut(&g, 1) {
                g.sends(1, &b);
            }
            on(&mut g, sim::airs::KEPT, 6.0);
            g.sends(0, &b);
            assert!(!shut(&g, 0) && g.waiting().is_none(), "{craft:?}: with air outside, at once");
            g.sends(0, &b);
            on(&mut g, sim::airs::VOID, 12.0);
            assert_eq!(g.empties(0).iter().filter(|e| **e).count(), 1, "{craft:?}: its door shut");
            g.sends(0, &b);
            assert!(shut(&g, 0) && g.waiting() == Some(0) && g.warning().is_some_and(|w| w.1.starts_with("No air outside")), "{craft:?}");
            on(&mut g, sim::airs::VOID, 5.0);
            assert_eq!(g.waiting(), None, "{craft:?}: let go of");
            (0..2).for_each(|_| g.sends(0, &b));
            assert!(!shut(&g, 0) && g.waiting().is_none(), "{craft:?}");
            on(&mut g, sim::airs::VOID, 20.0);
            g.sends(1, &b);
            assert!(shut(&g, 1) && g.waiting() == Some(1) && g.warning().is_some_and(|w| w.0 == ShipPart::Door), "{craft:?}: {}", g.airs_said());
            g.sends(1, &b);
            assert!(!shut(&g, 1));
            on(&mut g, sim::airs::VOID, 20.0);
            g.sends(1, &b);
            assert!(shut(&g, 1), "{craft:?}: shut at once");
            g.sends(1, &b);
            assert!(!shut(&g, 1), "{craft:?}: nothing left to lose, opened at once");
        }
    }
    /// Every ship's hatch, off the ground, opens only as it is asked for twice within four seconds, warned of meanwhile; it shuts at once, and on the ground opens at once (the owner,
    /// 2026-12-25).
    #[test]
    fn a_hatch_is_asked_for_twice_off_the_ground() {
        for craft in ALL {
            let (mut g, mut b) = (Boarding::from(craft), Body::parked_as(craft, [0.0, 10.0, 0.0], 0.0));
            let on = |g: &mut Boarding, b: &Body, s: f64| (0..(s * 120.0) as usize).for_each(|_| g.beat(b, &Who { flies: true, ..Who::NOBODY }, &mut |_, _| 0.0, 1.0 / 120.0));
            g.ramp(&b);
            assert!(g.goes()[0][1] > 0.0 && !g.waits(), "on the ground, at once");
            g.ramp(&b);
            b.touching = false;
            g.ramp(&b);
            assert!(g.goes()[0][1] == 0.0 && g.waits(), "asked once in the air");
            on(&mut g, &b, 4.1);
            assert!(!g.waits(), "let go of after a while");
            g.ramp(&b);
            assert!(g.goes()[0][1] == 0.0 && g.waits(), "asked anew, once");
            on(&mut g, &b, 1.0);
            g.ramp(&b);
            assert!(g.goes()[0][1] > 0.0 && !g.waits(), "asked again");
            g.ramp(&b);
            assert!(g.goes()[0][1] == 0.0 && !g.waits(), "shut at once");
            g.ramp(&b);
            b.touching = true;
            on(&mut g, &b, 0.1);
            assert!(!g.waits(), "landed, it waits for nothing");
        }
    }
    /// In every ship its cockpit's lamps go down as it leaves the ground, hovering as in flight, not at once, and come up again once it is set down, its engine on or off.
    #[test]
    fn a_cockpit_s_lamps_go_down_off_the_ground() {
        for craft in ALL {
            let (mut g, mut b) = (Boarding::from(craft), Body::parked_as(craft, [0.0, 10.0, 0.0], 0.0));
            let on = |g: &mut Boarding, b: &Body, s: f64| (0..(s * 120.0) as usize).for_each(|_| g.beats(b, &Who { flies: true, ..Who::NOBODY }, &mut |_, _| 0.0, 1.0 / 120.0));
            b.on = true;
            on(&mut g, &b, 3.0);
            assert_eq!(g.flown, 0.0, "parked, its engine on");
            b.touching = false;
            on(&mut g, &b, 0.5);
            assert!(g.flown > 0.2 && g.flown < 0.5, "on their way: {}", g.flown);
            on(&mut g, &b, 1.5);
            assert_eq!(g.flown, 1.0, "hovering");
            (b.flies, b.touching) = (true, true);
            on(&mut g, &b, 1.0);
            assert_eq!(g.flown, 1.0, "in flight mode");
            b.flies = false;
            on(&mut g, &b, 2.0);
            assert_eq!(g.flown, 0.0, "set down");
        }
    }
    /// The Tel'tak's hatch and its wings share a place: with these out it stays shut, and says why; with it open these wait, and it shuts for them.
    #[test]
    fn a_hatch_and_wings_wait_for_each_other() {
        let (mut g, mut b) = (Boarding::from(Craft::Teltak), Body::parked_as(Craft::Teltak, [0.0, 10.0, 0.0], 0.0));
        let on = |g: &mut Boarding, b: &Body, s: f64| (0..(s * 120.0) as usize).for_each(|_| g.beat(b, &Who::NOBODY, &mut |_, _| 0.0, 1.0 / 120.0));
        assert!(g.clears_pods() && g.warns().is_none());
        b.pods.at = 0.5;
        g.ramp(&b);
        assert!(g.goes()[0][1] == 0.0 && g.warns().is_some());
        b.pods.at = 0.0;
        g.ramp(&b);
        on(&mut g, &b, 6.0);
        assert!(g.goes()[0] == [1.0, 1.0] && !g.clears_pods() && g.warns().is_none());
        g.shuts();
        assert!(!g.clears_pods());
        on(&mut g, &b, 6.0);
        assert!(g.clears_pods());
    }
    /// The Tel'tak's landing gear: out as it stands, whatever is asked; hovering, where its player has it, its hatch opening once it is out and shut before it goes in; in as it flies, out again by
    /// itself as it hovers after; out by itself near the ground, or coming down on it. The jumper has none.
    #[test]
    fn its_landing_gear_is_out_where_it_has_to_be() {
        let stood = Body::parked_as(Craft::Teltak, [0.0, 10.0, 0.0], 0.0);
        let (mut g, mut b) = (Boarding::from(Craft::Teltak), stood);
        // (The ground 40 m under it, or so high.)
        let on = |g: &mut Boarding, b: &Body, ground: f64, s: f64| (0..(s * 120.0) as usize).for_each(|_| g.beat(b, &Who::NOBODY, &mut |_, _| ground, 1.0 / 120.0));
        let lowest = stood.height_over(&|_, _| 0.0);
        let at = |g: &Boarding| g.gear_goes().expect("it has one");
        assert_eq!(at(&g), [1.0, 1.0]);
        g.gear();
        on(&mut g, &b, lowest, 1.0);
        assert!(at(&g) == [1.0, 1.0] && g.warns().is_some(), "it stands on it");
        b.touching = false;
        on(&mut g, &b, lowest - 40.0, 5.0);
        assert!(at(&g) == [1.0, 1.0] && g.warns().is_none(), "taken off");
        g.gear();
        on(&mut g, &b, lowest - 40.0, 3.0);
        assert_eq!((at(&g), g.look(&b).gear), ([0.0, 0.0], 0.0), "asked in");
        (0..2).for_each(|_| g.ramp(&b));
        on(&mut g, &b, lowest - 40.0, 1.0);
        assert!(at(&g)[1] == 1.0 && g.goes()[0] == [0.0, 1.0], "its hatch asked for: that first");
        on(&mut g, &b, lowest - 40.0, 6.0);
        assert_eq!(g.goes()[0], [1.0, 1.0]);
        g.gear();
        on(&mut g, &b, lowest - 40.0, 1.0);
        assert!(at(&g)[0] == 1.0 && g.goes()[0][0] < 1.0, "asked in: its hatch first");
        on(&mut g, &b, lowest - 40.0, 6.0);
        assert_eq!((at(&g)[0], g.goes()[0][0]), (0.0, 0.0));
        on(&mut g, &b, lowest - 0.5, 0.1);
        assert_eq!(at(&g)[1], 1.0, "near the ground");
        on(&mut g, &b, lowest - 40.0, 4.0);
        assert_eq!(at(&g), [1.0, 1.0], "and it stays out");
        g.gear();
        on(&mut g, &b, lowest - 40.0, 3.0);
        b.v[1] = -5.0;
        on(&mut g, &b, lowest - 40.0, 0.1);
        assert_eq!(at(&g)[1], 0.0, "coming down from high");
        on(&mut g, &b, lowest - 15.0, 0.1);
        assert_eq!(at(&g)[1], 1.0, "coming down on it");
        (b.v[1], b.flies) = (0.0, true);
        on(&mut g, &b, lowest - 40.0, 3.0);
        g.gear();
        assert!(at(&g) == [0.0, 0.0] && g.warns().is_some(), "in flight");
        b.flies = false;
        on(&mut g, &b, lowest - 40.0, 3.0);
        assert_eq!(at(&g), [1.0, 1.0], "hovering again");
        assert!(Boarding::from(Craft::Jumper).gear_goes().is_none());
    }
}
