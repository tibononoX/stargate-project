//! How a trip goes on (today's `Trip.step` and what it stands on): how long is left of its way, the stars that close in and when, the eye turned
//! after the tube.
use super::rings::{Along, Sway, ahead_of};
use super::slit::{BENDS, SLIT};
use super::tunnel::{V3, cross, dot, least, less, most, place_along, scaled, smooth, unit};
use super::{ARRIVAL, ENTRY, FOLLOWED, FOLLOWS, HOLDS, LEANS, LOOKS, MOUTH, STARS_PACE, STRETCHES, Trip};
use base::sums::{exp, length};
use std::f64::consts::PI;

impl Trip {
    pub(super) fn place(&self) -> Along {
        Along { u: self.along, left: most(0.5, self.left * self.widens()), gone: self.gone, straight: self.straight() }
    }
    pub(super) fn sway(&self) -> Sway {
        Sway { far: self.p.sway_far, long: self.p.sway_long }
    }
    pub(super) fn tube_ahead(&self) -> V3 {
        ahead_of(&self.tunnel, self.place(), self.sway(), self.seed, LOOKS)
    }
    /// The eye turned a little after where the tube goes, leaning into the bend as a flier does: the more the faster it turns.
    pub(super) fn look(&mut self, dt: f64) {
        let was = self.ahead;
        let to = unit(self.tube_ahead());
        self.ahead = unit(less(to, scaled(less(to, self.ahead), exp(-dt / self.p.turns))));
        self.up = unit(less(self.up, scaled(self.ahead, dot(self.up, self.ahead))));
        if dt <= 0.0 || self.calm {
            return;
        }
        let turning = dot(less(self.ahead, was), cross(self.ahead, self.up)) / dt;
        let all = (self.p.leans * PI) / 180.0;
        let leans = all * most(-1.25, least(1.25, turning / (self.p.speed / self.p.tightest)));
        self.lean += (leans - self.lean) * (1.0 - exp(-dt / LEANS));
    }

    /// When all turns white at the end, the trip's time, as soon as the world is there (none till then): followed ahead as the steps will take
    /// it, the end caught up with as they catch it up.
    pub fn white_from(&self) -> Option<f64> {
        if self.white_at.is_some() || self.ready_at.is_none() {
            return self.white_at;
        }
        let speed = self.p.speed;
        let (to, span) = (self.arrives(), self.wider());
        let (mut time, mut left) = (self.time, self.left);
        let mut k = 0.0;
        while k < FOLLOWS / FOLLOWED {
            k += 1.0;
            time += FOLLOWED;
            if time < ENTRY.turns_from {
                continue;
            }
            let widens = self.widens_at(time);
            left = most(0.0, left - (speed * FOLLOWED) / widens + (speed * self.gone_in(time, to, span) - left) * (1.0 - exp(-FOLLOWED / STRETCHES[1])));
            if left * widens < ARRIVAL.at {
                return Some(time);
            }
        }
        Some(to - ARRIVAL.at / speed)
    }
    /// How far to a side the tunnel goes off ahead, as one sees it: -1 to 1, the view's right (the eye's as last viewed).
    pub fn leans(&self) -> f64 {
        dot(unit(ahead_of(&self.tunnel, self.place(), self.sway(), self.seed, 2.0 * LOOKS)), [0, 1, 2].map(|j| f64::from(self.eye[j])))
    }
    /// How much of its end is seen straight from the eye: none once the tube's wall, at its farthest aside of the way there, hides its middle.
    pub(super) fn seen(&self) -> f64 {
        let (place, sway) = (self.place(), self.sway());
        let far = place.left;
        let end = unit(ahead_of(&self.tunnel, place, sway, self.seed, far));
        let mut aside = 0.0;
        for k in 1..12 {
            let at = ahead_of(&self.tunnel, place, sway, self.seed, (far * f64::from(k)) / 12.0);
            aside = most(aside, length(less(at, scaled(end, dot(at, end)))));
        }
        1.0 - smooth(0.45, 1.15, aside)
    }

    /// From the first star to the bands' time being over, s.
    fn passage(&self) -> f64 {
        SLIT.bands / self.params.slit_pace + self.params.bands_last
    }
    /// Whether no stars are to close in, as far as is known: none ever, or those that came are not sure to come again.
    fn none(&self) -> bool {
        !self.comes && self.times > 0
    }
    /// How long since the first of the stars closing in, s at the show's pace (below 0: before it; none: none sure to come).
    pub(super) fn since(&self) -> Option<f64> {
        self.slit.filter(|_| self.comes).map(|slit| (self.time - slit) * self.params.slit_pace)
    }
    /// Nobody arrives before they are through: the first time, or once they are sure to come.
    fn slit_done(&self) -> f64 {
        match self.slit {
            Some(slit) if !self.none() && self.closes.is_none() => slit + SLIT.ends / self.params.slit_pace,
            _ => 0.0,
        }
    }
    /// The first time they come so as to lead to the end, as in the show, if it is near enough; never sooner than asked.
    pub(super) fn first_slit(&self) -> f64 {
        let at = self.params.slit_at;
        least(most(most(at, ENTRY.turns_to + 1.0), self.ending() - self.passage()), most(at, MOUTH.late))
    }
    /// How far the tube has closed round one again after them, 0 to 1.
    pub(super) fn closed(&self) -> f64 {
        self.closes.map_or(0.0, |closes| smooth(0.0, MOUTH.closes, self.time - closes))
    }
    /// How straight the way is drawn ahead now, 0 to 1: from the first star till the bands stand above and below, then less and less.
    pub(super) fn straight(&self) -> f64 {
        if self.p.straight <= 0.0 {
            return 0.0;
        }
        self.since().map_or(0.0, |since| self.p.straight * smooth(-1.6, 0.4, since) * (1.0 - smooth(BENDS[0], BENDS[1], since)))
    }
    /// How many times wider the way's bends are drawn now (1: their own width): round the stars and the bands; still the way's own.
    pub(super) fn widens(&self) -> f64 {
        self.widens_at(self.time)
    }
    /// So at `time`, as far as is known now.
    fn widens_at(&self, time: f64) -> f64 {
        let Some(slit) = self.slit.filter(|_| !self.none()) else { return 1.0 };
        let into = smooth(-1.2, 0.8, time - slit);
        let out = self.closes.map_or(0.0, |closes| smooth(0.0, 1.4 * MOUTH.closes, time - closes));
        1.0 + (self.params.bands_bends - 1.0) * into * (1.0 - out)
    }
    /// While their bends are so: from the moment they widen till the tube is round again, or the end, s (as far as is known).
    pub(super) fn wider(&self) -> Option<[f64; 2]> {
        let slit = self.slit.filter(|_| !self.none())?;
        let over = slit + self.passage();
        let end = self.closes.unwrap_or_else(|| if self.ending() - over > MOUTH.stays { over } else { f64::INFINITY });
        Some([slit - 0.2, end + 0.7 * MOUTH.closes])
    }
    /// How much of the tube goes by between those two moments, s at its own pace: less of it while its bends are wider (`span`).
    pub(super) fn gone_in(&self, from: f64, to: f64, span: Option<[f64; 2]>) -> f64 {
        let all = most(0.0, to - from);
        let Some(span) = span else { return all };
        let overlap = most(0.0, least(to, span[1]) - most(from, span[0]));
        all - (1.0 - 1.0 / self.params.bands_bends) * overlap
    }
    /// On with the stars that close in: when the first come, whether the next do, when the tube closes again, when they come again.
    fn slit_on(&mut self) {
        let Some(mut slit) = self.slit else { return };
        let (pace, again) = (self.params.slit_pace, self.params.slit_again);
        if !self.comes {
            if self.times == 0 {
                slit = self.first_slit();
                self.slit = Some(slit);
            }
            if self.time < slit - MOUTH.comes {
                return;
            }
            // (Again only while there is time for all of it: never to hold up one's arrival. The first always come.)
            if self.times == 0 || (self.ready_at.is_none() && self.arrives() - self.time > MOUTH.comes + SLIT.ends / pace) {
                self.comes = true;
            } else {
                self.slit = Some(slit + 1.0);
            }
        } else if let Some(closes) = self.closes {
            if self.time > closes + MOUTH.closes {
                self.slit = Some(self.time + most(MOUTH.comes + 1.0, again));
                (self.comes, self.closes) = (false, None);
                self.times += 1;
            }
        } else {
            // (The end soon: the bands stay, the light at the end between them. Waited for too long: the tunnel again.)
            let over = slit + self.passage();
            if self.time > over && (self.arrives() - self.time > MOUTH.stays || (self.ready_at.is_none() && self.time > over + MOUTH.stays)) {
                self.closes = Some(self.time);
            }
        }
    }
    /// When one should arrive, as far as is known, they apart: once the way is gone all along, every turn of it made, and the world there.
    fn ending(&self) -> f64 {
        let bends = if self.slit.is_none() { 0.0 } else { (1.0 - 1.0 / self.params.bands_bends) * (self.passage() + 1.0) };
        let soonest = most(ENTRY.turns_to + self.params.least, ENTRY.turns_from + self.needs + bends);
        match self.ready_at {
            Some(ready) => most(soonest, ready + ARRIVAL.comes),
            None => most(most(soonest, self.due + ARRIVAL.comes), self.time + HOLDS),
        }
    }
    pub(super) fn arrives(&self) -> f64 {
        most(self.ending(), self.slit_done())
    }

    /// On by `dt` seconds.
    pub fn step(&mut self, dt: f64) {
        let speed = self.p.speed;
        self.time += dt;
        self.gone += speed * dt;
        self.slit_on();
        let here = place_along(&self.tunnel, self.along);
        for j in 0..3 {
            self.goes[j] = here[3 + j] as f32;
            self.travelled[j] = (f64::from(self.travelled[j]) + here[3 + j] * speed * STARS_PACE * dt) as f32;
        }
        self.look(dt);
        if self.white_at.is_some() || self.time < ENTRY.turns_from {
            return;
        }
        let widens = self.widens();
        let should = speed * self.gone_in(self.time, self.arrives(), self.wider());
        let was = self.left;
        let went = (speed * dt) / widens;
        self.left = most(0.0, was - went + (should - was) * (1.0 - exp(-dt / STRETCHES[usize::from(self.ready_at.is_some())])));
        // (So much of the way goes by as it is drawn now.)
        self.along = least(1.0, self.along + (1.0 - self.along) * least(1.0, went / most(1e-3, was)));
        if self.left * widens < ARRIVAL.at && self.ready_at.is_some() {
            self.white_at = Some(self.time);
        }
    }
}
