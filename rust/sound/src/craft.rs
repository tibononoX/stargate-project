//! The ships heard, what is each one's own in `ships.rs`. The jumper (docs/systems/the-jumper-heard.md): its hum and its pods' drive, the notes and the noise measured in the show and in the owner's reference as
//! the web made them, from each side of it, unlike each other; its power up and down, its pods, its ramp, its lamps. Inside, its walls keep most of its highs
//! out and its cabin's own air is round one, in space too; outside, all of it, from where it is. How hard it goes is told by ear, and from outside how
//! fast: the air torn past it (`air.rs`), of which its cabin has a trace.
use crate::BLOCK;
use crate::clips::Clips;
use crate::dsp::{Biquad, Kind, Noise, OnePole, Swell, turn};
use crate::made::{ClipPlay, Drive};

mod air;
pub mod breaks;
pub mod leak;
mod made;
pub mod rush;
mod ships;
mod tears;
pub mod travels;
pub mod tried;
pub mod voice;
pub use made::{MADE, recording};
pub(crate) use ships::Own;
pub use ships::Ship;
use voice::{Over, Voice};

/// Its two sides a little apart in pitch: heard to turn slowly round one, never the same note in both ears.
const APART: f32 = 0.0011;
/// What of the air outside is felt in its cabin at its most speed: dull, under so many Hz, and well under its engine at rest.
const HULL: f32 = 220.0;
const TRACE: f32 = 0.09;
/// So much louder its engine, from within and from outside, and so much of the air torn past it is heard from outside (the owner, 2026-12-28: that wind quieter, the engines a bit louder):
/// 3 dB more, 9 dB less. Said here and not in the table: the ear gets used to an engine as loud as that, and evens out what is told it there.
const LOUDER: f32 = 1.41;
const WIND: f32 = 0.35;

/// One of its sides (0 its left, 1 its right): its hum, its drive, the air over its hull; `aboard`, through its walls, its cabin's own air with it.
#[derive(Clone, Copy, Debug)]
pub struct Engine {
    /// How hard it strains, how hard the air presses on it, how far up it is wound, how far its pods are out, how much it moves about in hover, how far its ramp is
    /// down: each 0 to 1.
    pub strain: f32,
    pub press: f32,
    pub up: f32,
    pub pods: f32,
    pub moves: f32,
    pub open: f32,
    aboard: bool,
    own: &'static Own,
    /// What is set of it by hand, over that.
    over: Over,
    apart: f32,
    loops: [ClipPlay; 2],
    /// Each of those eased, in their order.
    eased: [OnePole; 6],
    noise: Noise,
    whine: Biquad,
    whistle: Biquad,
    /// Where its whistle is, 0 to 1.
    effort: OnePole,
    air: air::Air,
    walls: [Biquad; 3],
    vent: [Biquad; 2],
    swells: [Swell; 2],
    drift: (Swell, Noise),
    phase: [f32; 2],
    /// The rate its filters are made for.
    rate: f32,
}
/// How fast each of what it is told is followed, Hz.
const EASES: [f32; 6] = [2.0, 6.0, 6.0, 3.0, 0.7, 3.0];
/// The whistle in a drive: its Hz at rest, so many octaves up pushed hardest; how fast it follows, Hz, so that it is heard to go there; how sharp it is; how far it wanders, octaves.
const WHISTLE: (f32, f32) = (700.0, 1.6);
const FOLLOWS: f32 = 0.3;
const SHARP: f32 = 2.2;
const WANDERS: f32 = 1.6;
/// The drift of its pitch, the same on both its sides (apart, they beat): to another so many times a second, so far at the most.
const DRIFT: (f32, f32) = (0.5, 0.15);
impl Engine {
    /// One side of the jumper's.
    pub fn new(clips: &Clips, side: usize, aboard: bool, seed: u32, rate: f32) -> Engine {
        Engine::of((Ship::Jumper, &Ship::Jumper.voice()), clips, side, aboard, seed, rate)
    }
    /// One side of a ship's by its figures, its loops among those read (`made::recording`); silent of them where they are not.
    pub fn of((ship, voice): (Ship, &Voice), clips: &Clips, side: usize, aboard: bool, seed: u32, rate: f32) -> Engine {
        let (side, own) = (side % 2, ship.own());
        let mut noise = Noise::new(seed ^ (0x51 + side as u32));
        let of = |name: &str| {
            let clip = clips.find(&format!("{} {side}", ship.recording(name))).unwrap_or(usize::MAX);
            // (Begun in the middle of it for one of its sides: the two never meet.)
            ClipPlay { clip, at: clips.pcm.get(clip).map_or(0.0, |p| f64::from(0.37 * own.apart) * side as f64 * p.len() as f64), pitch: 1.0, looped: true }
        };
        let swells = [Swell::new(0.13, 0.12, &mut noise), Swell::new(0.21, 0.14, &mut noise)];
        let air = air::Air::new(&mut noise);
        let mut same = Noise::new(seed ^ 0xd1);
        let drift = (Swell::new(DRIFT.0, DRIFT.1, &mut same), same);
        let mut e = Engine {
            strain: 0.0,
            press: 0.0,
            up: 1.0,
            pods: 0.0,
            moves: 0.0,
            open: 0.0,
            aboard,
            own,
            over: voice.over(ship),
            apart: 1.0 + own.apart * APART * (2.0 * side as f32 - 1.0),
            loops: [of("hum"), of("drive")],
            eased: Default::default(),
            noise,
            whine: Biquad::default(),
            whistle: Biquad::default(),
            effort: OnePole::default(),
            air,
            walls: Default::default(),
            vent: Default::default(),
            swells,
            drift,
            phase: [0.0; 2],
            rate,
        };
        e.tune(rate);
        e.eased[2].y = 1.0;
        e
    }
    /// Its filters for the rate it is played at.
    fn tune(&mut self, rate: f32) {
        self.rate = rate;
        self.eased.iter_mut().zip(EASES).for_each(|(e, hz)| e.k = OnePole::new(hz, rate / BLOCK as f32).k);
        // (Slower than `OnePole::new` goes.)
        self.effort.k = 1.0 - (-std::f32::consts::TAU * FOLLOWS * BLOCK as f32 / rate).exp();
        self.walls[2].set(Kind::Low, HULL, 0.6, rate);
        self.vent[0].set(Kind::High, 90.0, 0.6, rate);
        self.vent[1].set(Kind::Low, 450.0, 0.5, rate);
    }
    /// The same, as it is when it is first heard: at a hatch, it is not started again.
    pub fn as_it_is(mut self, d: Drive) -> Engine {
        let d = [d.a, d.b, d.c, d.d, d.e, d.f];
        [self.strain, self.press, self.up, self.pods, self.moves, self.open] = d;
        self.eased.iter_mut().zip(d).for_each(|(e, d)| e.y = d.clamp(0.0, 1.0));
        self.effort.y = self.works();
        self
    }
    /// How hard its drive works, 0 to 1: pushed, or holding it up, or holding its speed in flight mode; none as it stands.
    fn works(&self) -> f32 {
        let [strain, _, up, pods, moves, _] = self.eased.each_ref().map(|e| e.y);
        up * strain.max(0.5 * pods).max(0.4 * moves)
    }
    pub fn fill(&mut self, out: &mut [f32], clips: &Clips, rate: f32) -> bool {
        if rate != self.rate {
            self.tune(rate);
        }
        let asked = [self.strain, self.press, self.up, self.pods, self.moves, self.open];
        let was: [f32; 6] = std::array::from_fn(|k| self.eased[k].y);
        let now: [f32; 6] = std::array::from_fn(|k| self.eased[k].low(asked[k].clamp(0.0, 1.0)));
        let dt = out.len() as f32 / rate;
        let (own, set) = (self.own, self.over);
        let pushed = own.pushed * set.answer;
        let breath: [f32; 2] = std::array::from_fn(|k| self.swells[k].on(dt, &mut self.noise));
        let drift = self.drift.0.on(dt, &mut self.drift.1);
        // How loud each is, for what it does then: its hum, its drive, its turbines winding, the air over it, its cabin's.
        let without = usize::from(!self.aboard);
        let levels = |[strain, press, up, pods, moves, _]: [f32; 6]| {
            let over = press.sqrt();
            let up2 = up * up.sqrt();
            let works = if self.aboard { strain } else { strain.max(own.held * over) };
            [
                up2 * (1.0 - (1.0 - own.hum_out) * pods) * (1.0 + own.hovering[1] * moves) * (1.0 + pushed * strain) * 0.62 * own.hums[without] * set.hum * set.engine,
                up2 * (own.coasts + (1.0 - own.coasts) * works.powf(0.8) * set.answer) * (0.5 + 0.5 * pods) * own.drives[without] * set.engine,
                (0.24 * up * (1.0 - up) + 0.025 * up * strain) * set.whine * set.engine,
                if self.aboard { TRACE * over * over.sqrt() } else { 0.0 },
                if self.aboard { 0.14 } else { 0.0 },
            ]
        };
        let (a, b) = (levels(was), levels(now));
        let [strain, press, up, pods, moves, open] = now;
        let over = press.sqrt();
        let spool = (own.spool + (1.0 - own.spool) * up) * self.apart * set.depth;
        self.loops[0].pitch = spool * (1.0 + own.hovering[0] * moves);
        self.loops[1].pitch = spool * (own.pods_in + (1.0 - own.pods_in) * pods) * (1.0 + own.throttle * set.answer * strain) * (1.0 + own.drifts * (drift - 1.0));
        let mut both = [[0.0f32; BLOCK]; 2];
        let n = out.len().min(BLOCK);
        for (l, to) in self.loops.iter_mut().zip(&mut both) {
            l.fill(&mut to[..n], clips, rate);
        }
        self.whistled(&mut both[1][..n], drift, rate);
        if self.aboard {
            let [shut, wide] = [own.walls[0] * set.walls, own.walls[1].max(own.walls[0] * set.walls)];
            let hz = shut * (wide / shut).powf(open);
            self.walls[0].set(Kind::Low, hz, 0.6, rate);
            self.walls[1].set(Kind::Low, 1.4 * hz, 0.6, rate);
        }
        self.whine.set(Kind::Band, (2200.0 + 1500.0 * strain) * (0.2 + 0.8 * up), 2.5, rate);
        let mut torn = [0.0f32; BLOCK];
        if !self.aboard {
            self.air.add(&mut torn[..n], over, &mut self.noise, rate);
        }
        for (k, o) in out[..n].iter_mut().enumerate() {
            let t = k as f32 / n as f32;
            let l = |i: usize| a[i] + (b[i] - a[i]) * t;
            // (It labours as it is pushed: some beats a second, and a slow turning over.)
            let [beats, more, much] = own.labours;
            let labours = 1.0 + much * set.throb * strain * turn(&mut self.phase[0], beats + more * strain, rate) + 0.06 * turn(&mut self.phase[1], 0.7 + 0.5 * strain, rate);
            let (white, pink) = (self.noise.white(), self.noise.pink());
            // (A hum that is in its cabin itself is not behind its walls.)
            let hum = both[0][k] * l(0) * breath[0] * LOUDER;
            let (behind, within) = if self.aboard && own.hums_within { (0.0, hum) } else { (hum, 0.0) };
            let engine = behind + (both[1][k] * l(1) * breath[1] * labours + self.whine.run(white) * l(2)) * LOUDER;
            *o = if self.aboard {
                let x = self.walls[0].run(engine);
                self.walls[1].run(x) * 1.25 + within + self.walls[2].run(pink) * l(3) + self.vented(pink) * l(4)
            } else {
                engine + torn[k] * WIND
            };
            *o = (0.9 * *o).tanh();
        }
        true
    }
    /// The whistle in its drive: a breath of it stands out, climbing as it is pushed and sinking as it is eased, most while it does (docs/teltak-plan/sounds.md).
    fn whistled(&mut self, drive: &mut [f32], drift: f32, rate: f32) {
        let [steady, moved] = self.over.whistles;
        if moved <= 0.0 {
            return;
        }
        let works = self.works();
        let is = self.effort.low(works);
        let stands = steady + (moved - steady) * (3.0 * (works - is).abs()).min(1.0);
        let hz = WHISTLE.0 * (WHISTLE.1 * is + WANDERS * (drift - 1.0)).exp2() * (0.4 + 0.6 * self.eased[2].y) * self.over.depth;
        self.whistle.set(Kind::Peak(stands), hz, SHARP, rate);
        self.whistle.block(drive);
    }
    fn vented(&mut self, x: f32) -> f32 {
        let x = self.vent[0].run(x);
        self.vent[1].run(x)
    }
}

/// What is heard of it once: its power coming up, going down; its pods going out, in; its ramp on its way, its ramp at its stop; its lamps coming on, those overhead
/// aft and in its cockpit, its side lamps, its dashboard.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Shot {
    PowersUp,
    PowersDown,
    PodsOut,
    PodsIn,
    Ramp,
    RampStops,
    LampsAft,
    LampsFore,
    LampsSide,
    LampsDash,
    /// Its landing gear, with what slides aside with it; its other door; the keys its pilot presses for its power; its screens, as they change.
    Slide,
    Door,
    Keys,
    Screen,
    /// It comes down on the ground.
    Settles,
}
impl Shot {
    /// Its row in the table, its recording's name among its ship's (a ship with none of that name: nothing); how loud it is to who is aboard, dB over what it is a metre from it outside; whether it is heard whole from
    /// there: part of the cabin one is in, not through its walls.
    pub fn told(self) -> (&'static str, &'static str, f32, bool) {
        match self {
            Shot::PowersUp => ("jumper's power", "powers up", -15.0, false),
            Shot::PowersDown => ("jumper's power", "powers down", -15.0, false),
            Shot::Settles => ("jumper's power", "settles", -15.0, false),
            Shot::PodsOut => ("jumper's pods", "pods out", -14.0, false),
            Shot::PodsIn => ("jumper's pods", "pods in", -14.0, false),
            Shot::Ramp => ("ramp", "ramp", -6.0, true),
            Shot::RampStops => ("ramp", "ramp stops", -6.0, true),
            Shot::LampsAft => ("jumper's lamps", "lamps aft", 8.0, true),
            Shot::LampsFore => ("jumper's lamps", "lamps fore", 8.0, true),
            Shot::LampsSide => ("jumper's lamps", "lamps side", 8.0, true),
            Shot::LampsDash => ("jumper's lamps", "lamps dash", 8.0, true),
            Shot::Slide => ("ramp", "slide", -8.0, true),
            Shot::Door => ("ramp", "door", -8.0, true),
            Shot::Keys => ("jumper's lamps", "keys", 2.0, true),
            Shot::Screen => ("jumper's lamps", "screen", 2.0, true),
        }
    }
    /// Where it is from who is aboard: to its left, over them, along to its nose; whether each of its sides has its own.
    pub fn from_within(self, ship: Ship) -> ([f64; 3], bool) {
        match self {
            Shot::PowersUp | Shot::PowersDown | Shot::Settles | Shot::PodsOut | Shot::PodsIn => ([0.94, 0.0, -0.34], true),
            Shot::Ramp | Shot::RampStops | Shot::Slide => {
                let ([_, over, nose], each) = ship.own().way_in_within;
                ([each, over, nose], true)
            }
            Shot::Door => ([0.3, -0.1, -0.95], true),
            Shot::Keys | Shot::Screen => ([0.12, -0.35, 0.9], true),
            Shot::LampsAft => ([0.0, 0.5, -0.85], false),
            Shot::LampsFore => ([0.0, 0.85, 0.5], false),
            Shot::LampsSide => ([0.0, 0.2, 0.4], false),
            Shot::LampsDash => ([0.0, -0.3, 0.95], false),
        }
    }
}
/// What of it does what is heard once: powered; how fast its pods and its ramp go (out and down over none); its lamps lit, overhead aft and fore, at its sides, its
/// dashboard's.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Does {
    pub on: bool,
    pub pods: f32,
    pub ramp: f32,
    pub lamps: [bool; 4],
    /// How fast its landing gear goes, with what slides aside with it, and its other door.
    pub slide: f32,
    pub door: f32,
    /// Down on the ground, its engine holding it no more.
    pub down: bool,
}
impl Does {
    /// What is heard as it goes from one to another (the web's `craftShots`).
    pub fn heard(was: &Does, now: &Does, mut each: impl FnMut(Shot)) {
        if was.on != now.on {
            each(if now.on { Shot::PowersUp } else { Shot::PowersDown });
        }
        if now.on && now.down && !was.down {
            each(Shot::Settles);
        }
        // (As it sets off, or turns back on its way.)
        let off = |a: f32, b: f32| b != 0.0 && (a == 0.0 || a.signum() != b.signum());
        if off(was.pods, now.pods) {
            each(if now.pods > 0.0 { Shot::PodsOut } else { Shot::PodsIn });
        }
        if off(was.ramp, now.ramp) {
            each(Shot::Ramp);
        } else if was.ramp != 0.0 && now.ramp == 0.0 {
            each(Shot::RampStops);
        }
        for (was, now, s) in [(was.slide, now.slide, Shot::Slide), (was.door, now.door, Shot::Door)] {
            if off(was, now) {
                each(s);
            }
        }
        for (k, s) in [Shot::LampsAft, Shot::LampsFore, Shot::LampsSide, Shot::LampsDash].into_iter().enumerate() {
            if now.lamps[k] && !was.lamps[k] {
                each(s);
            }
        }
    }
}
/// What its walls let through of what is heard once, Hz.
pub const THROUGH_WALLS: f32 = 1300.0;
