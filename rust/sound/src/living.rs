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
/// Two of a kind keep so far apart, a share of how far they are placed: so many tries at it. Each goes about so many m round the middle of its own stretch of
/// land; a tree is looked for within so many m of a place drawn there; after so many looks in vain, it sings over the open ground, or, where the trees never
/// come, has another stretch; so many looks at the trees at a time. The highest a bird sits, m.
const APART: f32 = 0.3;
const TRIES: usize = 8;
const ABOUT: f32 = 25.0;
const AROUND: f32 = 12.0;
const LOOKS: u8 = 8;
const LATE: u8 = 60;
const AT_A_TIME: u8 = 4;
const TOP: f32 = 40.0;
/// A bird, a far beast, is answered by another of its kind so often; a beast so many s after the first is done, at least and by chance; the pitch of each of them,
/// of their kind's. A bird goes to another place of its own after a song so often.
const ANSWERS: f64 = 0.4;
const THINKS: (f64, f64) = (0.5, 9.0);
const SIZES: [f32; 2] = [1.0, 0.86];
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
/// How long its song is over by, s; a far beast's about, until it is told (`Living::lasts`).
fn over(k: SongKind) -> f64 {
    match k {
        SongKind::Coo => 4.8,
        SongKind::Roar => 13.0,
        SongKind::Whoop => 11.0,
        SongKind::Howl => 9.0,
        SongKind::Bellow => 7.0,
        SongKind::Bugle => 5.0,
        SongKind::Cry | SongKind::Pipe | SongKind::Hoot | SongKind::Churr => 3.0,
        _ => 2.4,
    }
}

/// One of a kind's places: the middle of its stretch of land, or none of its land where it was looked for; where the ear was then; where it is there now.
#[derive(Clone, Copy, Debug, Default)]
struct Perch {
    stretch: Option<Vec3>,
    from: Option<Vec3>,
    at: Option<Vec3>,
    /// It flew off: none until then, s. It goes elsewhere then, once its song is over.
    silent: f64,
    leaves: Option<f64>,
    /// Looks at the trees in vain; those that found them still to come.
    looks: u8,
    late: u8,
}
/// What the places are drawn by: the land and the trees round an ear, when; whether it goes somewhere; the looks at the trees that are left.
struct Round<'a> {
    r: &'a Ring,
    here: Vec3,
    now: f64,
    comes: bool,
    flees: Option<(Vec3, f32)>,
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
    /// A beast calls: none of its kind begins, nor answers, for so many s.
    calls: f64,
    perches: [Perch; 4],
}
impl Caller {
    fn count(&self) -> usize {
        self.singer.many.clamp(1, 4) as usize
    }
    /// One of them: a beast's of its own size.
    fn one(&self, who: usize) -> Singer {
        let own = if self.singer.class == Class::Beast { SIZES[who % SIZES.len()] } else { 1.0 };
        Singer { pitch: self.singer.pitch * own, ..self.singer }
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
    /// Where the ear was when the land was last asked, and when, s; whom the trees were last looked at for.
    was: Option<Vec3>,
    asked: f64,
    turn: usize,
    /// What goes by that birds flee, and from how near it, m.
    pub flees: Option<(Vec3, f32)>,
}
impl Default for Living {
    fn default() -> Living {
        Living { world: None, richness: 0.0, dealt: [false; HOMES], callers: Vec::new(), crowds: [None; CROWDS], hums: [None; HUMS], was: None, asked: 0.0, turn: 0, flees: None }
    }
}
/// One that has its stretch of land given a place on it, `its` telling the land it lives on: a bird a tree that stands there, where the trees are known; another,
/// where its stretch is. A bird flies off as the ear comes, and goes elsewhere now and then.
fn perched(p: &mut Perch, s: &Singer, its: impl Fn(Of) -> bool, on: &mut Round<'_>, stream: &mut Stream) {
    let Some(middle) = p.stretch else { return };
    let here = on.here;
    if s.class != Class::Bird {
        p.at = Some(middle + Vec3::Y);
        return;
    }
    let near = |at: Vec3, by: f32| (at - here).with_y(0.0).length() < by && (at.y - here.y).abs() < FLIES.1;
    let flees = on.flees;
    let flees = |at: Vec3| flees.is_some_and(|(from, by)| from.distance(at) < by);
    if let Some(at) = p.at.filter(|at| on.comes && near(*at, FLIES.0) || flees(*at)) {
        on.flown.push(at);
        *p = Perch { at: None, silent: on.now + SILENT.0 + SILENT.1 * stream.share(), leaves: None, looks: 0, late: 0, ..*p };
    }
    if p.leaves.is_some_and(|l| on.now > l) {
        *p = Perch { at: None, leaves: None, looks: 0, late: 0, ..*p };
    }
    if p.at.is_some() || on.now < p.silent {
        return;
    }
    let (a, d, up) = (stream.share() as f32 * std::f32::consts::TAU, ABOUT * (stream.share() as f32).sqrt(), stream.share() as f32);
    let spot = middle - here + Vec3::new(a.sin() * d, 0.0, a.cos() * d);
    let there = on.r.nearest(spot.x, spot.z);
    // (Not here, not now: tried again with the next look.)
    if !its(there.of) || matches!(there.water, Water::Sea | Water::Lake) || near(here + spot, FLIES.0 + OFF) || flees(here + spot) {
        return;
    }
    let (in_tree, in_open) = habit(s.kind);
    let ground = on.around.ground(spot.x, spot.z).unwrap_or(middle.y - here.y);
    let mut at = spot.with_y(ground + in_open[0] + (in_open[1] - in_open[0]) * up);
    if let Some([low, top]) = in_tree.filter(|_| there.trees > 0.0 && p.looks < LOOKS) {
        if on.asks == 0 {
            return;
        }
        on.asks -= 1;
        match on.around.tree([spot.x, spot.z], AROUND) {
            Trees::Untold => at.y = at.y.max(ground + 3.0 + 8.0 * up),
            Trees::Tree(foot, high) => at = foot + Vec3::Y * high.min(TOP) * (low + (top - low) * up),
            Trees::None => {
                p.looks += 1;
                return;
            }
            Trees::Later => {
                p.late += 1;
                if p.late > LATE {
                    *p = Perch::default();
                }
                return;
            }
        }
        // (The tree may stand nearer than the place it was looked for at.)
        if near(here + at, FLIES.0 + 1.0) || flees(here + at) {
            return;
        }
    }
    p.at = Some(here + at);
}
impl Living {
    /// Another world's: what was round is gone.
    pub fn world(&mut self, w: &World) {
        *self = Living { world: Some(*w), richness: if w.lives == rules::system::Life::Complex { w.richness() } else { 0.0 }, ..Living::default() };
    }
    /// Whether what lives there is of an Earth's kind: its birds, its trees.
    pub fn earthly(&self) -> bool {
        self.world.is_some_and(|w| life::by_covers(w.biome))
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
        (self.was, self.asked) = (Some(here), now);
        let mut round = Round { r, here, now, comes, flees: self.flees, around, asks: AT_A_TIME, flown: Vec::new() };
        for (p, _) in r.all() {
            if let Some(home) = self.home(p.of).filter(|h| !self.dealt[*h]) {
                self.dealt[home] = true;
                self.deal(home, &w);
            }
        }
        // (Each kind the first in its turn: the looks at the trees are few.)
        let all = self.callers.len();
        self.turn = (self.turn + 1) % all.max(1);
        for i in (0..all).map(|i| (i + self.turn) % all) {
            let mut c = self.callers[i];
            for k in 0..c.count() {
                let mates = c.perches.map(|p| p.stretch);
                self.settled(&mut c.perches[k], (&c.singer, c.home), (k, &mates), &round, stream);
                perched(&mut c.perches[k], &c.singer, |of| self.home(of) == Some(c.home), &mut round, stream);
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
            self.callers.push(Caller { singer, home, next: (home == WHOLE).then_some(0.0), answers: None, calls: 0.0, perches: [Perch::default(); 4] });
        }
        for (k, (of, thick)) in lot.crowds.into_iter().enumerate().filter_map(|(k, c)| Some((k, c?))) {
            self.crowds[k].get_or_insert(Crowd { of, thick: [0.0; HOMES] }).thick[home] = thick;
        }
        for (hum, of) in self.hums.iter_mut().zip([lot.bees, lot.flies]) {
            if let Some(of) = of {
                hum.get_or_insert(Hum { of, thick: [0.0; HOMES] }).thick[home] = 1.0;
            }
        }
        // (Three lands' birds at once at the most; a fourth's join those of another.)
        if let Some(of) = lot.flock {
            let slots = 2..HUMS;
            let its = slots.clone().find(|k| self.hums[*k].is_none_or(|h| h.of == of)).unwrap_or(slots.start + home % slots.len());
            self.hums[its].get_or_insert(Hum { of, thick: [0.0; HOMES] }).thick[home] = 1.0;
        }
    }
    fn hum(&mut self, life: &Life, home: usize) {
        for (h, of) in self.hums.iter_mut().zip(&life.drones) {
            h.get_or_insert(Hum { of: *of, thick: [0.0; HOMES] }).thick[home] = 1.0;
        }
    }
    /// One of its kind given a stretch of land round the ear if it has none near: drawn once anywhere round it, and its own if the land there is, so that as many
    /// of them live there as there is land for them; a bird's away from its mates'. It keeps it for as long as the ear is near.
    fn settled(&self, p: &mut Perch, (s, home): (&Singer, usize), (k, mates): (usize, &[Option<Vec3>; 4]), on: &Round<'_>, stream: &mut Stream) {
        let far = |at: Vec3| (at - on.here).length();
        if p.stretch.is_some_and(|m| far(m) <= LEFT * s.far.1) || (p.stretch.is_none() && p.from.is_some_and(|f| far(f) <= TRIED * s.far.1)) {
            return;
        }
        *p = Perch::default();
        let bird = s.class == Class::Bird;
        for _ in 0..TRIES {
            let a = stream.share() as f32 * std::f32::consts::TAU;
            // (A bird more often near than far: one to walk up to, those far off few and faint.)
            let near = if bird { s.far.0.max(FLIES.0 + OFF) } else { s.far.0 };
            let d = near + (s.far.1 - near) * (stream.share() as f32).powf(if bird { 1.6 } else { 1.0 });
            let (east, north) = (a.sin() * d, a.cos() * d);
            let there = on.r.nearest(east, north);
            // (A place not known yet: looked for again with the next.)
            if there.of == Of::Unknown {
                return;
            }
            p.from = Some(on.here);
            if self.home(there.of) != Some(home) || (home != WHOLE && matches!(there.water, Water::Sea | Water::Lake)) {
                return;
            }
            let ground = if s.far.1 < FAR { on.around.ground(east, north).unwrap_or(-EYES) } else { 0.0 };
            let middle = on.here + Vec3::new(east, ground, north);
            // (From high up, all that lives below is too far to be heard.)
            if far(middle) > LEFT * s.far.1 {
                return;
            }
            if !bird || mates.iter().enumerate().all(|(o, m)| o == k || m.is_none_or(|m| m.distance(middle) >= APART * s.far.1)) {
                p.stretch = Some(middle);
                return;
            }
        }
    }
    /// The ear's frame taken anew: each place where it was on the planet.
    pub fn moved(&mut self, to: impl Fn(Vec3) -> Vec3) {
        self.was = self.was.map(&to);
        for p in self.callers.iter_mut().flat_map(|c| &mut c.perches) {
            (p.at, p.from, p.stretch) = (p.at.map(&to), p.from.map(&to), p.stretch.map(&to));
        }
    }
    /// Each kind that sings or calls round the ear, and how many of it have a place there.
    pub fn round_one(&self) -> impl Iterator<Item = (&Singer, usize)> {
        self.callers.iter().map(|c| (&c.singer, c.there().count()))
    }
    /// A far beast's call was just begun, so many s long: none of its kind begins till it is over, whatever cover they live in.
    pub fn lasts(&mut self, kind: SongKind, long: f32) {
        self.callers.iter_mut().filter(|c| c.singer.kind == kind).for_each(|c| c.calls = f64::from(long));
    }
    /// Who calls in these `dt` s, and from where, in `due`: each kind as often as `lively` has it (its phrases a second), by how many of it are there.
    pub fn calls(&mut self, dt: f32, stream: &mut Stream, lively: impl Fn(&Singer) -> f32, due: &mut Vec<(Singer, Vec3)>) {
        // (A beast that begins here: its like in another cover hears it.)
        let mut begun = None;
        for c in &mut self.callers {
            let beast = c.singer.class == Class::Beast;
            if c.calls > 0.0 {
                c.calls = (c.calls - f64::from(dt)).max(0.0);
                continue;
            }
            if beast && begun == Some(c.singer.kind) {
                continue;
            }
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
                    due.extend(c.perches[who].at.map(|at| (c.one(who), at)));
                    if beast {
                        (c.calls, begun) = (over(c.singer.kind), Some(c.singer.kind));
                    }
                }
                if beast {
                    continue;
                }
            }
            // (As often as before, its answers counted.)
            let (bird, pairs) = (c.singer.class == Class::Bird, matches!(c.singer.class, Class::Bird | Class::Beast) && there > 1);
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
            due.push((c.one(who), at));
            if beast {
                (c.calls, begun) = (over(c.singer.kind), Some(c.singer.kind));
            }
            if pairs && stream.share() < ANSWERS {
                let other = c.there().nth((nth + 1 + (stream.share() * (there - 1) as f64) as usize) % there);
                // (A bird's from when the first began; a beast's from when it is done.)
                let (least, more) = if bird { (over(c.singer.kind) + 0.3, 1.2) } else { THINKS };
                c.answers = other.map(|(k, _)| (k, least + more * stream.share()));
            }
            if bird && stream.share() < MOVES {
                c.perches[who].leaves = Some(self.asked + over(c.singer.kind));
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
                DroneOf::Bees(_) | DroneOf::Flies(_) => crate::beds::green(p),
                DroneOf::Bladders(_) => crate::beds::trees(p),
                DroneOf::Pipes(..) => 1.0,
                DroneOf::Flock(..) => crate::beds::trees(p).max(0.5 * crate::beds::green(p)),
            }
    }
}
