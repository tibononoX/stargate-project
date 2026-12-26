//! What happens seldom, the land's own (docs/rust-plan/21-the-sound/04-the-covers.md, "Rare, and its mark"): ice that cracks, a stone that ticks as it cools, a
//! branch that falls, a dune that booms. Each is a handful of grains, a knock, a crack, a hiss or a tone that falls, put together anew each time by what
//! really makes it; no recording. Which cover has which, when one may happen, and how far off, is told here; that one does, `score/rare.rs`.
use crate::dsp::{Biquad, Kind, Noise, gain, smooth, turn};
use crate::layers::Layer;
use crate::life::Moment;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Event {
    /// Ice that cracks: a snap, then its highs before its lows, as they run through the sheet; ice that groans.
    IceCrack,
    IceGroan,
    /// A stone that ticks as it cools or warms; one that rolls a little way; a slope that comes down.
    StoneTick,
    Pebble,
    Rockfall,
    /// Clay and small stones off a gully's side.
    Clay,
    /// A dead branch that falls through the leaves; a cone or a fruit that does; a trunk split by a hard frost; one that groans in the wind.
    Branch,
    Cone,
    TrunkCrack,
    TrunkGroan,
    /// Snow sliding off a bough.
    SnowSlide,
    /// A salt crust that ticks and creaks.
    Crust,
    /// A bubble that breaks in a bog; something that slides into the water.
    Bubble,
    Plunge,
    /// A dune that booms as its dry sand slides.
    Dune,
    /// Lava's skin that breaks as it cools, as glass; a vent's burst.
    Glass,
    Vent,
    /// A dry pod that bursts in the heat.
    Pod,
    /// Something that flies up from the ground: wings.
    Wings,
}
use Event::*;
pub const ALL: [Event; 19] =
    [IceCrack, IceGroan, StoneTick, Pebble, Rockfall, Clay, Branch, Cone, TrunkCrack, TrunkGroan, SnowSlide, Crust, Bubble, Plunge, Dune, Glass, Vent, Pod, Wings];

/// What one is, before it is heard.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    /// Its row in the table, which has its level; how far off it happens, m, at the least and the most.
    pub name: &'static str,
    pub far: [f32; 2],
    /// How warm it must be, °C, at the least and the most.
    pub celsius: [f32; 2],
    /// Its sun over the horizon, degrees, at the least and the most.
    pub sun: [f32; 2],
    /// The wind it wants, m/s, at the least and the most.
    pub wind: [f32; 2],
    /// Whether it is something alive.
    pub alive: bool,
}
const ANY: [f32; 2] = [-1e3, 1e3];
const fn n(name: &'static str, far: [f32; 2]) -> Nature {
    Nature { name, far, celsius: ANY, sun: ANY, wind: ANY, alive: false }
}
pub const fn nature(e: Event) -> Nature {
    match e {
        IceCrack => Nature { celsius: [-1e3, 2.0], ..n("ice cracking", [60.0, 500.0]) },
        IceGroan => Nature { celsius: [-1e3, 2.0], ..n("ice groaning", [80.0, 500.0]) },
        StoneTick => Nature { sun: [-1e3, 40.0], ..n("a stone ticking", [3.0, 16.0]) },
        Pebble => n("a pebble rolling", [8.0, 50.0]),
        Rockfall => n("a rockfall", [200.0, 800.0]),
        Clay => n("clay falling", [15.0, 80.0]),
        Branch => n("a branch falling", [30.0, 130.0]),
        Cone => n("something falling through the leaves", [8.0, 40.0]),
        TrunkCrack => Nature { celsius: [-1e3, -8.0], ..n("a trunk splitting", [40.0, 220.0]) },
        TrunkGroan => Nature { wind: [1.5, 1e3], ..n("a trunk groaning", [15.0, 70.0]) },
        SnowSlide => Nature { celsius: [-12.0, 1.0], ..n("snow off a bough", [8.0, 45.0]) },
        Crust => Nature { sun: [-1e3, 60.0], ..n("a crust ticking", [2.0, 14.0]) },
        Bubble => Nature { celsius: [1.0, 1e3], ..n("a bubble breaking", [3.0, 18.0]) },
        Plunge => Nature { celsius: [3.0, 1e3], alive: true, ..n("something in the water", [20.0, 80.0]) },
        Dune => Nature { celsius: [12.0, 1e3], sun: [5.0, 90.0], wind: [2.0, 1e3], ..n("a dune booming", [250.0, 900.0]) },
        Glass => n("lava cracking", [5.0, 45.0]),
        Vent => n("a vent bursting", [50.0, 300.0]),
        Pod => Nature { celsius: [16.0, 1e3], sun: [10.0, 90.0], ..n("a pod bursting", [3.0, 18.0]) },
        Wings => Nature { celsius: [-8.0, 1e3], sun: [-4.0, 90.0], alive: true, ..n("wings", [12.0, 45.0]) },
    }
}
/// Among whose sounds it is, for who listens to one kind alone: what falls from the trees, the water's, the birds', and the rest of the land's with its wind.
pub fn layer(e: Event) -> Layer {
    match e {
        Branch | Cone | TrunkCrack | TrunkGroan | SnowSlide | Pod => Layer::Leaves,
        IceCrack | IceGroan | Bubble | Plunge => Layer::Water,
        Wings => Layer::Birds,
        StoneTick | Pebble | Rockfall | Clay | Crust | Dune | Glass | Vent => Layer::Wind,
    }
}
impl Nature {
    /// Whether it may happen now, where there is life or not.
    pub fn may(&self, m: &Moment, life: bool) -> bool {
        let is = |v: f32, [least, most]: [f32; 2]| v >= least && v <= most;
        is(m.celsius, self.celsius) && is(m.sun, self.sun) && is(m.wind, self.wind) && (life || !self.alive)
    }
}
/// Those of each cover, in the land's own order (`covers::COVERS`), each with its share of them; how much oftener than elsewhere one happens there.
pub const OF_COVERS: [(f32, &[(Event, f32)]); 32] = [
    /* ice */ (1.4, &[(IceCrack, 1.0), (IceGroan, 0.6)]),
    /* bare rock */ (1.0, &[(Rockfall, 0.5), (Pebble, 1.0), (StoneTick, 0.8)]),
    /* tundra */ (0.7, &[(Bubble, 0.5), (Wings, 1.0)]),
    /* taiga */ (1.0, &[(TrunkCrack, 1.0), (SnowSlide, 1.0), (Cone, 0.6), (Branch, 0.4), (TrunkGroan, 0.5)]),
    /* woods */ (1.0, &[(Branch, 0.7), (Cone, 1.0), (Wings, 0.8), (TrunkGroan, 0.4), (SnowSlide, 0.6)]),
    /* meadows */ (0.6, &[(Wings, 1.0)]),
    /* steppe */ (0.6, &[(Wings, 1.0), (Pebble, 0.2)]),
    /* savanna */ (0.8, &[(Wings, 1.0), (Pod, 0.8), (Branch, 0.3)]),
    /* jungle */ (1.0, &[(Branch, 1.0), (Cone, 1.0), (Wings, 0.8)]),
    /* desert */ (1.2, &[(StoneTick, 1.0), (Pebble, 0.7)]),
    /* badlands */ (1.6, &[(Clay, 1.0), (Pebble, 0.6)]),
    /* high ground */ (1.0, &[(Pebble, 1.0), (Rockfall, 0.4), (Wings, 0.3)]),
    /* lava plain */ (1.0, &[(StoneTick, 1.0), (Vent, 0.6), (Pebble, 0.4)]),
    /* frost-broken stone */ (1.2, &[(StoneTick, 1.0), (Pebble, 1.0), (TrunkCrack, 0.4)]),
    /* dried sea bed */ (1.4, &[(Crust, 1.0)]),
    /* sand sea */ (0.5, &[(Dune, 1.0)]),
    /* beach */ (0.4, &[(Wings, 1.0)]),
    /* polar desert */ (0.8, &[(StoneTick, 1.0), (Pebble, 0.4)]),
    /* cold desert */ (0.9, &[(StoneTick, 1.0), (Pebble, 0.5)]),
    /* tussock moor */ (0.7, &[(Wings, 1.0), (Bubble, 0.6)]),
    /* evergreen forest */ (1.1, &[(Cone, 1.0), (Branch, 0.5), (Wings, 0.6), (TrunkGroan, 0.3)]),
    /* Mediterranean scrub */ (1.0, &[(Pod, 1.0), (Pebble, 0.8), (Wings, 0.4)]),
    /* heath and moor */ (0.8, &[(Pod, 1.0), (Wings, 0.8)]),
    /* temperate rainforest */ (1.2, &[(TrunkGroan, 1.0), (Branch, 1.0), (Cone, 0.5)]),
    /* marsh */ (1.2, &[(Plunge, 0.8), (Wings, 1.0), (Bubble, 0.8)]),
    /* swamp forest */ (1.6, &[(Plunge, 1.0), (Bubble, 1.0), (Branch, 0.6)]),
    /* bog */ (1.4, &[(Bubble, 1.0)]),
    /* mangrove */ (1.4, &[(Plunge, 1.0), (Bubble, 0.8)]),
    /* salt marsh */ (0.8, &[(Wings, 1.0), (Bubble, 0.8)]),
    /* green ribbon */ (1.0, &[(Plunge, 0.8), (Wings, 1.0), (Cone, 0.6)]),
    /* fresh lava */ (4.0, &[(Glass, 1.0), (Vent, 0.3)]),
    /* old lava */ (0.8, &[(StoneTick, 0.6), (Cone, 0.8), (Pebble, 0.5)]),
];

/// One of its grains: when, s; how long it rises and how long it takes to fall to a third; the pitch it goes from and to, Hz, and how fast; how narrow, how
/// much of it is noise, 0 to 1; how loud.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Grain {
    at: f32,
    rise: f32,
    falls: f32,
    hz: [f32; 2],
    glide: f32,
    q: f32,
    noise: f32,
    gain: f32,
}
const GRAINS: usize = 48;
/// So many heard at once: one more takes the place of the softest.
const AT_ONCE: usize = 8;
/// Samples worked out together.
const STEP: usize = 8;
#[derive(Clone, Copy, Debug, Default)]
struct Voice {
    of: Option<usize>,
    /// When it began, s.
    from: f32,
    phase: f32,
    /// (Two of them, one after the other: one alone lets far too much hiss by.)
    band: [Biquad; 2],
    /// How loud it is now.
    now: f32,
}
/// One of them, once.
#[derive(Clone, Copy, Debug)]
pub struct Rare {
    grains: [Grain; GRAINS],
    n: usize,
    next: usize,
    /// Samples played.
    at: u32,
    on: [Voice; AT_ONCE],
    noise: Noise,
    k: f32,
}
/// As one is put together.
struct Sheet {
    grains: [Grain; GRAINS],
    n: usize,
    noise: Noise,
}
impl Sheet {
    fn put(&mut self, g: Grain) {
        if self.n < GRAINS {
            self.grains[self.n] = g;
            self.n += 1;
        }
    }
    /// Somewhere between two.
    fn of(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.noise.share()
    }
    /// A knock of something hard: a short tone and a little of its touch.
    fn knock(&mut self, at: f32, hz: f32, falls: f32, gain: f32) {
        self.put(Grain { at, rise: 0.0006, falls, hz: [hz * 1.04, hz], glide: falls, q: 1.5, noise: 0.45, gain });
    }
    /// A crack: all pitches at once, dry.
    fn crack(&mut self, at: f32, hz: f32, falls: f32, gain: f32) {
        self.put(Grain { at, rise: 0.0004, falls, hz: [hz, 0.6 * hz], glide: falls, q: 0.5, noise: 1.0, gain });
    }
    /// A hiss that comes and goes.
    fn hiss(&mut self, at: f32, (rise, falls): (f32, f32), hz: f32, gain: f32) {
        self.put(Grain { at, rise, falls, hz: [hz, hz], glide: 1.0, q: 0.7, noise: 1.0, gain });
    }
    /// Something heavy met the ground.
    fn thud(&mut self, at: f32, hz: f32, falls: f32, gain: f32) {
        self.put(Grain { at, rise: 0.004, falls, hz: [1.5 * hz, hz], glide: 0.5 * falls, q: 1.0, noise: 0.3, gain });
    }
    /// So many knocks of something that rolls or falls down a slope, over `long` s, thick at first or in their middle, fewer and softer as it comes to rest.
    fn tumble(&mut self, (at, long): (f32, f32), many: usize, hz: [f32; 2], falls: f32, gain: f32) {
        for k in 0..many {
            let x = (k as f32 + self.of(0.0, 0.8)) / many as f32;
            let (when, pitch, loud) = (at + long * x.powf(1.5), self.of(hz[0], hz[1]), self.of(0.35, 1.0) * (1.0 - 0.75 * x));
            let falls = falls * self.of(0.7, 1.3);
            self.knock(when, pitch, falls, gain * loud);
        }
    }
    /// Wood or ice under strain: it sticks and slips, so many times a second, more or less evenly.
    fn creak(&mut self, at: f32, many: usize, per_s: [f32; 2], hz: f32, gain: f32) {
        let mut t = at;
        for k in 0..many {
            let x = k as f32 / many as f32;
            t += self.of(0.75, 1.25) / (per_s[0] + (per_s[1] - per_s[0]) * x);
            let pitch = hz * self.of(0.96, 1.04);
            let loud = self.of(0.6, 1.0) * (4.0 * x * (1.0 - x)).max(0.15).sqrt();
            self.put(Grain { at: t, rise: 0.001, falls: 0.012, hz: [pitch, pitch], glide: 1.0, q: 4.0, noise: 0.5, gain: gain * loud });
        }
    }
}
impl Rare {
    pub fn new(e: Event, seed: u32) -> Rare {
        let mut s = Sheet { grains: [Grain::default(); GRAINS], n: 0, noise: Noise::new(seed) };
        write(e, &mut s);
        // (In their order, whatever they were written in.)
        s.grains[..s.n].sort_unstable_by(|a, b| a.at.total_cmp(&b.at));
        Rare { grains: s.grains, n: s.n, next: 0, at: 0, on: [Voice::default(); AT_ONCE], noise: s.noise, k: gain(level(e)) }
    }
    /// s.
    pub fn length(&self) -> f32 {
        self.grains[..self.n].iter().map(|g| g.at + g.rise + 7.0 * g.falls).fold(0.0, f32::max)
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let dt = 1.0 / rate;
        // (A few samples at a time: its pitch and its fade are worked out once for them, and carried from one to the next.)
        for some in out.chunks_mut(STEP) {
            let t = self.at as f32 * dt;
            self.at += some.len() as u32;
            some.fill(0.0);
            while self.next < self.n && t >= self.grains[self.next].at {
                let softest = (0..AT_ONCE).min_by(|a, b| self.on[*a].now.total_cmp(&self.on[*b].now)).unwrap_or(0);
                self.on[softest] = Voice { of: Some(self.next), from: t, now: f32::MAX, ..Voice::default() };
                self.next += 1;
            }
            for v in &mut self.on {
                let Some(g) = v.of.map(|i| self.grains[i]) else { continue };
                let x = t - v.from;
                if x > g.rise + 7.0 * g.falls {
                    *v = Voice::default();
                    continue;
                }
                let hz = g.hz[1] + (g.hz[0] - g.hz[1]) * (-x / g.glide).exp();
                let mut hiss = 0.0;
                if g.noise > 0.0 {
                    v.band.iter_mut().for_each(|b| b.set(Kind::Band, hz, g.q, rate));
                    // (A band of noise as loud as a tone, however narrow.)
                    hiss = g.noise * 0.98 / (hz / (g.q * rate)).sqrt();
                }
                let (mut falls, by) = ((-(x - g.rise).max(0.0) / g.falls).exp(), (-dt / g.falls).exp());
                v.now = g.gain * falls;
                for (k, o) in some.iter_mut().enumerate() {
                    let x = x + k as f32 * dt;
                    let env = if x < g.rise { smooth(0.0, g.rise, x) } else { falls };
                    if x >= g.rise {
                        falls *= by;
                    }
                    let mut y = 0.0;
                    if g.noise < 1.0 {
                        y += (1.0 - g.noise) * turn(&mut v.phase, hz, rate);
                    }
                    if g.noise > 0.0 {
                        y += hiss * v.band.iter_mut().fold(self.noise.white(), |x, b| b.run(x));
                    }
                    *o += self.k * g.gain * env * y;
                }
            }
        }
        self.next < self.n || self.on.iter().any(|v| v.of.is_some())
    }
}
/// dB: what brings each to the nominal level at its loudest, or, where it is too short to be as loud, its peak to the full scale (`tests/rare.rs` tells it).
fn level(e: Event) -> f32 {
    match e {
        Bubble => 3.5,
        TrunkGroan | Pebble | Clay => 3.0,
        Crust => 1.0,
        StoneTick => 0.0,
        Cone => -1.0,
        Glass => -2.5,
        SnowSlide | Pod => -3.5,
        Branch => -4.0,
        Wings => -4.5,
        TrunkCrack => -5.0,
        IceCrack | Plunge => -6.0,
        Rockfall | Vent => -6.5,
        IceGroan => -9.0,
        Dune => -10.0,
    }
}
/// Each put together, never twice the same.
fn write(e: Event, s: &mut Sheet) {
    match e {
        IceCrack => ice_crack(s),
        IceGroan => ice_groan(s),
        StoneTick => {
            let hz = s.of(2300.0, 5200.0);
            s.knock(0.0, hz, 0.006, 1.0);
            if s.of(0.0, 1.0) < 0.5 {
                let (at, soft) = (s.of(0.12, 0.9), s.of(0.3, 0.8));
                let hz = hz * s.of(0.9, 1.15);
                s.knock(at, hz, 0.005, soft);
            }
        }
        Pebble => {
            let (many, long, hz) = (s.of(5.0, 13.0) as usize, s.of(0.7, 1.9), s.of(1100.0, 2100.0));
            s.tumble((0.0, long), many, [0.8 * hz, 1.5 * hz], 0.011, 1.0);
        }
        Rockfall => rockfall(s),
        Clay => {
            let (many, long) = (s.of(9.0, 20.0) as usize, s.of(0.9, 2.2));
            s.tumble((0.0, long), many, [420.0, 1100.0], 0.016, 0.9);
            s.hiss(0.05, (0.25, 0.25 * long), 1500.0, 0.1);
        }
        Branch => branch(s),
        Cone => cone(s),
        TrunkCrack => trunk_crack(s),
        TrunkGroan => {
            let (hz, slow, many) = (s.of(260.0, 480.0), s.of(18.0, 30.0), s.of(22.0, 44.0) as usize);
            let quick = slow * s.of(1.2, 2.2);
            s.creak(0.0, many, [slow, quick], hz, 0.9);
        }
        SnowSlide => {
            s.hiss(0.0, (0.28, 0.3), 1300.0, 0.55);
            for k in 0..3 {
                let (at, hz, loud) = (0.5 + 0.16 * k as f32 + s.of(0.0, 0.1), s.of(120.0, 200.0), s.of(0.4, 0.9));
                s.put(Grain { at, rise: 0.012, falls: 0.06, hz: [hz, hz], glide: 1.0, q: 0.8, noise: 0.9, gain: loud });
            }
        }
        Crust => crust(s),
        // (Short and dull: gas through mud, not a clear one that rings.)
        Bubble => {
            let mut at = 0.0;
            for _ in 0..s.of(1.0, 4.4) as usize {
                let (hz, loud) = (s.of(170.0, 380.0), s.of(0.45, 1.0));
                s.put(Grain { at, rise: 0.006, falls: 0.022, hz: [hz, 1.7 * hz], glide: 0.05, q: 2.0, noise: 0.4, gain: loud });
                at += s.of(0.12, 0.6);
            }
        }
        Plunge => plunge(s),
        Dune => dune(s),
        Glass => {
            for _ in 0..s.of(7.0, 22.0) as usize {
                let (at, hz, falls, loud) = (1.6 * s.of(0.0, 1.0).powf(1.6), s.of(2600.0, 8200.0), s.of(0.008, 0.045), s.of(0.15, 0.7));
                s.put(Grain { at, rise: 0.0005, falls, hz: [hz, hz], glide: 1.0, q: 3.0, noise: 0.2, gain: loud });
            }
            s.crack(0.0, 2600.0, 0.012, 0.8);
        }
        Vent => vent(s),
        Pod => {
            s.crack(0.0, 3600.0, 0.006, 1.0);
            for _ in 0..s.of(2.0, 6.0) as usize {
                let (at, hz, loud) = (s.of(0.1, 0.6), s.of(3000.0, 6000.0), s.of(0.12, 0.35));
                s.knock(at, hz, 0.004, loud);
            }
        }
        Wings => {
            let (per_s, many, hz) = (s.of(11.0, 17.0), s.of(9.0, 18.0), s.of(500.0, 900.0));
            for k in 0..many as usize {
                let (x, at) = (k as f32 / many, (k as f32 + s.of(0.0, 0.15)) / per_s);
                let loud = (1.0 - 0.8 * x) * s.of(0.7, 1.0);
                s.put(Grain { at, rise: 0.018, falls: 0.022, hz: [1.4 * hz, hz], glide: 0.03, q: 0.8, noise: 1.0, gain: loud });
            }
        }
    }
}
/// Four long strains that sink, each with its upper ones, and a creak in their middle.
fn ice_groan(s: &mut Sheet) {
    let (hz, long) = (s.of(48.0, 85.0), s.of(1.2, 2.6));
    for k in 0..4 {
        let at = long * (k as f32 + s.of(0.0, 0.6)) / 4.0;
        let (from, to) = (hz * s.of(1.05, 1.35), hz * s.of(0.8, 1.0));
        s.put(Grain { at, rise: 0.35, falls: 0.5, hz: [from, to], glide: 0.8, q: 5.0, noise: 0.45, gain: 0.9 });
        s.put(Grain { at: at + 0.1, rise: 0.2, falls: 0.35, hz: [3.1 * from, 2.9 * to], glide: 0.8, q: 6.0, noise: 0.7, gain: 0.28 });
    }
    let hz = s.of(260.0, 420.0);
    s.creak(0.5 * long, 14, [14.0, 34.0], hz, 0.22);
}
/// It knocks on a bough or two, then on the ground.
fn cone(s: &mut Sheet) {
    let taps = s.of(1.0, 4.9) as usize;
    let mut at = 0.0;
    for _ in 0..taps {
        let (hz, loud) = (s.of(2200.0, 4200.0), s.of(0.2, 0.5));
        s.crack(at, hz, 0.012, loud);
        at += s.of(0.09, 0.28);
    }
    let hz = s.of(110.0, 190.0);
    s.thud(at + 0.15, hz, 0.05, 1.0);
    s.crack(at + 0.15, 1400.0, 0.02, 0.35);
}
/// The snap, and what the trunk rings of it; sometimes a second.
fn trunk_crack(s: &mut Sheet) {
    let hz = s.of(240.0, 420.0);
    s.crack(0.0, 1700.0, 0.014, 1.0);
    s.knock(0.001, hz, 0.055, 0.8);
    s.knock(0.004, 2.3 * hz, 0.03, 0.45);
    if s.of(0.0, 1.0) < 0.4 {
        let at = s.of(0.06, 0.35);
        s.crack(at, 1500.0, 0.01, 0.35);
    }
}
/// Plates of salt that part, one by one; some creak on each other.
fn crust(s: &mut Sheet) {
    let many = s.of(2.0, 7.0) as usize;
    let mut at = 0.0;
    for _ in 0..many {
        let (hz, loud) = (s.of(3400.0, 7000.0), s.of(0.3, 1.0));
        s.knock(at, hz, 0.0035, loud);
        at += s.of(0.05, 0.7);
    }
    if s.of(0.0, 1.0) < 0.5 {
        let hz = s.of(1500.0, 2600.0);
        s.creak(at, 16, [45.0, 85.0], hz, 0.45);
    }
}
/// It goes in, the water closes over it, bubbles come up.
fn plunge(s: &mut Sheet) {
    s.crack(0.0, 900.0, 0.03, 0.7);
    s.hiss(0.01, (0.07, 0.16), 1100.0, 0.8);
    s.thud(0.03, 130.0, 0.07, 0.7);
    for _ in 0..7 {
        let (at, hz, loud) = (s.of(0.12, 0.8), s.of(380.0, 1000.0), s.of(0.1, 0.35));
        s.put(Grain { at, rise: 0.004, falls: 0.02, hz: [hz, 1.3 * hz], glide: 0.03, q: 2.0, noise: 0.35, gain: loud });
    }
}
/// Gas that breaks through melt.
fn vent(s: &mut Sheet) {
    let long = s.of(0.5, 1.3);
    s.hiss(0.0, (0.04, 0.6 * long), 700.0, 0.6);
    s.hiss(0.05, (0.15, 0.5 * long), 2800.0, 0.25);
    s.thud(0.0, 55.0, 0.2, 0.7);
    // (It sputters: gas that breaks through melt, never one smooth breath.)
    for k in 0..16 {
        let x = (k as f32 + s.of(0.0, 0.9)) / 16.0;
        let (hz, loud) = (s.of(260.0, 900.0), s.of(0.3, 1.0) * (1.0 - 0.8 * x));
        s.put(Grain { at: 1.8 * long * x, rise: 0.008, falls: 0.03 + 0.01 * (k % 4) as f32, hz: [1.3 * hz, hz], glide: 0.05, q: 0.8, noise: 0.95, gain: loud });
    }
}
/// 70 to 105 Hz, its fainter tones over it, for as long as its sand slides.
fn dune(s: &mut Sheet) {
    let (hz, long) = (s.of(70.0, 105.0), s.of(9.0, 18.0));
    for (times, loud) in [(1.0, 0.9), (1.004, 0.5), (2.0, 0.22), (3.0, 0.09)] {
        s.put(Grain { at: 0.0, rise: 0.4 * long, falls: 0.22 * long, hz: [hz * times * 0.97, hz * times], glide: 0.3 * long, q: 14.0, noise: 0.3, gain: loud });
    }
    s.hiss(0.0, (0.4 * long, 0.2 * long), 2600.0, 0.05);
}
/// A snap, then its highs before its lows as they run through the sheet, given back once or twice by its far edges; and under it the whole sheet's blow.
fn ice_crack(s: &mut Sheet) {
    s.crack(0.0, 3200.0, 0.01, 0.7);
    let (mut at, mut loud) = (0.004, 0.9);
    for _ in 0..s.of(2.0, 4.9) as usize {
        let (from, to, falls) = (s.of(3200.0, 5200.0), s.of(170.0, 320.0), s.of(0.07, 0.16));
        s.put(Grain { at, rise: 0.001, falls, hz: [from, to], glide: 0.022, q: 6.0, noise: 0.25, gain: loud });
        at += s.of(0.07, 0.3);
        loud *= s.of(0.35, 0.65);
    }
    let hz = s.of(45.0, 70.0);
    s.thud(0.03, hz, 0.35, 0.8);
}
/// A block comes off, strikes, and takes others with it down the slope.
fn rockfall(s: &mut Sheet) {
    let long = s.of(2.6, 5.0);
    s.crack(0.0, 1100.0, 0.03, 0.8);
    let at = s.of(0.4, 0.9);
    s.thud(at, 75.0, 0.16, 1.0);
    s.crack(at, 700.0, 0.05, 0.8);
    for k in 0..4 {
        let (when, hz, loud) = (at + 0.25 * long * (k as f32 + s.of(0.3, 1.0)), s.of(60.0, 130.0), s.of(0.25, 0.6));
        s.thud(when, hz, 0.08, loud);
    }
    s.tumble((at + 0.05, long), 34, [230.0, 900.0], 0.03, 0.85);
    s.hiss(at, (0.4, 0.25 * long), 420.0, 0.16);
    s.hiss(at, (0.6, 0.25 * long), 90.0, 0.3);
}
/// It gives, breaks, goes down through the leaves and meets the ground.
fn branch(s: &mut Sheet) {
    let hz = s.of(320.0, 520.0);
    s.creak(0.0, 9, [16.0, 40.0], hz, 0.3);
    let at = s.of(0.42, 0.6);
    for k in 0..3 {
        let (when, hz, loud) = (at + 0.03 * k as f32 + s.of(0.0, 0.02), s.of(1300.0, 2300.0), s.of(0.5, 1.0));
        s.crack(when, hz, 0.016, loud);
    }
    let falls = s.of(0.7, 1.4);
    for k in 0..6 {
        let (when, hz, loud) = (at + 0.15 + falls * (k as f32 + s.of(0.0, 0.8)) / 6.0, s.of(2400.0, 4200.0), s.of(0.12, 0.4));
        s.hiss(when, (0.04, 0.09), hz, loud);
    }
    let down = at + 0.2 + falls;
    s.thud(down, 85.0, 0.09, 0.9);
    s.crack(down, 900.0, 0.03, 0.5);
    let last = down + s.of(0.08, 0.2);
    s.crack(last, 1500.0, 0.02, 0.3);
}
