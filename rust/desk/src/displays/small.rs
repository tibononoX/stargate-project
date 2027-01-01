//! The displays' solids, drawn as light in small (rust/docs/systems/the-jumpers-hud-displays.md; `draw::solids`; the mockup's `solids.js`): the jumper
//! itself, a piece of land, the gate, a world, each in its own corner of one picture, laid on the glass as a mark. Here: what they are made of, how each
//! is seen, where it stands, and what the card is told of them this frame. Their lists keep their room: no frame asks for memory.
use base::jobs::{Asked, Need, Pool, State};
use draw::scene::Scene;
use draw::solids::{Drawn, Form, Mesh, Of, Part, Solid};
use forms::gate::lit as gate_lit;
use forms::jumper::lit::{GLASS, Lit};
use forms::jumper::pods::places::Place;
use sim::craft::{Craft, LITTLE, Posed};

use super::hand::{Hand, P2, soft};
use crate::hud_painter::{CYAN, GOLD, WHITE};

pub type V3 = [f64; 3];
pub type M4 = [f64; 16];

/// Four by four, by columns.
pub mod turns {
    use super::{M4, V3};
    pub const ONE: M4 = of([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], [0.0; 3]);
    pub const fn of([x, y, z]: [V3; 3], at: V3) -> M4 {
        [x[0], x[1], x[2], 0.0, y[0], y[1], y[2], 0.0, z[0], z[1], z[2], 0.0, at[0], at[1], at[2], 1.0]
    }
    pub fn mul(a: &M4, b: &M4) -> M4 {
        core::array::from_fn(|i| (0..4).map(|k| a[k * 4 + i % 4] * b[i / 4 * 4 + k]).sum())
    }
    pub fn all<const N: usize>(m: [M4; N]) -> M4 {
        m.iter().skip(1).fold(m[0], |a, b| mul(&a, b))
    }
    pub const fn moved(at: V3) -> M4 {
        of([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], at)
    }
    pub const fn scaled(k: f64) -> M4 {
        of([[k, 0.0, 0.0], [0.0, k, 0.0], [0.0, 0.0, k]], [0.0; 3])
    }
    pub fn x(a: f64) -> M4 {
        let (s, c) = a.sin_cos();
        of([[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]], [0.0; 3])
    }
    pub fn y(a: f64) -> M4 {
        let (s, c) = a.sin_cos();
        of([[c, 0.0, -s], [0.0, 1.0, 0.0], [s, 0.0, c]], [0.0; 3])
    }
    pub fn z(a: f64) -> M4 {
        let (s, c) = a.sin_cos();
        of([[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]], [0.0; 3])
    }
    pub fn put(m: &M4, p: V3) -> V3 {
        [0, 1, 2].map(|r| m[r] * p[0] + m[r + 4] * p[1] + m[r + 8] * p[2] + m[r + 12])
    }
    pub fn sub(a: V3, b: V3) -> V3 {
        [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
    }
    pub fn dot(a: V3, b: V3) -> f64 {
        a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
    }
    pub fn cross(a: V3, b: V3) -> V3 {
        [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
    }
    pub fn unit(a: V3) -> V3 {
        let l = dot(a, a).sqrt().max(1e-12);
        [a[0] / l, a[1] / l, a[2] / l]
    }
    /// From where an eye stands to its own frame (right, up, back), looking at a place.
    pub fn look(eye: V3, at: V3) -> M4 {
        let z = unit(sub(eye, at));
        let x = unit(cross([0.0, 1.0, 0.0], z));
        let y = cross(z, x);
        [x[0], y[0], z[0], 0.0, x[1], y[1], z[1], 0.0, x[2], y[2], z[2], 0.0, -dot(x, eye), -dot(y, eye), -dot(z, eye), 1.0]
    }
    /// From an eye's frame to its corner of the picture: so wide an angle up and down (radians), so many times as wide; depth from 0 near to 1 far.
    pub fn lens(up: f64, wide: f64, near: f64, far: f64) -> M4 {
        let f = 1.0 / (0.5 * up).tan();
        [f / wide, 0.0, 0.0, 0.0, 0.0, f, 0.0, 0.0, 0.0, 0.0, far / (near - far), -1.0, 0.0, 0.0, near * far / (near - far), 0.0]
    }
}
use turns::{moved, mul, put, unit};

/// The corners of the picture: the jumper's, what is under it, the place in hand; where each is, how wide and high, points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    Ship,
    Under,
    Sight,
}
const PICTURE: [f64; 2] = [480.0, 450.0];
impl Room {
    pub const fn at(self) -> [f64; 4] {
        match self {
            Room::Ship => [0.0, 0.0, 300.0, 200.0],
            Room::Under => [0.0, 200.0, 480.0, 250.0],
            Room::Sight => [300.0, 0.0, 180.0, 180.0],
        }
    }
}
/// How a corner is seen: from an eye, looking at a place, so wide an angle up and down (radians), rolled so far.
#[derive(Clone, Copy, Debug)]
pub struct View {
    pub room: Room,
    pub eye: V3,
    pub seen: M4,
}
impl View {
    pub fn of(room: Room, eye: V3, at: V3, up: f64, roll: f64) -> View {
        let [_, _, w, h] = room.at();
        View { room, eye, seen: turns::all([turns::lens(up, w / h, 0.05, 400.0), turns::z(roll), turns::look(eye, at)]) }
    }
    /// Where a place falls in the corner, points from its top left.
    pub fn point(&self, p: V3) -> P2 {
        let m = &self.seen;
        let w = m[3] * p[0] + m[7] * p[1] + m[11] * p[2] + m[15];
        let [x, y, _] = put(m, p);
        let [_, _, wide, high] = self.room.at();
        [0.5 * (x / w + 1.0) * wide, 0.5 * (1.0 - y / w) * high]
    }
}

/// The forms given, by their place in the list: the jumper, the gate, what opens in it; the lands' meshes.
const SHIP: usize = 0;
const GATE: usize = 1;
const HORIZON: usize = 2;
/// How high the gate is, from its middle, m, its chevrons with it.
const HIGH: f64 = 3.45;
pub const ROUND: usize = 0;
pub const AHEAD: usize = 1;
pub const HERE: usize = 2;
/// How far a strip ahead goes, and how far aside, in its own units.
pub const LONG: f64 = 3.3;
pub const ASIDE: f64 = 0.62;

/// A colour as the solids' light has it: the screen's, brightened for light on light.
pub fn light(c: [f32; 3]) -> V3 {
    c.map(|v| f64::from(v).powf(1.4))
}
pub fn times(a: V3, k: f64) -> V3 {
    a.map(|v| v * k)
}

/// How far its ramp is turned from shut, radians, so much of the way down: as the jumper itself has it on level ground.
/// How the jumper is drawn: its ramp so much of the way down, its pods so much of the way out, its landing gear, where it has one, its hull's colour, its glass's, its ramp's, its pods',
/// how strong its lines are, how formed it is.
#[derive(Clone, Copy, Debug)]
pub struct Ship {
    pub ramp: f64,
    pub pods: f64,
    pub gear: f64,
    pub colours: [V3; 4],
    pub lines: f64,
    pub formed: f64,
}
/// A piece of land: which mesh, how it is laid (`solid_land_corners.wgsl`), its squares of lines (how many a place of the ground) with how far aside the jumper's
/// way goes a unit ahead, where its far end fades, its colours, how much of what is
/// behind it hides, how formed.
#[derive(Clone, Copy, Debug)]
pub struct Land {
    pub mesh: usize,
    pub laid: Laid,
    pub cells: [f64; 2],
    pub ends: [f64; 2],
    pub low: V3,
    pub high: V3,
    pub thick: f64,
    pub strong: f64,
    pub formed: f64,
    /// Units a line of light forms it over; how much of its height it has risen to.
    pub span: f64,
    pub lift: f64,
}
/// Where a piece of land's heights are and how they are laid: its square of heights (its first place in the list, so many a side), where on that square it
/// begins (its own count), a unit of it across and a unit ahead there; units a metre up, the height it stands on (m), its foot under it (units), how tall it is
/// told (m); the jumper's height over it (m), how that changes a unit ahead, how far aside it is told near (units; 0: not), how it falls away with the world's
/// round (m a unit ahead squared).
#[derive(Clone, Copy, Debug, Default)]
pub struct Laid {
    pub first: usize,
    pub side: usize,
    pub from: P2,
    pub right: P2,
    pub ahead: P2,
    pub up: f64,
    pub base: f64,
    pub foot: f64,
    pub tall: f64,
    pub line: V3,
    pub falls: f64,
}
/// The land's colours in small, as the mockup has them.
pub const LAND: [V3; 2] = [[0.03, 0.30, 0.44], [0.62, 0.95, 1.0]];

/// A world's kind, its colours with it (`solid_world.wgsl`); this world, off its own map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ball {
    World,
    Rock,
    Gas,
    Ice,
    Star,
    This,
}
impl Ball {
    fn told(self) -> (f32, V3, V3) {
        match self {
            Ball::World => (0.0, [0.02, 0.17, 0.36], [0.34, 0.86, 0.92]),
            Ball::Rock => (1.0, [0.10, 0.22, 0.30], [0.62, 0.84, 0.92]),
            Ball::Gas => (2.0, [0.10, 0.30, 0.42], [0.72, 0.95, 1.0]),
            Ball::Ice => (3.0, [0.30, 0.55, 0.68], [0.92, 1.0, 1.0]),
            Ball::Star => (1.0, [1.0, 0.62, 0.20], [1.0, 0.93, 0.70]),
            Ball::This => (4.0, [0.02, 0.17, 0.36], [0.34, 0.86, 0.92]),
        }
    }
}
/// A world in small: its kind, its middle in its corner and its radius (points), which way each of the eye's axes (right, up, to it) is on it, its sun's way
/// as the eye has it, its seed, how strong its lines are, how soft its corner's sides are, its highest land (m) and whether it has seas, how formed.
#[derive(Clone, Copy, Debug)]
pub struct World {
    pub ball: Ball,
    pub at: P2,
    pub r: f64,
    pub turn: [V3; 3],
    pub sun: V3,
    pub seed: f64,
    pub lines: f64,
    pub fade: V3,
    pub tallest: f64,
    pub seas: bool,
    pub formed: f64,
}

/// The gate as its DHD has it: how many chevrons are locked and how long ago each was (s; less than 0: not), how open it is (0 to 1), how far its ring is
/// turned (radians).
#[derive(Clone, Copy, Debug)]
pub struct Gate {
    pub locked: [f64; 9],
    pub open: f64,
    pub ring: f64,
}
impl Default for Gate {
    fn default() -> Gate {
        Gate { locked: [-1.0; 9], open: 0.0, ring: 0.0 }
    }
}

/// What is kept from frame to frame: the jumper made in light, off to the side; what the card is told this frame.
#[derive(Default)]
pub struct Small {
    made: Option<Lit>,
    asked: Option<Asked<Lit>>,
    /// The ship it is of, and where its parts are.
    craft: Option<(Craft, Posed)>,
    given: bool,
    /// The picture's pixels a point, this frame.
    fine: f64,
    solids: Vec<Solid>,
    parts: Vec<Part>,
    drawn: Vec<Drawn>,
}
fn f32s<const N: usize>(v: [f64; N]) -> [f32; N] {
    v.map(|c| c as f32)
}
fn four(v: V3, w: f64) -> [f32; 4] {
    [v[0] as f32, v[1] as f32, v[2] as f32, w as f32]
}
/// How the light falls on a part: by the lamp, at its edges, how much of what is behind it hides, how strong as a line.
const SURFACE: [f32; 4] = [0.40, 1.0, 0.66, 0.0];
const PANE: [f32; 4] = [0.8, 0.6, 0.66, 0.0];

fn posing(craft: Craft) -> (Craft, Posed) {
    (craft, (craft.spec().little.posed)())
}
impl Small {
    /// Whether they can be drawn: the ship one is in made (asked of the pool the first time), all given to this card.
    pub fn ready(&mut self, craft: Craft, pool: Option<&Pool>, device: &wgpu::Device, scene: &mut Scene) -> bool {
        if self.craft.as_ref().is_none_or(|c| c.0 != craft) {
            self.craft = Some(posing(craft));
            (self.made, self.asked, self.given) = (None, None, false);
        }
        let lit = craft.spec().little.lit;
        if let Some(a) = &mut self.asked {
            match a.take() {
                State::Done(l) => (self.made, self.asked) = (Some(l), None),
                State::Failed => self.asked = None,
                State::Waiting => {}
            }
        }
        if self.made.is_none() && self.asked.is_none() {
            match pool {
                Some(pool) => self.asked = Some(pool.ask(Need::Ahead, move |_| lit())),
                None => self.made = Some(lit()),
            }
        }
        let Some(made) = &self.made else { return false };
        if !self.given || !scene.solids_has() {
            let (gate, horizon) = (gate_lit::lit(), horizon());
            let lands = [round(110, 42), strip(44, 170), square(60)];
            let [ship, gate] = [made, &gate].map(|l| Form { corners: &l.corners, faces: &l.faces, edges: &l.edges });
            let forms = [ship, gate, Form { corners: &horizon.0, faces: &horizon.1, edges: &[] }];
            let meshes: Vec<Mesh<'_>> = lands.iter().map(|(spots, faces)| Mesh { spots, faces }).collect();
            scene.solids_put(device, &forms, &meshes);
            (self.solids, self.parts, self.drawn) = (Vec::with_capacity(draw::solids::MOST), Vec::with_capacity(draw::solids::PARTS_MOST), Vec::with_capacity(draw::solids::MOST));
            self.given = true;
            return false;
        }
        true
    }
    /// Whether anything is drawn this frame.
    pub fn any(&self) -> bool {
        !self.drawn.is_empty()
    }
    /// A frame begun, a point of the window so many of its pixels: nothing drawn yet.
    pub fn begin(&mut self, unit: f64) {
        self.fine = (1.25 * unit).clamp(1.25, 2.5);
        self.solids.clear();
        self.parts.clear();
        self.drawn.clear();
    }
    /// How large their picture is, px.
    pub fn size(&self) -> [u32; 2] {
        PICTURE.map(|p| (p * self.fine).ceil() as u32)
    }
    /// The card told: whether anything is drawn.
    pub fn told(&self, queue: &draw::writes::Queue, scene: &mut Scene) -> bool {
        !self.drawn.is_empty() && scene.solids_told(queue, &self.solids, &self.parts, &self.drawn)
    }
    fn corner(&self, room: Room) -> [u32; 4] {
        room.at().map(|v| (v * self.fine).round() as u32)
    }
    /// A corner of the picture laid on the glass, its top left there (points), so much of it.
    pub fn lay(&self, h: &mut Hand<'_>, room: Room, [x, y]: P2) {
        if !self.any() {
            return;
        }
        let [_, _, w, hi] = room.at();
        // (From the co-pilot's seat its place is turned about, not itself: its left stays its left.)
        let (left, right) = if h.s.side > 0.0 { (x, x + w) } else { (x + w, x) };
        let on = [[left, y], [right, y], [left, y + hi]].map(|p| h.on(p));
        let ([Some(a), Some(b), Some(c)], size) = (on, self.size()) else { return };
        let [px, py, pw, ph] = self.corner(room);
        let uv = |x: u32, y: u32| [x as f32 / size[0] as f32, y as f32 / size[1] as f32];
        h.p.solid([a, b, c], (uv(px, py), uv(px + pw, py + ph)), h.a as f32);
    }
    /// Where a point of a corner is on the sheet, the corner laid with its top left there.
    pub fn over(h: &Hand<'_>, room: Room, at: P2, p: P2) -> P2 {
        Self::from(h.s.side, room, at, p)
    }
    /// The same from the seat on that side: from the co-pilot's the sheet is turned about, the corner itself is not.
    pub fn from(side: f64, room: Room, [x, y]: P2, [a, b]: P2) -> P2 {
        let [_, _, w, _] = room.at();
        [if side > 0.0 { x + a } else { x + w - a }, y + b]
    }

    fn solid(&mut self, s: Solid) -> Option<u32> {
        (self.solids.len() < draw::solids::MOST).then(|| {
            self.solids.push(s);
            self.solids.len() as u32 - 1
        })
    }
    fn draw(&mut self, of: Of, which: u32, room: Room) {
        if self.drawn.len() < draw::solids::MOST {
            let corner = self.corner(room);
            self.drawn.push(Drawn { of, which, corner });
        }
    }
    fn has(&self, parts: usize) -> bool {
        self.parts.len() + parts <= draw::solids::PARTS_MOST
    }
    /// The jumper, stood by `model` (its own frame: port, up, ahead).
    pub fn ship(&mut self, v: &View, model: &M4, s: &Ship) {
        let Some((craft, posed)) = self.craft.as_ref().filter(|_| self.has(2 * LITTLE)) else { return };
        let (little, [size, lower]) = (&craft.spec().little, craft.numbers().small);
        const HERE: Place = Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at: [0.0; 3] };
        let mut places = [HERE; LITTLE];
        let many = posed([s.ramp, s.pods, s.gear], &mut places);
        let model = &turns::all([*model, turns::moved([0.0, -lower, 0.0]), turns::scaled(size)]);
        for lines in [false, true] {
            if lines && s.lines <= 0.0 {
                continue;
            }
            let first = self.parts.len();
            for (k, p) in places[..many].iter().enumerate() {
                let colour = s.colours[(little.of)(k)];
                let mut light = if k == GLASS { PANE } else { SURFACE };
                if lines {
                    light[3] = s.lines as f32;
                }
                self.parts.push(Part { at: f32s(of_place(p)), colour: four(colour, 1.0), light });
            }
            let solid = Solid {
                seen: f32s(v.seen),
                stood: f32s(*model),
                eye: four(v.eye, s.formed),
                how: [1.0, first as f32, 0.0, 0.0],
                grows: [0.0, 0.0, (-size / 9.4) as f32, 0.5],
                ..Solid::default()
            };
            if let Some(which) = self.solid(solid) {
                self.draw(if lines { Of::Edges(SHIP) } else { Of::Faces(SHIP) }, which, v.room);
            }
        }
    }
    /// The gate in light, its faces then its edges, turned so far about its middle, so formed; `now`, for its open middle's slow beat (s).
    pub fn gate(&mut self, v: &View, g: &Gate, (turn, formed, now): (f64, f64, f64)) {
        use gate_lit::{FRAME, LAMPS, RING, STONES};
        if !self.has(2 * gate_lit::PARTS + 1) {
            return;
        }
        let solid = |first: usize, formed: f64| Solid {
            seen: f32s(v.seen),
            stood: f32s(turns::y(turn)),
            eye: four(v.eye, formed),
            how: [1.0, first as f32, 0.0, 0.0],
            // (Formed from its foot up.)
            grows: [0.0, (0.5 / HIGH) as f32, 0.0, 0.5],
            ..Solid::default()
        };
        if g.open > 0.0 {
            let first = self.parts.len();
            self.parts.push(Part { at: f32s(turns::ONE), colour: four([0.55 + 0.08 * (now * 2.3).sin(), 1.05, 1.5], 0.92 * g.open), light: [0.9, 1.0, 0.85, 0.0] });
            if let Some(which) = self.solid(solid(first, 1.0)) {
                self.draw(Of::Faces(HORIZON), which, v.room);
            }
        }
        for lines in [false, true] {
            let first = self.parts.len();
            for part in 0..gate_lit::PARTS {
                let nth = (part.max(STONES) - STONES) % 9;
                let at = match part {
                    FRAME => turns::ONE,
                    // (Turned as the gate's own is: from its top to its right.)
                    RING => turns::z(-g.ring),
                    _ => turns::z(-(nth as f64) * core::f64::consts::TAU / 9.0),
                };
                let since = if part >= LAMPS { g.locked[nth] } else { -1.0 };
                let fresh = if since >= 0.0 { (-since * 3.0).exp() } else { 0.0 };
                // (Its colour, how much of the lamp's light falls on it, how strong its lines are.)
                let (colour, body, line) = match part {
                    FRAME => (times(light(CYAN), 0.72), 0.75, 0.6),
                    RING => (times(light(CYAN), 0.5), 0.6, 0.42),
                    _ if since >= 0.0 => ([1.25 + fresh, 0.42 + 0.7 * fresh, 0.08 + 0.6 * fresh], 1.5, 0.9),
                    _ if part >= LAMPS => ([0.34, 0.70, 0.82], 1.0, 0.7),
                    _ => (times(light(CYAN), 0.8), 0.8, 0.65),
                };
                self.parts.push(Part { at: f32s(at), colour: four(colour, 1.0), light: [body, 1.0, 0.78, if lines { line } else { 0.0 }] });
            }
            if let Some(which) = self.solid(solid(first, formed)) {
                self.draw(if lines { Of::Edges(GATE) } else { Of::Faces(GATE) }, which, v.room);
            }
        }
    }
    /// A piece of land.
    pub fn land(&mut self, v: &View, l: &Land) {
        let a = &l.laid;
        let solid = Solid {
            seen: f32s(v.seen),
            stood: f32s(turns::ONE),
            eye: four(v.eye, l.formed),
            how: [l.strong as f32, 0.0, l.thick as f32, 0.0],
            grows: [0.0; 4],
            low: four(l.low, 0.0),
            high: four(l.high, 0.0),
            own: [
                f32s([a.from[0], a.from[1], a.right[0], a.right[1]]),
                f32s([a.ahead[0], a.ahead[1], a.first as f64, a.side as f64]),
                f32s([a.up, a.base, a.foot, a.tall]),
                f32s([a.line[0], a.line[1], a.line[2], a.falls]),
                f32s([l.cells[0], l.cells[1], l.ends[0], l.ends[1]]),
                f32s([l.lift, l.span, 0.0, 0.0]),
            ],
        };
        if let Some(which) = self.solid(solid) {
            self.draw(Of::Land(l.mesh), which, v.room);
        }
    }
    /// A world in a corner.
    pub fn world(&mut self, room: Room, w: &World) {
        let [_, _, wide, high] = room.at();
        let (kind, low, top) = w.ball.told();
        let [x, y, z] = w.turn;
        let solid = Solid {
            eye: four([0.0; 3], w.formed),
            how: [1.0, 0.0, kind, 0.0],
            low: four(low, 0.0),
            high: four(top, 0.0),
            own: [
                f32s([2.0 * w.at[0] / wide - 1.0, 1.0 - 2.0 * w.at[1] / high, 2.0 * w.r / wide, 2.0 * w.r / high]),
                four(x, w.seed),
                four(y, w.lines),
                four(z, w.tallest),
                four(unit(w.sun), 0.0),
                four(w.fade, if w.seas { 1.0 } else { 0.0 }),
            ],
            ..Solid::default()
        };
        if let Some(which) = self.solid(solid) {
            self.draw(Of::World, which, room);
        }
    }
    /// How many solids and parts this frame has, for tests.
    pub fn counts(&self) -> [usize; 3] {
        [self.solids.len(), self.parts.len(), self.drawn.len()]
    }
}
/// A ball's turn about its pole by `spin`, its pole leant toward the eye by `lean`.
pub fn spun(spin: f64, lean: f64) -> [V3; 3] {
    let t = mul(&turns::y(spin), &turns::x(lean));
    [[t[0], t[1], t[2]], [t[4], t[5], t[6]], [t[8], t[9], t[10]]]
}
fn of_place(p: &Place) -> M4 {
    turns::of([p.x, p.y, p.z], p.at)
}
/// The jumper in small: its colours, its lines faint.
pub fn little(colour: V3, formed: f64) -> Ship {
    Ship { ramp: 0.0, pods: 1.0, gear: 0.0, colours: [colour, light(WHITE), colour, colour], lines: 0.5, formed }
}
/// Its colours as it is: its power, its ramp (0 shut to 1 down), wrong or not, its pods out and pushing.
pub fn golden() -> V3 {
    light(GOLD)
}
/// How much of its height a land has risen to, as its line of light goes over it.
pub fn risen(formed: f64) -> f64 {
    soft(formed * 1.3)
}
/// A place moved, scaled and turned as a jumper is: at `at`, its nose away from the eye, so rolled and pitched, so small.
pub fn stood(at: V3, (roll, pitch): (f64, f64), scale: f64) -> M4 {
    turns::all([moved(at), turns::y(core::f64::consts::PI), turns::z(roll), turns::x(-pitch), turns::scaled(scale)])
}

type Built = (Vec<draw::solids::Corner>, Vec<u32>);
/// What opens in the gate: a disc, its ways out leaning outward, so that its edge is lit.
fn horizon() -> Built {
    const HOLE: f64 = forms::gate::layout::RADIUS * forms::gate::layout::BAND.opening;
    let (mut corners, mut faces) = (vec![[0.0, 0.0, 0.0, 0.0, 0.0, 1.0, 0.0]], Vec::new());
    for i in 0..=48u32 {
        let t = core::f64::consts::TAU * f64::from(i) / 48.0;
        corners.push(f32s([HOLE * t.cos(), HOLE * t.sin(), 0.0, 0.5 * t.cos(), 0.5 * t.sin(), 0.7, 0.0]));
        if i > 0 {
            faces.extend([0, i, i + 1]);
        }
    }
    (corners, faces)
}
type Sheeted = (Vec<draw::solids::Spot>, Vec<u32>);
/// A sheet of land by its places, `(n + 1)` by `(m + 1)` of them, then its cut sides along those lists of them.
fn sheeted(n: u32, m: u32, place: &dyn Fn(u32, u32) -> P2, sides: &[&dyn Fn(u32) -> (u32, u32)], ends: &[u32]) -> Sheeted {
    let (mut spots, mut faces) = (Vec::new(), Vec::new());
    let w = n + 1;
    for j in 0..=m {
        for i in 0..=n {
            let p = place(i, j);
            spots.push(f32s([p[0], p[1], 0.0]));
            if i > 0 && j > 0 {
                let a = j * w + i;
                let b = a - w;
                faces.extend([a, a - 1, b, a - 1, b - 1, b]);
            }
        }
    }
    for (side, end) in sides.iter().zip(ends) {
        let mut was: Option<u32> = None;
        for k in 0..=*end {
            let (i, j) = side(k);
            let p = place(i, j);
            let a = spots.len() as u32;
            spots.extend([f32s([p[0], p[1], 1.0]), f32s([p[0], p[1], 2.0])]);
            if let Some(b) = was {
                faces.extend([b, a, b + 1, a, a + 1, b + 1]);
            }
            was = Some(a);
        }
    }
    (spots, faces)
}
/// Cut round.
fn round(n: u32, m: u32) -> Sheeted {
    let place = move |i: u32, j: u32| {
        let (a, r) = (core::f64::consts::TAU * f64::from(i) / f64::from(n), f64::from(j) / f64::from(m));
        [a.cos() * r, a.sin() * r]
    };
    sheeted(n, m, &place, &[&move |k| (k, m)], &[n])
}
/// The strip ahead, from the jumper on; its far end open: it fades there.
fn strip(n: u32, m: u32) -> Sheeted {
    let place = move |i: u32, j: u32| [ASIDE * (2.0 * f64::from(i) / f64::from(n) - 1.0), -LONG * f64::from(j) / f64::from(m)];
    sheeted(n, m, &place, &[&|k| (k, 0), &|k| (0, k), &move |k| (n, k)], &[n, m, m])
}
/// The ground under a hover, a square of it: its three sides toward the eye cut.
fn square(n: u32) -> Sheeted {
    let place = move |i: u32, j: u32| [2.0 * f64::from(i) / f64::from(n) - 1.0, 1.0 - 2.0 * f64::from(j) / f64::from(n)];
    sheeted(n, n, &place, &[&|k| (k, 0), &|k| (0, k), &move |k| (n, k)], &[n, n, n])
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Shut, its ramp lies where it was made, in the hull's own back; down, its end is under the hull's floor.
    #[test]
    fn its_ramp_is_shut_when_it_is() {
        use forms::jumper::ramp::ramp_end;
        let its = |ramp: f64| {
            let mut to = [Place { x: [0.0; 3], y: [0.0; 3], z: [0.0; 3], at: [0.0; 3] }; LITTLE];
            (Craft::Jumper.spec().little.posed)()([ramp, 1.0, 0.0], &mut to);
            to[forms::jumper::lit::RAMP]
        };
        let shut = its(0.0);
        assert!(shut.at.iter().all(|v| v.abs() < 1e-9) && shut.y == [0.0, 1.0, 0.0] && shut.z == [0.0, 0.0, 1.0], "shut: as it was made");
        assert!(its(1.0).y[1] < 0.5 && ramp_end(forms::jumper::ramp::ramp_down(sim::ship::STANDS))[0] < 0.0, "down");
    }
    /// A place looked at falls in its corner's middle, one over it higher, one to the right further right; nearer nearer.
    #[test]
    fn a_view_puts_places_where_they_are_seen() {
        let v = View::of(Room::Ship, [0.0, 3.0, 10.0], [0.0; 3], 0.5, 0.0);
        let [_, _, w, h] = Room::Ship.at();
        let m = v.point([0.0; 3]);
        assert!((m[0] - 0.5 * w).abs() < 1e-6 && (m[1] - 0.5 * h).abs() < 1e-6, "{m:?}");
        assert!(v.point([0.0, 1.0, 0.0])[1] < m[1] && v.point([1.0, 0.0, 0.0])[0] > m[0]);
        let deep = |p: V3| put(&v.seen, p)[2] / (v.seen[3] * p[0] + v.seen[7] * p[1] + v.seen[11] * p[2] + v.seen[15]);
        assert!(deep([0.0, 0.0, 2.0]) < deep([0.0; 3]) && deep([0.0; 3]) < deep([0.0, 0.0, -2.0]));
        assert!((0.0..=1.0).contains(&deep([0.0, 0.0, -300.0])) && deep([0.0, 2.9, 9.8]) >= 0.0);
        // (Rolled to the right, its right goes down.)
        let r = View::of(Room::Ship, [0.0, 0.0, 10.0], [0.0; 3], 0.5, -0.3);
        assert!(r.point([1.0, 0.0, 0.0])[1] > r.point([0.0; 3])[1]);
    }

    /// Every solid's lists hold together: each face by corners that are there, a cut side under each edge.
    #[test]
    fn the_solids_are_whole() {
        let (corners, faces) = horizon();
        assert!(faces.len() % 3 == 0 && faces.iter().all(|f| (*f as usize) < corners.len()));
        assert!(corners.iter().all(|c| c[3].hypot(c[4]).hypot(c[5]) > 0.5), "a way out of each");
        for (name, (spots, faces), sides) in [("round", round(110, 42), 1), ("strip", strip(44, 170), 3), ("square", square(60), 3)] {
            assert!(faces.len() % 3 == 0 && faces.iter().all(|f| (*f as usize) < spots.len()), "{name}");
            assert!(spots.iter().filter(|s| s[2] > 1.5).count() > 40 * sides, "{name}");
        }
    }

    /// The jumper, the gate and a land told in one frame fit in the lists, each drawn in its own corner.
    #[test]
    fn a_frame_s_solids_fit() {
        let mut s = Small { craft: Some(posing(Craft::Jumper)), ..Small::default() };
        s.begin(1.0);
        let v = View::of(Room::Under, [0.0, 2.0, 5.0], [0.0; 3], 0.5, 0.0);
        for _ in 0..3 {
            s.ship(&v, &turns::ONE, &little(golden(), 1.0));
        }
        s.gate(&View::of(Room::Sight, [0.0, 1.0, 15.0], [0.0; 3], 0.68, 0.0), &Gate { open: 1.0, ..Gate::default() }, (0.0, 1.0, 0.0));
        assert_eq!(s.counts(), [9, 6 * LITTLE + 2 * gate_lit::PARTS + 1, 9]);
        let [w, h] = s.size();
        assert!(s.drawn.iter().all(|d| d.corner[0] + d.corner[2] <= w && d.corner[1] + d.corner[3] <= h));
    }
}
