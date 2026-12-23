//! Who lives round the ear: the voices of each cover the land near is of (`covers`), or where the land does not say, those of its world's biome (`life`);
//! each singer's places on its own cover, each chorus as thick as it is over the land round. What they call, and how loud, is `score`'s.
use base::glam::Vec3;
use base::stream::Stream;

use crate::beds::{Of, Patch, Ring, Water};
use crate::covers::{COVERS, CROWDS, Lot, lot_of};
use crate::life::{self, ChorusOf, Class, DroneOf, Life, Singer};
use crate::score::World;

/// So many homes: each cover, then the whole land of a world heard by its biome.
const HOMES: usize = COVERS.len() + 1;
const WHOLE: usize = COVERS.len();
/// So many drones at once.
pub const HUMS: usize = 5;
/// A place is drawn anew once it is so many times as far as its kind is ever placed, or the ear so far (a share of the same) from where none was found.
const LEFT: f32 = 1.25;
const TRIED: f32 = 0.3;

/// One of a kind's places: where, or none of its land where it was looked for; where the ear was then.
#[derive(Clone, Copy, Debug)]
struct Perch {
    at: Option<Vec3>,
    from: Option<Vec3>,
}
#[derive(Clone, Copy, Debug)]
struct Caller {
    singer: Singer,
    home: usize,
    /// s to its next phrase; none: not drawn yet.
    next: Option<f64>,
    perches: [Perch; 4],
}
impl Caller {
    fn count(&self) -> usize {
        self.singer.many.clamp(1, 4) as usize
    }
    /// Those of its kind that are there.
    fn there(&self) -> impl Iterator<Item = Vec3> {
        self.perches.iter().take(self.count()).filter_map(|p| p.at)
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
}
impl Default for Living {
    fn default() -> Living {
        Living { world: None, richness: 0.0, dealt: [false; HOMES], callers: Vec::new(), crowds: [None; CROWDS], hums: [None; HUMS] }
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
    /// The land round the ear asked anew: the covers met for the first time dealt their voices, those who sing found places on their own.
    pub fn round(&mut self, r: &Ring, here: Vec3, stream: &mut Stream) {
        let Some(w) = self.world else { return };
        for (p, _) in r.all() {
            if let Some(home) = self.home(p.of).filter(|h| !self.dealt[*h]) {
                self.dealt[home] = true;
                self.deal(home, &w);
            }
        }
        for i in 0..self.callers.len() {
            let mut c = self.callers[i];
            let many = c.count();
            for p in c.perches.iter_mut().take(many) {
                self.perched(p, (&c.singer, c.home), r, (here, &mut *stream));
            }
            self.callers[i] = c;
        }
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
            self.callers.push(Caller { singer, home, next: (home == WHOLE).then_some(0.0), perches: [Perch { at: None, from: None }; 4] });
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
    /// One of its kind given a place round the ear if it has none near: drawn anywhere round it, kept if the land there is its own.
    fn perched(&self, p: &mut Perch, (s, home): (&Singer, usize), r: &Ring, (here, stream): (Vec3, &mut Stream)) {
        let gone = p.at.is_some_and(|at| (at - here).length() > LEFT * s.far.1);
        let again = p.at.is_none() && p.from.is_none_or(|f| (f - here).length() > TRIED * s.far.1);
        if !gone && !again {
            return;
        }
        let a = stream.share() as f32 * std::f32::consts::TAU;
        let d = stream.between(f64::from(s.far.0), f64::from(s.far.1)) as f32;
        let up = if s.class == Class::Bird { 4.0 + 8.0 * stream.share() as f32 } else { 1.0 };
        let there = r.nearest(a.sin() * d, a.cos() * d);
        // (A place not known yet: looked for again with the next.)
        let known = there.of != Of::Unknown;
        let its = self.home(there.of) == Some(home) && (home == WHOLE || !matches!(there.water, Water::Sea | Water::Lake));
        *p = Perch { at: (known && its).then(|| here + Vec3::new(a.sin() * d, up, a.cos() * d)), from: known.then_some(here) };
    }
    /// The ear's frame taken anew: each place where it was on the planet.
    pub fn moved(&mut self, to: impl Fn(Vec3) -> Vec3) {
        for p in self.callers.iter_mut().flat_map(|c| &mut c.perches) {
            (p.at, p.from) = (p.at.map(&to), p.from.map(&to));
        }
    }
    /// Who calls in these `dt` s, and from where, in `due`: each kind as often as `lively` has it (its phrases a second), by how many of it are there.
    pub fn calls(&mut self, dt: f32, stream: &mut Stream, lively: impl Fn(&Singer) -> f32, due: &mut Vec<(Singer, Vec3)>) {
        for c in &mut self.callers {
            let (all, there) = (c.count(), c.there().count());
            let per_s = lively(&c.singer) * there as f32 / all as f32;
            if per_s <= 0.0 {
                continue;
            }
            let wait = |stream: &mut Stream| -(1.0 - stream.share()).max(1e-6).ln() / f64::from(per_s);
            let next = c.next.unwrap_or_else(|| wait(stream)) - f64::from(dt);
            if next > 0.0 {
                c.next = Some(next);
                continue;
            }
            c.next = Some(wait(stream));
            let who = (stream.share() * there as f64) as usize;
            due.extend(c.there().nth(who.min(there - 1)).map(|at| (c.singer, at)));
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
