//! What today's Play in 3D tells the graphics card as it draws its gate (today's `tuner/camera/gateWorld.ts` `GateWorld.draw`, before the DHD): which
//! pieces, in which order, and every uniform told at each draw call, by today's names (`draws`). With it the pure rules that drawing and the 2D page's
//! (`gate3d/glGate3d.ts`) read: how far a locking chevron has slid, how far the iris's blades have swung, the lamps on their way to lit, the stone's
//! colours and patina (`stone`). Sums in 64 bits as today's, made 32 where today's hands a number to the card. Held to today's to the bit: `tests/gate_told.rs`.
//! Not told here: `u_see` (the view's, told elsewhere), and what every program of the scene is told of its light, air and shadows.
pub mod called;
pub mod lamps;
pub mod stone;

use super::Mesh;
use super::layout::{CHEVRONS, DEG, RADIUS, RAISED, RISE, SHUTTING, swing_for};
use base::sums::{cos, exp, length, power, sin};
pub use called::{Called, Signs};
pub use lamps::{CHEVRON_SECTORS, Lamps, lit_sectors};
use std::f64::consts::PI;
use stone::{NUMBERS, Numbers, palette, shades};

type V3 = [f64; 3];

/// The ring's outer diameter, m (today's `mount.ts`); the art's units across it; the event horizon's middle in the art, from its top.
const RING_METRES: f64 = 6.7;
const ART: f64 = 756.0;
const HORIZON_CY: f64 = 398.305;
/// Where the ground cuts the art's gate, and its ring's bottom, from its top, in gate sizes (today's `mount.ts`).
const GROUND_LINE: f64 = (398.0 + 0.58 * 378.0) / 800.0;
const RING_BOTTOM: f64 = 776.0 / 800.0;
/// How high a planet's platform is, and Earth's ramp at the ring, m (today's `mount.ts` `PLATFORM`, `sgcRamp.ts` `RAMP`).
const PLATFORM_HIGH: f64 = 1.02;
const RAMP_TOP: f64 = 0.42 * 3.35;
/// Radii a unit of the art's.
const UNIT: f64 = RING_METRES / ART / RADIUS;
/// The lines on its stone are drawn this near, m.
pub const LINES: f64 = 90.0;
/// How bright the lit chevrons' glass is, how much it blooms (today's `gateLighting.ts`; none saved over them).
pub const GLASS: [f64; 2] = [1.0, 1.0];
/// The sky's light on its stone, from high up on this side: what its lip and its chevrons shade.
const FROM: V3 = [-0.196, 0.784, 0.588];

/// What the gate stands on: its platform, the ground itself, Earth's ramp, or a plain floor (the whole ring on it).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Footing {
    Ramp,
    Buried,
    Sgc,
    Floor,
}
/// The gate's middle over the ground, m (today's `gateShine.ts` `centreOf`); `raised`: how much higher than the art's it stands, gate sizes.
pub fn centre_of(footing: Footing, raised: f64) -> f64 {
    let up = match footing {
        Footing::Ramp => PLATFORM_HIGH,
        Footing::Sgc => RAMP_TOP,
        _ => 0.0,
    };
    let line = if footing == Footing::Floor { RING_BOTTOM } else { GROUND_LINE + raised };
    up + (line * 800.0 - HORIZON_CY) * (RING_METRES / ART)
}
/// The same for Play in 3D's gate (today's `centreFor`).
pub fn centre_for(footing: Footing) -> f64 {
    centre_of(footing, RAISED)
}

/// How far the top chevron's V and its wedge have slid outwards, radii, its top and bottom parts so far down (the art's units).
pub fn slid_of(lock_top: f64, lock_bottom: f64) -> [f64; 2] {
    [-lock_bottom * UNIT, -lock_top * UNIT]
}

/// A CSS `cubic-bezier` timing (today's `gateMotion.ts`): progress in time to progress in value.
fn eased([x1, y1, x2, y2]: [f64; 4], t: f64) -> f64 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let cx = 3.0 * x1;
    let bx = 3.0 * (x2 - x1) - cx;
    let ax = 1.0 - cx - bx;
    let cy = 3.0 * y1;
    let by = 3.0 * (y2 - y1) - cy;
    let ay = 1.0 - cy - by;
    let x = |u: f64| ((ax * u + bx) * u + cx) * u;
    let y = |u: f64| ((ay * u + by) * u + cy) * u;
    let dx = |u: f64| (3.0 * ax * u + 2.0 * bx) * u + cx;
    let mut u = t;
    for _ in 0..8 {
        let err = x(u) - t;
        if err.abs() < 1e-7 {
            return y(u);
        }
        let d = dx(u);
        if d.abs() < 1e-6 {
            break;
        }
        u -= err / d;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    u = t;
    for _ in 0..40 {
        let v = x(u);
        if (v - t).abs() < 1e-7 {
            break;
        }
        if v < t {
            lo = u;
        } else {
            hi = u;
        }
        u = (lo + hi) / 2.0;
    }
    y(u)
}
/// The iris's blades in the art (today's `gateMotion.ts` `IRIS`): their timing, how far they turn to close, degrees.
const IRIS_EASE: [f64; 4] = [0.3, 0.4, 0.8, 0.6];
const IRIS_CLOSED: f64 = -60.0;
/// How far the iris's blades have swung in, radians, where the art's have turned to `iris` (degrees): as far through its time, the hole as wide as the
/// show's then is.
pub fn swung_of(iris: f64) -> f64 {
    let way = iris / IRIS_CLOSED;
    let way = if way > 1.0 {
        1.0
    } else if way > 0.0 {
        way
    } else {
        0.0
    };
    if way == 0.0 {
        return 0.0;
    }
    // The time that is, the art's timing undone.
    let (mut lo, mut hi) = (0.0, 1.0);
    for _ in 0..24 {
        let mid = (lo + hi) / 2.0;
        if eased(IRIS_EASE, mid) < way {
            lo = mid;
        } else {
            hi = mid;
        }
    }
    let i = SHUTTING.iter().position(|p| p[0] >= hi).unwrap_or(0).max(1);
    let ([t0, a0], [t1, a1]) = (SHUTTING[i - 1], SHUTTING[i]);
    swing_for(a0 + ((a1 - a0) * (hi - t0)) / (t1 - t0))
}

/// Seen from anywhere, the light can be anywhere: on the gate's front (`way` 1) or its back (-1) it never falls level with the stone, nor from behind
/// it: it is dimmer there instead. Where it comes from, how much of it there is.
pub fn light_on([x, y, z]: V3, way: f64) -> (V3, f64) {
    let ahead = if z * way > 0.45 { z * way } else { 0.45 };
    let size = length([x, y, ahead]);
    let share = (z * way + 0.3) / 0.6;
    (
        [x / size, y / size, ahead / size],
        0.7 + 0.3
            * if share > 1.0 {
                1.0
            } else if share > 0.0 {
                share
            } else {
                0.0
            },
    )
}

/// What a colour as written (sRGB, 0 to 1) reflects of the light (today's `camera/light.ts`).
pub fn reflects(c: f64) -> f64 {
    if c <= 0.04045 { c / 12.92 } else { power((c + 0.055) / 1.055, 2.4) }
}
/// A light as a mid-grey stone's colour (0.4) is seen under it through the eye's curve, over that colour.
pub fn seen_grey(light: f64) -> f64 {
    let t = 1.0 - exp(-reflects(0.4) * light);
    (if t <= 0.003_130_8 { 12.92 * t } else { 1.055 * power(t, 1.0 / 2.4) - 0.055 }) / 0.4
}

/// Which of its two programs: its faces', its engraved lines'.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Program {
    Faces,
    Cuts,
}
/// Which piece, and which of the nine times it is drawn round: a ninth of the frame, of its outer side, of its back; its symbol ring.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Piece {
    Sector(usize),
    Side(usize),
    Ring,
    Back(usize),
}
/// A draw call: `count` its triangles' corners (faces), or its lines (cuts: a strip of four corners each); every uniform the program has been told by
/// then in this drawing, in the order each was first told, as the card keeps it.
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub program: Program,
    pub piece: Piece,
    pub count: usize,
    pub told: Vec<(&'static str, Vec<f32>)>,
}
/// How much of a piece there is: its triangles' corners, its engraved lines.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Count {
    pub faces: usize,
    pub lines: usize,
}
impl Count {
    pub fn of(mesh: &Mesh) -> Count {
        Count { faces: mesh.triangles.len(), lines: mesh.count }
    }
}
/// Its four pieces'. Its side and its back are not made here yet (today's `tuner/models/gateBack.ts`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Counts {
    pub sector: Count,
    pub ring: Count,
    pub side: Count,
    pub back: Count,
}
/// Its ground at its foot, the scene's: its colour, how high the land is drawn under its legs (m); what its years laid on it, its moss's colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub foot: V3,
    pub high: f64,
    pub aged: V3,
    pub moss: V3,
}
/// What the gate does now and what it is drawn with: its ring's turn (degrees), its locking chevron's parts (the art's units), where it stands, its
/// lamps' levels (`Lamps::step` of `lit_sectors`), its foot, its pieces.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Now {
    pub ring: f64,
    pub lock_top: f64,
    pub lock_bottom: f64,
    pub footing: Footing,
    pub levels: [f64; CHEVRONS],
    pub foot: Foot,
    pub counts: Counts,
}
/// The land's light: which way it comes from (a unit long), its light on level ground, the sky's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub from: V3,
    pub direct: V3,
    pub ambient: V3,
}

/// What a program has been told, by name, in the order each was first told.
pub type Table = Vec<(&'static str, Vec<f32>)>;
/// The room a drawing is told in, kept from one to the next: each program's uniforms (what a drawing does not tell stays as the one before left it),
/// the stone's colours.
#[derive(Clone, Debug, Default)]
pub struct Room {
    tables: [Table; 2],
    palette: Vec<f32>,
}
/// Who is given each draw call: its program, its piece, its count, what the program has been told by then.
pub type Sink<'a> = &'a mut dyn FnMut(Program, Piece, usize, &Table);
/// The card as far as it is told: each program's uniforms, the one in use, who is given the draw calls.
struct Card<'a> {
    room: &'a mut Room,
    program: Program,
    sink: Sink<'a>,
}
impl Card<'_> {
    fn tell(&mut self, name: &'static str, values: &[f64]) {
        let table = &mut self.room.tables[self.program as usize];
        let told = values.iter().map(|v| *v as f32);
        match table.iter_mut().find(|(n, _)| *n == name) {
            Some(at) => {
                at.1.clear();
                at.1.extend(told);
            }
            None => table.push((name, told.collect())),
        }
    }
    fn draw(&mut self, piece: Piece, count: Count) {
        let count = if self.program == Program::Faces { count.faces } else { count.lines };
        (self.sink)(self.program, piece, count, &self.room.tables[self.program as usize]);
    }
    /// A piece nine times round; `top`: the top one's V and wedge slid. Its faces are told which ninth, and how lit its chevron is.
    fn each(&mut self, now: &Now, piece: fn(usize) -> Piece, top: Option<[f64; 2]>) {
        for i in 0..CHEVRONS {
            let a = (i as f64 * 2.0 * PI) / CHEVRONS as f64;
            self.tell("u_turn", &[cos(a), sin(a)]);
            self.tell("u_slid", &top.filter(|_| i == 0).unwrap_or([0.0, 0.0]));
            let (which, count) = (piece(i), now.counts);
            let (count, sector, lit) = match which {
                Piece::Back(_) => (count.back, i as f64 + 20.0, 0.0),
                Piece::Side(_) => (count.side, i as f64, now.levels[i] * 0.5),
                _ => (count.sector, i as f64, now.levels[i]),
            };
            if self.program == Program::Faces {
                self.tell("u_sector", &[sector]);
                self.tell("u_lit", &[lit]);
            }
            self.draw(which, count);
        }
    }
    fn ring(&mut self, now: &Now) {
        self.tell("u_turn", &[cos(now.ring * DEG), sin(now.ring * DEG)]);
        self.tell("u_slid", &[0.0, 0.0]);
        if self.program == Program::Faces {
            self.tell("u_sector", &[-1.0]);
            self.tell("u_lit", &[0.0]);
        }
        self.draw(Piece::Ring, now.counts.ring);
    }
}
/// Its front, or its back, put there.
fn placed(way: f64, centre: f64) -> [f64; 12] {
    [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, way, 0.0, centre, 0.0]
}

/// What a drawing works out once: its stone's numbers, how far its top chevron has slid, how high its middle is.
struct Once {
    t: Numbers,
    slid: [f64; 2],
    centre: f64,
}

/// Its faces: its front (its nine sectors, its side's, its ring), then its back.
fn faces(card: &mut Card, now: &Now, &Once { ref t, slid, centre }: &Once) {
    card.program = Program::Faces;
    card.tell("u_own", &[0.0]);
    card.tell("u_from", &FROM);
    card.tell("u_relief", &[t.relief, 0.24]);
    card.tell("u_glass", &GLASS);
    if card.room.palette.is_empty() {
        card.room.palette = palette(t);
    }
    let (table, stone) = (&mut card.room.tables[Program::Faces as usize], &card.room.palette);
    if !table.iter().any(|(n, _)| *n == "u_stone") {
        table.push(("u_stone", stone.clone()));
    }
    card.tell("u_patina", &[t.patina, t.patina_size, t.panels]);
    card.tell("u_mottle", &[t.mottle, (RADIUS * 100.0) / t.mottle_size]);
    card.tell("u_lights", &[0.0]);
    card.tell("u_down", &[-slid[0]]);
    card.tell("u_swung", &[1.0, 0.0]);
    card.tell("u_back", &[-(RISE.inside + 0.001)]);
    let side = |card: &mut Card, way: f64| {
        card.tell("u_place", &placed(way, centre));
        card.tell("u_foot", &[now.foot.foot[0], now.foot.foot[1], now.foot.foot[2], now.foot.high]);
        card.tell("u_aged", &now.foot.aged);
        card.tell("u_moss", &now.foot.moss);
        card.tell("u_side", &[way]);
        card.tell("u_first", &[if way > 0.0 { 0.0 } else { stone::STONES.len() as f64 }]);
        card.tell("u_patch", &shades(t, way < 0.0).patches);
    };
    side(card, 1.0);
    card.each(now, Piece::Sector, Some(slid));
    card.each(now, Piece::Side, None);
    card.ring(now);
    side(card, -1.0);
    card.each(now, Piece::Back, None);
}

/// Its engraved lines, near enough: its front's unless the eye is behind it, its side's, its back's unless the eye is before it.
fn cuts(card: &mut Card, now: &Now, &Once { ref t, slid, centre }: &Once, eye: V3, px: f64, size: (f64, f64), light: &Light) {
    let whole = [light.ambient[0] + light.direct[0], light.ambient[1] + light.direct[1], light.ambient[2] + light.direct[2]];
    let all = whole[0] + whole[1] + whole[2];
    let share = (light.direct[0] + light.direct[1] + light.direct[2]) / (if all > 1e-4 { all } else { 1e-4 }) / 0.44;
    let strong = if share < 1.0 { share } else { 1.0 };
    card.program = Program::Cuts;
    card.tell("u_from", &FROM);
    card.tell("u_cut", &[t.cuts_dark, t.cuts_wide, t.cuts_lit, t.worn]);
    card.tell("u_size", &[size.0, size.1]);
    card.tell("u_px", &[RADIUS * px]);
    // (Each side's worn edges as bright as that side is.)
    let start = |card: &mut Card, way: f64| {
        let facing = (light.from[2] * way + 0.1) / 0.3;
        let faced = strong
            * if facing > 1.0 {
                1.0
            } else if facing > 0.0 {
                facing
            } else {
                0.0
            };
        card.tell("u_place", &placed(way, centre));
        card.tell("u_light", &whole.map(|c| seen_grey(c * (1.0 - 0.22 * (strong - faced)))));
        card.tell("u_worn", &shades(t, way < 0.0).worn);
    };
    if eye[2] > -0.5 {
        start(card, 1.0);
        card.each(now, Piece::Sector, Some(slid));
        card.ring(now);
    }
    start(card, 1.0);
    card.each(now, Piece::Side, None);
    if eye[2] < 0.5 {
        start(card, -1.0);
        card.each(now, Piece::Back, None);
    }
}

/// Every draw call of the gate as the eye at `eye` sees it (m, the gate's own frame), in today's order, with what its program has been told by then;
/// `px`: device px a metre, a metre off; `size`: the window's, device px.
pub fn draws(now: &Now, eye: V3, px: f64, size: (f64, f64), light: &Light) -> Vec<Draw> {
    let mut all = Vec::new();
    told(&mut Room::default(), now, (eye, px, size), light, &mut |program, piece, count, told| all.push(Draw { program, piece, count, told: told.clone() }));
    all
}
/// The same, each draw call given to `sink` as it comes, told in `room`: nothing is asked of memory after a room's first drawing.
pub fn told(room: &mut Room, now: &Now, (eye, px, size): (V3, f64, (f64, f64)), light: &Light, sink: Sink) {
    let mut card = Card { room, program: Program::Faces, sink };
    let once = Once { t: NUMBERS, slid: slid_of(now.lock_top, now.lock_bottom), centre: centre_for(now.footing) };
    faces(&mut card, now, &once);
    if length([eye[0], eye[1] - once.centre, eye[2]]) < LINES {
        cuts(&mut card, now, &once, eye, px, size, light);
    }
}
