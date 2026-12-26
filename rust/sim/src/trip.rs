//! A trip through the wormhole, moment by moment (today's `web/src/lib/wormhole/trip.ts`): the flash as one steps in, one's last view bleached,
//! breaking up into streaks; the eye turning into the tunnel; the tunnel, along the tube of the way dialled (`tunnel`), every turn of it made, bands
//! of light running through its wall both ways, the eye leaning into its bends; its mouth opening on the dark, the stars that close in to a slit
//! (`slit`), a band of cloud above and one below; the light at the end between them, or the tunnel again while the world isn't there; all white, then
//! the world one comes out on.
//! It lasts as long as its way's turns take, and hides that world's loading: what is left of the way is always drawn as long as it should still take
//! (`Trip::expect`), every bend of it there; nobody arrives before that world is there (`Trip::ready`), nor later than it takes to see the end come.
//! The same trip for the same address, whoever makes it. Pure: given the same calls it goes the same way.
//! Driven a frame: `expect` or `ready` as the world says, `step` by the frame's time in steps of a sixtieth of a second at most, then `view`, which
//! `told::draw` hands the card. Held to today's (`tests/trip_told.rs`): all the card is handed to the bit; of its own numbers of 64 bits some 6 in
//! 100 a last place or so off, where a sine was taken on the way. Not here: its sound, the page.
pub mod clouds;
mod goes;
mod params;
pub mod rings;
pub mod slit;
pub mod told;
pub mod tunnel;
mod vectors;
mod view;

use base::stream::Stream;
use rings::{RINGS, ROWS};
use tunnel::{Bears, Tunnel, V3, most, place_along, tunnel_of, unit};
pub use params::{WORMHOLE, WormholeParams};
pub use view::{LINES, Lines, View};

/// Stepping in, s from its first picture, all white: white till when; wholly out of it; one's last view all streaks, gone; the eye turns into the
/// tunnel, from, to.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Entry {
    pub held: f64,
    pub back: f64,
    pub drawn: f64,
    pub gone: f64,
    pub turns_from: f64,
    pub turns_to: f64,
}
pub const ENTRY: Entry = Entry { held: 0.05, back: 0.5, drawn: 0.95, gone: 1.75, turns_from: 0.8, turns_to: 2.05 };
/// When one's last view began to break up, s: before anything of it is seen.
const BREAKS: f64 = -0.35;
/// How fast it comes up at one, times bigger a second (to that power).
const RUSHES: f64 = 0.9;
/// Where the eye looks at first, off the tunnel's own way, radians: at its wall going by.
const ASIDE: f64 = 1.36;
/// Once the world is there: how long the end takes to come, s; the light at the end grows from so far, all white so near, radii; white for so long
/// at least, s; then out of it, s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Arrival {
    pub comes: f64,
    pub from: f64,
    pub at: f64,
    pub held: f64,
    pub out: f64,
}
pub const ARRIVAL: Arrival = Arrival { comes: 2.6, from: 11.0, at: 1.4, held: 0.3, out: 0.85 };
/// While it isn't: the end stays so far off at least, s.
const HOLDS: f64 = 3.6;
/// How soon the way ahead takes another length, s: while waiting, once the world is there.
const STRETCHES: [f64; 2] = [1.6, 0.5];
/// When it turns white, followed ahead by so many seconds at most, by steps of so long.
const FOLLOWS: f64 = 60.0;
const FOLLOWED: f64 = 1.0 / 60.0;
/// How far ahead the eye looks for where the tube goes, radii.
const LOOKS: f64 = 7.0;
/// How soon it leans into a bend, and back, s.
const LEANS: f64 = 0.45;
/// How fast the stars outside go by, of the wall's own pace.
const STARS_PACE: f64 = 0.9;
/// Round the stars that close in: the tunnel's mouth comes into sight so long before the first of them, and goes by so long after it, s; the tube
/// flatter, so wide and so high (of its radius); it closes round one again in so long, s; the first come at the latest so long after one stepped
/// in, s; the bands stay to the end if it comes within so long of their time, s.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Mouth {
    pub comes: f64,
    pub goes: f64,
    pub wide: f64,
    pub high: f64,
    pub closes: f64,
    pub late: f64,
    pub stays: f64,
}
pub const MOUTH: Mouth = Mouth { comes: 3.4, goes: 0.4, wide: 1.7, high: 0.95, closes: 1.6, late: 14.0, stays: 4.5 };
/// The wall goes on farther than anything is drawn.
const WHOLE: f64 = 1e4;
/// Bands of light at a time.
pub const BANDS: usize = 8;
/// The most the whole view may go bright and dark again, times a second, for photosensitive players.
pub const FLASHES: f64 = 1.5;

/// A band of light in the wall: when it passes the eye (s), which way and how fast past it (radii a second, above 0 going ahead of it), how long
/// it is, how bright.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Band {
    pub at: f64,
    pub goes: f64,
    pub long: f64,
    pub bright: f64,
}
/// The trip's bands of light passing the eye up to a moment, one after the other, by its seed.
pub fn bands_of(p: &WormholeParams, seed: u32, until: f64) -> Vec<Band> {
    let mut random = Stream::new(seed, 4101);
    let mut out = Vec::new();
    let least = most(1.0 / FLASHES, p.apart_least);
    // (The first leaves the eye behind as it begins to turn into the tunnel: its ring goes by, then runs ahead of it.)
    let mut at = ENTRY.turns_from + 0.2;
    while at < until {
        let [which, fast, long, strong] = [(); 4].map(|()| random.share());
        let ahead = out.is_empty() || which < 0.42;
        out.push(Band {
            at,
            goes: if ahead { p.overtakes * (0.8 + 0.5 * fast) } else { -p.comes * (0.7 + 0.6 * fast) },
            // (Now and then a long one: a whole stretch of the tube alight, its folds seen.)
            long: p.long * if long > 0.78 { 2.2 + 1.6 * fast } else { 0.6 + 0.8 * long },
            bright: p.bright * (0.6 + 0.4 * strong),
        });
        at += least + (most(least, p.apart_most) - least) * random.share();
    }
    out
}

/// How a trip stands: on its way; all white at its end; out of it, the world showing through more and more.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ends {
    Going,
    White,
    Out,
}
/// The stars closing in, as their sound needs it: when the first comes, once that is sure (s; none: none to come), and when the tube began to close
/// round one again after them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SlitHeard {
    pub first: Option<f64>,
    pub closes: Option<f64>,
}

/// A trip, as far as it has gone.
#[derive(Clone, Debug)]
pub struct Trip {
    pub tunnel: Tunnel,
    /// Seconds since one stepped in.
    pub time: f64,
    /// How much of the way is behind, 0 to 1; how much is left of the tube, radii, as long as it is drawn where its bends have their own width; how
    /// much has gone by.
    pub along: f64,
    pub left: f64,
    pub gone: f64,
    /// When the world was there, when all was white at the end (s), if they are.
    pub ready_at: Option<f64>,
    pub white_at: Option<f64>,
    due: f64,
    /// How long its way takes at its own pace, s, every turn of it made.
    needs: f64,
    /// When the first of the stars closing in comes, s (none: never); whether that is sure; when the tube began to close again after them; how
    /// many times they came.
    slit: Option<f64>,
    comes: bool,
    closes: Option<f64>,
    times: u32,
    bands: Vec<Band>,
    ahead: V3,
    up: V3,
    /// How far the eye leans into the bend, radians (to the right above 0).
    lean: f64,
    travelled: [f32; 3],
    goes: [f32; 3],
    rings: Vec<f32>,
    eye: [f32; 9],
    seed: u32,
    /// The numbers asked for, and those it goes by (slower and with no sway for who asks for less motion).
    params: WormholeParams,
    p: WormholeParams,
    calm: bool,
}

impl Trip {
    /// `way`: the way through the galaxy (today's `system.ts` `wormholeWay`), two points at the least; `seed`: its address's (`seed_of`);
    /// `expected`: how long the world should take to be there, s; `calm`: for who asks for less motion: slower, no band of light passing, no stars
    /// closing in, no sway, no leaning.
    pub fn new(way: &[V3], seed: u32, expected: f64, params: &WormholeParams, calm: bool) -> Trip {
        let p = if calm { WormholeParams { speed: params.speed * 0.4, sway_far: 0.0, ..*params } } else { *params };
        let tunnel = tunnel_of(way, Bears { tightest: p.tightest, runs: p.straights, most: p.speed * if calm { p.least } else { most(p.least, p.most) } });
        let mut trip = Trip {
            needs: tunnel.long / p.speed,
            tunnel,
            time: 0.0,
            along: 0.0,
            left: 0.0,
            gone: 0.0,
            ready_at: None,
            white_at: None,
            due: expected,
            slit: (!calm && params.slit_at > 0.0).then_some(params.slit_at),
            comes: false,
            closes: None,
            times: 0,
            bands: if calm { Vec::new() } else { bands_of(params, seed, 200.0) },
            ahead: [0.0; 3],
            up: [0.0; 3],
            lean: 0.0,
            travelled: [0.0; 3],
            goes: [0.0; 3],
            rings: vec![0.0; 4 * ROWS * RINGS.many],
            eye: [0.0; 9],
            seed,
            params: *params,
            p,
            calm,
        };
        if trip.slit.is_some() {
            trip.slit = Some(trip.first_slit());
        }
        trip.left = p.speed * trip.gone_in(ENTRY.turns_from, trip.arrives(), trip.wider());
        // (Its first up by its address: the disc the way lies in across the view at a slant, so that its turns aren't all to the left and right.)
        let turn = 0.45 + 0.5 * (f64::from(seed % 89) / 89.0);
        let here = place_along(&trip.tunnel, 0.0);
        trip.ahead = unit(trip.tube_ahead());
        let (c, s) = (base::sums::cos(turn), base::sums::sin(turn));
        trip.up = [0, 1, 2].map(|j| here[9 + j] * c + here[6 + j] * s);
        trip.look(0.0);
        trip
    }

    /// The world should still take that long, s: the way ahead is drawn as long.
    pub fn expect(&mut self, seconds: f64) {
        if self.ready_at.is_none() {
            self.due = self.time + most(0.0, seconds);
        }
    }
    /// The world is there: the end of the tunnel comes.
    pub fn ready(&mut self) {
        self.ready_at.get_or_insert(self.time);
    }

    pub fn state(&self) -> Ends {
        match self.white_at {
            None => Ends::Going,
            Some(at) if self.time < at + ARRIVAL.held => Ends::White,
            Some(_) => Ends::Out,
        }
    }
    /// Out of it: nothing more to draw.
    pub fn over(&self) -> bool {
        self.white_at.is_some_and(|at| self.time > at + ARRIVAL.held + ARRIVAL.out)
    }
    /// When one comes out, s from now (none: the world isn't there yet).
    pub fn arrives_in(&self) -> Option<f64> {
        self.ready_at.map(|_| most(0.0, self.ends_at() + ARRIVAL.held - self.time))
    }
    /// Its bands of light, as they pass; its seed; how hard it bends now, 0 to 1 (as the eye leans into it): what its sound is made by.
    pub fn bands(&self) -> &[Band] {
        &self.bands
    }
    pub fn seed(&self) -> u32 {
        self.seed
    }
    pub fn bends(&self) -> f64 {
        (self.lean.abs() / (self.p.leans.to_radians() * 1.25).max(1e-6)).min(1.0)
    }
    /// The stars closing in, as their sound needs it.
    pub fn slit_heard(&self) -> SlitHeard {
        SlitHeard { first: self.slit.filter(|_| self.comes), closes: self.closes }
    }
    /// When one should be all white at the end, s, as far as is known now.
    pub fn ends_at(&self) -> f64 {
        self.white_at.unwrap_or_else(|| self.arrives())
    }
    /// When the first of the stars closing in come, s, as far as is known now (none: none, or they came already).
    pub fn stars_at(&self) -> Option<f64> {
        if self.times == 0 { self.slit } else { None }
    }
}

/// A trip's seed, from the two gates' addresses.
pub fn seed_of(from: &str, to: &str) -> u32 {
    // (Today's takes of each sign the first 16 bits of its text.)
    let first = |c: char| u32::from(c.encode_utf16(&mut [0; 2])[0]);
    from.chars().chain(['>']).chain(to.chars()).fold(2_166_136_261u32, |h, c| (h ^ first(c)).wrapping_mul(16_777_619))
}
