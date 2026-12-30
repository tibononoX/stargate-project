//! The mixer, on the sound device's thread: takes orders, never waits, asks for no memory once made. Points (one place each) panned or through the
//! head; wide sounds round the ear; the place's echoes; the deep way; what comes through one's own body.
use std::sync::Arc;

use base::glam::{Quat, Vec3};

use crate::BLOCK;
use crate::clips::Clips;
use crate::dsp::{Biquad, Delay, Kind, OnePole, Turned, smooth};
use crate::ears::{Ears, Layout, Round, Ways, decode_gain, encode, pan, speaker_dir, virtual_ring};
use crate::echoes::{Bloom, Echoes, Room};
use crate::made::{Drive, Gen};
use crate::ride::{Ride, Told};

/// So many points played at once: those that count most at the ear (`score`).
pub const POINTS: usize = 24;
/// Points over those, where what was taken a voice from dies away.
const SPARE: usize = 6;
/// So many wide sounds, each of up to `STREAMS` sides.
pub const BEDS: usize = 16;
pub const STREAMS: usize = 4;
/// s all of it takes to be silenced, or to be heard again.
pub const HUSHED: f32 = 0.03;
/// What comes round one reaches an ear from the nine virtual speakers at once, and its lows add up more than its highs do, so that it sounded shut in. Evened
/// against a point from the same side (`what_comes_round_one_has_the_pitches_of_a_point`): its lows by so much, dB, its highs so much over them, from so many Hz.
const EVEN: [f32; 3] = [-1.8, 2.3, 700.0];
/// So much louder it stays than a point would be, dB, as the wide sounds were balanced: taken off the ride and the air round a big sound, which were not.
const ROUND_OVER: f32 = 5.3;
/// How much of the ride's lows goes by the deep way.
const RIDE_DEEP: f32 = 0.35;
/// s a point may be late by its way: what its line holds.
pub const LATEST: f32 = 2.6;
/// A side of a wide sound with a lesser share of it is not heard.
const SHARE: f32 = 1e-6;
/// s: a sound that lasts comes over so long, and any that is stopped goes over it.
const COMES: f32 = 0.04;
/// s: how late a point is, the highs it keeps, a ship's loudness and its pitch follow what they are told over so long, on through the time from one telling to the next (in steps, its
/// pitch would jump at each); a point so much later or sooner at once is elsewhere.
const FOLLOWS: [f32; 4] = [0.05, 0.1, 0.02, 0.03];
const ELSEWHERE: f32 = 0.1;
/// A wide sound's sides follow the land in so long, s; one becomes another sound over so long.
const SIDES_EASE: f32 = 0.35;
pub(crate) const OTHER_OVER: f32 = 1.6;

/// How a point reaches the ear now: from where (the world's frame, from the ear), its gain through the air and through the body, the highs the
/// way keeps (Hz), how late (s), how wide it looks from there (the half of its angle, radians; 0: a point), its sends to the echoes, to the air round
/// it (`Bloom`) and to the deep way; whether it is one's own or the interface's, heard in the wormhole too.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Placing {
    pub dir: Vec3,
    pub gain: f32,
    pub body: f32,
    pub cut: f32,
    pub late: f32,
    /// How many times its own pitch it is heard at: a ship's, going by.
    pub pitch: f32,
    pub wide: f32,
    pub send: f32,
    pub bloom: f32,
    pub lfe: f32,
    pub own: bool,
    /// A recording: heard as it was made, no ear's colour put on it but to a side.
    pub as_is: bool,
}
pub const HERE: Placing =
    Placing { dir: Vec3::Z, gain: 0.0, body: 0.0, cut: 20_000.0, late: 0.0, pitch: 1.0, wide: 0.0, send: 0.0, bloom: 0.0, lfe: 0.0, own: false, as_is: false };
/// How unlike the two sides of a thing so wide are (the half of its angle, radians), 0 to 1: so much of it, turned about (`Turned`), is put over its middle on the one
/// and taken off on the other. The two together are what it is, and nothing of it is late.
pub fn flanks(wide: f32) -> f32 {
    0.65 * smooth(0.01, 0.4, wide)
}
/// Of that, what a flank is given: on speakers, half its power to each; to the ears, less, the near one hearing its own side's highs the more.
const GIVEN: [f32; 2] = [0.707, 0.42];
/// A wide sound's sides: each a direction and its share; how spread they are; its gain, highs kept, sends.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sides {
    pub sides: [(Vec3, f32); STREAMS],
    pub spread: f32,
    pub gain: f32,
    pub cut: f32,
    pub send: f32,
    pub lfe: f32,
}
#[derive(Clone, Debug)]
pub enum Order {
    Ears(Ears),
    /// All that comes out times this, 0 to 1: at none nothing is worked out, and all goes on from there once it is heard again.
    Out(f32),
    /// From the world's frame to the head's.
    Head(Quat),
    Room(Room),
    Start(usize, Gen, Placing),
    Place(usize, Placing),
    Drive(usize, Drive),
    Stop(usize),
    /// What a side of it is to be made of, told before it (a side at a time: an order is no bigger than its biggest).
    BedOf(usize, usize, Gen),
    /// Begun, by its sides.
    Bed(usize, Sides),
    BedSides(usize, Sides),
    /// Each side's.
    BedDrive(usize, [Drive; STREAMS]),
    /// One side of it another sound from now on, the one it was dying away under it.
    BedSide(usize, usize, Gen),
    BedStop(usize),
    /// The ride through the wormhole: the world's sounds hushed while it lasts.
    Ride(Told),
}

/// A source heard at another pitch than its own (its ship comes or goes): so much of it made ahead, how far through that one is, between which two samples.
#[derive(Clone, Copy)]
struct Bent {
    on: bool,
    ahead: [f32; BLOCK],
    at: usize,
    between: f32,
    two: [f32; 2],
}
impl Default for Bent {
    fn default() -> Bent {
        Bent { on: false, ahead: [0.0; BLOCK], at: BLOCK, between: 0.0, two: [0.0; 2] }
    }
}
struct Point {
    source: Gen,
    live: bool,
    ending: bool,
    /// How much of it is let out, 0 to 1: what lasts comes and goes over `COMES`.
    shown: f32,
    /// s since its source was over.
    over: f32,
    to: Placing,
    now: Placing,
    lp: Biquad,
    line: Delay,
    bent: Bent,
    pans: [f32; 8],
    turned: Turned,
    /// Its two sides', where it is wide.
    flanks: [[f32; 8]; 2],
}
impl Point {
    /// A block of its source, as fast as its pitch asks. False once it is over.
    fn made(&mut self, out: &mut [f32; BLOCK], clips: &Clips, rate: f32) -> bool {
        self.bent.on |= self.to.pitch != 1.0 || self.now.pitch != 1.0;
        if !self.bent.on {
            return self.source.fill(out, clips, rate);
        }
        let (b, mut sounding) = (&mut self.bent, true);
        let to = self.now.pitch + (self.to.pitch - self.now.pitch) * (1.0 - (-(BLOCK as f32) / rate / FOLLOWS[3]).exp());
        for (k, o) in out.iter_mut().enumerate() {
            b.between += self.now.pitch + (to - self.now.pitch) * k as f32 / BLOCK as f32;
            while b.between >= 1.0 {
                if b.at == BLOCK {
                    sounding &= self.source.fill(&mut b.ahead, clips, rate);
                    b.at = 0;
                }
                b.two = [b.two[1], b.ahead[b.at]];
                (b.at, b.between) = (b.at + 1, b.between - 1.0);
            }
            *o = b.two[0] + (b.two[1] - b.two[0]) * b.between;
        }
        sounding
    }
    /// Where it is `dt` s on, on its way to what it was told.
    fn followed(&mut self, dt: f32) -> Placing {
        let [late, cut, gain, pitch] = FOLLOWS.map(|s| 1.0 - (-dt / s).exp());
        let (was, to) = (self.now, self.to);
        Placing {
            late: if (to.late - was.late).abs() > ELSEWHERE { to.late } else { was.late + (to.late - was.late) * late },
            cut: was.cut * (to.cut / was.cut).powf(cut),
            gain: if to.pitch == 1.0 { to.gain } else { was.gain + (to.gain - was.gain) * gain },
            pitch: was.pitch + (to.pitch - was.pitch) * pitch,
            ..to
        }
    }
}
/// A point's ways to the ears, among all of them (`Mixer::near`): its middle, its two sides.
const WAYS: usize = 3;
struct Bed {
    gens: [Gen; STREAMS],
    /// What each side was before, and how much of it is left, 0 to 1.
    was: [(Gen, f32); STREAMS],
    live: bool,
    to: Sides,
    /// Its sides on their way to those.
    now: [(Vec3, f32); STREAMS],
    gain: f32,
    lp: [Biquad; STREAMS],
}
pub struct Mixer {
    pub rate: f32,
    ears: Ears,
    head: Quat,
    clips: Arc<Clips>,
    points: Vec<Point>,
    beds: Vec<Bed>,
    echoes: Echoes,
    bloom: Bloom,
    pub ride: Ride,
    /// How much of the world's sounds is heard, a block ago and now.
    world: [f32; 2],
    /// The points' ways into the two ears, and the virtual speakers'.
    near: Ways,
    virtuals: Ways,
    even: [Biquad; 2],
    buf: [f32; BLOCK],
    other: [f32; BLOCK],
    out: [[f32; BLOCK]; 8],
    round: [[f32; BLOCK]; 4],
    send: [f32; BLOCK],
    blooms: [f32; BLOCK],
    lfe: [f32; BLOCK],
    body: [f32; BLOCK],
    lfe_lp: [Biquad; 2],
    body_lp: OnePole,
    /// How much of it all comes out: now, and where it goes.
    whole: (f32, f32),
    still: bool,
    /// Held under -1 dB.
    pub top: crate::top::Top,
}
/// A wide sound begun, all told.
pub fn bed(i: usize, gens: [Gen; STREAMS], sides: Sides) -> impl Iterator<Item = Order> {
    gens.into_iter().enumerate().map(move |(s, g)| Order::BedOf(i, s, g)).chain([Order::Bed(i, sides)])
}
impl Mixer {
    pub fn new(ears: Ears, rate: f32, clips: Arc<Clips>) -> Mixer {
        let head = match ears {
            Ears::Headphones(h) => h,
            Ears::Speakers(_) => crate::ears::HEADS[1],
        };
        let point = || Point {
            source: Gen::Silent,
            live: false,
            ending: false,
            over: 0.0,
            shown: 0.0,
            to: HERE,
            now: HERE,
            lp: Biquad::default(),
            line: Delay::new((LATEST * rate) as usize + 4),
            bent: Bent::default(),
            pans: [0.0; 8],
            turned: Turned::new(rate),
            flanks: [[0.0; 8]; 2],
        };
        let bed = || Bed {
            gens: Default::default(),
            was: Default::default(),
            live: false,
            now: [(Vec3::Z, 0.0); STREAMS],
            to: Sides { sides: [(Vec3::Z, 0.0); STREAMS], spread: 1.0, gain: 0.0, cut: 20_000.0, send: 0.0, lfe: 0.0 },
            gain: 0.0,
            lp: [Biquad::default(); STREAMS],
        };
        let round = virtual_ring();
        let mut virtuals = Ways::new(round.len(), head, rate);
        round.iter().enumerate().for_each(|(i, d)| virtuals.way(i).toward(*d));
        Mixer {
            rate,
            ears,
            head: Quat::IDENTITY,
            clips,
            points: (0..POINTS + SPARE).map(|_| point()).collect(),
            beds: (0..BEDS).map(|_| bed()).collect(),
            echoes: Echoes::new(rate),
            bloom: Bloom::new(rate),
            ride: Ride::new(rate),
            world: [1.0; 2],
            near: Ways::new(WAYS * (POINTS + SPARE), head, rate),
            virtuals,
            even: [Biquad::new(Kind::HighShelf(EVEN[1]), EVEN[2], 0.6, rate); 2],
            buf: [0.0; BLOCK],
            other: [0.0; BLOCK],
            out: [[0.0; BLOCK]; 8],
            round: [[0.0; BLOCK]; 4],
            send: [0.0; BLOCK],
            blooms: [0.0; BLOCK],
            lfe: [0.0; BLOCK],
            body: [0.0; BLOCK],
            lfe_lp: [Biquad::new(Kind::Low, 100.0, 0.707, rate); 2],
            body_lp: OnePole::new(900.0, rate),
            whole: (1.0, 1.0),
            still: false,
            top: crate::top::Top::new(rate),
        }
    }
    pub fn ears(&self) -> Ears {
        self.ears
    }
    pub fn channels(&self) -> usize {
        self.ears.channels()
    }
    pub fn order(&mut self, o: Order) {
        match o {
            Order::Ears(e) => {
                if let Ears::Headphones(h) = e {
                    (0..WAYS * self.points.len()).for_each(|i| self.near.way(i).worn(h, Vec3::Z));
                    virtual_ring().iter().enumerate().for_each(|(i, d)| self.virtuals.way(i).worn(h, *d));
                }
                self.ears = e;
            }
            Order::Out(by) => self.whole.1 = by.clamp(0.0, 1.0),
            Order::Head(q) => self.head = q,
            Order::Room(r) => self.echoes.room(&r),
            Order::Start(i, source, at) => {
                // (A voice taken from what still plays: that dies away in a spare one, not cut.)
                if i < POINTS && self.points[i].live {
                    // (None left, a kawoosh begun with all that sounds: the one nearest its end.)
                    let left = |s: &usize| if self.points[*s].live { self.points[*s].shown } else { -1.0 };
                    let spare = (POINTS..POINTS + SPARE).min_by(|a, b| left(a).total_cmp(&left(b))).unwrap_or(POINTS);
                    self.points.swap(i, spare);
                    (0..WAYS).for_each(|w| self.near.swap(WAYS * i + w, WAYS * spare + w));
                    self.points[spare].ending = true;
                }
                if let Some(p) = self.points.get_mut(i) {
                    p.source = source;
                    p.live = true;
                    p.ending = false;
                    p.over = 0.0;
                    p.shown = if p.source.lasts() { 0.0 } else { 1.0 };
                    p.to = at;
                    p.now = Placing { gain: 0.0, body: 0.0, ..at };
                    p.line.clear();
                    p.bent = Bent::default();
                    p.lp.clear();
                    p.turned.clear();
                }
            }
            Order::Place(i, at) => {
                if let Some(p) = self.points.get_mut(i) {
                    p.to = at;
                }
            }
            Order::Drive(i, d) => {
                if let Some(p) = self.points.get_mut(i) {
                    p.source.drive(d);
                }
            }
            Order::Stop(i) => {
                if let Some(p) = self.points.get_mut(i) {
                    p.ending = true;
                }
            }
            Order::BedOf(i, s, g) => {
                // (In the wormhole nothing round is heard: what was is gone, and another world's begins anew.)
                let heard = self.world != [0.0; 2];
                if let Some(b) = self.beds.get_mut(i).filter(|_| s < STREAMS) {
                    // (Still heard: it dies away under the new one.)
                    let old = std::mem::replace(&mut b.gens[s], g);
                    b.was[s] = if heard && b.live && b.gain > 0.0 && b.now[s].1 > SHARE { (old, 1.0) } else { (Gen::Silent, 0.0) };
                }
            }
            Order::Bed(i, sides) => {
                let heard = self.world != [0.0; 2];
                if let Some(b) = self.beds.get_mut(i) {
                    b.to = sides;
                    if !heard || !b.live || b.gain <= 0.0 {
                        (b.live, b.now, b.gain) = (true, sides.sides, 0.0);
                    }
                }
            }
            Order::BedSides(i, s) => {
                if let Some(b) = self.beds.get_mut(i) {
                    b.to = s;
                }
            }
            Order::BedDrive(i, d) => {
                if let Some(b) = self.beds.get_mut(i) {
                    b.gens.iter_mut().zip(d).for_each(|(g, d)| g.drive(d));
                    b.was.iter_mut().zip(d).for_each(|(g, d)| g.0.drive(d));
                }
            }
            Order::BedSide(i, s, g) => {
                if let Some(b) = self.beds.get_mut(i).filter(|_| s < STREAMS) {
                    b.was[s] = (std::mem::replace(&mut b.gens[s], g), 1.0);
                }
            }
            Order::BedStop(i) => {
                if let Some(b) = self.beds.get_mut(i) {
                    b.to.gain = 0.0;
                }
            }
            Order::Ride(told) => self.ride.told(told),
        }
    }
    /// Which points are free (none playing, none dying away).
    pub fn free(&self, i: usize) -> bool {
        self.points.get(i).is_some_and(|p| !p.live)
    }
    /// One block, the channels one after another per sample (as a device takes them).
    pub fn block(&mut self, out: &mut [f32]) {
        // (Silenced: one block more, for what the top still holds.)
        let still = self.whole == (0.0, 0.0);
        if still && self.still {
            out.fill(0.0);
            return;
        }
        self.still = still;
        for c in &mut self.out {
            c.fill(0.0);
        }
        for c in &mut self.round {
            c.fill(0.0);
        }
        self.send.fill(0.0);
        self.blooms.fill(0.0);
        self.lfe.fill(0.0);
        self.body.fill(0.0);
        self.ride.run();
        self.world = [self.world[1], self.ride.world()];
        for i in 0..self.points.len() {
            if self.points[i].live {
                self.point(i);
            }
        }
        if matches!(self.ears, Ears::Headphones(_)) {
            self.near.run(&mut self.out[..2]);
        }
        // (In the wormhole the wide sounds wait where they are: none of them is anywhere in itself.)
        if self.world != [0.0; 2] {
            for i in 0..self.beds.len() {
                self.bed(i);
            }
        }
        let send = self.send;
        self.echoes.run(&send, &mut self.round);
        let round = self.round_by();
        let blooms = self.blooms.map(|x| x * round);
        self.bloom.run(&blooms, &mut self.round);
        self.decode();
        self.finish(out);
    }
    fn point(&mut self, i: usize) {
        let (rate, head, ears) = (self.rate, self.head, self.ears);
        let p = &mut self.points[i];
        let sounding = p.made(&mut self.buf, &self.clips, rate);
        let [h0, h1] = if p.to.own { [1.0; 2] } else { self.world };
        // (Not heard in the wormhole, it goes on all the same: a recording begun before is over after.)
        if h0 == 0.0 && h1 == 0.0 {
            p.now = p.to;
            if p.ending || !sounding {
                p.live = false;
                p.source = Gen::Silent;
            }
            return;
        }
        let n = BLOCK as f32;
        let now = p.followed(n / rate);
        p.lp.set(Kind::Low, now.cut, 0.7, rate);
        let by = n / (COMES * rate);
        let (s0, s1) = (p.shown, (p.shown + if p.ending { -by } else { by }).clamp(0.0, 1.0));
        p.shown = s1;
        let (g0, g1) = (p.now.gain * s0, now.gain * s1);
        let (b0, b1) = (p.now.body * s0, p.to.body * s1);
        let (l0, l1) = (p.now.late * rate, now.late * rate);
        let dir = head * p.now.dir.lerp(p.to.dir, 0.5).normalize_or(Vec3::Z);
        // (A wide thing: all of it from its middle, and from its flanks what makes the one unlike the other.)
        let share = flanks(p.to.wide);
        let middle = 1.0 / (1.0 + share * share).sqrt();
        let flank = share * middle * GIVEN[usize::from(matches!(ears, Ears::Headphones(_)))];
        let (old, was) = (p.pans, p.flanks);
        match ears {
            Ears::Speakers(l) => pan(l, dir, 0.0, &mut p.pans),
            Ears::Headphones(_) => self.near.way(WAYS * i).toward_as(dir, p.to.as_is),
        }
        if share > 0.0 {
            for ((w, pans), side) in p.flanks.iter_mut().enumerate().zip([-1.0f32, 1.0]) {
                let dir = Quat::from_rotation_y(side * p.to.wide) * dir;
                match ears {
                    Ears::Speakers(l) => pan(l, dir, 0.0, pans),
                    Ears::Headphones(_) => self.near.way(WAYS * i + 1 + w).toward_as(dir, p.to.as_is),
                }
            }
        }
        let still = l0 == 0.0 && l1 == 0.0;
        let mut loud = 0.0f32;
        let mut whole = [0.0f32; BLOCK];
        for k in 0..BLOCK {
            let t = k as f32 / n;
            let x = p.lp.run(self.buf[k]);
            p.line.push(x);
            let hush = h0 + (h1 - h0) * t;
            let y = hush * if still { x } else { p.line.read(l0 + (l1 - l0) * t) };
            let g = g0 + (g1 - g0) * t;
            let all = y * g;
            loud = loud.max(all.abs());
            whole[k] = all;
            self.body[k] += x * hush * (b0 + (b1 - b0) * t);
            let shown = s0 + (s1 - s0) * t;
            self.send[k] += y * p.to.send * shown;
            self.blooms[k] += y * p.to.bloom * shown;
            self.lfe[k] += all * p.to.lfe;
        }
        // (Its sides first, then its middle: each to the speakers, or by its way to the ears.)
        let apart = if share > 0.0 { whole.map(|x| p.turned.run(x) * flank) } else { [0.0; BLOCK] };
        let parts = [(&apart, 1.0, was[0], p.flanks[0]), (&apart, -1.0, was[1], p.flanks[1]), (&whole, middle, old, p.pans)];
        for (w, (from, by, was, pans)) in parts.into_iter().enumerate().skip(if share > 0.0 { 0 } else { 2 }) {
            match ears {
                Ears::Speakers(l) => {
                    for (c, _) in l.speakers().iter().filter(|s| was[s.0] != 0.0 || pans[s.0] != 0.0) {
                        for (k, (o, x)) in self.out[*c].iter_mut().zip(from).enumerate() {
                            *o += x * by * (was[*c] + (pans[*c] - was[*c]) * (k as f32 / n));
                        }
                    }
                }
                Ears::Headphones(_) => self.near.feed(WAYS * i + (w + 1) % WAYS).iter_mut().zip(from).for_each(|(o, x)| *o = x * by),
            }
        }
        p.now = Placing { dir: p.now.dir.lerp(p.to.dir, 0.5).normalize_or(Vec3::Z), ..now };
        // (Its source over, what of it is still on its way is let come.)
        p.over = if sounding { 0.0 } else { p.over + n / rate };
        if (p.ending && s1 <= 0.0 && loud < 1e-5) || (loud < 1e-5 && p.over > p.now.late + 0.05) || p.over > LATEST + 1.0 {
            p.live = false;
            p.source = Gen::Silent;
        }
    }
    fn bed(&mut self, i: usize) {
        let rate = self.rate;
        let b = &mut self.beds[i];
        if !b.live {
            return;
        }
        let (g0, g1) = (b.gain * self.world[0], b.to.gain * self.world[1]);
        let ends = b.gain <= 0.0 && b.to.gain <= 0.0;
        let (eases, fades) = (1.0 - (-(BLOCK as f32) / rate / SIDES_EASE).exp(), BLOCK as f32 / rate / OTHER_OVER);
        for s in 0..STREAMS {
            let ((dir, share), to) = (b.now[s], b.to.sides[s]);
            let next = share + (to.1 - share) * eases;
            b.now[s] = ((dir * share.max(1e-6) + (to.0 * to.1 - dir * share) * eases).normalize_or(to.0), next);
            if share <= SHARE && to.1 <= 0.0 {
                b.was[s] = (Gen::Silent, 0.0);
                continue;
            }
            b.gens[s].fill(&mut self.buf, &self.clips, rate);
            if b.was[s].1 > 0.0 {
                let old = &mut b.was[s];
                old.0.fill(&mut self.other, &self.clips, rate);
                let left = (old.1 - fades).max(0.0);
                for (k, (x, o)) in self.buf.iter_mut().zip(&self.other).enumerate() {
                    let u = old.1 + (left - old.1) * k as f32 / BLOCK as f32;
                    *x = *x * (1.0 - u).sqrt() + o * u.sqrt();
                }
                *old = if left > 0.0 { (std::mem::take(&mut old.0), left) } else { (Gen::Silent, 0.0) };
            }
            b.lp[s].set(Kind::Low, b.to.cut, 0.7, rate);
            let e: Round = encode(dir, b.to.spread);
            for k in 0..BLOCK {
                let u = k as f32 / BLOCK as f32;
                let g = (g0 + (g1 - g0) * u) * (share + (next - share) * u);
                self.buf[k] = b.lp[s].run(self.buf[k]) * g;
            }
            for (round, e) in self.round.iter_mut().zip(e) {
                round.iter_mut().zip(&self.buf).for_each(|(o, y)| *o += e * y);
            }
            for (into, by) in [(&mut self.send, b.to.send), (&mut self.lfe, b.to.lfe)] {
                into.iter_mut().zip(&self.buf).for_each(|(o, y)| *o += y * by);
            }
        }
        b.gain = b.to.gain;
        if ends {
            b.live = false;
        }
    }
    fn round_by(&self) -> f32 {
        if matches!(self.ears, Ears::Headphones(_)) { crate::dsp::gain(-ROUND_OVER) } else { 1.0 }
    }
    /// What is round, turned with the head, to the speakers or to the ears through the virtual ones.
    fn decode(&mut self) {
        let h = self.head;
        let mut r = self.round;
        for k in 0..BLOCK {
            let v = h * Vec3::new(r[1][k], r[2][k], r[3][k]);
            (r[1][k], r[2][k], r[3][k]) = (v.x, v.y, v.z);
        }
        // (The ride's is in the view's frame already.)
        if self.ride.live() {
            let by = self.round_by();
            for (r, ride) in r.iter_mut().zip(&self.ride.out) {
                r.iter_mut().zip(ride).for_each(|(r, x)| *r += by * x);
            }
            self.lfe.iter_mut().zip(&self.ride.deep).for_each(|(l, x)| *l += RIDE_DEEP * x);
        }
        match self.ears {
            Ears::Speakers(l) => {
                let sp = l.speakers();
                for (c, az) in sp {
                    let d = decode_gain(speaker_dir(*az), sp.len());
                    for k in 0..BLOCK {
                        self.out[*c][k] += d[0] * r[0][k] + d[1] * r[1][k] + d[2] * r[2][k] + d[3] * r[3][k];
                    }
                }
            }
            Ears::Headphones(_) => {
                let ring = virtual_ring();
                let mut two = [[0.0f32; BLOCK]; 2];
                for (i, u) in ring.iter().enumerate() {
                    let d = decode_gain(*u, ring.len());
                    for (k, x) in self.virtuals.feed(i).iter_mut().enumerate() {
                        *x = d[0] * r[0][k] + d[1] * r[1][k] + d[2] * r[2][k] + d[3] * r[3][k];
                    }
                }
                self.virtuals.run(&mut two);
                let low = crate::dsp::gain(EVEN[0]);
                for ((out, two), even) in self.out.iter_mut().zip(&two).zip(&mut self.even) {
                    out.iter_mut().zip(two).for_each(|(o, x)| *o += even.run(x * low));
                }
            }
        }
    }
    fn finish(&mut self, out: &mut [f32]) {
        let ch = self.channels();
        let (mains, lfe): (&[(usize, f32)], Option<usize>) = match self.ears {
            Ears::Headphones(_) => (Layout::Stereo.speakers(), None),
            Ears::Speakers(l) => (l.speakers(), l.lfe()),
        };
        let spread = 1.0 / (mains.len() as f32).sqrt();
        let by = BLOCK as f32 / (HUSHED * self.rate);
        let (w0, w1) = (self.whole.0, self.whole.0 + (self.whole.1 - self.whole.0).clamp(-by, by));
        self.whole.0 = w1;
        for k in 0..BLOCK {
            let whole = w0 + (w1 - w0) * (k + 1) as f32 / BLOCK as f32;
            let first = self.lfe_lp[0].run(self.lfe[k]);
            let low = self.lfe_lp[1].run(first);
            let body = self.body_lp.low(self.body[k]);
            for (c, az) in mains {
                let front = if az.abs() <= 45.0 { 1.0 } else { 0.4 };
                self.out[*c][k] += body * front * 0.8 + if lfe.is_none() { low * spread } else { 0.0 };
            }
            if let Some(c) = lfe {
                self.out[c][k] += low;
            }
            self.out[..ch].iter_mut().for_each(|o| o[k] *= whole);
        }
        self.top.hold(&mut self.out, ch);
        for (k, frame) in out.chunks_exact_mut(ch).enumerate() {
            frame.iter_mut().zip(&self.out).for_each(|(x, o)| *x = o[k]);
        }
    }
}
