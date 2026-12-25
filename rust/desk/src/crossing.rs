//! One in the water of an open gate (`sim::passing`): gone through it into the place behind it, or round the gate to its back; which side of the water
//! the eye is on; what of one is cut away there; the outline left in it as one comes out. Told to the card each frame (`draw::through`).
use draw::through::{Block, Cut, LIMBS, LOOK, Shown};
use sim::passing::{STEPS_OUT, THROUGH, WIDE, eye_held, eye_within, goes_through};
use sim::rig::smooth;
use world::moment::At;

use crate::flown::Flown;
use crate::gated::BALL;

/// How long the outline takes to close in, s (the owner's second clip: some 0.6).
pub const CLOSES: f64 = 0.6;
/// How soon the place comes or goes where the eye does not go through the water itself (the camera was behind the gate already), s; this near the water it does.
const TURNS: f64 = 0.25;
/// How soon the camera comes round to its side of the water as it opens or shuts, s.
const COMES_ROUND: f64 = 0.3;
const AT_IT: f64 = 0.5;
/// Past the water by this much, m, the eye sees nothing of the world through it (`pass/beyond.wgsl`: 0.4).
const NOTHING: f64 = 0.45;
/// How near the camera is to one's own eyes as one begins to fade before it, and as nothing is left of one, m.
const FADES: [f64; 2] = [1.6, 0.8];
/// How fast the place's streaks drift, m/s, and how much faster as the wormhole is about to take one.
const DRIFTS: f64 = 0.7;
const RUSHES: f64 = 9.0;

#[derive(Default)]
pub struct Crossing {
    /// Gone through the water from before it: in the place behind it.
    pub within: bool,
    /// All of one is through it, and the wormhole about to take one: one goes on by oneself.
    led: bool,
    /// Gone through it this frame, or in there since before: no walk round its back.
    pub(crate) through: bool,
    /// Gone round the gate to its back.
    round: bool,
    /// Whether the eye is past the water, how much the place is all it sees, how far its streaks have drifted.
    eye: bool,
    much: f64,
    drift: f64,
    /// How much the camera is held on its side of the water, 0 to 1, and how high the water's middle is or last was.
    held: f64,
    centre: f64,
    /// The outline of who came out, how long ago, s.
    left: Option<(Limbs, f64)>,
}
/// How a gate's water is seen, in the gate's frame, m.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// How high its middle is; none: no water one may go through.
    pub water: Option<f64>,
    /// One's own eyes, and the eye the frame is drawn from.
    pub own: Option<[f64; 3]>,
    pub eye: [f64; 3],
    /// The gate in the view; a map open; a trip's white or its tunnel over it all.
    pub in_view: bool,
    pub map: bool,
    pub hidden: bool,
}
/// Limbs as lines in the water: from here to there, how thick, m.
pub type Limbs = ([[f32; 4]; LIMBS], [f32; LIMBS]);

impl Crossing {
    /// In the place behind the water of the gate one comes out of, the eye there already.
    pub(crate) fn arrives(&mut self) {
        *self = Crossing { within: true, eye: true, much: 1.0, held: 1.0, ..Crossing::default() };
    }
    /// All of one gone through the water, one goes on by oneself, `at`: where one is from the gate; told while the world there is being made.
    pub(crate) fn leads_on(&mut self, at: Option<[f64; 2]>) {
        self.led |= self.within && at.is_some_and(|[_, z]| z < -THROUGH);
    }
    /// One's outline left in the water, from now on.
    pub fn leaves(&mut self, limbs: Limbs) {
        self.left = Some((limbs, 0.0));
    }
    /// What the card is told of it, `s` seconds after the last, and which of it is drawn.
    pub fn told(&mut self, seen: &Seen, s: f64) -> (Block, Shown) {
        self.left = self.left.take().map(|(l, t)| (l, t + s)).filter(|l| l.1 < CLOSES);
        let (Some(centre), Some(own)) = (seen.water, seen.own) else {
            (self.eye, self.much) = (false, 0.0);
            return Default::default();
        };
        let ([ex, ey, ez], wide) = (seen.eye, sim::horizon::told::HORIZON_RADIUS);
        let within = !seen.map && !self.round && eye_within(own, seen.eye, centre);
        if within != self.eye {
            self.eye = within;
            if ez.abs() < AT_IT {
                self.much = f64::from(within);
            }
        }
        self.much = (self.much + s / TURNS * if within { 1.0 } else { -1.0 }).clamp(0.0, 1.0);
        self.drift += s * (DRIFTS + RUSHES * if self.within { smooth(0.7, sim::passing::TAKES, -ez) } else { 0.0 });
        let by_it = own[0].abs() < WIDE + 0.15;
        let cut = match (self.round, self.within || by_it) {
            (false, true) => Cut::Through,
            (true, true) if own[2] > -1.0 => Cut::Behind,
            _ => Cut::None,
        };
        let mut told = Block {
            eye: [f64::from(within), self.much, self.drift, f64::from(!self.round)].map(|v| v as f32),
            ring: [centre as f32, wide as f32, cut as u8 as f32, 0.0],
            look: LOOK,
            ..Block::default()
        };
        // (The camera come up to him, on its way into his eyes: he fades into the place, never his inside seen.)
        let far = base::sums::length([0, 1, 2].map(|k| seen.eye[k] - own[k]));
        told.look.over_him += (1.0 - LOOK.over_him) * smooth(FADES[1], FADES[0], far) as f32;
        if let Some(((limbs, thick), t)) = &self.left {
            (told.limbs, told.thick, told.left[0]) = (*limbs, *thick, (t / CLOSES) as f32);
        }
        let alone = within && self.much >= 1.0 && ez < -NOTHING && !seen.hidden;
        let near = !self.round && ez > 0.0 && ez < 0.6 && ex.hypot(ey - centre) < wide + 0.5;
        (told, Shown { place: within || self.much > 0.0 || near, outline: self.left.is_some() && seen.in_view, alone, within })
    }
}

impl Flown {
    /// How high the middle of the gate's water is, where one is on foot by a gate whose wormhole is calm: water one may go through.
    fn water(&self) -> Option<f64> {
        let g = self.gated.as_ref().filter(|_| self.walks && !self.seated && !self.walking.is_aboard())?;
        g.dialled.as_ref()?.moves?.wormhole.filter(|w| w.ready)?;
        self.by_gate().map(|_| g.horizon.centre())
    }
    /// One's own eyes in the gate's frame, m.
    fn own_eyes(&self) -> Option<[f64; 3]> {
        self.walking.feet().map(|[x, y, z]| [x, y + crate::walking::EYES, z])
    }
    /// A frame of it, once one has moved: `at`, where one is from the gate, `before`, how far before it one was; `takes`: whether its wormhole takes one.
    pub(crate) fn crosses(&mut self, at: Option<[f64; 2]>, before: Option<f64>, takes: bool) {
        let (water, dt) = (self.water(), self.when.since);
        let c = &mut self.crossing;
        c.centre = water.unwrap_or(c.centre);
        c.held = (c.held + dt / COMES_ROUND * if water.is_some() { 1.0 } else { -1.0 }).clamp(0.0, 1.0);
        c.through = c.within;
        c.led &= c.within && water.is_some();
        let Some([x, z]) = at else { return (c.within, c.round, c.held) = (false, false, 0.0) };
        if water.is_none() {
            // (It shut with one in there: put back out before it.)
            if std::mem::take(&mut c.within) {
                let yaw = self.at.yaw;
                self.put_by_gate([x, STEPS_OUT.stops], yaw);
                self.trip.before = None;
            } else {
                c.round = z < 0.0;
            }
            return;
        }
        let came = !c.within && takes && before.is_some_and(|b| goes_through(x, b, z));
        let out = c.within && z > 0.0;
        if came {
            (c.within, c.through) = (true, true);
        } else if out {
            c.within = false;
            c.left = self.walking.person.as_ref().and_then(|p| p.outline()).map(|l| (l, 0.0));
        }
        c.round = !c.within && z < 0.0;
        if came || out {
            self.touch(x);
        }
    }
    /// The camera's place while the water is open: after one through it, or kept on one's side of it.
    pub(crate) fn eye_by_the_water(&self, at: At) -> At {
        let c = &self.crossing;
        let (Some(own), false, None, true) = (self.own_eyes(), c.round, self.walking.map_eye, c.held > 0.0) else { return at };
        let (chart, r) = (&self.over.under.chart, self.over.radius());
        let [x, z] = chart.flat(at.up, r);
        let was = [x, at.y, z];
        let there = eye_held(own, was, self.water().unwrap_or(c.centre));
        let much = smooth(0.0, 1.0, c.held);
        let held = [0, 1, 2].map(|k| was[k] + (there[k] - was[k]) * much);
        if held == was { at } else { At { up: chart.way([held[0], held[2]], r), y: held[1], ..at } }
    }
    /// How far before the gate the eye is that the frame is drawn from, m: one's own where one sees through one's own eyes.
    pub(crate) fn eye_before(&self) -> Option<f64> {
        let eye = self.eye_on_foot()?;
        Some(self.over.under.chart.flat(eye.up, self.over.radius())[1])
    }
    /// Told to the card, `s` seconds after the last: the eye is where the frame is drawn from.
    pub(crate) fn beyond_beat(&mut self, scene: &mut draw::scene::Scene, queue: &wgpu::Queue, s: f64) {
        let [x, z] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let mut c = std::mem::take(&mut self.crossing);
        // (The world drawn on under the white of a trip's end: all of it is on the card as the eye comes to the water.)
        let (told, shown) = c.told(&Seen {
            water: self.water(),
            // (None of the place for a camera still on its way round from behind the gate.)
            own: self.own_eyes().filter(|_| c.within || c.round || c.held >= 1.0),
            eye: [x, self.at.y, z],
            in_view: self.sight.shows(BALL.0, BALL.1),
            map: self.walking.map_eye.is_some(),
            hidden: self.trip.covers(),
        }, s);
        self.crossing = c;
        scene.through_told(queue, &told, shown);
    }
    /// Whether one goes in or comes out by oneself: nothing is taken from the player.
    pub(crate) fn is_led(&self) -> bool {
        self.crossing.led || self.trip.comes_out()
    }
    /// The way one goes by oneself, as one faces (to one's right, back): on into the wormhole, or straight out of the gate; none, one's own.
    pub(crate) fn led_way(&mut self, s: f64) -> Option<[f64; 2]> {
        let ahead = [self.at.yaw.sin(), -self.at.yaw.cos()];
        let out = self.by_gate().is_some_and(|at| self.trip.steps_out(at[1], s));
        if out { Some(ahead.map(|v| -v)) } else { self.crossing.led.then_some(ahead) }
    }
    /// Whether nothing of him is to be drawn: all of him past the water and the eye not, or the eye come to his own.
    pub(crate) fn out_of_sight(&self) -> bool {
        let c = &self.crossing;
        self.walking.is_nearly_in() || c.within && !c.eye && self.own_eyes().is_some_and(|e| e[2] < -1.2)
    }
}
