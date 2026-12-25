//! One in the water of an open gate (`sim::passing`): gone through it into the place behind it, or round the gate to its back; which side of the water
//! the eye is on; what of one is cut away there; the outline left in it as one comes out. Told to the card each frame (`draw::through`).
use draw::through::{Block, Cut, LIMBS, Shown};
use sim::passing::{STEPS_OUT, WIDE, eye_held, eye_within, goes_through};
use sim::rig::smooth;
use world::moment::At;

use crate::flown::Flown;
use crate::gated::BALL;

/// How long the outline takes to close in, s (the owner's second clip: some 0.6).
const CLOSES: f64 = 0.6;
/// How soon the place comes or goes where the eye does not go through the water itself (the camera was behind the gate already), s; this near the water it does.
const TURNS: f64 = 0.25;
const AT_IT: f64 = 0.5;
/// Past the water by this much, m, the eye sees nothing of the world through it (`pass/beyond.wgsl`: 0.4).
const NOTHING: f64 = 0.45;
/// How fast the place's streaks drift, m/s, and how much faster as the wormhole is about to take one.
const DRIFTS: f64 = 0.7;
const RUSHES: f64 = 9.0;

#[derive(Default)]
pub struct Crossing {
    /// Gone through the water from before it: in the place behind it.
    pub within: bool,
    /// Gone through it this frame, or in there since before: no walk round its back.
    pub(crate) through: bool,
    /// Gone round the gate to its back.
    round: bool,
    /// Whether the eye is past the water, how much the place is all it sees, how far its streaks have drifted.
    eye: bool,
    much: f64,
    drift: f64,
    /// The outline of who came out, how long ago, s.
    left: Option<(Limbs, f64)>,
}
/// Limbs as lines in the water: from here to there, how thick, m.
pub type Limbs = ([[f32; 4]; LIMBS], [f32; LIMBS]);

impl Crossing {
    /// In the place behind the water of the gate one comes out of, the eye there already.
    pub(crate) fn arrived() -> Crossing {
        Crossing { within: true, eye: true, much: 1.0, ..Crossing::default() }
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
        let water = self.water().is_some();
        let c = &mut self.crossing;
        c.through = c.within;
        let Some([x, z]) = at else { return (c.within, c.round) = (false, false) };
        if !water {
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
        let (Some(centre), Some(own), false, None) = (self.water(), self.own_eyes(), self.crossing.round, self.walking.map_eye) else { return at };
        let (chart, r) = (&self.over.under.chart, self.over.radius());
        let [x, z] = chart.flat(at.up, r);
        let was = [x, at.y, z];
        let held = eye_held(own, was, centre);
        if held == was { at } else { At { up: chart.way([held[0], held[2]], r), y: held[1], ..at } }
    }
    /// How far before the gate the eye is that the frame is drawn from, m: one's own where one sees through one's own eyes.
    pub(crate) fn eye_before(&self) -> Option<f64> {
        let eye = self.eye_on_foot()?;
        Some(self.over.under.chart.flat(eye.up, self.over.radius())[1])
    }
    /// Told to the card, `s` seconds after the last: the eye is where the frame is drawn from.
    pub(crate) fn beyond_beat(&mut self, scene: &mut draw::scene::Scene, queue: &wgpu::Queue, s: f64) {
        let (water, own) = (self.water(), self.own_eyes());
        let [ex, ez] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let eye = [ex, self.at.y, ez];
        let in_view = self.sight.shows(BALL.0, BALL.1);
        let (covers, map) = (self.trip.covers(), self.walking.map_eye.is_some());
        let c = &mut self.crossing;
        c.left = c.left.take().map(|(l, t)| (l, t + s)).filter(|l| l.1 < CLOSES);
        let (Some(centre), Some(own)) = (water, own) else {
            (c.eye, c.much) = (false, 0.0);
            return scene.through_told(queue, &Block::default(), Shown::default());
        };
        let within = !map && !c.round && eye_within(own, eye, centre);
        if within != c.eye {
            c.eye = within;
            if ez.abs() < AT_IT {
                c.much = f64::from(within);
            }
        }
        c.much = (c.much + s / TURNS * if within { 1.0 } else { -1.0 }).clamp(0.0, 1.0);
        c.drift += s * (DRIFTS + RUSHES * if c.within { smooth(0.7, sim::passing::TAKES, -ez) } else { 0.0 });
        let by_it = own[0].abs() < WIDE + 0.15;
        let cut = match (c.round, c.within || by_it) {
            (false, true) => Cut::Through,
            (true, true) if own[2] > -1.0 => Cut::Behind,
            _ => Cut::None,
        };
        let mut told = Block { eye: [f64::from(within), c.much, c.drift, f64::from(!c.round)].map(|v| v as f32), ring: [centre as f32, sim::horizon::told::HORIZON_RADIUS as f32, cut as u8 as f32, 0.0], ..Block::default() };
        if let Some(((limbs, thick), t)) = &c.left {
            (told.limbs, told.thick, told.left[0]) = (*limbs, *thick, (t / CLOSES) as f32);
        }
        // (The world drawn on under the white of a trip's end: all of it is on the card as the eye comes to the water.)
        let alone = within && c.much >= 1.0 && ez < -NOTHING && !covers;
        let near = !c.round && ez > 0.0 && ez < 0.6 && ex.hypot(self.at.y - centre) < sim::horizon::told::HORIZON_RADIUS + 0.5;
        let shown = Shown { place: within || c.much > 0.0 || near, outline: c.left.is_some() && in_view, alone, within };
        scene.through_told(queue, &told, shown);
    }
    /// Whether all of one is past the water and the eye is not: nothing of him to draw.
    pub(crate) fn out_of_sight(&self) -> bool {
        self.crossing.within && !self.crossing.eye && self.own_eyes().is_some_and(|e| e[2] < -1.2)
    }
}
