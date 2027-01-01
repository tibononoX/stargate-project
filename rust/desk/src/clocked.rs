//! A run's two clocks. The world's moment (`When::time`, `sim::clock`): the real one, the same for every player, whatever world is gone to and however
//! long a load took; another pace or a moment picked for who works on the game alone. And what is played (`When::played`): the gate's machine, its
//! horizon and its sounds, the gusts in the grass, a real second a second whatever the worlds' clock does.
use web_time::{SystemTime, UNIX_EPOCH};

pub use sim::clock::Pace;
use sim::clock::day_ms;
use world::moment::{Over, When};
use world::worlds::Body;

use crate::flown::Flown;
use crate::start::From;

/// The computer's clock, ms since 1970.
pub fn now_ms() -> f64 {
    SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0)
}

/// The clocks a run starts with, over a gate whose day is so.
pub(crate) fn starts(from: &From, day: &rules::environment::Day) -> (When, Pace) {
    let time = from.time(day);
    let pace = from.pace();
    // (Told a moment, what is played begins at it too, so that a picture of it is the same each time.)
    let played = if pace == Pace::Live { now_ms() } else { time };
    (When { time, played, since: 0.0, forced: from.weather() }, pace)
}

/// A world's hour told by its sky, as seen from far over it: where its sun is there, which way its land lies in the system's ways.
fn hour_told(over: &mut Over, when: &When) {
    let (up, y) = ([0.0, 1.0, 0.0], 10.0 * over.radius());
    let eye = world::sky::Eye { up, frame: over.under.chart.frame(up), y, high: y, aloft: Some(1.0) };
    over.light.sky.at(when.time, when.forced, &eye, &mut over.light.hour);
}
/// An hour asked for over another body of the gate's system: its day is its sun's there, not one counted from the epoch as a gate's is, and the moment is put
/// right by as much as its clock is off (ticket 2: 12 h asked for on a moon showed 18.72, its land in the dark). Then, asked or not, how its land is turned
/// and where its sky's bodies are, told before the first beat: a free eye or a ship out in space is carried by them, and with none was put at the world's middle.
pub(crate) fn at_hour(over: &mut Over, when: &mut When, hour: Option<f64>) {
    let (body, day) = (over.place().mapped.facts.which.body, over.place().gate.env.day);
    if let Some(hour) = hour.filter(|_| body != Body::Gate && day.locked.is_none()) {
        // (Its year goes on meanwhile: a few times over it is right to the second.)
        for _ in 0..4 {
            hour_told(over, when);
            let off = (hour - over.light.hour.heavens.hour + 12.0).rem_euclid(24.0) - 12.0;
            when.time += off / 24.0 * day_ms(day.minutes);
        }
    }
    over.light.sky.turned(when.time, &mut over.light.hour);
}

/// Both, and the eye's, `s` seconds on, the world's day lasting `day` ms: the clocks held, a loading screen over all.
fn goes_on(s: f64, (pace, day): (Pace, f64), (held, hidden): (bool, bool), when: &mut When) {
    // (Held while a picture is waited for too, `settled`: a second a beat, it was hours later by the time all was in, and the more the longer that took,
    // till 2026-12-23. The real moment is then read again at the next beat.)
    if !held {
        when.time = pace.on(when.time, s * 1000.0, (day, now_ms()));
        when.played += s * 1000.0;
    }
    // (Behind a loading screen a second a beat, for the eye, its waves and its lights alone: so quick a load is over before an eye is used to the night,
    // which then came up from black for three seconds.)
    when.since = if hidden { s.max(1.0) } else { s };
}

impl Flown {
    /// A beat's: `s` seconds on.
    pub(crate) fn clocks_on(&mut self, s: f64) {
        let day = day_ms(self.over.place().gate.env.day.minutes);
        goes_on(s, (self.pace, day), (self.still || self.whole, self.settles()), &mut self.when);
    }
    /// So many hours of its clock later (for who works on the game); from there as life goes, if it showed the real moment.
    pub fn later(&mut self, hours: f64) {
        self.when.time += hours / 24.0 * day_ms(self.over.place().gate.env.day.minutes);
        if self.pace == Pace::Live {
            self.pace = Pace::Times(1.0);
        }
    }
    /// So many seconds of play later, whether it is held or not (a copy driven by orders).
    pub(crate) fn seconds_on(&mut self, s: f64) {
        self.when.time += s * 1000.0 * sim::clock::REAL;
    }
    /// Its clock at another pace, or back at the real moment (for who works on the game): no longer held by `--now`.
    pub fn paced(&mut self, pace: Pace) {
        (self.pace, self.still) = (pace, false);
    }
    /// All of it stopped for a picture; `alike`: what is played (the wind) at a moment that is the same each time. How it went (`goes_again`).
    pub(crate) fn stops(&mut self, alike: bool) -> (Pace, bool, Option<f64>) {
        const ALIKE: f64 = 1.765e12;
        let was = (self.pace, self.still, alike.then_some(self.when.played));
        self.still = true;
        if alike {
            self.when.played = ALIKE;
        }
        was
    }
    pub(crate) fn goes_again(&mut self, (pace, still, played): (Pace, bool, Option<f64>)) {
        (self.pace, self.still) = (pace, still);
        self.when.played = played.unwrap_or(self.when.played);
    }
    /// How its clock goes on.
    pub fn pace(&self) -> Pace {
        if self.still { Pace::Times(0.0) } else { self.pace }
    }
    /// Whether it stands still: by `--now`, or put so in the developer's panel.
    pub(crate) fn clock_held(&self) -> bool {
        self.pace() == Pace::Times(0.0)
    }
    /// Put at a moment, both clocks, going on as life does (`--views`).
    pub(crate) fn put_at(&mut self, time: f64) {
        (self.when.time, self.when.played) = (time, time);
        if self.pace == Pace::Live {
            self.pace = Pace::Times(1.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::clock::real_moment;

    fn when(time: f64) -> When {
        When { time, played: time, since: 0.0, forced: None }
    }
    /// However long a wait held it, on whatever world after: the real moment again; what is played goes on from where it was.
    #[test]
    fn the_real_moment_is_come_back_to_after_a_wait() {
        let (mut w, day) = (when(1000.0), day_ms(40.0));
        goes_on(1.0, (Pace::Live, day), (true, true), &mut w);
        assert_eq!((w.time, w.played, w.since), (1000.0, 1000.0, 1.0), "held");
        goes_on(0.016, (Pace::Live, day_ms(17.0)), (false, false), &mut w);
        assert!((w.time - real_moment(now_ms())).abs() < 100.0 && w.played == 1016.0 && w.since == 0.016);
    }
    /// The gate and the wind go at one pace whatever the worlds' clock does.
    #[test]
    fn what_is_played_goes_by_real_seconds_at_every_pace() {
        for (n, by) in [(0.0, 0.0), (1.0, 1000.0 / 60.0), (60.0, 1000.0)] {
            let mut w = when(5.0e6);
            goes_on(1.0, (Pace::Times(n), day_ms(24.0)), (false, false), &mut w);
            assert!((w.time - 5.0e6 - by).abs() < 1e-6 && w.played == 5.001e6, "{n}x: {w:?}");
        }
    }
    /// A game merely started shows the real moment; an hour asked goes on from there as life does; `--now` with it, the very moment asked, for both.
    #[test]
    fn a_run_starts_at_the_real_moment_unless_told_another() {
        let day = rules::solar::earth_environment().day;
        let of = |from: From| starts(&from, &day);
        let (w, pace) = of(From::default());
        assert!(pace == Pace::Live && (w.time - real_moment(now_ms())).abs() < 100.0 && (w.played - now_ms()).abs() < 1000.0);
        let (w, pace) = of(From { hour: Some(14.0), ..From::default() });
        let ms = day_ms(day.minutes);
        assert!(pace == Pace::Times(1.0) && w.played == w.time && (((w.time / ms + day.offset).rem_euclid(1.0)) * 24.0 - 14.0).abs() < 1e-6);
        let (w, _) = of(From { now: Some(1.765e12), ..From::default() });
        assert_eq!((w.time, w.played), (1.765e12, 1.765e12));
        assert_eq!(of(From { pace: Some(60.0), ..From::default() }).1, Pace::Times(60.0));
        let (w, pace) = of(From { kept: Some(7.0e10), pace: Some(10.0), ..From::default() });
        assert_eq!((w.time, pace), (7.0e10, Pace::Times(10.0)), "a run resumed");
    }
}
