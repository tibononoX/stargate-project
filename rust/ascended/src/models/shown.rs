//! A model as the Model Viewer asks for it: which, seen from where, before what, lit how, each of its states; told each frame to the viewer's own
//! view (`desk::posed`, the orbit, the layers), the jumper's parts on their way in their own time.
use std::time::Instant;

use desk::posed::Posed;
use sim::craft::Craft;
use draw::layers::{LAYERS, Layers};
use forms::dhd::told::SPOT;
use forms::jumper::{bulkhead, pods, ramp, weapons};
use sim::ship::{STANDS, Way, way_on};
use world::moment::gate_foot::GateFoot;

use super::facts::Thing;
use super::{Asks, Model, Seen, teltak};
use crate::editor::lit::{Lamped, Lit};
use crate::orbit::{Aim, Alone};
use crate::view::{Grown, View};

/// What it stands before: nothing, dark or pale (as the web's page has them), or the world by its gate.
pub const BEFORE: [&str; 3] = ["Nothing, dark", "Nothing, pale", "The world, by its gate"];
const DARK: [f32; 4] = [0.035, 0.05, 0.07, 1.0];
const PALE: [f32; 4] = [0.82, 0.85, 0.88, 1.0];
/// How it is lit.
pub const LIGHTS: [&str; 3] = ["A lamp, going along with the eye", "A lamp, held", "The world's own"];
/// How high its floor is over the ground, flying, m; how fast it turns by itself, radians a second (the web's); where a man, a rock or a plant is
/// stood on the gate's chart, in front of it, m; the eye's least height over the ground where there is one, m.
const FLIES: f64 = 2.4;
const TURNS: f64 = 0.35;
const FRONT: [f64; 2] = [0.0, 9.0];
const OVER: f64 = 0.15;
/// The gate's chevron locked: its top and its bottom part slid so far (the web's `gateMotion.ts` `LOCK`, the art's units).
const LOCK: [f64; 2] = [-3.2, 12.0];

/// The jumper as asked: its ramp down, its door open, its pods out, its weapon bays out, flying; its headlight, its lamps (its aft cabin's, its
/// cockpit's, its sides', its dashboard's); its level of detail (none: by its size on the screen); the Tel'tak's landing gear out, its
/// console's hood open.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ship {
    pub ramp: bool,
    pub door: bool,
    pub pods: bool,
    pub weapons: bool,
    pub flying: bool,
    pub head: bool,
    pub lamps: [bool; 4],
    pub level: Option<usize>,
    pub gear: bool,
    pub hood: bool,
    /// The place it bears the marks of (`world::moment::ship_worn::SHOWN`), and how much of them, 0 to 1.
    pub worn: usize,
    pub much: f64,
    /// How old its marks for good are (`world::moment::ship_aged::AGES`).
    pub aged: usize,
}
impl Default for Ship {
    fn default() -> Ship {
        Ship { ramp: false, door: true, pods: false, weapons: false, flying: false, head: false, lamps: [true; 4], level: None, gear: true, hood: false, worn: 0, much: 1.0, aged: 0 }
    }
}
/// The gate as asked: its chevrons lit (the ninth the top one), its ring's turn, degrees, its top chevron locked.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Gate {
    pub lit: usize,
    pub ring: f64,
    pub locked: bool,
}

pub struct Shown {
    pub model: Model,
    /// The view last asked of it, by its place among the model's.
    pub view: usize,
    /// Seen from elsewhere than its list has it (a ship from its pilot's eye), till another view is asked.
    pub from: Option<Seen>,
    pub kind: usize,
    pub before: usize,
    pub spins: bool,
    pub light: usize,
    /// The lamp's: round the chart from its +z, held; how high; degrees.
    pub lamp: [f64; 2],
    pub ship: Ship,
    pub gate: Gate,
    pub dhd_lit: bool,
    /// The eye is to go to its view, once where it stands is known.
    pub framing: bool,
    /// Its ramp, its door, its pods, its weapon bays, the Tel'tak's landing gear and its console's hood on their way.
    ways: [Way; 6],
    /// How high its frame's middle was over its foot the frame before, m.
    up: f64,
    last: Instant,
    reader: Option<GateFoot>,
}
impl Default for Shown {
    fn default() -> Shown {
        let still = |at: f64| Way { at, speed: 0.0 };
        Shown {
            model: Model::Gate,
            view: 0,
            from: None,
            kind: 1,
            before: 0,
            spins: false,
            light: 0,
            lamp: [20.0, 48.0],
            ship: Ship::default(),
            gate: Gate::default(),
            dhd_lit: false,
            framing: true,
            ways: [still(0.0), still(1.0), still(0.0), still(0.0), still(0.0), still(0.0)],
            up: 0.0,
            last: Instant::now(),
            reader: None,
        }
    }
}

/// Where a model stands: its frame's middle on the gate's chart, its foot over the gate's ground, its frame's middle over its foot, m; its turn.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stands {
    pub at: [f64; 2],
    pub foot: f64,
    pub up: f64,
    pub turn: f64,
}
impl Stands {
    /// The eye's aim for a view of it, its places times `size`.
    pub fn aim(&self, s: &Seen, size: f64) -> Aim {
        let (sin, cos) = self.turn.sin_cos();
        let [x, y, z] = s.at.map(|v| v * size);
        let at = [self.at[0] + cos * x + sin * z, self.at[1] - sin * x + cos * z];
        Aim { at, high: self.up + y, round: s.round.to_radians() + self.turn, lift: s.lift.to_radians(), far: s.far * size }
    }
}

impl Shown {
    /// Another model, or another view of it: the eye sent there, what the view shows of the jumper asked out.
    pub fn look(&mut self, model: Model, view: usize) {
        (self.model, self.view, self.from, self.framing) = (model, view.min(model.views().len() - 1), None, true);
        let Asks { flying, pods, ramp, weapons, gear, hood } = self.model.views()[self.view].asks;
        let s = &mut self.ship;
        (s.flying, s.pods) = (flying.unwrap_or(s.flying), pods.unwrap_or(s.pods));
        (s.ramp, s.weapons, s.gear) = (ramp.unwrap_or(s.ramp), weapons.unwrap_or(s.weapons), gear.unwrap_or(s.gear));
        s.hood = hood.unwrap_or(s.hood);
    }
    /// From there.
    pub fn look_from(&mut self, from: Seen) {
        (self.from, self.framing) = (Some(from), true);
    }
    fn seen(&self) -> Seen {
        self.from.unwrap_or(self.model.views()[self.view])
    }
    /// The jumper's parts `dt` s nearer to what is asked, in the times the game gives them.
    fn moved(&mut self, dt: f64) {
        let s = self.ship;
        let theirs = [[ramp::SECONDS, ramp::EASE], [pods::SECONDS, pods::EASE], [weapons::SECONDS, weapons::EASE]];
        let [first, wings, last] = if self.model == Model::Teltak { teltak::times() } else { theirs };
        let one = |on: bool| if on { 1.0 } else { 0.0 };
        // (The Tel'tak's landing gear and its hatch wait for each other.)
        let [gear, ramp] = if self.model == Model::Teltak { teltak::goes([s.gear, s.ramp], [self.ways[4].at, self.ways[0].at]) } else { [0.0, one(s.ramp)] };
        let timed = [(ramp, first), (one(s.door), bulkhead::DOORS), (one(s.pods), wings), (one(s.weapons), last), (gear, teltak::GEAR), (one(s.hood), teltak::HOOD)];
        for (way, (to, time)) in self.ways.iter_mut().zip(timed) {
            *way = way_on(*way, to, dt, time);
        }
    }
    /// All its parts where they are asked at once (a shot, a test).
    pub fn arrived(&mut self) {
        let s = self.ship;
        for (way, out) in self.ways.iter_mut().zip([s.ramp, s.door, s.pods, s.weapons, s.gear, s.hood]) {
            *way = Way { at: if out { 1.0 } else { 0.0 }, speed: 0.0 };
        }
    }
    /// Flying: asked, or its pods still out.
    fn flies(&self) -> bool {
        self.ship.flying || self.ways[2].at > 0.0
    }
    /// The jumper's look now.
    pub fn look_of_ship(&self) -> forms::jumper::told::Look {
        let one = |on: bool| if on { 1.0 } else { 0.0 };
        let [aft, cockpit, sides, dash] = self.ship.lamps.map(one);
        let [ramp, door, pods, weapons, gear, hood] = self.ways.map(|w| w.at);
        if self.model == Model::Teltak {
            return teltak::look([aft, cockpit], [pods, gear, ramp, weapons, hood], self.flies().then_some(FLIES));
        }
        forms::jumper::told::Look {
            lift: if self.flies() { FLIES } else { STANDS },
            power: [cockpit, aft],
            panels: Some([sides, dash]),
            dials: None,
            groups: None,
            drive: one(self.flies()),
            turn: ramp::ramp_down(STANDS) * ramp,
            pods,
            door,
            head: one(self.ship.head),
            weapons,
            gear: 0.0,
            hood: 0.0,
            whites: 0.0,
            low: if self.flies() { 0.0 } else { 1.0 },
        }
    }
    /// Where the model stands in this view's world, once its ground is there.
    pub fn stands(&mut self, v: &View) -> Option<Stands> {
        let reader = self.reader.get_or_insert_with(|| GateFoot::new(v.flown.over.place()));
        let mut land = |at: [f64; 2]| crate::stood::land_at(&v.flown, reader, at);
        Some(match self.model {
            Model::Gate => Stands { at: [0.0; 2], foot: 0.0, up: Posed { whole: self.before < 2, ..Posed::default() }.gate_high(), turn: 0.0 },
            Model::Dhd => Stands { at: [SPOT[0], SPOT[1]], foot: v.flown.dhd_foot()?, up: forms::dhd::mesh::STANDS, turn: SPOT[2] },
            Model::Jumper | Model::Teltak => {
                let b = &v.flown.ship.as_ref()?.flying.ship;
                let ([x, y, z], up) = (sim::views::foot_of(b), self.look_of_ship().lift);
                Stands { at: [x, z], foot: y, up, turn: Craft::Jumper.numbers().spot.1 }
            }
            Model::Man | Model::Woman => Stands { at: FRONT, foot: land(FRONT)?, up: 0.0, turn: 0.0 },
            Model::Thing => {
                let (foot, Thing { middle: [x, y, z], .. }) = (land(FRONT)?, Thing::of(v, self.kind)?);
                Stands { at: [FRONT[0] + x, FRONT[1] + z], foot, up: y, turn: 0.0 }
            }
        })
    }
    /// Its light and its layers, over the editor's.
    pub fn lit(&self) -> Lit {
        let mut hidden = Layers::ALL;
        if self.before < 2 {
            for (layer, ..) in LAYERS {
                hidden = hidden.with(layer, !self.model.layers().contains(&layer));
            }
        }
        let lamp = Lamped { on: self.light < 2, from_eye: self.light == 0, turn: self.lamp[0], high: self.lamp[1], ..Lamped::default() };
        Lit { hidden: hidden.0, lamp, ..Lit::default() }
    }
    /// A frame: all of it told to the viewer's view. Another world's view, or one made again: the eye sent to it anew.
    pub fn beat(&mut self, v: &mut View) {
        let dt = self.last.elapsed().as_secs_f64().min(0.1);
        self.last = Instant::now();
        self.moved(dt);
        if v.flown.posed.is_none() {
            (self.framing, self.reader) = (true, None);
        }
        let alone = self.before < 2;
        (v.lit, v.backdrop) = (Some(self.lit()), if self.before == 1 { PALE } else { DARK });
        (v.reach, v.grown) = if alone { (Some(FAR_OFF), Grown::NONE) } else { (None, Grown::ALL) };
        let [w, h] = v.scene.size().map(f64::from);
        let as_high = |high: f64| 2.0 * ((high / 2.0).to_radians().tan() * w / h).atan().to_degrees();
        v.flown.widen(self.seen().high.map_or_else(|| wide_for(v.scene.size()), |high| as_high(high) as f32));
        let stands = self.stands(v);
        self.posed(v, stands);
        let Some(stands) = stands else { return };
        let thing = Thing::of(v, self.kind).filter(|_| self.model == Model::Thing);
        let size = thing.map_or(1.0, |t| t.radius);
        let Some(o) = &mut v.orbit else { return };
        o.alone = Some(Alone { far: self.model.reach(), lift: [-1.5, 1.5], foot: stands.foot, over: (!alone).then_some(OVER) });
        // (Its floor rises as it flies: the eye goes up with it.)
        if std::mem::take(&mut self.framing) {
            o.jump(stands.aim(&self.seen(), size));
        } else if self.up != stands.up {
            o.raised(stands.up - self.up);
        }
        self.up = stands.up;
        if self.spins {
            o.asked.round += TURNS * dt;
        }
    }
    fn posed(&mut self, v: &mut View, stands: Option<Stands>) {
        let g = self.gate;
        let [top, bottom] = if g.locked { LOCK } else { [0.0; 2] };
        let gate = desk::gated::Doing { ring: g.ring, lock_top: top, lock_bottom: bottom, lit: g.lit.min(8) as i32, lock_lit: g.lit > 8 };
        let man = stands.filter(|_| self.model.walks(v)).map(|s| ([s.at[0], s.foot, s.at[1]], s.turn));
        let craft = if self.model == Model::Teltak { Craft::Teltak } else { Craft::Jumper };
        v.flown.posed = Some(Posed { ship: Some(self.look_of_ship()), craft, worn: world::moment::ship_worn::shown(self.ship.worn, self.ship.much), aged: world::moment::ship_aged::AGES[self.ship.aged].1, level: self.ship.level, gate: Some(gate), whole: self.before < 2, dhd: Some(self.dhd_lit), man });
        let thing = stands.filter(|_| self.model == Model::Thing).zip(Thing::of(v, self.kind));
        let south = crate::stood::south(v.flown.over.place());
        let shown = thing.map(|(s, t)| desk::lying::ShownThing { kind: self.kind, at: FRONT, foot: s.foot, size: t.size, turn: 0.0, model: None, south, light: 1.0 });
        v.flown.show_things(shown.as_slice());
    }
}
/// How wide the view is, degrees, in a picture of so many px: a longer lens than the game's, the web's (`models/orbit.ts` `focalOf`), as its views
/// were set by.
pub fn wide_for([w, h]: [u32; 2]) -> f32 {
    let (w, h) = (w as f32, h as f32);
    2.0 * (w / (2.0 * 1.45 * h.min(w * 0.95))).atan().to_degrees()
}
/// The patch a model alone is seen in, m: past all the eye reaches, so that only where nothing is drawn is backdrop.
const FAR_OFF: f64 = 5000.0;
