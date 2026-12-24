//! Who lives round the ear: the voices of each cover the land near is of (`covers`), or where the land does not say, those of its world's biome (`life`);
//! each singer's places on its own cover, each chorus as thick as it is over the land round. What they call, and how loud, is `score`'s.
use base::glam::Vec3;
use base::stream::Stream;

use crate::beds::{Of, Patch, Ring, Water};
use crate::calls::SongKind;
use crate::covers::{COVERS, CROWDS, Lot, lot_of};
use crate::life::{self, ChorusOf, Class, DroneOf, Life, Singer};
use crate::place::{Around, Trees};
use crate::score::World;

/// So many homes: each cover, then the whole land of a world heard by its biome.
const HOMES: usize = COVERS.len() + 1;
const WHOLE: usize = COVERS.len();
/// So many drones at once.
pub const HUMS: usize = 5;
/// A place is drawn anew once it is so many times as far as its kind is ever placed, or the ear so far (a share of the same) from where none was found.
const LEFT: f32 = 1.25;
const TRIED: f32 = 0.3;
/// m: farther, it is a far voice, not one of those near one. How high an ear is over its ground where nobody says.
const FAR: f32 = 500.0;
const EYES: f32 = 1.7;
/// A bird flies off, silent, as someone comes within so many m of the foot of what it is on, and of it, by moving more than so far between two looks at the
/// land; it sings again, somewhere else, so many s after: at least, and by chance. It settles so much farther off.
const FLIES: (f32, f32) = (14.0, 40.0);
const COMES: f32 = 0.15;
const SILENT: (f64, f64) = (20.0, 40.0);
const OFF: f32 = 4.0;
/// Two of a kind keep so far apart, a share of how far they are placed. A tree is looked for within so many m of a place drawn; so many looks in vain, then on
/// the open ground; so many looks at the trees at a time. The highest a bird sits, m.
const APART: f32 = 0.3;
const AROUND: f32 = 12.0;
const LOOKS: u8 = 8;
const AT_A_TIME: u8 = 4;
const TOP: f32 = 40.0;
/// A bird is answered by another of its kind so often; it goes to another place after a song so often.
const ANSWERS: f64 = 0.4;
const MOVES: f64 = 0.1;
/// Where a kind sings from: how far up a tree, a share of its height (none: never in one); where none stands, how high over the ground, m.
fn habit(k: SongKind) -> (Option<[f32; 2]>, [f32; 2]) {
    match k {
        SongKind::Caw => (Some([0.8, 0.97]), [6.0, 20.0]),
        SongKind::Coo | SongKind::Hoot => (Some([0.5, 0.85]), [2.0, 5.0]),
        SongKind::Churr => (Some([0.15, 0.35]), [1.0, 1.5]),
        SongKind::Chirps => (Some([0.25, 0.7]), [1.0, 2.5]),
        SongKind::Whistle => (Some([0.6, 0.95]), [1.5, 3.0]),
        // (Over open land, a lark's: sung as it climbs.)
        SongKind::Warble | SongKind::Trill => (Some([0.55, 0.95]), [12.0, 35.0]),
        _ => (None, [4.0, 12.0]),
    }
}
/// How long its song is over by, s, at the most.
fn over(k: SongKind) -> f64 {
    match k {
        SongKind::Coo => 4.8,
        SongKind::Cry | SongKind::Pipe | SongKind::Hoot | SongKind::Churr => 3.0,
        _ => 2.4,
    }
}

/// One of a kind's places: where, or none of its land where it was looked for; where the ear was then.
#[derive(Clone, Copy, Debug, Default)]
struct Perch {
    at: Option<Vec3>,
    from: Option<Vec3>,
    /// It flew off: none until then, s.
    silent: f64,
    /// Looks in vain so far.
    looks: u8,
}
/// What the places are drawn by: the land and the trees round an ear, when; whether it goes somewhere; the looks at the trees that are left.
struct Round<'a> {
    r: &'a Ring,
    here: Vec3,
    now: f64,
    comes: bool,
    around: &'a dyn Around,
    asks: u8,
    /// Where one flew off from.
    flown: Vec<Vec3>,
}
#[derive(Clone, Copy, Debug)]
struct Caller {
    singer: Singer,
    home: usize,
    /// To its next phrase, in the mean time between two; none: not drawn yet.
    next: Option<f64>,
    /// Which of them answers the last, in so many s.
    answers: Option<(usize, f64)>,
    perches: [Perch; 4],
}
impl Caller {
    fn count(&self) -> usize {
        self.singer.many.clamp(1, 4) as usize
    }
    /// Those of its kind that are there, each by its number.
    fn there(&self) -> impl Iterator<Item = (usize, Vec3)> {
        self.perches.iter().take(self.count()).enumerate().filter_map(|(k, p)| Some((k, p.at?)))
    }
}
/// A chorus, and how thick it is in each home.
#[derive(Clone, Copy, Debug)]
struct Crowd {
    of: ChorusOf,
    thick: [f32; HOMES],
}
#[derive(Clone, Copy, Debug)]
struct Hum {
    of: DroneOf,
    thick: [f32; HOMES],
}
pub struct Living {
    world: Option<World>,
    /// How rich its life is, 0 to 1.
    pub richness: f32,
    dealt: [bool; HOMES],
    callers: Vec<Caller>,
    crowds: [Option<Crowd>; CROWDS],
    hums: [Option<Hum>; HUMS],
    /// Where the ear was when the land was last asked.
    was: Option<Vec3>,
}
impl Default for Living {
    fn default() -> Living {
        Living { world: None, richness: 0.0, dealt: [false; HOMES], callers: Vec::new(), crowds: [None; CROWDS], hums: [None; HUMS], was: None }
    }
}
impl Living {
    /// Another world's: what was round is gone.
    pub fn world(&mut self, w: &World) {
        *self = Living { world: Some(*w), richness: if w.lives == rules::system::Life::Complex { w.richness() } else { 0.0 }, ..Living::default() };
    }
    /// Which home a place is.
    fn home(&self, of: Of) -> Option<usize> {
        match of {
            Of::Unknown => None,
            Of::Cover(c) if self.world.is_some_and(|w| life::by_covers(w.biome)) => Some(usize::from(c) % COVERS.len()),
            _ => Some(WHOLE),
        }
    }
    /// The land round the ear asked anew: the covers met for the first time dealt their voices, those who sing found places on their own. Told: where a bird
    /// flew off from, as one came near.
    pub fn round(&mut self, r: &Ring, (here, now): (Vec3, f64), around: &dyn Around, stream: &mut Stream) -> Vec<Vec3> {
        let Some(w) = self.world else { return Vec::new() };
        let comes = self.was.is_some_and(|w| w.distance(here) > COMES);
        self.was = Some(here);
        let mut round = Round { r, here, now, comes, around, asks: AT_A_TIME, flown: Vec::new() };
        for (p, _) in r.all() {
            if let Some(home) = self.home(p.of).filter(|h| !self.dealt[*h]) {
                self.dealt[home] = true;
                self.deal(home, &w);
            }
        }
        for i in 0..self.callers.len() {
            let mut c = self.callers[i];
            let many = c.count();
            for k in 0..many {
                let mates = c.perches.map(|p| p.at);
                self.perched(&mut c.perches[k], (&c.singer, c.home, &mates), &mut round, stream);
            }
            self.callers[i] = c;
        }
        round.flown
    }
    fn deal(&mut self, home: usize, w: &World) {
        let lot = if home == WHOLE {
            let life = life::life_of(w.biome, w.variant, w.lives, w.habitability, w.seed);
            self.hum(&life, home);
            Lot::whole(&life)
        } else {
            lot_of(home, w)
        };
        for singer in lot.singers {
            // (As today, a world heard by its biome is met all singing at once.)
            self.callers.push(Caller { singer, home, next: (home == WHOLE).then_some(0.0), answers: None, perches: [Perch::default(); 4] });
        }
        for (k, (of, thick)) in lot.crowds.into_iter().enumerate().filter_map(|(k, c)| Some((k, c?))) {
            self.crowds[k].get_or_insert(Crowd { of, thick: [0.0; HOMES] }).thick[home] = thick;
        }
        if let Some(of) = lot.bees {
            self.hums[0].get_or_insert(Hum { of, thick: [0.0; HOMES] }).thick[home] = 1.0;
        }
    }
    fn hum(&mut self, life: &Life, home: usize) {
        for (h, of) in self.hums.iter_mut().zip(&life.drones) {
            h.get_or_insert(Hum { of: *of, thick: [0.0; HOMES] }).thick[home] = 1.0;
        }
    }
    /// One of its kind given a place round the ear if it has none near: drawn anywhere round it, kept if the land there is its own; a bird's in a tree that
    /// stands there, where the trees are known, away from its mates.
    fn perched(&self, p: &mut Perch, (s, home, mates): (&Singer, usize, &[Option<Vec3>; 4]), on: &mut Round<'_>, stream: &mut Stream) {
        let here = on.here;
        let bird = s.class == Class::Bird;
        let by = |at: Vec3| (at - here).with_y(0.0).length() < FLIES.0 && (at.y - here.y).abs() < FLIES.1;
        if let Some(at) = p.at.filter(|at| bird && on.comes && by(*at)) {
            on.flown.push(at);
            *p = Perch { silent: on.now + SILENT.0 + SILENT.1 * stream.share(), ..Perch::default() };
        }
        let gone = p.at.is_some_and(|at| (at - here).length() > LEFT * s.far.1);
        let moved = p.from.is_none_or(|f| (f - here).length() > TRIED * s.far.1);
        if on.now < p.silent || !(gone || p.at.is_none() && (moved || p.looks > 0)) {
            return;
        }
        // (Not here, not now: tried again with the next look.)
        let looks = if gone || moved { 0 } else { p.looks };
        let again = |looks: u8| Perch { from: (looks > 0).then_some(here), looks, ..Perch::default() };
        let a = stream.share() as f32 * std::f32::consts::TAU;
        let near = if bird { s.far.0.max(FLIES.0 + OFF) } else { s.far.0 };
        // (A bird more often near than far: one to walk up to, those far off few and faint.)
        let d = near + (s.far.1 - near) * (stream.share() as f32).powf(if bird { 1.6 } else { 1.0 });
        let up = if bird { stream.share() as f32 } else { 0.0 };
        let (east, north) = (a.sin() * d, a.cos() * d);
        let there = on.r.nearest(east, north);
        // (A place not known yet: looked for again with the next.)
        let known = there.of != Of::Unknown;
        let its = self.home(there.of) == Some(home) && (home == WHOLE || !matches!(there.water, Water::Sea | Water::Lake));
        if !(known && its) {
            *p = Perch { from: known.then_some(here), ..Perch::default() };
            return;
        }
        let (in_tree, in_open) = habit(s.kind);
        let mut at = Vec3::new(east, 1.0, north);
        if s.far.1 < FAR {
            let over = if bird { in_open[0] + (in_open[1] - in_open[0]) * up } else { 1.0 };
            at.y = on.around.ground(east, north).unwrap_or(-EYES) + over;
        }
        if let Some([low, top]) = in_tree.filter(|_| bird && there.trees > 0.0) {
            if on.asks == 0 {
                *p = again(looks);
                return;
            }
            on.asks -= 1;
            match on.around.tree([east, north], AROUND) {
                Trees::Untold => at.y = at.y.max(3.0 + 8.0 * up - EYES),
                Trees::Tree(foot, high) => at = foot + Vec3::Y * high.min(TOP) * (low + (top - low) * up),
                Trees::None if looks + 1 >= LOOKS => {}
                none => {
                    *p = again(looks + u8::from(none == Trees::None));
                    return;
                }
            }
        }
        let at = here + at;
        let crowded = |m: &Vec3| m.distance(at) < APART * s.far.1 && p.at != Some(*m);
        *p = if bird && mates.iter().flatten().any(crowded) { again((looks + 1).min(LOOKS)) } else { Perch { at: Some(at), from: Some(here), ..Perch::default() } };
    }
    /// The ear's frame taken anew: each place where it was on the planet.
    pub fn moved(&mut self, to: impl Fn(Vec3) -> Vec3) {
        self.was = self.was.map(&to);
        for p in self.callers.iter_mut().flat_map(|c| &mut c.perches) {
            (p.at, p.from) = (p.at.map(&to), p.from.map(&to));
        }
    }
    /// Who calls in these `dt` s, and from where, in `due`: each kind as often as `lively` has it (its phrases a second), by how many of it are there.
    pub fn calls(&mut self, dt: f32, stream: &mut Stream, lively: impl Fn(&Singer) -> f32, due: &mut Vec<(Singer, Vec3)>) {
        for c in &mut self.callers {
            let (all, there) = (c.count(), c.there().count());
            let per_s = f64::from(lively(&c.singer)) * there as f64 / all as f64;
            if per_s <= 0.0 {
                c.answers = None;
                continue;
            }
            if let Some((who, left)) = c.answers.take() {
                let left = left - f64::from(dt);
                if left > 0.0 {
                    c.answers = Some((who, left));
                } else {
                    due.extend(c.perches[who].at.map(|at| (c.singer, at)));
                }
            }
            // (As often as before, its answers counted.)
            let (bird, pairs) = (c.singer.class == Class::Bird, c.singer.class == Class::Bird && there > 1);
            let per_s = if pairs { per_s / (1.0 + ANSWERS) } else { per_s };
            let wait = |stream: &mut Stream| -(1.0 - stream.share()).max(1e-6).ln();
            let next = c.next.unwrap_or_else(|| wait(stream)) - f64::from(dt) * per_s;
            if next > 0.0 {
                c.next = Some(next);
                continue;
            }
            c.next = Some(wait(stream));
            let nth = ((stream.share() * there as f64) as usize).min(there - 1);
            let Some((who, at)) = c.there().nth(nth) else { continue };
            due.push((c.singer, at));
            if pairs && stream.share() < ANSWERS {
                let other = c.there().nth((nth + 1 + (stream.share() * (there - 1) as f64) as usize) % there);
                c.answers = other.map(|(k, _)| (k, over(c.singer.kind) + 0.3 + 1.2 * stream.share()));
            }
            if bird && stream.share() < MOVES {
                c.perches[who] = Perch::default();
            }
        }
    }
    pub fn crowd(&self, k: usize) -> Option<ChorusOf> {
        self.crowds[k].map(|c| c.of)
    }
    /// How thick a chorus is at a place, 0 to 1: insects by what grows there; frogs at fresh water and on wet ground.
    pub fn crowded(&self, k: usize, p: &Patch) -> f32 {
        let Some((c, home)) = self.crowds[k].as_ref().zip(self.home(p.of)) else { return 0.0 };
        let there = match (c.of.class, home, p.water) {
            (Class::Frog, WHOLE, _) => crate::beds::wet(p),
            (Class::Frog, _, Water::Lake | Water::River(_)) => 1.0,
            (Class::Frog, _, Water::Dry) => COVERS[home].wet,
            (Class::Frog, ..) => 0.0,
            _ => crate::beds::green(p),
        };
        c.thick[home] * there
    }
    pub fn drone(&self, k: usize) -> Option<DroneOf> {
        self.hums[k].map(|h| h.of)
    }
    /// How much of a drone's makers a place has, by what grows there (`beds`' shares).
    pub fn hums(&self, k: usize, p: &Patch) -> f32 {
        let Some((h, home)) = self.hums[k].as_ref().zip(self.home(p.of)) else { return 0.0 };
        h.thick[home]
            * match h.of {
                DroneOf::Bees(_) => crate::beds::green(p),
                DroneOf::Bladders(_) => crate::beds::trees(p),
                DroneOf::Pipes(..) => 1.0,
            }
    }
}
