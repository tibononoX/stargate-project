//! A ship's sound on its way to one (docs/systems/the-jumper-heard.md; the owner, 2026-12-28: "sound needs time to travel, ships fly-by should respect that as well"): what it did this last
//! half minute is kept, and what is heard is the ship as it was when that sound left it. One faster than sound comes in silence: its sound is there all at once, ripped.
use std::collections::VecDeque;

use base::glam::Vec3;

use crate::events::{JumperNow, More};

/// s kept, and how far apart at the least.
const KEPT: f64 = 30.0;
const EACH: f64 = 1.0 / 40.0;
/// m the ship, or the ear, may move from one beat to the next over what it flies: more, it is elsewhere.
const LEAPS: f64 = 60.0;
/// Its pitch as it comes and as it goes is kept between so many times its own.
const PACE: [f32; 2] = [0.35, 2.6];
/// s of its doings gone over at once: it has come faster than its sound.
const AT_ONCE: f64 = 0.25;
/// s from one rip to the next, at the least.
const APART: f64 = 1.5;
/// Under so many times the speed of sound it may break through it anew; so much faster from one telling to the next is no flying.
const AGAIN: f32 = 0.93;
const FLOWN: f32 = 0.4;

/// s since what is heard now left a ship that is at `at` (m, from the ear) and has always gone so (m/s), `on` s ago; none: faster than sound, nothing of it is there yet.
pub fn left(at: Vec3, goes: Vec3, sound: f32, on: f32) -> Option<f32> {
    let (more, half) = (at.length_squared() - (sound * on).powi(2), at.dot(goes) + sound * sound * on);
    let root = half * half + (sound * sound - goes.length_squared()) * more;
    let under = half + root.max(0.0).sqrt();
    (root >= 0.0 && under > 0.0).then(|| on + more / under)
}
/// How many times its own pitch it is heard at, from where it was, going so.
pub fn pitch(at: Vec3, goes: Vec3, sound: f32) -> f32 {
    (1.0 / (1.0 + at.dot(goes) / (at.length().max(0.1) * sound)).max(1e-3)).clamp(PACE[0], PACE[1])
}
/// Whether a ship breaks through the speed of sound, by what one is told of it each beat.
#[derive(Clone, Copy, Debug, Default)]
pub struct Watched {
    /// How many times the speed of sound it went; whether it is through.
    was: Option<f32>,
    through: bool,
}
impl Watched {
    /// It goes so fast (m/s) in an air whose sound goes so fast (none: no air; come from there, it is through already).
    pub fn told(&mut self, goes: f32, sound: Option<f32>) -> bool {
        let Some(sound) = sound else {
            (self.was, self.through) = (None, true);
            return false;
        };
        let fast = goes / sound;
        let was = self.was.replace(fast);
        let through = fast >= 1.0 || self.through && fast > AGAIN;
        through && !std::mem::replace(&mut self.through, through) && was.is_some_and(|w| fast - w < FLOWN)
    }
}
/// What is heard of it now: as it was then, how many times its own pitch, whether the sky rips.
#[derive(Clone, Copy, Debug)]
pub struct Arrives {
    pub now: JumperNow,
    pub more: More,
    pub pitch: f32,
    pub rips: bool,
}
#[derive(Clone, Debug, Default)]
pub struct Path {
    told: VecDeque<(f64, JumperNow, More)>,
    /// When it last broke through.
    through: Option<f64>,
    /// When what was last heard of it had left it, and where the ear was; whether nothing was; when it last ripped.
    heard: Option<f64>,
    ear: Option<[f64; 3]>,
    silent: bool,
    ripped: Option<f64>,
}
fn off(a: [f64; 3], b: [f64; 3]) -> f64 {
    ((a[0] - b[0]).powi(2) + (a[1] - b[1]).powi(2) + (a[2] - b[2]).powi(2)).sqrt()
}
fn from(ear: [f64; 3], at: [f64; 3]) -> Vec3 {
    Vec3::from(std::array::from_fn::<f32, 3, _>(|k| (at[k] - ear[k]) as f32))
}
fn goes(m: &More) -> Vec3 {
    Vec3::from(m.goes.map(|v| v as f32))
}
impl Path {
    /// What it does now.
    pub fn told(&mut self, now: f64, j: &JumperNow, m: &More, through: bool) {
        if let Some((t, was, before)) = self.told.back() {
            let dt = now - t;
            let flown = f64::from(goes(before).length().max(goes(m).length())) * dt;
            if !(0.0..1.0).contains(&dt) || off(was.at, j.at) > 2.0 * flown + LEAPS {
                self.told.clear();
                self.forget();
            }
        }
        let n = self.told.len();
        if n > 1 && now - self.told[n - 2].0 < EACH {
            self.told.pop_back();
        }
        while self.told.front().is_some_and(|f| now - f.0 > KEPT) {
            self.told.pop_front();
        }
        self.told.push_back((now, *j, *m));
        if through {
            self.through = Some(now);
        }
    }
    /// Not heard so for now: from within, or not at all.
    pub fn forget(&mut self) {
        (self.heard, self.ear, self.silent) = (None, None, false);
    }
    pub fn clear(&mut self) {
        *self = Path::default();
    }
    /// The last moment of it whose sound has come so far as the ear: when, and what it did.
    fn come(&self, ear: [f64; 3], sound: f64, now: f64) -> Option<(f64, JumperNow, More)> {
        let comes = |s: &(f64, JumperNow, More)| s.0 + off(ear, s.1.at) / sound;
        let mut after: Option<&(f64, JumperNow, More)> = None;
        for s in self.told.iter().rev() {
            let at = comes(s);
            if at <= now {
                let Some(a) = after else { return Some(*s) };
                let u = ((now - at) / (comes(a) - at)).clamp(0.0, 1.0);
                let between = |a: [f64; 3], b: [f64; 3]| std::array::from_fn(|k| a[k] + (b[k] - a[k]) * u);
                let near = if u < 0.5 { s } else { a };
                return Some((s.0 + (a.0 - s.0) * u, JumperNow { at: between(s.1.at, a.1.at), ..near.1 }, More { goes: between(s.2.goes, a.2.goes), ..near.2 }));
            }
            after = Some(s);
        }
        // (Before one knew of it, it went as it did then.)
        let (t, j, m) = self.told.front()?;
        let since = left(from(ear, j.at), goes(m), sound as f32, (now - t) as f32)?;
        let back = f64::from(since) - (now - t);
        Some((t - back, JumperNow { at: std::array::from_fn(|k| j.at[k] - m.goes[k] * back), ..*j }, *m))
    }
    /// What is heard of it now by one who stands at `ear`, in an air whose sound goes so fast.
    pub fn arrives(&mut self, ear: [f64; 3], sound: f32, now: f64) -> Option<Arrives> {
        if self.ear.replace(ear).is_some_and(|was| off(was, ear) > LEAPS) {
            (self.heard, self.silent) = (None, false);
        }
        let Some((t, j, more)) = self.come(ear, f64::from(sound), now) else {
            (self.heard, self.silent) = (None, true);
            return None;
        };
        let was = self.heard.replace(t);
        let fast = goes(&more).length() >= sound;
        let at_once = std::mem::take(&mut self.silent) || was.is_some_and(|w| t - w > AT_ONCE);
        let broke = was.is_some_and(|w| self.through.is_some_and(|b| w < b && b <= t));
        let rips = (at_once && fast || broke) && self.ripped.is_none_or(|r| !(0.0..APART).contains(&(now - r)));
        if rips {
            self.ripped = Some(now);
        }
        Some(Arrives { now: j, more, pitch: pitch(from(ear, j.at), goes(&more), sound), rips })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SOUND: f32 = 340.0;
    /// A ship along X, so far off at its nearest, m, where it is at so many s, by its speed then; heard 60 times a second for 20 s: when, how late, how high, whether it rips.
    fn heard(x: &dyn Fn(f64) -> f64, near: f64) -> Vec<(f64, Option<(f64, f32, bool)>)> {
        let mut p = Path::default();
        let mut w = Watched::default();
        (0..1200)
            .map(|k| {
                let t = f64::from(k) / 60.0;
                let speed = (x(t + 0.001) - x(t - 0.001)) / 0.002;
                let j = JumperNow { up: 1.0, aboard: false, at: [x(t), near, 0.0], strain: 0.0, press: 0.0 };
                p.told(t, &j, &More { goes: [speed, 0.0, 0.0], ..More::default() }, w.told(speed as f32, Some(SOUND)));
                let a = p.arrives([0.0; 3], SOUND, t);
                (t, a.map(|a| (t - p.heard.unwrap_or(t), a.pitch, a.rips)))
            })
            .collect()
    }
    fn rips(all: &[(f64, Option<(f64, f32, bool)>)]) -> Vec<f64> {
        all.iter().filter(|h| h.1.is_some_and(|h| h.2)).map(|h| h.0).collect()
    }
    /// At its nearest, 1700 m off, at 10 s: heard there at 15.
    #[test]
    fn it_is_heard_where_it_was() {
        let all = heard(&|t| 100.0 * (t - 10.0), 1700.0);
        let (_, there) = all[900];
        let (late, pitch, _) = there.unwrap_or_else(|| panic!("not heard"));
        println!("{late:.3} s late, {pitch:.3} times its pitch");
        assert!((late - 5.0).abs() < 0.02 && (pitch - 1.0).abs() < 0.01);
        assert!(rips(&all).is_empty() && all.iter().all(|h| h.1.is_some()));
        // (Its lateness goes on with no step, from what was before one knew of it too.)
        let late: Vec<f64> = all.iter().filter_map(|h| h.1.map(|h| h.0)).collect();
        assert!(late.windows(2).all(|w| (w[1] - w[0]).abs() < 0.02), "it jumps");
    }
    /// Nothing till its cone is there, then all at once; its sound going away after.
    #[test]
    fn faster_than_sound_it_comes_in_silence() {
        for (speed, near) in [(480.0, 60.0), (400.0, 60.0), (480.0, 900.0)] {
            let all = heard(&|t| speed * (t - 10.0), near);
            let mach = speed / f64::from(SOUND);
            let comes = 10.0 + near * (mach * mach - 1.0).sqrt() / speed;
            let first = all.iter().find(|h| h.1.is_some()).map_or(0.0, |h| h.0);
            println!("{speed} m/s, {near} m off: heard from {first:.2} s, its cone there at {comes:.2}; it rips at {:.2?}", rips(&all));
            assert!((first - comes).abs() < 0.06 && rips(&all) == [first]);
            assert!(all.iter().filter_map(|h| h.1).next_back().is_some_and(|h| h.1 < 0.5), "lower as it goes");
        }
    }
    /// Going away as it breaks through at 5 s, 1000 m off: heard some 3 s after. Breaking through as it comes: one rip, as it goes by.
    #[test]
    fn it_is_heard_to_break_through() {
        let going = |t: f64| 340.0 * (t - 5.0) + 10.0 * (t - 5.0).powi(2) + 1000.0;
        let away = rips(&heard(&going, 100.0));
        println!("going away, it rips at {away:.2?}");
        assert!(away.len() == 1 && (away[0] - 7.95).abs() < 0.1, "{away:?}");
        let coming = rips(&heard(&|t| going(t) - 2200.0, 100.0));
        println!("coming, at {coming:.2?}");
        assert!(coming.len() == 1 && (7.0..9.0).contains(&coming[0]), "{coming:?}");
    }
    #[test]
    fn it_breaks_through_once() {
        let times = |f: &dyn Fn(f32) -> (f32, Option<f32>)| {
            let mut w = Watched::default();
            (0..1200)
                .filter(|k| {
                    let (v, s) = f(*k as f32 / 60.0);
                    w.told(v, s)
                })
                .count()
        };
        assert_eq!(times(&|t| ((200.0 + 40.0 * t).min(480.0), Some(SOUND))), 1);
        assert_eq!(times(&|t| (335.0 + 10.0 * (3.0 * t).sin(), Some(SOUND))), 1, "at the edge of it");
        assert_eq!(times(&|t| (480.0, (t > 9.0).then_some(SOUND))), 0, "come from space");
        assert_eq!(times(&|t| (if t < 2.0 { 0.0 } else { 480.0 }, Some(SOUND))), 0, "set going at once");
    }
}
