//! The night's callers near (`nights`): each a point in its own place, where the land has its kind: insects in what grows, frogs at the fresh water's edge or on
//! wet ground. Only those that have a voice of their own (`own`), as all have in the game: else a chorus is its wide sound only.
use base::glam::Vec3;

use super::{Hearing, How, Ticket, named};
use crate::banks;
use crate::beasts::Beast;
use crate::beds::Ring;
use crate::calls::{Phrase, SongKind};
use crate::covers::CROWDS;
use crate::layers::{Layer, Voice as Named};
use crate::life::{self, ChorusOf, Moment, Singer};
use crate::made::{Drive, Gen};
use crate::nights::{Bird, Caller, Callers, Nature, Voice};
use crate::place::{Around, Trees};
use crate::songs::Song;
use crate::sung::Sung;

/// So many at once at the most, of all kinds.
pub(super) const MOST: usize = 9;
#[derive(Clone, Copy, Debug)]
struct Kept {
    ticket: Ticket,
    of: (Voice, Nature),
    /// Which chorus it is of, which of its kind here.
    crowd: usize,
    which: u32,
    at: Vec3,
    /// Silent until then, s.
    hushed: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Near {
    kept: [Option<Kept>; MOST],
    /// Where the ear was when they were last asked.
    was: Option<Vec3>,
    /// dB each wide chorus is held down beside them, now.
    less: [f32; CROWDS],
}
impl Near {
    /// The ear's frame taken anew.
    pub(super) fn moved(&mut self, to: impl Fn(Vec3) -> Vec3) {
        for k in self.kept.iter_mut().flatten() {
            k.at = to(k.at);
        }
        self.was = self.was.map(&to);
    }
}
/// From higher than so many metres over the ground, none is told from its chorus.
const HIGH: f32 = 25.0;
/// Whoever moves faster than so many m/s is heard coming; how long one stays silent, s: at least, and by chance.
const COMES: f32 = 0.3;
/// m: one who passes higher over it, or lower, does not frighten it.
const OVER: f32 = 25.0;
const SILENT: (f64, f64) = (8.0, 9.0);

impl Hearing {
    /// Asked anew with the ring: those whose land is left behind let go, those missing placed, one of a kind at a time; each told how warm it is, and who comes.
    pub(super) fn call_near(&mut self, around: &dyn Around, m: &Moment, high: f32) {
        let any = self.own.night.iter().any(Option::is_some) && self.air.carries() && !self.air.under_water && high < HIGH;
        let Some(r) = self.ring.filter(|_| any) else {
            self.none_near();
            return;
        };
        let comes = self.nights.was.is_some_and(|w| w.distance(self.here) > COMES * super::RING_EVERY as f32);
        self.nights.was = Some(self.here);
        let rich = 0.5 + 0.5 * self.living.richness;
        let kinds: [Option<(ChorusOf, (Voice, Nature), Callers, usize)>; CROWDS] = std::array::from_fn(|i| {
            let c = self.living.crowd(i)?;
            let v = Voice::of(c.kind)?;
            let of = (v, self.own.calls(v)?);
            let callers = of.1.callers?;
            let thick = r.all().filter(|(_, d)| *d <= callers.near[1] * 1.2).map(|(p, _)| self.living.crowded(i, p)).fold(0.0, f32::max);
            let on = self.fright.lives(c.class, c.active, m) * rich;
            Some((c, of, callers, if on > 0.02 { (callers.many * thick * on.sqrt()).ceil() as usize } else { 0 }))
        });
        for k in 0..MOST {
            let Some(mut one) = self.nights.kept[k].take() else { continue };
            let its = kinds[one.crowd].filter(|(_, of, _, many)| *of == one.of && (one.which as usize) < *many);
            let there = self.slots.iter().any(|s| s.ticket == one.ticket.0 && s.playing.is_some());
            let far = one.at.distance(self.here);
            let Some((c, _, callers, _)) = its.filter(|(_, _, c, _)| there && far < 1.5 * c.near[1]) else {
                self.stop(one.ticket);
                continue;
            };
            // (By how near its foot one comes, however high it sits.)
            let near = one.at - self.here;
            if comes && near.with_y(0.0).length() < callers.hushes && near.y.abs() < OVER {
                one.hushed = self.now + SILENT.0 + SILENT.1 * self.nears.share();
            }
            self.drive(one.ticket, Drive { a: life::pace(c.warmth, m.celsius), b: f32::from(u8::from(self.now < one.hushed)), ..Drive::default() });
            self.nights.kept[k] = Some(one);
        }
        for (i, kind) in kinds.iter().enumerate() {
            let Some((c, of, callers, many)) = kind else { continue };
            for which in 0..*many as u32 {
                let is = |k: &Option<Kept>| k.is_some_and(|k| k.crowd == i && k.which == which);
                if self.nights.kept.iter().any(is) {
                    continue;
                }
                let Some(free) = self.nights.kept.iter().position(Option::is_none) else { return };
                let Some(at) = self.perch(&r, i, of.0, callers, (which, *many)) else { continue };
                let ground = around.ground(at.x, at.z).unwrap_or(-high.max(0.0));
                let over = match of.0 {
                    Voice::BushCricket => 1.5,
                    Voice::Cicada => 5.0,
                    Voice::Grasshopper => 0.3,
                    _ => 0.15,
                };
                // (A cicada is on a tree that stands there, halfway up.)
                let at = match if of.0 == Voice::Cicada { around.tree([at.x, at.z], callers.near[0]) } else { Trees::Untold } {
                    Trees::Tree(foot, tall) => self.here + foot + Vec3::Y * (0.5 * tall),
                    Trees::Untold => self.here + at + Vec3::Y * (ground + over),
                    Trees::Later | Trees::None => continue,
                };
                let row = named(if of.0 == Voice::Frog { "a frog" } else { "an insect" });
                let one = Caller::new(*of, c.call, (c.seed, which), self.now, life::pace(c.warmth, m.celsius));
                let source = Gen::Caller(if self.own.songs { one.real(&self.clips) } else { one });
                let how = How { layer: Layer::sung(c.class), voice: Named::Chorus(c.kind), ..How::of(row, true) };
                let ticket = self.start(row, Some(at), of.0.over(), source, how);
                self.nights.kept[free] = Some(Kept { ticket, of: *of, crowd: i, which, at, hushed: 0.0 });
            }
        }
    }
    /// A place for one of a kind, m east and north of the ear: a few drawn, the first its land has kept. None this time.
    /// Each has its own share of the way round, or of the bank: they stand apart.
    fn perch(&mut self, r: &Ring, crowd: usize, v: Voice, c: &Callers, (which, many): (u32, usize)) -> Option<Vec3> {
        // (A frog's: along the nearest fresh water's edge, a step from it on either side.)
        let bank = if v == Voice::Frog { banks::reach(r).map(|b| b.0).or_else(|| banks::shore(r, false, 2).map(|b| b.0)).filter(|b| b.far < c.near[1]) } else { None };
        for _ in 0..6 {
            let [a, b, d] = [(); 3].map(|()| self.nears.share() as f32);
            let a = (which as f32 + a) / many.max(1) as f32;
            let at = match bank.and_then(|b| b.at[0].zip(b.at[1])) {
                Some((near, next)) => {
                    let along = (next - near).normalize_or(Vec3::X);
                    near + along * (2.0 * a - 1.0) * c.near[1] * 0.6 + near.normalize_or(Vec3::Z) * (2.0 * b - 1.0)
                }
                None => {
                    let far = c.near[0] + (c.near[1] - c.near[0]) * b;
                    Vec3::new((a * std::f32::consts::TAU).sin(), 0.0, (a * std::f32::consts::TAU).cos()) * far
                }
            };
            let its = self.living.crowded(crowd, r.nearest(at.x, at.z));
            if at.length() >= c.near[0] * 0.8 && if bank.is_some() { its > 0.0 || v == Voice::Frog } else { its > 0.05 && d < its * 1.5 } {
                return Some(at);
            }
        }
        None
    }
    /// One bird's phrase from a place on the planet, as the game's sing: its kind, its pitch (Hz), its take. For a tool, which hears one where it wants it.
    pub fn sings(&mut self, (kind, pitch, take): (SongKind, f32, u32), at: [f64; 3], db: f32) -> Ticket {
        let source = self.voiced(kind, pitch, (4, take));
        let at = self.frame.map(|f| f.local(at));
        let how = How { layer: Layer::Birds, voice: Named::Song(kind), ..How::of(named("song"), false) };
        self.start(named("song"), at, db, source, how)
    }
    pub(super) fn none_near(&mut self) {
        for k in 0..MOST {
            if let Some(one) = self.nights.kept[k].take() {
                self.stop(one.ticket);
            }
        }
    }
    /// dB a wide chorus is held down beside those of it that are near: eased, some two seconds.
    pub(super) fn beside(&mut self, crowd: usize, dt: f32) -> f32 {
        let near = self.nights.kept.iter().flatten().find(|k| k.crowd == crowd).and_then(|k| k.of.1.callers).map_or(0.0, |c| c.far);
        self.nights.less[crowd] += (near - self.nights.less[crowd]) * (dt / 1.5).min(1.0);
        self.nights.less[crowd]
    }
    /// A singer's phrase: today's, or a night bird's own.
    pub(super) fn sung(&mut self, s: &Singer, pitch: f32, seed: u32) -> Gen {
        self.voiced(s.kind, pitch, (s.seed, seed))
    }
    /// `bird`: what it always is; `take`: this once.
    fn voiced(&self, kind: SongKind, pitch: f32, (bird, take): (u32, u32)) -> Gen {
        if let Some(real) = Some(()).filter(|()| self.own.songs).and_then(|()| Sung::new(&self.clips, kind, pitch, (bird, take))) {
            return Gen::Sung(real);
        }
        if let Some(of) = Voice::bird(kind).and_then(|v| Some((v, self.own.calls(v)?))) {
            return Gen::Bird(Bird::new(of, pitch, (bird, take)));
        }
        match kind {
            _ if self.own.songs && Song::is(kind) => Gen::Song(Song::new(kind, pitch, (bird, take))),
            _ if self.own.songs && Beast::is(kind) => Gen::Beast(Beast::new(kind, pitch, (bird, take))),
            _ => Gen::Phrase(Phrase::new(kind, pitch, take)),
        }
    }
}
