//! What is put in the tuner's own place besides its land: one of the plain things that may hide a sound, with water running behind it; one who sings from a place of
//! its own. So that what hides is judged by walking past a thing with a steady sound behind it, and a night's bird without waiting for one
//! (docs/ascended-editor-plan/10-the-audio-tuner.md, "With Game - Sound"). The gate and the jumper of "Also" stand there too, and may hide as well.
use base::glam::Vec3;
use desk::between::{DHD, hull_of};
use forms::gate::layout::RADIUS;
use sim::craft::Craft;
use sim::horizon::told::HORIZON_RADIUS;
use sound::calls::SongKind;
use sound::flowing::{Flowing, Voice, nature};
use sound::hides::Thing;
use sound::made::Gen;
use sound::place::{Around, Met, Trees};
use sound::score::{Hearing, Ticket};

use super::look::Look;
use super::places::{GATE, JUMPER};

/// What may stand before the ear, by name.
pub const BETWEEN: [&str; 6] = ["An open gate", "A gate at rest", "A jumper", "A great boulder", "A small boulder", "A DHD"];
/// How far north of the place's middle it stands, m; the DHD, which hides nothing from so far, nearer.
const FAR: f32 = 5.0;
const NEAR: f32 = 2.0;
/// The water that runs behind it, m north of the middle and over the ground; dB over its row's level.
const SPRING: ([f64; 2], f64, f32) = ([0.0, 15.0], 0.6, 6.0);
/// How far to each side one walks past it, m.
pub const PAST: f32 = 10.0;
/// How high a gate's middle is over its ground, m.
pub const HIGH: f64 = 2.9;

/// One who sings from a place of its own: what, its pitch, Hz; where, m east and north of the middle and over the ground; how often, s; dB over its row's level.
/// Whether each time it is the same phrase, so that nothing but its way changes.
pub struct Sings {
    pub name: &'static str,
    kind: SongKind,
    pitch: f32,
    at: ([f64; 2], f64),
    every: f64,
    db: f32,
    same: bool,
}
pub const SINGERS: [Sings; 3] = [
    Sings { name: "A bird 90 m off", kind: SongKind::Whistle, pitch: 2700.0, at: ([30.0, 85.0], 7.0), every: 3.2, db: 6.0, same: true },
    Sings { name: "An owl", kind: SongKind::Hoot, pitch: 420.0, at: ([18.0, 30.0], 8.0), every: 9.0, db: 3.0, same: false },
    Sings { name: "A nightjar", kind: SongKind::Churr, pitch: 1050.0, at: ([18.0, 30.0], 8.0), every: 9.0, db: 3.0, same: false },
];

/// One of `BETWEEN` where it stands, m east, up and north of the place's middle on its ground.
fn thing(k: usize) -> Thing {
    let at = |up: f32, north: f32| Vec3::new(0.0, up, north);
    let ways = [Vec3::X, Vec3::Y, Vec3::Z];
    let gate = |hole: f64| Thing::Hoop(at(HIGH as f32, FAR), Vec3::Z, RADIUS as f32, hole as f32);
    let hull = hull_of(Craft::Jumper);
    match k {
        0 => gate(0.0),
        1 => gate(HORIZON_RADIUS),
        // (Its long side across.)
        2 => Thing::Box(at(hull.y, FAR), ways, Vec3::new(hull.z, hull.y, hull.x)),
        3 => Thing::Ball(at(1.0, FAR), 1.8),
        4 => Thing::Ball(at(0.5, FAR), 0.8),
        _ => Thing::Box(at(DHD.y, NEAR), ways, DHD),
    }
}
/// All that was put in the place, from its middle: what stands before the ear, the open gate and the jumper of "Also". A gate the place has of its own is its to
/// tell, as is all else that stands there.
pub fn all(l: &Look, gated: bool) -> [Option<Thing>; 3] {
    let at = |[east, north]: [f64; 2], up: f32| Vec3::new(east as f32, up, north as f32);
    let hull = hull_of(Craft::Jumper);
    [
        l.between.filter(|_| l.cover.is_some()).map(thing),
        (l.gate && !gated).then(|| Thing::Hoop(at(GATE, HIGH as f32), Vec3::Z, RADIUS as f32, 0.0)),
        l.jumper.then(|| Thing::Box(at(JUMPER, hull.y), [Vec3::X, Vec3::Y, Vec3::Z], hull)),
    ]
}

/// What is round the ear, and what was put there: `things` from the ear.
pub struct With<'a> {
    pub around: &'a dyn Around,
    pub things: [Option<Thing>; 3],
}
impl Around for With<'_> {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met> {
        self.around.ray(from, dir, far)
    }
    fn ground(&self, east: f32, north: f32) -> Option<f32> {
        self.around.ground(east, north)
    }
    fn tree(&self, at: [f32; 2], within: f32) -> Trees {
        self.around.tree(at, within)
    }
    fn things(&self, each: &mut dyn FnMut(Thing)) {
        self.around.things(each);
        self.things.into_iter().flatten().for_each(each);
    }
}

/// What of it sounds, to one hearing: kept going from beat to beat.
#[derive(Default)]
pub struct Sounding {
    spring: Option<Ticket>,
    /// Who sings, s to its next phrase, how many it has sung, the last.
    bird: Option<(usize, f64, u32, Ticket)>,
}
impl Sounding {
    pub fn ends(&mut self, h: &mut Hearing) {
        for t in [self.spring.take(), self.bird.take().map(|b| b.3)].into_iter().flatten() {
            h.stop(t);
        }
    }
    /// A beat of `dt` s; `by`: a place of the chart's, from the middle and over the ground.
    pub fn beat(&mut self, h: &mut Hearing, dt: f64, by: &dyn Fn([f64; 2], f64) -> [f64; 3], l: &Look) {
        let runs = l.cover.is_some() && l.between.is_some();
        match self.spring.filter(|t| h.playing(*t)) {
            None if runs => {
                let (at, up, db) = SPRING;
                let water = Flowing::new((Voice::Brook, nature(Voice::Brook)), 5, 0.3, 0.0, sound::RATE);
                self.spring = Some(h.play("bank", Some(by(at, up)), db, Gen::Flowing(water), true));
            }
            Some(t) if !runs => {
                h.stop(t);
                self.spring = None;
            }
            _ => {}
        }
        let sings = l.sings.filter(|_| l.cover.is_some());
        if self.bird.map(|b| b.0) != sings {
            self.bird.iter().for_each(|b| h.stop(b.3));
            self.bird = sings.map(|k| (k, 0.0, 0, Ticket::default()));
        }
        let Some((k, next, sung, last)) = &mut self.bird else { return };
        *next -= dt;
        if *next <= 0.0 {
            let s = &SINGERS[*k];
            *next += s.every;
            if *sung == 0 || !h.playing(*last) {
                *sung += 1;
                *last = h.sings((s.kind, s.pitch, if s.same { 7 } else { *sung }), by(s.at.0, s.at.1), s.db);
            }
        }
    }
}
