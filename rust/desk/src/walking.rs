//! Who walks over a world flown over: carried on by `sim::foot` on the chart, over the land as it is drawn and the rocks and stumps near him. The
//! way asked is the eye's own, level.
use std::cell::{Cell, RefCell};

use sim::foot::{Ground, Input, Mover, Solid, moved};
use sim::met::rocks_top;
use sim::bob::{Bob, bob_eye, bobbed, head_from};
use sim::rig::{Ask, Eye, RIG, Rig, View, Who, eye_for, rigged};
use world::moment::{At, Under};
use world::worlds::{Placed, Squares};

/// An eye on foot is so high over its feet, m (today's `bob.ts`); crouched, so much lower.
pub const EYES: f64 = 1.68;
const CROUCHED: f64 = 0.5;
/// How far round him the rocks and stumps he may meet are gathered, m; how far over the ground his feet are kept (today's `NEAR_ROCKS`,
/// `OVER_GROUND`).
const NEAR_ROCKS: f64 = 5.0;
const OVER_GROUND: f64 = 0.008;
/// How much the view moves with his head through his eyes (today's setting at its default, its most).
const HEAD_BOB: f64 = 0.75;

/// Him, and what he meets near him, gathered where he last was (on the chart): the rocks as they lie, and all he bumps into.
pub struct Walking {
    walker: Option<Mover>,
    gathered: [f64; 2],
    met: crate::underfoot::Met,
    joined: Vec<Solid>,
    /// His body, once his figure is read.
    pub person: Option<crate::personed::Personed>,
    /// The camera on foot (today's `rig.ts`), the way of seeing asked, and where the view is drawn from now (none: his own eyes).
    rig: Option<Rig>,
    pub view: View,
    pub drawn: Option<At>,
    /// His head through his eyes (today's `bob.ts`).
    bob: Option<Bob>,
    /// How much his head moves the view, the player's comfort: 1 as the game has it, 0 still.
    pub motion: f64,
    /// The map open (today's M): the camera up to its map view (`rig`'s `map`), and back as it shuts.
    pub map: bool,
}
impl Default for Walking {
    fn default() -> Walking {
        Walking { walker: None, gathered: [f64::NAN; 2], met: Default::default(), joined: Vec::new(), person: crate::personed::Personed::new().map_err(|e| println!("the person: {e}")).ok(), rig: None, view: View::Eyes, drawn: None, bob: None, motion: 1.0, map: false }
    }
}
impl Walking {
    /// Stood where the eye is from now on: who walked elsewhere is forgotten.
    pub fn stood(&mut self) {
        self.walker = None;
        if let Some(p) = &mut self.person {
            p.stood();
        }
        (self.rig, self.bob) = (None, None);
    }
    /// Whether he is seen from behind him, not through his eyes.
    pub fn behind(&self) -> bool {
        self.view != View::Eyes
    }
    /// Where his feet are, on the chart.
    pub fn feet(&self) -> Option<[f64; 3]> {
        self.walker.map(|m| [m.x, m.y, m.z])
    }
    /// How he stands now, for sitting down from it.
    pub fn stood_at(&self) -> Option<sim::seated::Stood> {
        let m = self.walker?;
        self.person.as_ref()?.standing(forms::person::pose::Spot { x: m.x, y: m.y, z: m.z, facing: m.facing })
    }
    /// The next way of seeing (today's V): near, middle, far behind him, through his eyes.
    pub fn next_view(&mut self) {
        self.view = View::ALL[(self.view as usize + 1) % View::ALL.len()];
    }
    /// A beat of `s` seconds: where the eye is after it. `things`: what lies among the trees, if any is drawn; `asked`: the way he is asked
    /// to go as he faces (to his right, back), how fast, a jump, a crouch.
    pub fn step(&mut self, (place, squares, under): (&Placed, &Squares, &mut Under), (things, ship): (Option<&crate::lying::Lying>, Option<&crate::boarding::ShipGround>), at: &At, asked: &Input, s: f64) -> At {
        let (r, chart) = (place.globe.radius, under.chart);
        let [x, z] = chart.flat(at.up, r);
        let under = RefCell::new(under);
        let last = Cell::new(at.y - EYES);
        // (Where its squares are not there yet, the ground as it last was.)
        let land = |x: f64, z: f64| {
            if let Some(ground) = under.borrow_mut().floor(chart.way([x, z], r), squares) {
                last.set(ground);
            }
            last.get()
        };
        // (What he meets, gathered again once he has gone a metre, or the chart was laid anew: the rocks and stumps within reach.)
        if let Some(things) = things.filter(|_| !((self.gathered[0] - x).abs() < 1.0 && (self.gathered[1] - z).abs() < 1.0)) {
            self.gathered = [x, z];
            self.met.gather(things, place, &chart, [x, z], NEAR_ROCKS + 1.5);
        }
        let rocks = &self.met.rocks;
        // (Where the jumper stands turned off square, its floors are the ground there.)
        let floor = |x: f64, z: f64| ship.map_or(f64::NEG_INFINITY, |g| g.floor(x, z));
        let earth = |x: f64, z: f64| land(x, z).max(rocks_top(rocks, x, z)).max(floor(x, z)) + OVER_GROUND;
        let (sin, cos) = (at.yaw.sin(), at.yaw.cos());
        let input = Input { x: asked.x * cos + asked.z * sin, z: -asked.x * sin + asked.z * cos, ..*asked };
        // (The chart may have been laid anew since: he is where the eye is on it. Under the Earth's pull on every world, as today's game has him.)
        // (With the jumper's, in the room they had.)
        self.joined.clear();
        if let Some(g) = ship {
            self.joined.reserve(self.met.blocks.capacity() + g.blocks.capacity());
            self.joined.extend(self.met.blocks.iter().chain(&g.blocks).cloned());
        }
        let ground = Ground { earth: &earth, solids: ship.map_or(&[][..], |g| &g.solids), blocks: if ship.is_some() { &self.joined } else { &self.met.blocks } };
        // (Stood anew: on what is under his feet there, the jumper's floors too.)
        let was = self.walker.take().unwrap_or_else(|| Mover::standing([x, ground.surface_at(x, z, at.y - EYES + 0.3), z], 0.0));
        let was = self.person.as_ref().map_or(was, |p| p.drive(&was));
        let m = moved(&Mover { x, z, ..was }, &input, &ground, s, 1.0);
        if let Some(p) = &mut self.person {
            p.walk(&m, &ground, s);
        }
        self.walker = Some(m);
        // (The camera after him: the mouse turned the eye's way, which is the rig's, and the way he goes is the rig's, as today's.)
        let rig = self.rig.get_or_insert_with(|| Rig::at([m.x, m.y, m.z], at.yaw, &RIG));
        let drag = [(rig.yaw_to - at.yaw) / (0.0026 * RIG.mouse), (at.pitch - rig.pitch_to) / (0.0026 * RIG.mouse)];
        let ask = Ask { turn: 0.0, way: 0.0, drag, view: self.view, map: self.map };
        let who = Who { at: [m.x, m.y, m.z], v: [m.vx, m.vz], facing: m.facing, sprints: asked.pace == sim::foot::Pace::Sprint && (m.vx, m.vz) != (0.0, 0.0), crouches: m.crouched };
        *rig = rigged(rig, &RIG, &who, &ask, &earth, s, None);
        let (yaw, pitch) = (rig.yaw_to, rig.pitch_to);
        let eyes = m.y + if m.crouched { EYES - CROUCHED } else { EYES };
        let head = self.person.as_ref().and_then(|p| p.head(sim::bob::EYES)).filter(|_| self.view == View::Eyes);
        self.bob = head.map(|h| bobbed(self.bob.as_ref(), head_from(h, [m.x, m.y, m.z], m.facing), base::sums::length([m.vx, m.vz]) > 0.4 || !m.grounded, s));
        // (Through his eyes too, the map open takes the view up to it, as today's.)
        let e = if self.view == View::Eyes && rig.map < 0.004 { bob_eye(Eye { at: [m.x, eyes, m.z], pitch, yaw, roll: 0.0 }, self.bob.as_ref(), m.facing, HEAD_BOB * self.motion) } else { eye_for(rig, &RIG, &earth, false, None) };
        self.drawn = Some(At { up: chart.way([e.at[0], e.at[2]], r), y: e.at[1], yaw: e.yaw, pitch: e.pitch, roll: e.roll });
        At { up: chart.way([m.x, m.z], r), y: eyes, yaw, pitch, ..*at }
    }
}
