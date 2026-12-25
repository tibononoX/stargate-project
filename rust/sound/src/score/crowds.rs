//! The wide choruses of what lives there: those of a kind too far to be told from one another, from the sides their land lies on.
use super::{CHORUSES, DRONES, Hearing};
use crate::beds::{self, Ring};
use crate::calls::{Chorus, ChorusKind};
use crate::covers::CROWDS;
use crate::dsp::smooth;
use crate::flock::{Flock, Kinds};
use crate::life::{self, Active, Class, Moment};
use crate::living::HUMS;
use crate::made::{Drive, Drone, DroneKind, Gen};
use crate::mixer::STREAMS;
use crate::strange::Strange;
use crate::swarm::Swarm;
use crate::wings::{FEW, Wings};

/// dB, the birds afar against the hums' row: some 50 dB at the ear at dawn, under those near and over the leaves.
const FLOCK_DB: f32 = -6.0;
/// What makes one of the hums.
#[derive(Clone, Copy)]
enum Of {
    Plain(DroneKind),
    Wings(f32, usize),
    Flock(Kinds),
}

impl Hearing {
    /// Each kind's crowd, as thick as its land has it, as lively as the moment; then what hums, drones and pipes.
    pub(super) fn choruses(&mut self, r: &Ring, m: &Moment, base: f32, dt: f32) {
        let rich = 0.5 + 0.5 * self.living.richness;
        for i in 0..CROWDS {
            let Some(c) = self.living.crowd(i) else {
                self.bed(CHORUSES + i, beds::NONE, 0.0, |_, _| Gen::Silent, [Drive::default(); STREAMS]);
                continue;
            };
            // (Nobody falls silent at once, all together, as a season turns or a line is flown over.)
            let to = self.fright.lives(c.class, c.active, m) * rich;
            let on = self.lively[i].map_or(to, |was| was + (to - was) * (dt / 1.2).min(1.0));
            self.lively[i] = Some(on);
            let (hush, over) = if c.class == Class::Frog { (120.0, 0.0) } else { (150.0, 0.4) };
            let h = beds::over_area(r, |p| self.living.crowded(i, p), hush, over);
            let db = base + self.spl("chorus") + 20.0 * (c.level / 0.07).log10() + 10.0 * on.max(1e-6).log10() - self.beside(i, dt);
            let pace = life::pace(c.warmth, m.celsius);
            // (Those that have a caller of their own have a crowd afar as well.)
            let own = self.own.crowds(c.kind);
            let made = |_, seed| {
                let seed = seed ^ c.seed;
                if own && Strange::is(c.kind) {
                    Gen::Strange(Strange::new(c.kind, c.call, seed))
                } else if own {
                    Gen::Swarm(Swarm::new(c.kind, c.call, seed, crate::RATE))
                } else {
                    Gen::Chorus(Chorus::new(c.call, (c.many as usize).div_ceil(STREAMS).max(1), seed, crate::RATE))
                }
            };
            self.bed(CHORUSES + i, if on > 0.01 { h } else { beds::NONE }, db, made, [Drive { a: pace, ..Drive::default() }; STREAMS]);
        }
        for i in 0..HUMS {
            let Some(d) = self.living.drone(i) else {
                self.bed(DRONES + i, beds::NONE, 0.0, |_, _| Gen::Silent, [Drive::default(); STREAMS]);
                continue;
            };
            // (What makes it, how near it lies, how much of it there is now, dB against its row, what drives it.)
            let w = self.wind.speed;
            let plain = |kind, near, on| (Of::Plain(kind), near, on, 0.0, w);
            let (of, (hush, over), on, more, driven) = match d {
                life::DroneOf::Bees(hz) => {
                    let of = if self.own.crowds(ChorusKind::Crickets) { Of::Wings(hz, FEW) } else { Of::Plain(DroneKind::Bees(hz)) };
                    (of, (30.0, 0.5), self.fright.lives(Class::Insect, Active::Day, m), 0.0, w)
                }
                // (Those of cold lands fly in less warmth than others; a wind keeps them down. A midge is a thin sound.)
                life::DroneOf::Flies(hz) => {
                    let on = self.fright.lives(Class::Insect, Active::Always, &Moment { celsius: m.celsius + 4.0, ..*m });
                    let (many, softer) = if hz > 350.0 { (1, -24.0) } else { (2, -12.0) };
                    (Of::Wings(hz, many), (30.0, 0.5), on * smooth(9.0, 4.0, m.wind), softer, w)
                }
                life::DroneOf::Bladders(p) => plain(DroneKind::Bladders(p), (150.0, 0.5), 1.0),
                life::DroneOf::Pipes(p, q) => plain(DroneKind::Pipes(p, q), (250.0, 0.0), 1.0),
                // (The livelier the hour the more of them sing, none the louder.)
                life::DroneOf::Flock(kinds, active) => {
                    let busy = if self.own.songs { self.fright.lives(Class::Bird, active, m) } else { 0.0 };
                    (Of::Flock(kinds), (150.0, 0.0), if busy > 0.02 { 1.0 } else { 0.0 }, FLOCK_DB, busy)
                }
            };
            let h = beds::over_area(r, |p| self.living.hums(i, p), hush, over);
            let db = base + self.spl("drone") + more + 10.0 * (on * rich).max(1e-6).log10();
            let made = |_, seed| match of {
                Of::Plain(kind) => Gen::Drone(Drone::new(kind, seed, crate::RATE)),
                Of::Wings(hz, many) => Gen::Wings(Wings::new(hz, many, seed)),
                Of::Flock(kinds) => Gen::Flock(Flock::new(kinds, seed, crate::RATE)),
            };
            self.bed(DRONES + i, if on > 0.01 { h } else { beds::NONE }, db, made, [Drive { a: driven, ..Drive::default() }; STREAMS]);
        }
    }
}
