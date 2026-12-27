//! What the Nature Viewer stands of a small family (the low cacti, the bushes, the mushrooms, the small plants, the stones): its kinds, five at the most, put on
//! the card past the world's own and stood by the gate through the game's own door (`Flown::sow_shown`, `strew_shown`, `show_things`), drawn by
//! its own programs as it draws the world's; the eye let nearer and lower than round a tree (`Orbit::close`).
use std::f64::consts::PI;

use base::jobs::{Asked, Need, Pool, State};
use desk::flown::Flown;
use desk::lying::ShownThing;
use world::moment::gate_foot::GateFoot;

use crate::orbit::Aim;
use crate::view::View;

/// A small kind as it is stood: how big it is alone; so far (0 to 1) from the least it stands at in the world to the most; how far across it is
/// and how high so big, all in m; how many models it has, each the next one's; which of them it is alone or beside others (none: its first).
pub trait Little: Clone + Send + 'static {
    fn alone(&self) -> f64;
    fn at(&self, share: f64) -> f64;
    fn across(&self, size: f64) -> f64;
    fn high(&self, size: f64) -> f64 {
        size
    }
    fn forms(&self) -> usize {
        1
    }
    fn itself(&self) -> Option<usize> {
        None
    }
    /// How light the nth of twelve is among its kind (`ShownThing::light`).
    fn light(&self, _nth: usize) -> f64 {
        1.0
    }
    /// These on the card past the world's own.
    fn show(kinds: Vec<Self>, flown: &mut Flown);
}

/// What is stood: the chosen kind alone; twelve of it from its least to its most; every kind side by side; each of the chosen's models.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Show {
    One,
    Twelve,
    Side,
    Forms,
    /// The chosen kind in each of the looks its rock is painted in, side by side.
    Looks,
}

/// Where each stands, m from the spot: which of `kinds`, its offset east and south, its size and its turn; none in another.
pub fn laid_out<K: Little>(kinds: &[K], chosen: usize, shown: Show) -> Vec<(usize, [f64; 2], f64, f64)> {
    let k = &kinds[chosen];
    let golden = PI * (3.0 - 5f64.sqrt());
    let spread = |n: usize, room: f64, i: usize| (i as f64 - (n as f64 - 1.0) / 2.0) * room;
    // (A little room more than the widest takes: a third of it, 30 cm at the most past that.)
    let room = |wide: f64| 1.3 * wide + wide.min(0.3);
    match shown {
        Show::One => vec![(chosen, [0.0, 0.0], k.alone(), 0.0)],
        Show::Twelve => {
            let room = room(k.across(k.at(1.0)));
            (0..12).map(|i| (chosen, [spread(6, room, i % 6), (i / 6) as f64 * room], k.at(((7 * i) % 12) as f64 / 11.0), i as f64 * golden)).collect()
        }
        Show::Side | Show::Looks => {
            let room = room(kinds.iter().map(|k| k.across(k.alone())).fold(0.0, f64::max));
            kinds.iter().enumerate().map(|(i, k)| (i, [spread(kinds.len(), room, i), 0.0], k.alone(), 0.0)).collect()
        }
        Show::Forms => {
            let room = room(k.across(k.alone()));
            (0..k.forms()).map(|i| (chosen, [spread(k.forms(), room, i), 0.0], k.alone(), 0.0)).collect()
        }
    }
}

/// How it is looked at: round it, how far down, radians.
const ROUND: f64 = 0.7;
const LIFT: f64 = 0.3;
/// Never framed nearer than this, m.
const NEAR: f64 = 0.45;

/// The kinds asked, put on the card and stood; where they wait for the card and the ground.
pub struct Stand<K> {
    asking: Option<Asked<Vec<K>>>,
    /// Made, to be put on the card.
    fresh: bool,
    pub kinds: Vec<K>,
    /// Waiting to be stood (their kinds on the card, their ground read), and how: which is chosen, what is shown; whether the eye is framed on
    /// them then.
    standing: Option<((usize, Show), bool)>,
    reader: Option<GateFoot>,
    /// How far from the spot what stands reaches, m.
    pub reach: f64,
}
impl<K> Default for Stand<K> {
    fn default() -> Stand<K> {
        Stand { asking: None, fresh: false, kinds: Vec::new(), standing: None, reader: None, reach: 0.0 }
    }
}
impl<K: Little> Stand<K> {
    /// Kinds made on the pool, on the card once made.
    pub fn ask(&mut self, pool: &Pool, make: impl FnOnce() -> Vec<K> + Send + 'static) {
        self.asking = Some(pool.ask(Need::UnderTheFeet, move |_| make()));
    }
    /// Kinds made already, on the card with the next beat.
    pub fn given(&mut self, kinds: Vec<K>) {
        (self.kinds, self.fresh, self.asking) = (kinds, true, None);
    }
    /// Shown otherwise (which is chosen, what is shown): stood again once their kinds and their ground are there, the eye framed on them again
    /// or left as it was turned (tried).
    pub fn stand(&mut self, how: (usize, Show), frame: bool) {
        self.standing = Some((how, frame || self.standing.is_some_and(|s| s.1)));
    }
    /// None shown: they leave the view.
    pub fn gone(&mut self, view: &mut View) {
        view.flown.show_things(&[]);
        self.standing = None;
        if let Some(o) = &mut view.orbit {
            o.close = false;
        }
    }
    pub fn waits(&self) -> bool {
        self.asking.is_some() || self.fresh || self.standing.is_some()
    }
    /// Each frame: those made put on the card; once they are there and the ground is read where they stand, stood there and looked at.
    pub fn beat(&mut self, view: &mut View, spot: [f64; 2]) {
        if let Some(a) = &mut self.asking
            && let State::Done(kinds) = a.take()
        {
            self.given(kinds);
        }
        if std::mem::take(&mut self.fresh) {
            K::show(self.kinds.clone(), &mut view.flown);
        }
        let (Some(((chosen, shown), frame)), None) = (self.standing, &self.asking) else { return };
        // (The eye sent far off before: back first, or their ground is never there to stand them on.)
        if let Some(o) = view.orbit.as_mut() {
            o.close = true;
            if o.away() {
                o.home(Aim { at: spot, high: 1.0, round: ROUND, lift: LIFT, far: 8.0 });
            }
        }
        let at = view.flown.shown_kinds().start;
        if view.flown.shown_kinds().len() < self.kinds.len() || self.kinds.is_empty() {
            return;
        }
        let reader = self.reader.get_or_insert_with(|| GateFoot::new(view.flown.over.place()));
        let south = crate::stood::south(view.flown.over.place());
        let mut things = Vec::new();
        let (mut reach, mut tallest) = (0f64, 0f64);
        for (k, [x, z], size, turn) in laid_out(&self.kinds, chosen.min(self.kinds.len() - 1), shown) {
            let place = [spot[0] + x, spot[1] + z];
            // (The land's height where it stands; none till its squares are there: asked again next frame.)
            let Some(foot) = crate::stood::land_at(&view.flown, reader, place) else { return };
            let model = if matches!(shown, Show::One | Show::Side | Show::Looks) { self.kinds[k].itself() } else { None };
            things.push(ShownThing { kind: at + k, at: place, foot, size, turn, model, south, light: self.kinds[k].light(things.len()) });
            (reach, tallest) = (reach.max(x.hypot(z) + 0.5 * self.kinds[k].across(size)), tallest.max(self.kinds[k].high(size)));
        }
        view.flown.show_things(&things);
        self.reach = reach;
        let middle = things.iter().fold([0.0; 2], |m, t| [m[0] + t.at[0] / things.len() as f64, m[1] + t.at[1] / things.len() as f64]);
        if let Some(o) = view.orbit.as_mut().filter(|_| frame) {
            // (A row of flat slabs is as wide as one of blocks, and no higher than its width says.)
            let row = if shown == Show::Looks { 1.6 * reach } else { 0.0 };
            o.home(Aim { at: middle, high: 0.5 * tallest, round: ROUND, lift: LIFT, far: (1.1 * reach + 1.2 * tallest).max(row).max(NEAR) });
        }
        self.standing = None;
    }
}
