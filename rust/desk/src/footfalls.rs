//! What his body does, kept to be heard (docs/systems/the-body-heard.md): each thing once, however many beats a picture has, and each part of a step as it is
//! seen. His body tells his heel as it lands, but his sole only as his heel leaves again, a third of a second on (today's `u`): half-way to his next step.
//! So a walk had twice the steps his legs made (the owner, 2026-12-24: "not synced with actual footsteps"). Here his sole is told as his toes come down.
use sim::person::body::{Cue, Did, Part};

/// So many of what his body did are kept.
const DID: usize = 32;
/// m over the land that is no longer its own ground.
const RAISED: f64 = 0.12;
/// His sole is down once his toes are so near what they stand on, m.
const DOWN: f64 = 0.01;

/// How far a foot is on its step.
#[derive(Clone, Copy, Debug, Default)]
enum Foot {
    #[default]
    Up,
    /// Its heel is down, as was told; its toes not yet.
    Heel(Did),
    Flat,
}
#[derive(Default)]
pub struct Footfalls {
    last: Vec<(Did, bool)>,
    all: u64,
    feet: [Foot; 2],
}
impl Footfalls {
    /// A beat's. (Two may go by in a picture: what he did in the first is still to be heard.) `soles`: how high each foot's toes are over what they come down
    /// on, m; none: it is in the air. `over`: how high what holds a place is over the land there.
    pub fn keeps(&mut self, did: &[Did], soles: [Option<f64>; 2], over: impl Fn([f64; 3]) -> f64) {
        if self.last.len() > DID {
            self.last.drain(..DID / 2);
        }
        for d in did {
            let foot = &mut self.feet[d.side.min(1)];
            match (d.kind, d.part, *foot) {
                // (Told already, as it came down.)
                (Cue::Step, Some(Part::Ball), Foot::Flat) => continue,
                (Cue::Step, Some(Part::Ball), _) => *foot = Foot::Flat,
                (Cue::Step, ..) => *foot = Foot::Heel(*d),
                _ => {}
            }
            self.told(*d, &over);
        }
        for (side, high) in soles.into_iter().enumerate() {
            match (high, self.feet[side]) {
                (None, _) => self.feet[side] = Foot::Up,
                (Some(high), Foot::Heel(heel)) if high < DOWN => {
                    self.feet[side] = Foot::Flat;
                    self.told(Did { part: Some(Part::Ball), ..heel }, &over);
                }
                _ => {}
            }
        }
    }
    fn told(&mut self, d: Did, over: impl Fn([f64; 3]) -> f64) {
        self.last.push((d, over(d.at) > RAISED));
        self.all += 1;
    }
    /// What he did since he had done so many things, the last few of it, and whether each was on what stands on the land; how many he has done.
    pub fn since(&self, had: u64) -> (&[(Did, bool)], u64) {
        let new = (self.all.saturating_sub(had) as usize).min(self.last.len());
        (&self.last[self.last.len() - new..], self.all)
    }
    /// He stands elsewhere: counted on, or whoever heard him so far would miss the next.
    pub fn anew(&self) -> Footfalls {
        Footfalls { all: self.all, ..Footfalls::default() }
    }
}

#[cfg(test)]
mod tests {
    use sim::beat::BEAT;
    use sim::foot::{Ground, Input, Mover, Pace, STILL, moved};

    use super::*;
    use crate::personed::Personed;

    #[test]
    fn what_he_did_in_two_beats_of_one_picture_is_all_told_and_once() {
        let one = |force: f64| Did { kind: Cue::Gear, at: [0.0; 3], force, side: 0, part: None, seconds: None };
        let mut d = Footfalls::default();
        for k in 0..3 {
            d.keeps(&[one(0.1 * f64::from(k))], [None; 2], |_| if k == 2 { 0.5 } else { 0.0 });
        }
        let told = |since: u64| d.since(since).0.iter().map(|d| (d.0.force, d.1)).collect::<Vec<_>>();
        assert_eq!(told(1), [(0.1, false), (0.2, true)]);
        assert_eq!((told(3).len(), told(0).len(), d.all, d.anew().all), (0, 3, 3, 3));
    }

    /// Walked some 20 m and run as far, turning: a print for each step heard (and for the two feet he stood on as he set off), each within 1 cm (1.5 at a
    /// run, whose boots slide by as much from one beat to the next) of where its boot was last drawn flat on the ground (by its ball: a boot slides a little as it comes down, and that joint rolls on as its heel rises).
    #[test]
    fn a_walk_leaves_a_print_for_each_step() {
        for (name, pace, seconds, near) in [("a walk", Pace::Walk, 14.0, 0.01), ("a run", Pace::Run, 6.0, 0.015)] {
            let earth = |x: f64, _: f64| 0.1 * x;
            let ground = Ground { earth: &earth, solids: &[], blocks: &[] };
            let mut p = Personed::new(sim::person::holds::Figure::Man).expect("the person");
            let mut m = Mover::standing([0.0; 3], 0.0);
            let mut heard = Footfalls::default();
            let (mut steps, mut prints, mut far, mut worst) = (0_usize, 0_usize, 0.0, 0.0_f64);
            // Each foot's ball as it last lay flat, and how many prints were held to one.
            let (mut balls, mut held): ([Option<[f64; 2]>; 2], usize) = ([None; 2], 0);
            for beat in 0..(seconds / BEAT) as usize {
                let turn = 0.4 * (beat as f64 * BEAT);
                let was = [m.x, m.z];
                m = moved(&p.drive(&m), &Input { x: turn.sin(), z: turn.cos(), pace, ..STILL }, &ground, BEAT, 1.0);
                far += base::sums::length([m.x - was[0], m.z - was[1]]);
                p.walk(&m, &ground, BEAT);
                let (had, high) = (heard.all, p.soles(&earth));
                heard.keeps(p.did(), high, |_| 0.0);
                let lands = |d: &Did| d.kind == Cue::Step && (pace != Pace::Walk || d.part == Some(Part::Heel));
                steps += heard.since(had).0.iter().filter(|(d, _)| lands(d)).count();
                for side in 0..2 {
                    balls[side] = p.ball(side).filter(|_| high[side].is_some_and(|h| h < 0.002)).or(balls[side]);
                    if let Some(([x, y, z], heading)) = p.left(side) {
                        prints += 1;
                        assert!((y - earth(x, z)).abs() < 0.03, "{name}: on the ground");
                        if let Some([bx, bz]) = balls[side].take() {
                            let ahead = p.ball_ahead();
                            let off = base::sums::length([x + ahead * heading.sin() - bx, z + ahead * heading.cos() - bz]);
                            if off > near {
                                println!("{name}: print {prints}, beat {beat}: {:.1} cm off", 100.0 * off);
                            }
                            (worst, held) = (worst.max(off), held + 1);
                        }
                    }
                }
            }
            println!("{name}: {far:.1} m, {steps} steps heard, {prints} prints, off their boots by {:.1} cm at most", 100.0 * worst);
            assert!(far > 15.0 && steps > 15 && prints.abs_diff(steps) <= 2, "{name}: {prints} prints of {steps} steps");
            assert!(worst < near && held * 5 > prints * 4, "{name}: {worst}, {held} of {prints} held to their boots");
        }
    }

    /// At each pace, on the level and up a slope: every step heard is one foot coming down, its sole right after its heel, nothing between two feet.
    #[test]
    fn a_walk_has_the_steps_its_legs_make() {
        for (name, much, pace, up) in [
            ("a slow walk", 0.35, Pace::Walk, 0.0),
            ("a walk", 1.0, Pace::Walk, 0.0),
            ("a walk uphill", 1.0, Pace::Walk, 0.25),
            ("a walk downhill", 1.0, Pace::Walk, -0.25),
            ("a run", 1.0, Pace::Run, 0.0),
            ("a sprint", 1.0, Pace::Sprint, 0.0),
        ] {
            let earth = |_: f64, z: f64| up * z;
            let ground = Ground { earth: &earth, solids: &[], blocks: &[] };
            let mut p = Personed::new(sim::person::holds::Figure::Man).expect("the person");
            let mut m = Mover::standing([0.0; 3], 0.0);
            let mut heard = Footfalls::default();
            // Each foot's falls: when it came down, when its sole was heard after it, ms.
            let (mut falls, mut soles, mut strays) = ([Vec::new(), Vec::new()], Vec::new(), 0);
            let mut was = [true; 2];
            for beat in 0..(8.0 / BEAT) as usize {
                m = moved(&p.drive(&m), &Input { z: much, pace, ..STILL }, &ground, BEAT, 1.0);
                p.walk(&m, &ground, BEAT);
                let had = heard.all;
                let high = p.soles(&earth);
                heard.keeps(p.did(), high, |_| 0.0);
                let ms = beat as f64 * BEAT * 1000.0;
                for side in 0..2 {
                    if high[side].is_some() && !was[side] {
                        falls[side].push(ms);
                    }
                    was[side] = high[side].is_some();
                }
                // (Not as he sets off.)
                for (d, _) in heard.since(had).0.iter().filter(|(d, _)| d.kind == Cue::Step && ms > 3000.0) {
                    let after = ms - falls[d.side].last().copied().unwrap_or(0.0);
                    if d.part == Some(Part::Heel) || pace != Pace::Walk { strays += usize::from(after > 0.0) } else { soles.push(after) }
                }
            }
            soles.sort_by(f64::total_cmp);
            let made: usize = falls.iter().map(|f| f.iter().filter(|ms| **ms > 3000.0).count()).sum();
            println!("{name}: {made} steps in 5 s, {strays} heard as no foot came down, soles heard after their heels by {soles:.0?} ms");
            assert!(strays == 0 && made > 5, "{name}: {strays} of {made}");
            assert!(pace != Pace::Walk || soles.len().abs_diff(made) <= 1, "{name}: {} soles of {made} steps", soles.len());
            // (The slowest recorded steps lower their toes for as long as this, whoever walks them.)
            let most = if much < 0.5 { 260.0 } else { 160.0 };
            assert!(soles.iter().all(|ms| (0.0..most).contains(ms)), "{name}: {soles:.0?}");
        }
    }
}
