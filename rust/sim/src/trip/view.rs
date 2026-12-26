//! What is drawn of a trip at a moment (today's `Trip.view`, its `TripView`): what `told::draw` hands the card.
use super::rings::{RINGS, ring_at, rings_of};
use super::slit::{GOES, SLIT};
use super::tunnel::{cross, dot, least, most, place_along, smooth, unit};
use super::{ARRIVAL, ASIDE, BANDS, BREAKS, Band, ENTRY, Entry, FLASHES, MOUTH, RUSHES, Trip, WHOLE};
use base::sums::{cos, exp, sin};
use std::f64::consts::PI;

/// What there is to see of a trip now. Its lists are the 32 bits the card is handed.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct View<'a> {
    /// The tube's rings round the eye (`rings::rings_of`).
    pub rings: &'a [f32],
    /// The eye's right, up and ahead, in the galaxy's axes as the rings are; its right and up as they would be were it not leaning into a bend; how
    /// far it leans, radians.
    pub eye: [f32; 9],
    pub level: [f32; 6],
    pub lean: f64,
    /// Seconds since one stepped in; how much of the tube has gone by; how far its end is, radii.
    pub time: f64,
    pub gone: f64,
    pub left: f64,
    /// How far one has gone among the stars, which way one goes there (the galaxy's axes).
    pub travelled: [f32; 3],
    pub goes: [f32; 3],
    /// How much light comes from its end; how much of that end is seen straight, no bend in the way; how much of its light floods the whole view.
    pub light: f64,
    pub seen: f64,
    pub flood: f64,
    /// Where that end is, as the eye has it: to its right, up, ahead, radii.
    pub end: [f64; 3],
    /// How long the streaks are on its wall, radii.
    pub drawn: f64,
    /// The bands of light now: how far ahead, how long, how bright (3 numbers each, `BANDS` of them).
    pub bands: [f32; 3 * BANDS],
    /// One's last view, bleached: how much of it is left, how far it has broken up into streaks, how many times bigger it has come.
    pub picture: f64,
    pub smear: f64,
    pub closer: f64,
    /// How far the eye has turned from it towards the tunnel, radians.
    pub turned: f64,
    /// The light's own streaks, running into the tunnel; the specks of light rushing past one.
    pub streaks: f64,
    pub specks: f64,
    /// The stars that close in to a slit: how long since the first, s at the show's pace (below 0: none); how many of them go on streaming past
    /// between the bands; which stars they are, others for each address and each time (a whole number).
    pub slit: f64,
    pub stream: f64,
    pub which: u32,
    /// How far ahead the tunnel's wall goes, radii, and how bright that edge of it is.
    pub edge: f64,
    pub rim: f64,
    /// How much of it is only a band above and one below (0: all the way round); how wide and how high it is then, of its radius.
    pub open: f64,
    pub flat: [f64; 2],
    /// Which way round it the eye's up is: its side, its over.
    pub top: [f64; 2],
    /// How much of the stars outside is seen.
    pub night: f64,
    /// All white: 1.
    pub white: f64,
    /// How much of all this is there, over the world one comes out on: 1, then 0 once out.
    pub there: f64,
}

/// Taken from the place behind the water, whose view it is: that place breaks up into lines from the first moment on, all lines, then gone (s since one was
/// taken).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lines {
    /// (Before one is taken: it is breaking up already in the first picture.)
    pub begins: f64,
    pub all: f64,
    pub thin: f64,
    pub gone: f64,
}
pub const LINES: Lines = Lines { begins: -0.3, all: 1.15, thin: 1.0, gone: 1.95 };
impl View<'_> {
    /// The same begun with no flash (the owner, 2026-12-25): one's last view as it was, drawn out into lines, no white over it.
    pub fn from_within(self, l: &Lines) -> Self {
        let t = self.time;
        let picture = if self.picture > 0.0 || t < l.gone { 1.0 - smooth(l.thin, l.gone, t) } else { 0.0 };
        View { picture, smear: smooth(l.begins, l.all, t), white: if t < ENTRY.back { 0.0 } else { self.white }, ..self }
    }
}

/// The bands of light now: the `BANDS` nearest the eye of those in sight, the nearest first; none with the tunnel's mouth, as bright a ring going by.
fn lit(bands: &[Band], time: f64, slit: Option<f64>) -> [f32; 3 * BANDS] {
    let mut near = [(0f64, Band { at: 0.0, goes: 0.0, long: 0.0, bright: 0.0 }); BANDS];
    let mut many = 0;
    for b in bands {
        let far = b.goes * (time - b.at);
        if !(far > -4.0 && far < 70.0 + 3.0 * b.long && slit.is_none_or(|slit| (b.at - slit - MOUTH.goes).abs() > 1.0 / FLASHES)) {
            continue;
        }
        // (Among those as near, the first stays first.)
        let at = near[..many].iter().position(|n| far.abs() < n.0.abs()).unwrap_or(many);
        if at < BANDS {
            many = (many + 1).min(BANDS);
            near.copy_within(at..many - 1, at + 1);
            near[at] = (far, *b);
        }
    }
    let mut out = [0.0; 3 * BANDS];
    for (k, (far, b)) in near[..many].iter().enumerate() {
        let bright = b.bright * (1.0 - 0.85 * smooth(11.0, 26.0, *far)) * (1.0 - smooth(45.0, 75.0, *far));
        out[3 * k..3 * k + 3].copy_from_slice(&[*far as f32, b.long as f32, bright as f32]);
    }
    out
}

impl Trip {
    /// What there is to see now; `frame`: how long a picture shows, s (today's: a sixtieth where none is said; the wall is drawn out by as much at
    /// least, or its folds would seem to stand or go back).
    pub fn view(&mut self, frame: f64) -> View<'_> {
        let (time, p, since) = (self.time, self.p, self.since());
        let far = self.left * self.widens();
        rings_of(&self.tunnel, self.place(), self.sway(), self.seed, &mut self.rings);
        let across = cross(self.ahead, self.up);
        let here = place_along(&self.tunnel, self.along);
        let (side, over) = ([here[6], here[7], here[8]], [here[9], here[10], here[11]]);
        let top = unit([dot(self.up, side), dot(self.up, over), 0.0]);
        let i = ring_at(far);
        let (ring, part) = (4 * i.floor() as usize, i % 1.0);
        let last = [0, 1, 2].map(|j| f64::from(self.rings[ring + j]) * (1.0 - part) + f64::from(self.rings[ring + 4 + j]) * part);
        // The tunnel's mouth, coming as fast as its wall goes by (from far away before that: no bend shows so far); nothing of it round the stars;
        // then the bands, from overhead and underfoot on.
        let until = since.map_or(f64::INFINITY, |since| MOUTH.goes - since / p.slit_pace);
        let past = since.map_or(0.0, |since| since - SLIT.bands);
        let further = most(0.0, until - 2.0);
        let edge = if since.is_none() || past > 4.0 {
            WHOLE
        } else if until > 0.0 {
            p.speed * until + 50.0 * (further * further)
        } else if past < 0.0 {
            RINGS.from
        } else {
            -0.8 + 9.0 * past + 11.0 * (past * past)
        };
        let closed = self.closed();
        let open = if since.is_none() || until > 0.0 { 0.0 } else { 1.0 - closed };
        // Leaning into the bend; a slight tremble, more in the bends (none for who asks for less motion).
        // (Upright while the way is straight: the slit lies level, as in the film.)
        let lean = self.lean * (1.0 - self.straight());
        let (cl, sl) = (cos(lean), sin(lean));
        let up = [0, 1, 2].map(|j| self.up[j] * cl + across[j] * sl);
        let right = [0, 1, 2].map(|j| across[j] * cl - self.up[j] * sl);
        let shake = if self.calm { 0.0 } else { ((p.trembles * PI) / 180.0) * (0.6 + 0.8 * least(1.0, lean.abs() / 0.3)) };
        let phase = f64::from(self.seed % 97) * 0.37;
        let dx = shake * (0.6 * sin(33.3 * time + phase) + 0.4 * sin(55.9 * time + 2.0 * phase));
        let dy = shake * (0.6 * sin(25.8 * time + 3.0 * phase) + 0.4 * sin(45.9 * time + phase));
        let ahead = unit([0, 1, 2].map(|j| self.ahead[j] + right[j] * dx + up[j] * dy));
        // (Aside at first, at the wall going by: then into the tunnel.)
        let aside = (if self.calm { 0.0 } else { ASIDE }) * (1.0 - smooth(ENTRY.turns_from, ENTRY.turns_to, time));
        let (c, s) = (cos(aside), sin(aside));
        for j in 0..3 {
            self.eye[j] = (right[j] * c + ahead[j] * s) as f32;
            self.eye[3 + j] = up[j] as f32;
            self.eye[6 + j] = (ahead[j] * c - right[j] * s) as f32;
        }
        let eye = self.eye.map(f64::from);
        let end = [0, 3, 6].map(|o| last[0] * eye[o] + last[1] * eye[o + 1] + last[2] * eye[o + 2]);
        let Entry { held, back, drawn, gone, turns_to, turns_from } = ENTRY;
        let out = self.white_at.map_or(0.0, |white| smooth(ARRIVAL.held, ARRIVAL.held + ARRIVAL.out, time - white));
        let (ready, calm) = (self.ready_at.is_some(), self.calm);
        let nearing = 1.0 - smooth(ARRIVAL.at, ARRIVAL.from, far);
        let flat = smooth(0.3, 2.6, since.unwrap_or(0.0));
        View {
            rings: &self.rings,
            eye: self.eye,
            level: [across[0], across[1], across[2], self.up[0], self.up[1], self.up[2]].map(|v| v as f32),
            lean,
            time,
            gone: self.gone,
            left: far,
            travelled: self.travelled,
            goes: self.goes,
            // (Only once it is near: seen from far round the bends, it was a comet beside the tube.)
            light: if ready { 1.0 - smooth(14.0, 30.0, far) } else { 0.0 },
            seen: if ready { self.seen() } else { 0.0 },
            end,
            flood: if ready { 5.0 * (nearing * nearing) } else { 0.0 },
            // (A long exposure while the eye looks at its wall.)
            drawn: p.speed * most(p.exposure, 1.15 * frame) + if calm { 0.0 } else { 1.5 * (1.0 - smooth(turns_from, turns_to, time)) },
            bands: lit(&self.bands, time, self.slit),
            // (For who asks for less motion, none of it: the white goes straight to the tunnel.)
            picture: if calm { 0.0 } else { 1.0 - smooth(drawn, gone, time) },
            smear: if calm { 0.0 } else { smooth(BREAKS, drawn, time) },
            closer: exp(RUSHES * least(time, gone)),
            turned: if calm { 0.0 } else { ASIDE - aside },
            streaks: if calm { 0.0 } else { smooth(back, drawn, time) * (1.0 - smooth(turns_to - 0.4, turns_to + 0.7, time)) },
            specks: if calm { 0.0 } else { p.specks * smooth(turns_to - 0.6, turns_to + 0.4, time) * (1.0 - 0.6 * open) },
            slit: since.filter(|since| !(*since < 0.0 || (*since > SLIT.gone && closed >= 1.0))).unwrap_or(-1.0),
            stream: since.filter(|since| !(*since < SLIT.bands)).map_or(0.0, |since| p.stream * (1.0 - closed) * (1.0 - p.straight * smooth(GOES[0], GOES[1], since))),
            which: ((u64::from(self.seed) + 7919 * u64::from(self.times)) % 1_000_003 * 2) as u32,
            edge,
            rim: if until > 0.0 { smooth(45.0, 20.0, edge) } else { 0.0 },
            open,
            flat: [1.0 + (MOUTH.wide - 1.0) * open * flat, 1.0 + (MOUTH.high - 1.0) * open * flat],
            top: [top[0], top[1]],
            // (The dark between them is their own; then it is the night, clearer than through the tunnel's haze.)
            night: since.map_or(1.0, |since| 1.0 - 0.95 * smooth(-0.4, 0.5, since) * (1.0 - smooth(3.2, 4.8, since)) + 0.9 * smooth(3.6, 5.0, since) * (1.0 - closed)),
            white: if self.white_at.is_some() { 1.0 } else { most(1.0 - smooth(held, back, time), if ready { 1.0 - smooth(ARRIVAL.at, ARRIVAL.at + 2.2, far) } else { 0.0 }) },
            there: 1.0 - out,
        }
    }
}
