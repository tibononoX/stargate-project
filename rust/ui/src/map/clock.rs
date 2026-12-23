//! The map's clock: the bodies go round as they do in the game; it follows the scene's moment till it is sped up, slowed, turned back or stopped;
//! Now brings it back: a preview, the world's own moment never moved. Speeds each way from a minute to a hundred years a second, counted in life as
//! the worlds' clock is (`sim::clock`), the fastest cut to the slowest planet going round in some 4 s.
use sim::clock::REAL;

/// Seconds a second, each way.
pub const SPEEDS: [f64; 10] = [60.0, 600.0, 3600.0, 21_600.0, 86_400.0, 864_000.0, 8_640_000.0, 31_557_600.0, 315_576_000.0, 3_155_760_000.0];
const SAID: [&str; 10] = ["1 min", "10 min", "1 h", "6 h", "1 day", "10 days", "100 days", "1 year", "10 years", "100 years"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    /// It follows the scene's moment.
    pub follow: bool,
    /// Its moment, ms of the rules' clock.
    pub t: f64,
    /// 0 life's pace; 1 to 10 faster, by `SPEEDS`; below 0 backwards.
    pub rate: i32,
    pub stopped: bool,
}
impl Default for Clock {
    fn default() -> Clock {
        Clock { follow: true, t: 0.0, rate: 0, stopped: false }
    }
}
/// How many of the speeds it has, for a slowest planet going round in so many s.
pub fn top(slowest: f64) -> i32 {
    (SPEEDS.iter().filter(|s| **s * 4.0 <= slowest).count() as i32).max(1)
}
impl Clock {
    fn speed(&self) -> f64 {
        match self.rate {
            0 => 1.0,
            r if r > 0 => SPEEDS[(r - 1) as usize],
            r => -SPEEDS[(-r - 1) as usize],
        }
    }
    /// A step of so many s: its moment.
    pub fn step(&mut self, now: f64, dt: f64) -> f64 {
        if self.follow {
            self.t = now;
        } else if !self.stopped {
            self.t += self.speed() * REAL * dt * 1000.0;
        }
        self.t
    }
    fn left(&mut self, now: f64) {
        if self.follow {
            (self.follow, self.t) = (false, now);
        }
    }
    pub fn faster(&mut self, now: f64, top: i32) {
        self.left(now);
        self.rate = (self.rate + 1).min(top);
    }
    pub fn slower(&mut self, now: f64, top: i32) {
        self.left(now);
        self.rate = (self.rate - 1).max(-top);
    }
    pub fn stop_or_run(&mut self, now: f64) {
        self.left(now);
        self.stopped = !self.stopped;
    }
    /// Back to the scene's moment.
    pub fn back_to_now(&mut self) {
        *self = Clock::default();
    }
    /// What it reads: its moment, its speed.
    pub fn said(&self, now: f64) -> (String, String) {
        if self.follow {
            return ("The scene's moment".into(), String::new());
        }
        let off = (self.t - now) / 1000.0 / REAL;
        let a = off.abs();
        let span = if a < 120.0 {
            format!("{a:.0} s")
        } else if a < 7200.0 {
            format!("{:.0} min", a / 60.0)
        } else if a < 2.0 * 86_400.0 {
            format!("{:.0} h", a / 3600.0)
        } else if a < 730.0 * 86_400.0 {
            format!("{:.0} days", a / 86_400.0)
        } else {
            format!("{:.0} years", a / 31_557_600.0)
        };
        let when = if a < 1.0 {
            "Now".into()
        } else if off > 0.0 {
            format!("In {span}")
        } else {
            format!("{span} ago")
        };
        let pace = match self.rate {
            _ if self.stopped => "Stopped".into(),
            0 => "1 s a second".into(),
            r if r > 0 => format!("{} a second", SAID[(r - 1) as usize]),
            r => format!("Back {} a second", SAID[(-r - 1) as usize]),
        };
        (when, pace)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_follows_the_scene_till_sped_and_its_fastest_is_cut_to_the_slowest_planet() {
        let mut c = Clock::default();
        assert_eq!(c.step(5000.0, 1.0), 5000.0);
        let t = top(10.0 * 86_400.0 * 4.0);
        assert_eq!(t, 6, "10 days a second goes round a planet of 40 days in 4 s: none faster");
        for _ in 0..9 {
            c.faster(5000.0, t);
        }
        assert_eq!(c.rate, 6);
        assert_eq!(c.step(5000.0, 0.5), 5000.0 + 432_000_000.0 * REAL);
        assert_eq!(c.said(5000.0), ("In 5 days".to_string(), "10 days a second".to_string()));
        for _ in 0..8 {
            c.slower(0.0, t);
        }
        assert_eq!(c.said(0.0).1, "Back 10 min a second", "through the scene's pace, then backwards");
        c.back_to_now();
        assert_eq!(c.said(1.0).0, "The scene's moment");
    }
}
