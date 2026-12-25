//! Where in a trip one is: played, held, slower, looped between two moments, or taken by hand to any of them. A moment is reached by the trip made again
//! and stepped there as the game's frames step it, nothing drawn on the way: a trip goes by its way, its seed and its numbers alone (`sim::trip`).
use sim::trip::{ARRIVAL, ENTRY, Trip};

/// A step of the game's own, s (`desk::tunnelled`): a moment gone to is the one it shows then.
pub const STEP: f64 = 1.0 / 60.0;
/// So long after its end before it starts again, s.
const REST: f64 = 0.6;
/// The shortest piece looped, s.
const PIECE: f64 = 0.1;
/// How fast it is played, of the game's own pace.
pub const PACES: [(&str, f64); 4] = [("As in the game", 1.0), ("Half as fast", 0.5), ("A quarter", 0.25), ("A tenth", 0.1)];

/// A trip gone on by `s`, its world there from `takes` on.
pub fn stepped(trip: &mut Trip, takes: f64, s: f64) {
    let to = trip.time + s;
    while to - trip.time > 1e-6 && !trip.over() {
        if trip.time >= takes {
            trip.ready();
        }
        trip.step(STEP.min(to - trip.time));
    }
}

/// A trip's own moments, s, as they stand once all of it is known: where the bar has its marks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moments {
    /// One's last view gone; the eye in the tunnel.
    pub within: f64,
    pub stars: Option<f64>,
    /// The world there; all white; the white gone from over it.
    pub there: f64,
    pub white: f64,
    pub over: f64,
}
impl Moments {
    /// Of a trip as it begins, gone through to its end.
    pub fn of(begins: &Trip, takes: f64) -> Moments {
        let (mut trip, stars) = (begins.clone(), begins.stars_at());
        // (One that never ends, its world never there, is not told: a minute past it, at most.)
        while !trip.over() && trip.time < takes + 60.0 {
            stepped(&mut trip, takes, STEP);
        }
        let white = trip.ends_at();
        Moments { within: ENTRY.turns_to, stars, there: takes, white, over: white + ARRIVAL.held + ARRIVAL.out }
    }
    /// How long the bar is, s.
    pub fn span(&self) -> f64 {
        self.over + REST
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Clock {
    /// s since one stepped in.
    pub at: f64,
    pub plays: bool,
    /// Which of `PACES`.
    pub pace: usize,
    /// Played over and over from one moment to another.
    pub piece: Option<[f64; 2]>,
}
impl Default for Clock {
    fn default() -> Clock {
        Clock { at: 0.0, plays: true, pace: 0, piece: None }
    }
}
impl Clock {
    /// A frame, `s` seconds after the last, of a trip that spans so long: from its end, or its piece's, back to where that begins.
    pub fn on(&mut self, s: f64, span: f64) {
        let [from, to] = self.piece.unwrap_or([0.0, span]);
        if self.plays {
            self.at += s * PACES[self.pace].1;
            if self.at >= to || self.at < from {
                self.at = from;
            }
        }
    }
    /// Taken to a moment by hand: held there.
    pub fn goes(&mut self, at: f64, span: f64) {
        (self.at, self.plays) = (at.clamp(0.0, span), false);
        // (Out of the piece looped, that is let go of: played, it would jump back.)
        self.piece = self.piece.filter(|[from, to]| (*from..=*to).contains(&self.at));
    }
    /// The piece between two moments, whichever comes first, played over and over; one too short is none.
    pub fn loops(&mut self, a: f64, b: f64, span: f64) {
        let [from, to] = [a.min(b), a.max(b)].map(|t| t.clamp(0.0, span));
        self.piece = (to - from >= PIECE).then_some([from, to]);
        if self.piece.is_some_and(|_| !(from..=to).contains(&self.at)) {
            self.at = from;
        }
    }
}

#[cfg(test)]
mod tests {
    use sim::trip::WORMHOLE;

    use super::*;

    const WAY: [[f64; 3]; 3] = [[0.0; 3], [4000.0, 1500.0, 0.0], [8000.0, 0.0, 0.0]];

    /// A moment gone to is the one a frame of the game's shows then: all that the card would be told of it the same; and a trip played on from there ends where
    /// the whole of it does.
    #[test]
    fn a_moment_gone_to_is_the_one_played_to() {
        let begins = Trip::new(&WAY, 7, 8.0, &WORMHOLE, false);
        let moments = Moments::of(&begins, 8.0);
        let [mut played, mut gone] = [(); 2].map(|()| begins.clone());
        (0..372).for_each(|_| stepped(&mut played, 8.0, STEP));
        stepped(&mut gone, 8.0, 6.2);
        assert!((played.time - gone.time).abs() < 1e-6 && (played.along - gone.along).abs() < 1e-9, "{} {}", played.along, gone.along);
        assert!(moments.stars.is_some_and(|s| moments.within < s) && moments.there <= moments.white && moments.white < moments.over, "{moments:?}");
        while !gone.over() {
            stepped(&mut gone, 8.0, STEP);
        }
        assert!((gone.ends_at() - moments.white).abs() < 0.02, "{} {moments:?}", gone.ends_at());
    }

    #[test]
    fn it_is_played_held_and_looped() {
        let mut c = Clock::default();
        c.on(1.0, 10.0);
        c.pace = 1;
        c.on(1.0, 10.0);
        assert_eq!(c.at, 1.5, "half as fast");
        c.goes(12.0, 10.0);
        c.on(1.0, 10.0);
        assert_eq!((c.at, c.plays), (10.0, false), "held where it was taken, its end at most");
        c.loops(4.0, 3.0, 10.0);
        (c.plays, c.pace) = (true, 0);
        assert_eq!((c.piece, c.at), (Some([3.0, 4.0]), 3.0));
        c.on(0.9, 10.0);
        c.on(0.2, 10.0);
        assert_eq!(c.at, 3.0, "from its end back to where it begins");
        c.goes(6.0, 10.0);
        assert_eq!(c.piece, None, "taken out of it, it is let go of");
        c.loops(5.0, 5.05, 10.0);
        assert_eq!(c.piece, None, "too short to be one");
    }
}
