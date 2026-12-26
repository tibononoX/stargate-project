//! WHERE TO GO: the display off the pillar (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, step 4; the mockup's `going`
//! and `sight`): one list, the Stargate, one's own marks, then the nearest of the land's places and of the sky's bodies; the row in hand large, its fact and its time there;
//! beside it the place itself in small, a line from it to where it is on the glass; bare icons over it say which are kept. It is made as it is called and holds still:
//! nothing moves under the cursor. Eight rows are shown, gone softly where there is more. Nothing here asks the computer for memory once its lists have their room.
mod laid;

use core::fmt::Write;

use rules::bodies::{BodyWorld, Role, SystemBodies, SystemBody};
use rules::moons::MoonSurface;
use rules::sky::BodyAir;
use rules::system::PlanetKind;
use sim::space::Which as Key;
use world::other_world::Which;

use super::called::eased;
use super::hand::{Kind, P2};
use super::heights::Round;
use super::sheet::go_spine;
use super::small::{Ball, V3};
use crate::arriving::Aim;
use crate::hud_painter::{Painter, Words};
use crate::hud_places::{Here, Places, destination};
pub use laid::{behind, go, on_the_land};

/// Where its first row is and how far each is under the last; so many shown; how wide it is.
const TOP: f64 = 216.0;
const PITCH: f64 = 32.0;
const SHOWN: usize = 8;
const WIDE: f64 = 238.0;
/// So many of the land's places, of the sky's bodies and of one's own marks at the most.
const LANDS: usize = 24;
/// So many of one kind of place at the most where all is listed: a coast's ten river mouths would hide its one volcano. This world alone listed: every one.
const EACH: usize = 3;
const SKIES: usize = 32;
pub const MARKS: usize = 32;
/// A row picked, the list goes by itself so long after, s.
const SHUT: f64 = 0.45;
/// The key held on a mark of one's own: let go within the first, s, it picks it; held for the second, it takes it off.
const TAPPED: f64 = 0.2;
const TAKES: f64 = 0.7;
/// What is picked is come to within so far of it, m: of a mark; of a place of the land, whose middle is a summit's or a mouth's.
const COME: P2 = [60.0, 300.0];
/// A place in small: how far it is from its middle to its edge, m, at the least and at the most; what is seen of a mark's.
const PLACE: P2 = [1_200.0, 14_000.0];
const MARKED: f64 = 1_400.0;

/// What is kept in the list: all, this world's, the sky's, one's own marks; by its icon and its name.
pub const KEEPS: [(Kind, &str); 4] = [(Kind::All, "All"), (Kind::Place, "This world"), (Kind::Planet, "The sky"), (Kind::Mark, "Your marks")];
const LAND_ONLY: usize = 1;
const SKY_ONLY: usize = 2;
const MARKS_ONLY: usize = 3;

/// What a row is of: the gate; one of one's own marks, by its number; a place of the land, by its place among its world's; a body of the sky's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Gate,
    Mark(u32),
    Place(usize),
    Body(u32),
}
/// One's own mark: its number, where it is from the planet's middle, what is there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mark {
    pub n: u32,
    pub at: V3,
    pub fact: Words,
}
#[derive(Clone, Copy)]
struct Row {
    of: Of,
    kind: Kind,
    name: Words,
    fact: Words,
    /// Where it is from the planet's middle (a body's: where it was as the list was made), its radius, m.
    at: V3,
    radius: f64,
    /// How far from its middle to its edge it is seen in small, m.
    wide: f64,
}
/// What is known of a body for good: its kind, how it looks in small, its name and its fact.
#[derive(Clone, Copy)]
struct Known {
    kind: Kind,
    ball: Ball,
    name: Words,
    fact: Words,
}
/// The gate as its DHD has it now: how many of its chevrons are locked, whether it is open and for how long yet, s; how far its ring is turned, radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dial {
    pub lit: usize,
    pub open: bool,
    pub left: Option<f64>,
    pub ring: f64,
}
/// What the list is read from this frame: what is seen through the glass, the land's places.
pub struct Near<'a> {
    pub here: &'a Here<'a>,
    pub places: &'a Places,
    pub which: Which,
}

pub struct State {
    of: Option<Which>,
    known: Vec<Known>,
    rows: Vec<Row>,
    /// The list is to be made again: it was called, another kind is kept, a mark was set.
    anew: bool,
    /// How many places its land had when the list was last made.
    lands: usize,
    keep: usize,
    /// The row in hand, how far the hand's band has come to it; the first shown, how far the list has come to it.
    sel: usize,
    lit: f64,
    top: usize,
    top_at: f64,
    pub picked: Option<Of>,
    /// How long ago it was picked, and whether the list is to go for it, s.
    since: f64,
    shut: bool,
    /// Whether the jumper has been far from what is picked; where what it came to is, let go `since` s ago.
    away: bool,
    pub came: Option<V3>,
    pub marks: Vec<Mark>,
    /// How long ago the last was made, s.
    marked: f64,
    /// The key held on the mark in hand, to take it off: so long already, s.
    taking: Option<f64>,
    /// Where they are kept from one run to the next (none: a run that tries something).
    pub kept: Option<super::marks::Kept>,
    /// The icon the cursor is on.
    pub tip: Option<usize>,
    dial: Dial,
    ages: [f64; 9],
    open: f64,
    /// Which place is seen in small, and how formed it is.
    seen: Option<Round>,
    formed: f64,
}
impl Default for State {
    fn default() -> State {
        State {
            of: None,
            known: Vec::new(),
            rows: Vec::new(),
            anew: true,
            lands: 0,
            keep: 0,
            sel: 0,
            lit: 0.0,
            top: 0,
            top_at: 0.0,
            picked: None,
            since: 9.0,
            shut: false,
            away: false,
            came: None,
            marks: Vec::new(),
            marked: 9.0,
            taking: None,
            kept: None,
            tip: None,
            dial: Dial::default(),
            ages: [-1.0; 9],
            open: 0.0,
            seen: None,
            formed: 0.0,
        }
    }
}
/// What of it a place of the sheet is on: a row, an icon over the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Row(usize),
    Keep(usize),
}

/// The gate's chevrons, from its top one round to its right: each lights as so many are locked, the top one the last (its machine's order).
const NTH: [usize; 9] = [7, 1, 2, 3, 0, 0, 4, 5, 6];

fn far_side(y: f64) -> f64 {
    go_spine(y) + WIDE
}
fn length(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

impl State {
    /// Called: the list made again from where the jumper is, on what is picked.
    pub fn called(&mut self) {
        (self.anew, self.shut, self.taking) = (true, false, None);
        if let Some(i) = self.picked.and_then(|p| self.rows.iter().position(|r| r.of == p)) {
            self.sel = i;
        }
    }
    /// The next row, or the one before.
    pub fn on(&mut self, by: isize) {
        self.taking = None;
        self.sel = self.sel.saturating_add_signed(by).min(self.rows.len().saturating_sub(1));
        self.in_sight();
    }
    /// A row pointed at, or an icon.
    pub fn hand(&mut self, s: Spot) {
        if let Spot::Row(i) = s {
            self.sel = i.min(self.rows.len().saturating_sub(1));
        }
        self.taking = None;
    }
    /// The list moved under the cursor.
    pub fn scrolled(&mut self, by: isize) {
        let was = self.top;
        self.top = self.top.saturating_add_signed(by).min(self.rows.len().saturating_sub(SHOWN));
        self.sel = (self.sel + self.top - was.min(self.sel + self.top)).min(self.rows.len().saturating_sub(1));
    }
    fn in_sight(&mut self) {
        let last = self.rows.len().saturating_sub(SHOWN);
        if self.sel < self.top + 1 {
            self.top = self.sel.saturating_sub(1);
        }
        if self.sel + 2 > self.top + SHOWN {
            self.top = self.sel + 2 - SHOWN;
        }
        self.top = self.top.min(last);
    }
    /// How many icons there are over it: one's own marks' only once there is one.
    fn keeps(&self) -> usize {
        if self.marks.is_empty() { MARKS_ONLY } else { KEEPS.len() }
    }
    /// Another kind kept: the next, or the one before.
    pub fn aside(&mut self, by: isize) {
        self.kept(self.keep.saturating_add_signed(by).min(self.keeps() - 1));
    }
    pub fn kept(&mut self, k: usize) {
        if k != self.keep {
            (self.keep, self.anew, self.taking) = (k, true, None);
        }
    }
    /// What is in hand picked: marked on the glass from now on; or let go, if it was.
    pub fn pick(&mut self) {
        let Some(r) = self.rows.get(self.sel) else { return };
        (self.away, self.came) = (false, None);
        if self.picked == Some(r.of) {
            self.picked = None;
        } else {
            (self.picked, self.since, self.shut) = (Some(r.of), 0.0, true);
        }
    }
    /// The mark of one's own that is in hand.
    pub fn marked_in_hand(&self) -> Option<u32> {
        if let Some(Of::Mark(n)) = self.rows.get(self.sel).map(|r| r.of) { Some(n) } else { None }
    }
    /// What does it pressed: whether it waits to know if it is held, as it does on a mark.
    pub fn begins(&mut self) -> bool {
        self.taking = self.marked_in_hand().map(|_| 0.0);
        self.taking.is_some()
    }
    /// It is let go: not held long enough to take the mark off, that is picked.
    pub fn ends(&mut self) {
        if self.taking.take().is_some() {
            self.pick();
        }
    }
    /// The list is not in hand any more: nothing of it is held.
    pub fn rests(&mut self) {
        self.taking = None;
    }
    /// How far it is held to take the mark in hand off, of all it takes.
    fn taken(&self) -> f64 {
        self.taking.map_or(0.0, |t| ((t - TAPPED) / (TAKES - TAPPED)).clamp(0.0, 1.0))
    }
    /// The mark in hand taken off, here and where it is kept; the row after it in hand.
    fn take_off(&mut self) {
        let Some(n) = self.marked_in_hand() else { return };
        self.marks.retain(|m| m.n != n);
        self.rows.remove(self.sel);
        self.sel = self.sel.min(self.rows.len().saturating_sub(1));
        self.top = self.top.min(self.rows.len().saturating_sub(SHOWN));
        self.picked = self.picked.filter(|p| *p != Of::Mark(n));
        if self.marks.is_empty() && self.keep == MARKS_ONLY {
            self.kept(0);
        }
        if let (Some(k), Some(which)) = (&mut self.kept, self.of) {
            k.put(which, &self.marks);
        }
    }
    /// A place marked as one's own, kept for the next run; with no room for more, the oldest goes.
    pub fn mark(&mut self, at: V3, fact: Words) {
        let n = self.marks.iter().map(|m| m.n).max().unwrap_or(0) + 1;
        if self.marks.len() >= MARKS {
            let gone = self.marks.remove(0);
            self.picked = self.picked.filter(|p| *p != Of::Mark(gone.n));
        }
        self.marks.push(Mark { n, at, fact });
        (self.anew, self.marked) = (true, 0.0);
        if let (Some(k), Some(which)) = (&mut self.kept, self.of) {
            k.put(which, &self.marks);
        }
    }
    /// A frame so long later; `out`: it is out; `resting`: nothing formed (it was away). Whether it is to go by itself.
    pub fn step(&mut self, dt: f64, d: &Dial) -> bool {
        self.lit = eased(self.lit, self.sel as f64, dt, 0.045);
        self.top_at = eased(self.top_at, self.top as f64, dt, 0.06);
        self.since += dt;
        self.marked += dt;
        self.taking = self.taking.map(|t| t + dt);
        if self.taking.is_some_and(|t| t >= TAKES) {
            self.taking = None;
            self.take_off();
        }
        self.formed = (self.formed + dt / 0.45).min(1.0);
        for (age, nth) in self.ages.iter_mut().zip(NTH) {
            let on = nth > 0 && d.lit >= nth;
            *age = if !on {
                -1.0
            } else if *age < 0.0 {
                0.0
            } else {
                *age + dt
            };
        }
        self.open = eased(self.open, if d.open { 1.0 } else { 0.0 }, dt, 0.09);
        self.dial = *d;
        let gone = self.shut && self.since >= SHUT;
        self.shut &= !gone;
        gone
    }
    fn y(&self, i: f64) -> f64 {
        TOP + (i - self.top_at) * PITCH
    }
    /// What of it is there.
    pub fn at(&self, [x, y]: P2) -> Option<Spot> {
        for k in 0..self.keeps() {
            let i = icon(k);
            if (x - i[0]).hypot(y - i[1]) < 16.0 {
                return Some(Spot::Keep(k));
            }
        }
        let i = ((y - TOP) / PITCH + self.top_at).round();
        let inside = y > TOP - 15.0 && y < TOP + SHOWN as f64 * PITCH - 15.0 && x > go_spine(y) - 12.0 && x < far_side(y) + 14.0;
        (inside && i >= 0.0 && (i as usize) < self.rows.len()).then_some(Spot::Row(i as usize))
    }
    /// How many rows it has, the name of the one in hand, whether it is seen in small whole: told to a test.
    pub fn told(&self) -> (usize, Option<&str>, bool) {
        (self.rows.len(), self.rows.get(self.sel).map(|r| r.name.as_str()), self.formed >= 1.0)
    }
    /// What Enter does there, as the hints say it.
    pub fn does(&self) -> &'static str {
        if self.rows.get(self.sel).is_some_and(|r| self.picked == Some(r.of)) { "No more going there" } else { "Go there" }
    }

    /// Its world's bodies known, once a world; what was picked on another world let go, its own marks taken up.
    pub fn of(&mut self, which: Which, bodies: &SystemBodies, places: &Places) {
        // (The land's are found a moment after its world is there.)
        self.anew |= core::mem::replace(&mut self.lands, places.list.len()) != places.list.len();
        if self.of == Some(which) {
            return;
        }
        (self.of, self.anew, self.sel, self.top) = (Some(which), true, 0, 0);
        self.picked = None;
        self.known.clear();
        self.known.extend((0..bodies.bodies.len()).map(|i| known(&bodies.bodies[i], places.name_of(i as u32))));
        self.rows.reserve(1 + MARKS + LANDS + SKIES);
        self.marks.clear();
        self.marks.reserve(MARKS);
        self.marks.extend(self.kept.iter().flat_map(|k| k.of(which)));
    }
    /// The list made: the gate, one's own marks, the latest first, the nearest of the land's, the nearest of the sky's; the same in hand as before.
    fn make(&mut self, n: &Near<'_>) {
        let held = self.rows.get(self.sel).map(|r| r.of);
        self.rows.clear();
        let h = n.here;
        let none = Words::default();
        if self.keep <= LAND_ONLY
            && let Some(at) = h.gate
        {
            let mut fact = none;
            let _ = write!(fact, "its DHD dials it");
            self.rows.push(Row { of: Of::Gate, kind: Kind::Gate, name: words("Stargate"), fact, at, radius: 0.0, wide: 0.0 });
        }
        if self.keep == 0 || self.keep == MARKS_ONLY {
            for m in self.marks.iter().rev() {
                let mut name = none;
                let _ = write!(name, "Mark {}", m.n);
                self.rows.push(Row { of: Of::Mark(m.n), kind: Kind::Mark, name, fact: m.fact, at: m.at, radius: 0.0, wide: MARKED });
            }
        }
        if self.keep <= LAND_ONLY {
            let r = h.from.radius;
            let place = |k: usize| n.places.list[k].way.map(|v| v * (r + n.places.list[k].high));
            let all = (0..n.places.list.len()).map(|k| (length(h.from.way(place(k))), k));
            let few = Few::of(all.clone().map(|(far, k)| (far, n.places.list[k].what)));
            let (near, many) = nearest::<LANDS>(all.filter(|(far, k)| self.keep != 0 || few.holds(*far, n.places.list[*k].what) || self.picked == Some(Of::Place(*k))));
            for (_, k) in &near[..many] {
                let q = &n.places.list[*k];
                self.rows.push(Row {
                    of: Of::Place(*k),
                    kind: Kind::Place,
                    name: words(q.what),
                    fact: q.fact,
                    at: place(*k),
                    radius: 0.0,
                    wide: (600.0 * q.size).clamp(PLACE[0], PLACE[1]),
                });
            }
        }
        if self.keep == 0 || self.keep == SKY_ONLY {
            let shown = h
                .bodies
                .iter()
                .enumerate()
                .filter(|(_, b)| matches!(b.key, Key::Moon(_) | Key::Planet(_) | Key::Giant | Key::GiantMoon(_) | Key::PlanetMoon(..)) && b.id.is_some());
            let (near, many) = nearest::<SKIES>(shown.map(|(k, b)| ((length(h.from.way(b.at)) - b.radius).max(0.0), k)));
            for (_, k) in &near[..many] {
                let b = &h.bodies[*k];
                let Some((id, q)) = b.id.and_then(|id| Some((id, self.known.get(id as usize)?))) else { continue };
                self.rows.push(Row { of: Of::Body(id), kind: q.kind, name: q.name, fact: q.fact, at: b.at, radius: b.radius, wide: 0.0 });
            }
        }
        self.sel = held.or(self.picked).and_then(|p| self.rows.iter().position(|r| r.of == p)).unwrap_or(0);
        if self.top == 0 || self.sel < self.top || self.sel >= self.top + SHOWN {
            self.in_sight();
            (self.lit, self.top_at) = (self.sel as f64, self.top as f64);
        }
        self.anew = false;
    }
    /// The gate, one's marks and the land's places: where each is from the planet's middle, its kind, whether it is picked.
    pub fn near(&self, n: &Near<'_>, out: &mut dyn FnMut(V3, Kind, bool)) {
        if let Some(gate) = n.here.gate {
            out(gate, Kind::Gate, self.picked == Some(Of::Gate));
        }
        for m in &self.marks {
            out(m.at, Kind::Mark, self.picked == Some(Of::Mark(m.n)));
        }
        for (k, q) in n.places.list.iter().enumerate() {
            out(q.way.map(|v| v * (n.here.from.radius + q.high)), Kind::Place, self.picked == Some(Of::Place(k)));
        }
    }
    /// The body picked: marked as a destination even where it is not seen (`hud_places.rs`).
    pub fn body(&self) -> Option<u32> {
        if let Some(Of::Body(id)) = self.picked { Some(id) } else { None }
    }
    /// What is picked, marked on the glass as a destination, whether the list is out or not: the gate is already, and in space the sky's bodies.
    pub fn marked(&self, p: &mut Painter, n: &Near<'_>) {
        let own = |b: &sim::space::Body| !matches!(b.key, Key::PlanetMoon(..));
        let already = n.here.space && self.body().is_some_and(|id| n.here.bodies.iter().any(|b| b.id == Some(id) && own(b)));
        if let Some((at, radius, name)) = self.target(n).filter(|_| !already) {
            destination(p, n.here, at, (name.as_str(), radius));
        }
    }
    /// What is picked let go once the jumper has come to it. (The gate has its own mark; a body's world, come to, has a list of its own.)
    pub fn comes(&mut self, n: &Near<'_>) {
        let within = match self.picked {
            Some(Of::Mark(_)) => COME[0],
            Some(Of::Place(_)) => COME[1],
            _ => return,
        };
        if let Some((at, ..)) = self.target(n) {
            self.come(at, length(n.here.from.way(at)), within);
        }
    }
    /// So far from what is picked now: let go within so far of it, once it has been twice as far, so that one picked beside it stays.
    fn come(&mut self, at: V3, far: f64, within: f64) {
        self.away |= far > 2.0 * within;
        if self.away && far < within {
            (self.picked, self.came, self.since, self.away) = (None, Some(at), 0.0, false);
        }
    }
    /// What is kept as the target, the gate too: which, where, its radius.
    pub fn aim(&self, n: &Near<'_>) -> Option<Aim> {
        let of = self.picked?;
        let (at, radius) = if of == Of::Gate { (n.here.gate?, 0.0) } else { self.target(n).map(|(at, radius, _)| (at, radius))? };
        Some(Aim { of, at, radius })
    }
    /// Where what is picked is now, from the planet's middle, its radius, its name; none for the gate, which has its own mark.
    fn target(&self, n: &Near<'_>) -> Option<(V3, f64, Words)> {
        match self.picked? {
            Of::Gate => None,
            Of::Mark(k) => self.marks.iter().find(|m| m.n == k).map(|m| {
                let mut name = Words::default();
                let _ = write!(name, "Mark {}", m.n);
                (m.at, 0.0, name)
            }),
            Of::Place(k) => n.places.list.get(k).map(|q| (q.way.map(|v| v * (n.here.from.radius + q.high)), 0.0, words(q.what))),
            Of::Body(id) => {
                let b = n.here.bodies.iter().find(|b| b.id == Some(id))?;
                Some((b.at, b.radius, self.known.get(id as usize)?.name))
            }
        }
    }
}
fn words(s: &str) -> Words {
    let mut w = Words::default();
    let _ = w.write_str(s);
    w
}
/// The nearest of all, in their order; how many.
fn nearest<const N: usize>(all: impl Iterator<Item = (f64, usize)>) -> ([(f64, usize); N], usize) {
    let (mut near, mut many) = ([(f64::INFINITY, 0); N], 0);
    for q in all {
        if q.0 >= near[N - 1].0 {
            continue;
        }
        let i = near.partition_point(|n| n.0 <= q.0);
        near.copy_within(i..N - 1, i + 1);
        near[i] = q;
        many = (many + 1).min(N);
    }
    (near, many)
}
/// How far the nearest few of each kind of place are.
struct Few([(&'static str, [f64; EACH]); 16]);
impl Few {
    fn of(all: impl Iterator<Item = (f64, &'static str)>) -> Few {
        let mut few = Few([("", [f64::INFINITY; EACH]); 16]);
        for (far, what) in all {
            let Some(kind) = few.0.iter_mut().find(|k| k.0 == what || k.0.is_empty()) else { continue };
            kind.0 = what;
            let i = kind.1.partition_point(|f| *f <= far);
            if i < EACH {
                kind.1.copy_within(i..EACH - 1, i + 1);
                kind.1[i] = far;
            }
        }
        few
    }
    /// Whether one so far is among the nearest few of its kind (a kind too many: it is).
    fn holds(&self, far: f64, what: &str) -> bool {
        self.0.iter().find(|k| k.0 == what).is_none_or(|k| far <= k.1[EACH - 1])
    }
}
/// What is said of a body: what it is of, its air, its pull or its moons.
fn known(b: &SystemBody, name: &str) -> Known {
    let mut fact = Words::default();
    let moon = b.role == Role::Moon;
    let world = b.world.as_ref().map(BodyWorld::world);
    let airs = |a: BodyAir| match a {
        BodyAir::None => "no air",
        BodyAir::Thin => "thin air",
        BodyAir::Earthlike => "Earth-like air",
        BodyAir::Thick => "thick air",
        BodyAir::Hazy => "a haze",
        BodyAir::Giant | BodyAir::IceGiant => "no ground",
    };
    let giant = b.planet.as_ref().filter(|p| p.kind.giant()).map(|p| (p.kind, p.moons));
    let ball = match (b.surface, giant, world.map(|w| w.air)) {
        (_, Some(_), _) => Ball::Gas,
        (Some(MoonSurface::Ice), ..) => Ball::Ice,
        (None, _, Some(BodyAir::Earthlike | BodyAir::Thick)) => Ball::World,
        _ => Ball::Rock,
    };
    let _ = match (giant, world) {
        (Some((kind, moons)), _) => {
            let of = if kind == PlanetKind::IceGiant { "ice giant" } else { "gas" };
            write!(fact, "{of} · {moons} moon{}", if moons == 1 { "" } else { "s" })
        }
        (None, Some(w)) => write!(fact, "{} · {:.2} g", airs(w.air), w.gravity),
        (None, None) => Ok(()),
    };
    Known { kind: if moon { Kind::Moon } else { Kind::Planet }, ball, name: words(name), fact }
}
/// Where the icons over the list are.
fn icon(k: usize) -> P2 {
    // (The title's own width: it never changes.)
    [super::sheet::pillar_x(176.0) + 8.0 + 108.0 + 66.0 + 30.0 * k as f64, 169.0]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn with(many: usize) -> State {
        let row = |k: usize| Row { of: Of::Place(k), kind: Kind::Place, name: words("Lake"), fact: Words::default(), at: [0.0, 1.0, 0.0], radius: 0.0, wide: 1.0 };
        State { rows: (0..many).map(row).collect(), anew: false, ..State::default() }
    }
    /// The nearest of many, in their order; fewer than there is room for, all of them.
    #[test]
    fn the_nearest_are_in_their_order() {
        let far = [5.0, 1.0, 9.0, 3.0, 7.0, 2.0];
        let of = |v: &[f64]| nearest::<4>(v.iter().copied().zip(0..));
        let (near, many) = of(&far);
        assert_eq!((many, near.map(|n| n.1)), (4, [1, 5, 3, 0]));
        assert_eq!(of(&far[..2]).1, 2);
    }
    /// Three of a kind at the most, the nearest of it.
    #[test]
    fn a_kind_of_place_does_not_fill_the_list() {
        let what = ["River mouth", "River mouth", "Volcano", "River mouth", "River mouth", "Lake"];
        let far = [1.0, 5.0, 9.0, 3.0, 2.0, 8.0];
        let few = Few::of(far.into_iter().zip(what));
        assert_eq!([0, 1, 2, 3, 4, 5].map(|k| few.holds(far[k], what[k])), [true, false, true, true, true, true]);
    }
    /// Going down a list of sixty, the row in hand is always shown, with one more after it until the last; back up the same.
    #[test]
    fn the_row_in_hand_is_always_shown() {
        let mut s = with(60);
        for by in [1, -1] {
            for _ in 0..70 {
                s.on(by);
                assert!(s.sel >= s.top && s.sel < s.top + SHOWN, "{} from {}", s.sel, s.top);
                assert!(s.sel == 59 || s.sel + 1 < s.top + SHOWN, "{} from {}", s.sel, s.top);
                assert!(s.top + SHOWN <= 60);
            }
        }
        assert_eq!((s.sel, s.top), (0, 0));
    }
    /// A mark in hand: its key let go soon picks it; held, it is taken off, for the next run too, the row after it in hand; nothing else is.
    #[test]
    fn a_mark_is_taken_off_by_the_key_held() {
        let folder = std::env::temp_dir().join(format!("stargate-taken-{}", std::process::id()));
        std::fs::create_dir_all(&folder).expect("a folder");
        let (here, mut s) = (Which::gate(3000), with(4));
        (s.of, s.kept) = (Some(here), Some(super::super::marks::Kept::new(&folder)));
        for k in 0..2 {
            s.mark([f64::from(k), 0.0, 0.0], words("taiga"));
            s.rows[1 + k as usize].of = Of::Mark(k + 1);
        }
        let d = Dial::default();
        assert!(!s.begins(), "the first row is no mark");
        s.on(1);
        assert!(s.begins());
        s.step(0.1, &d);
        s.ends();
        assert_eq!((s.picked, s.marks.len()), (Some(Of::Mark(1)), 2), "let go soon: picked");
        assert!(s.begins());
        (0..7).for_each(|_| {
            s.step(0.1, &d);
        });
        s.ends();
        assert_eq!((s.picked, s.marks.len(), s.rows.len(), s.marked_in_hand()), (None, 1, 3, Some(2)), "held: taken off, the next in hand");
        assert_eq!(super::super::marks::Kept::new(&folder).of(here).map(|m| m.n).collect::<Vec<_>>(), [2]);
        // (Another row taken in hand meanwhile: nothing is.)
        assert!(s.begins());
        s.on(-1);
        (0..9).for_each(|_| {
            s.step(0.1, &d);
        });
        assert_eq!(s.marks.len(), 1);
        std::fs::remove_dir_all(&folder).expect("its own folder");
    }
    /// What is picked is let go as the jumper comes to it, and only once it has been away: one picked beside it stays.
    #[test]
    fn what_is_come_to_is_let_go() {
        let mut s = with(4);
        s.pick();
        let picked = s.picked;
        for far in [30.0, 100.0, 30.0] {
            s.come([0.0; 3], far, 60.0);
        }
        assert_eq!((s.picked, s.came), (picked, None), "never away from it");
        s.come([1.0, 0.0, 0.0], 130.0, 60.0);
        s.come([1.0, 0.0, 0.0], 61.0, 60.0);
        assert_eq!(s.picked, picked);
        s.come([1.0, 0.0, 0.0], 59.0, 60.0);
        assert_eq!((s.picked, s.came, s.since), (None, Some([1.0, 0.0, 0.0]), 0.0));
        // (Picked again there, it stays; and what was come to is told no more.)
        s.pick();
        s.come([1.0, 0.0, 0.0], 20.0, 60.0);
        assert_eq!((s.picked, s.came), (picked, None));
    }
    /// The wheel moves the list, not the row under the cursor: the row in hand goes with it.
    #[test]
    fn the_wheel_moves_the_list_under_the_cursor() {
        let mut s = with(20);
        s.hand(Spot::Row(3));
        s.scrolled(1);
        assert_eq!((s.top, s.sel), (1, 4));
        s.scrolled(-1);
        s.scrolled(-1);
        assert_eq!((s.top, s.sel), (0, 3));
        for _ in 0..40 {
            s.scrolled(1);
        }
        assert_eq!(s.top, 12);
    }
    /// A row picked goes by itself a little later, and only once; picked again, it is let go.
    #[test]
    fn the_list_goes_once_a_row_is_picked() {
        let mut s = with(5);
        s.on(2);
        s.pick();
        assert_eq!(s.picked, Some(Of::Place(2)));
        let goes: usize = (0..120).filter(|_| s.step(1.0 / 60.0, &Dial::default())).count();
        assert_eq!(goes, 1);
        s.pick();
        assert_eq!(s.picked, None);
        assert!((0..120).all(|_| !s.step(1.0 / 60.0, &Dial::default())));
    }
    /// The chevrons light one after another as the DHD locks them, the top one the seventh; the two at the gate's foot never.
    #[test]
    fn the_chevrons_light_as_they_are_locked() {
        let mut s = with(1);
        let lit = |s: &State| s.ages.iter().map(|a| u8::from(*a >= 0.0)).collect::<Vec<_>>();
        s.step(0.1, &Dial { lit: 3, ..Dial::default() });
        assert_eq!(lit(&s), [0, 1, 1, 1, 0, 0, 0, 0, 0]);
        s.step(0.1, &Dial { lit: 7, ..Dial::default() });
        assert_eq!(lit(&s), [1, 1, 1, 1, 0, 0, 1, 1, 1]);
        assert!(s.ages[1] > s.ages[0]);
        s.step(0.1, &Dial::default());
        assert_eq!(lit(&s), [0; 9]);
    }
    /// A place of the sheet by its row or its icon; none past the list's foot.
    #[test]
    fn a_place_of_it_is_its_row() {
        let s = with(3);
        assert_eq!(s.at([go_spine(TOP + PITCH) + 40.0, TOP + PITCH]), Some(Spot::Row(1)));
        assert_eq!(s.at([go_spine(TOP + 4.0 * PITCH) + 40.0, TOP + 4.0 * PITCH]), None);
        assert_eq!(s.at(icon(2)), Some(Spot::Keep(2)));
        assert_eq!(s.at(icon(3)), None, "no mark yet");
    }
}
