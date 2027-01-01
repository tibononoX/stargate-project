//! How far a world being opened has come, for a loading screen (`ui::loading`; the owner, 2026-12-22: "make the viewport black with a loading
//! screen & progress bar until the scene is fully loaded", "I want that loading screen on the normal game too"): its steps, made aside then
//! round the eye, and where it is (`Flown::loading`, `opening.rs`; `Flown::new_told` at the game's start).
use std::io::Write;
use std::time::Duration;
use web_time::{Instant, SystemTime, UNIX_EPOCH};

use base::jobs::{Pool, Worked};
use world::other_world::Body;
use world::worlds::Which;

/// The steps of a world opened, as a loading screen says them (the owner, 2026-12-22: "more explicit like "Generating maps", "Compiling its
/// shaders""): made aside (its map, its gate's place, its sky and land, its programs), then gone over to, round the eye (its land, its trees,
/// its light read back).
pub const STEPS: [&str; 7] =
    ["Generating its maps", "Placing its gate", "Building its sky and its land", "Compiling its shaders", "Loading the land in view", "Growing its trees", "Measuring its light"];
/// How much of the bar each is: about as long as it takes, its shaders' as if some had changed, for that is when one waits (22 s of 25; there already,
/// they are passed at once).
pub const SHARES: [f64; 7] = [0.08, 0.03, 0.04, 0.45, 0.25, 0.12, 0.03];
/// The same, of a world waited for whole by a run with no window (`Flown::settled`): its trees are grown before its land is waited for.
pub const WHOLE: [&str; 7] = [STEPS[0], STEPS[1], STEPS[2], STEPS[3], STEPS[5], STEPS[4], STEPS[6]];
const WHOLES: [f64; 7] = [SHARES[0], SHARES[1], SHARES[2], SHARES[3], SHARES[5], SHARES[4], SHARES[6]];
/// The first step round the eye.
pub const ROUND: usize = 4;
/// How a beat makes what it lacks: as play does, a little of it, so that no frame waits; behind a loading screen, as much as is ready, all hands at
/// work (`Pool::all_hands`); the same for the view an order waits for (a driven copy's: `Flown::hurry`); or all of it, waited for in the beat (a
/// picture's, `Flown::settled`). In the first three, what stands far off out of a view waited for is left for later: `Flown::one_view`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Haste {
    Played,
    Hidden,
    OneView,
    Whole,
}
impl Haste {
    /// How long a beat may be at what the frame's own thread makes a little of each beat (the grass near, the meadow), `played` as one plays.
    pub fn may_take(self, played: Duration) -> Duration {
        match self {
            Haste::Played => played,
            Haste::Hidden | Haste::OneView => HIDDEN,
            Haste::Whole => Duration::MAX,
        }
    }
}
/// Behind a loading screen: its bar still moves some 30 times a second.
const HIDDEN: Duration = Duration::from_millis(15);
/// How far a world opened has come: which world; the step it is at (`STEPS`, those before it done) and how far into it, 0 to 1, where that is
/// counted (its shaders, its land's pieces, its trees), else 0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loading {
    pub which: Which,
    pub step: usize,
    pub within: f64,
}
/// How far a world has come round the eye, for its loading screen: forward only (the owner, 2026-12-23: "The loading screen is jumping back and forth
/// visually on the land part"). What is waited for goes up as well as down: each piece of land made asks for finer ones.
#[derive(Clone, Copy, Debug)]
pub struct Forward {
    pub step: usize,
    pub within: f64,
    /// For how many beats nothing of its step was waited for.
    clear: u32,
}
/// So many beats without a wait and a step is told as done: between two depths of pieces, its land waits for none for a beat or two.
const CLEAR: u32 = 8;
impl Default for Forward {
    fn default() -> Forward {
        Forward { step: ROUND, within: 0.0, clear: 0 }
    }
}
impl Forward {
    /// A beat: the first step something still waits for (none: nothing does), and of each step round the eye how much is made and how much waits.
    pub fn beat(&mut self, first: Option<usize>, come: impl Fn(usize) -> (usize, usize)) {
        let last = STEPS.len() - 1;
        self.clear = if first.is_none_or(|f| f > self.step) { self.clear + 1 } else { 0 };
        if self.clear > CLEAR && self.step < last {
            *self = Forward { step: first.unwrap_or(last).max(self.step + 1), ..Forward::default() };
        }
        let (made, left) = come(self.step);
        // (Never told as whole while its step is in hand.)
        self.within = self.within.max((made as f64 / (made + left).max(1) as f64).min(0.99));
        if first.is_none() && self.step == last {
            self.within = 1.0;
        }
    }
}
/// The world's name, as the loading screen says it before its system is made: a gate's its own, a planet by its star, a moon by its planet.
pub(crate) fn called(w: Which) -> String {
    match w.body {
        Body::Gate => rules::names::gate_world(w.seed),
        Body::Planet(k) => format!("{} {}", rules::names::star_of(w.seed), k + 1),
        Body::Moon(m) => format!("A moon of {} {}", rules::names::star_of(w.seed), m.planet + 1),
    }
}
/// As the loading screen says it (`ui::loading`).
pub fn shown(l: Loading) -> ui::loading::Opening {
    ui::loading::Opening { name: called(l.which), steps: &STEPS, shares: &SHARES, step: l.step, within: l.within }
}
/// The same, by the steps of a world waited for whole (`WHOLE`).
pub fn shown_whole(l: Loading) -> ui::loading::Opening {
    ui::loading::Opening { steps: &WHOLE, shares: &WHOLES, ..shown(l) }
}

/// A load told part by part, each from when to when since the first of them began: the game's start, from its first line to all of it in round
/// the eye. What the frame's own thread did in its beats meanwhile, and how much of the jobs' threads were at work, with them.
#[derive(Default)]
pub struct Load {
    parts: Vec<(&'static str, Instant, Instant)>,
    beats: Vec<(&'static str, Duration)>,
    n: usize,
    /// The step it was at, and since when.
    step: Option<(usize, Instant)>,
    /// The jobs' threads: how many, how long they had worked at its start and at its last beat.
    threads: usize,
    worked: [Duration; 2],
    /// Their jobs' times by where they were asked, since the game's start.
    pub jobs: Vec<Worked>,
    kept: bool,
}
/// A start's line in the file that scripts/turn.mjs names (`STARGATE_LOADED`), kept with the turn it is in: when it was over, how long it loaded, how much of
/// that its shaders were waited for, ms.
fn line(at: Duration, took: Duration, shaders: Duration) -> String {
    format!("{{\"at\":{},\"took\":{},\"shaders\":{}}}\n", at.as_millis(), took.as_millis(), shaders.as_millis())
}
impl Load {
    pub fn new(pool: &Pool) -> Load {
        Load { threads: pool.at_work(), worked: [pool.worked(); 2], ..Load::default() }
    }
    /// A part that ends now.
    pub fn part(&mut self, name: &'static str, began: Instant) {
        self.parts.push((name, began, Instant::now()));
    }
    /// What came before the first of them, since `began`.
    pub fn before(&mut self, name: &'static str, began: Instant) {
        if let Some(first) = self.parts.iter().map(|p| p.1).min() {
            self.parts.push((name, began, first));
        }
    }
    /// The step it is at (`STEPS`), told again and again: the one before it a part, from when it was first told.
    pub fn at(&mut self, step: usize) {
        if self.step.is_some_and(|(s, _)| s == step) {
            return;
        }
        if let Some((s, began)) = self.step.replace((step, Instant::now())) {
            self.part(STEPS[s], began);
        }
    }
    /// Its last step made aside ended.
    pub fn aside(&mut self) {
        if let Some((s, began)) = self.step.take() {
            self.part(STEPS[s], began);
        }
    }
    /// All of it in round the eye, for the first time: kept with the turn it is in; out of one, nothing.
    pub fn over(&mut self) {
        let (was, first, to) = (std::mem::replace(&mut self.kept, true), self.parts.iter().map(|p| p.1).min(), std::env::var_os("STARGATE_LOADED"));
        if let (false, Some(first), Some(to)) = (was, first, to) {
            let line = line(SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default(), first.elapsed(), self.shaders());
            // (Whether it could be written changes nothing for who plays.)
            let _ = std::fs::OpenOptions::new().create(true).append(true).open(to).and_then(|mut f| f.write_all(line.as_bytes()));
        }
    }
    fn shaders(&self) -> Duration {
        self.parts.iter().filter(|p| p.0 == STEPS[3]).map(|p| p.2 - p.1).sum()
    }
    /// Something still waited for in this beat: from the first beat it was to the last.
    pub fn waits(&mut self, name: &'static str) {
        let now = Instant::now();
        match self.parts.iter_mut().find(|p| p.0 == name) {
            Some(p) => p.2 = now,
            None => self.parts.push((name, now, now)),
        }
    }
    /// A beat's parts, as the frame's thread did them.
    pub fn beat(&mut self, parts: &[(&'static &'static str, Instant, Duration)], pool: &Pool) {
        self.n += 1;
        self.worked[1] = pool.worked();
        self.jobs = pool.worked_by();
        for (name, _, took) in parts {
            match self.beats.iter_mut().find(|b| b.0 == **name) {
                Some(b) => b.1 += *took,
                None => self.beats.push((name, *took)),
            }
        }
    }
    /// Its parts, in the order they began, s from the first one's: name, from, to.
    pub fn parts(&self) -> Vec<(&'static str, f64, f64)> {
        let Some(first) = self.parts.iter().map(|p| p.1).min() else { return Vec::new() };
        let of = |t: Instant| (t - first).as_secs_f64();
        let mut all: Vec<_> = self.parts.iter().map(|p| (p.0, of(p.1), of(p.2))).collect();
        all.sort_by(|a, b| a.1.total_cmp(&b.1));
        all
    }
    pub fn told(&self) -> String {
        let parts = self.parts();
        let whole = parts.iter().map(|p| p.2).fold(0.0, f64::max);
        let (jobs, most) = ((self.worked[1] - self.worked[0]).as_secs_f64(), whole * self.threads as f64);
        let mut text = format!("the load: {whole:.2} s, {} beats; the jobs' {} threads worked {jobs:.1} s of {most:.1}", self.n, self.threads);
        for (name, from, to) in &parts {
            text += &format!("\n  {from:>6.2} to {to:>6.2} s  {:>6.2}  {name}", to - from);
        }
        let mut beats = self.beats.clone();
        beats.sort_by_key(|b| std::cmp::Reverse(b.1));
        text += "\n  the jobs, by where they were asked:";
        for w in self.jobs.iter().filter(|w| w.took.as_millis() >= 50) {
            text +=
                &format!("\n    {:>7.2} s  {:>5} of {:.1} ms  {}:{}", w.took.as_secs_f64(), w.jobs, w.took.as_secs_f64() * 1000.0 / w.jobs as f64, w.place.file(), w.place.line());
        }
        text += "\n  the beats' own thread:";
        for (name, took) in beats.iter().filter(|b| b.1.as_millis() >= 20) {
            text += &format!("\n    {:>7.0} ms  {name}", took.as_secs_f64() * 1000.0);
        }
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_start_says_how_long_it_loaded_and_how_much_of_it_were_its_shaders() {
        let ms = Duration::from_millis;
        assert_eq!(line(ms(9000), ms(2500), ms(1200)), "{\"at\":9000,\"took\":2500,\"shaders\":1200}\n");
        let now = Instant::now();
        let load = Load { parts: vec![(STEPS[0], now, now + ms(300)), (STEPS[3], now + ms(300), now + ms(1000))], ..Load::default() };
        assert_eq!(load.shaders(), ms(700));
    }

    #[test]
    fn a_loading_screen_only_goes_forward() {
        let mut f = Forward::default();
        let (mut before, mut steps) = ((0, 0.0), vec![f.step]);
        // (Its land, each depth asking for a finer one, with a beat or two of nothing between; its trees; its land once more; its light; nothing.)
        let land = [3, 1, 0, 16, 40, 111, 88, 0, 0, 9, 1, 0].map(|left| ((left > 0).then_some(ROUND).or(Some(ROUND + 1)), left));
        let after = [(Some(ROUND + 1), 0); 20].into_iter().chain([(Some(ROUND), 7); 3]).chain([(Some(ROUND + 2), 0); 20]).chain([(None, 0); 20]);
        for (k, (first, left)) in land.into_iter().chain(after).enumerate() {
            f.beat(first, |step| if step == ROUND { (40 * k, left) } else { (k, 40) });
            assert!((f.step, f.within) >= before, "back from {before:?} to {f:?}");
            assert!(f.step > ROUND || k < 12 + CLEAR as usize, "its land done once it is");
            before = (f.step, f.within);
            steps.push(f.step);
        }
        assert!((SHARES.iter().sum::<f64>() - 1.0).abs() < 1e-9, "its steps are the whole bar");
        // (Waited for whole, by a run with no window: the same steps, each as long, in the order they are gone through.)
        for (step, share) in WHOLE.iter().zip(WHOLES) {
            assert_eq!(STEPS.iter().zip(SHARES).find(|s| s.0 == step).map(|s| s.1), Some(share), "{step}");
        }
        steps.dedup();
        assert_eq!((steps, f.within), (vec![ROUND, ROUND + 1, ROUND + 2], 1.0), "each step in its turn, to the end");
    }
}
