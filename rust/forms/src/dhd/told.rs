//! What today's Play in 3D tells the graphics card as it draws its DHD (today's `tuner/camera/gateWorld.ts` `GateWorld.drawDhd`): which of its corners,
//! and every uniform told by then, by today's names (`draws`, `told`). With it what that drawing reads: its keys' and its dome's lights on their way
//! (`DhdLights`, today's `dhd/glDhd.ts`), each key's place (`key_places`), where Play in 3D's DHD stands (`place_at`) and that as a matrix (`put`).
//! Sums in 64 bits as today's, made 32 where today's hands a number to the card (and where its lights are kept: they are the card's numbers). Held to
//! today's to the bit: `tests/dhd_told.rs`.
//! Not told here: `u_view`, the view's matrix times `put_whole` (`view` makes it); `u_symbols`, its picture's unit; and what every program of the
//! scene is told of its light, air, shadows and lamps.
pub mod lights;

use super::V3;
use super::layout::{DhdKey, HEAD, MAX_KEYS};
use super::mesh::DhdMesh;
use super::place::{DhdPlace, to_head, to_world};
use base::sums::{cos, length, sin};
pub use lights::{DhdLights, Look, Spot};

/// Where Play in 3D's DHD stands, m from its gate: x, z, how far it is turned (today's `tuner/camera/bulges.ts` `DHD_SPOT`).
pub const SPOT: [f64; 3] = [-4.1, 4.6, 0.35];
/// Its place, its ground `y` high there (today's `DHD_AT`: the land's height at its spot).
pub fn place_at(y: f64) -> DhdPlace {
    DhdPlace { x: SPOT[0], y, z: SPOT[1], turn: SPOT[2] }
}

/// Each key's place: its middle's angle, half of what it takes, its ring's inner and outer edge (today's `keyPlaces`).
pub fn key_places(keys: &[DhdKey]) -> [f32; MAX_KEYS * 4] {
    let mut places = [0f32; MAX_KEYS * 4];
    for (k, to) in keys.iter().zip(places.chunks_exact_mut(4)) {
        let step = HEAD.of(k.ring);
        to.copy_from_slice(&[k.angle, k.half, step.r0, step.r1].map(|v| v as f32));
    }
    places
}

/// From its head's frame to the world: its three axes, then where it is (today's `PUT`, told as `u_put`).
pub fn put(place: &DhdPlace) -> [f64; 12] {
    let at = to_world(place, [0.0; 3]);
    let mut all = [0.0; 12];
    for (i, v) in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().enumerate() {
        let to = to_world(place, v);
        for c in 0..3 {
            all[i * 3 + c] = to[c] - at[c];
        }
    }
    all[9..].copy_from_slice(&at);
    all
}
/// The same as a whole matrix of four columns.
pub fn put_whole(place: &DhdPlace) -> [f64; 16] {
    let (cols, mut all) = (put(place), [0.0; 16]);
    for i in 0..4 {
        all[i * 4..i * 4 + 3].copy_from_slice(&cols[i * 3..i * 3 + 3]);
        all[i * 4 + 3] = if i == 3 { 1.0 } else { 0.0 };
    }
    all
}
/// The view's matrix times it: what today's tells as `u_view`, in its order.
pub fn view(see: &[f64; 16], put: &[f64; 16]) -> [f64; 16] {
    std::array::from_fn(|i| (0..4).fold(0.0, |s, k| s + see[k * 4 + (i % 4)] * put[(i >> 2) * 4 + k]))
}

/// Which drawing: it whole, in the scene (today's `draw`); its lights alone, its dial's corners, for the bloom (today's `spread`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Whole,
    Lights,
}
/// Its corners' ranges in its mesh's triangles: its dial's (from, to), where what is solid ends.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Ranges {
    pub dial: [usize; 2],
    pub solid: usize,
}
impl Ranges {
    pub fn of(mesh: &DhdMesh) -> Ranges {
        Ranges { dial: mesh.dial, solid: mesh.solid }
    }
}
/// Its ground at its foot, the scene's (the gate's own): its colour, what its years laid on it, its moss's colour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Foot {
    pub foot: V3,
    pub aged: V3,
    pub moss: V3,
}
/// What it is drawn with: where it stands, its lights as they are (`DhdLights::step`'s), its keys' places, its foot, its corners.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    pub place: DhdPlace,
    pub lights: &'a DhdLights,
    pub places: &'a [f32; MAX_KEYS * 4],
    pub foot: Foot,
    pub ranges: Ranges,
}
/// The land's light: which way it comes from (a unit long), its light on level ground, the sky's, what the sunlit ground round about sends up (none
/// till the land round the eye is known).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Light {
    pub from: V3,
    pub direct: V3,
    pub ambient: V3,
    pub ground: Option<V3>,
}
/// How much of the light is the stronger's own, to 1 (today's `draw`, before it calls `drawDhd`), and all of it.
pub fn strong_of(light: &Light) -> (f64, V3) {
    let whole = [light.ambient[0] + light.direct[0], light.ambient[1] + light.direct[1], light.ambient[2] + light.direct[2]];
    let all = whole[0] + whole[1] + whole[2];
    let share = (light.direct[0] + light.direct[1] + light.direct[2]) / (if all > 1e-4 { all } else { 1e-4 }) / 0.44;
    (if share < 1.0 { share } else { 1.0 }, whole)
}

/// What its program has been told, by name, in the order each was first told.
pub type Table = Vec<(&'static str, Vec<f32>)>;
/// The room a drawing is told in, kept from one to the next: its program's uniforms.
#[derive(Clone, Debug, Default)]
pub struct Room {
    table: Table,
}
impl Room {
    fn tell(&mut self, name: &'static str, values: impl Iterator<Item = f32>) {
        match self.table.iter_mut().find(|(n, _)| *n == name) {
            Some(at) => {
                at.1.clear();
                at.1.extend(values);
            }
            None => self.table.push((name, values.collect())),
        }
    }
    fn f64s(&mut self, name: &'static str, values: &[f64]) {
        self.tell(name, values.iter().map(|v| *v as f32));
    }
}
/// Who is given the draw call: which drawing, the first of its triangles' corners and how many, what the program has been told by then.
pub type Sink<'a> = &'a mut dyn FnMut(Kind, usize, usize, &Table);
/// A draw call: `count` of its triangles' corners from `first`; every uniform told, in the order each was first told.
#[derive(Clone, Debug, PartialEq)]
pub struct Draw {
    pub kind: Kind,
    pub first: usize,
    pub count: usize,
    pub told: Table,
}

/// The DHD's draw call as the eye at `eye` sees it (m, the gate's own frame), with what its program has been told by then.
pub fn draws(now: &Now, eye: V3, kind: Kind, light: &Light) -> Vec<Draw> {
    let mut all = Vec::new();
    told(&mut Room::default(), now, (eye, kind), light, &mut |kind, first, count, told| all.push(Draw { kind, first, count, told: told.clone() }));
    all
}
/// The same, the draw call given to `sink`, told in `room`: nothing is asked of memory after a room's first drawing.
pub fn told(room: &mut Room, now: &Now, (eye, kind): (V3, Kind), light: &Light, sink: Sink) {
    // (Its lights alone: `spread` tells it none of the light is the stronger's.)
    let (strong, whole) = match (kind, strong_of(light)) {
        (Kind::Whole, both) => both,
        (Kind::Lights, (_, whole)) => (0.0, whole),
    };
    let (place, turn) = (&now.place, now.place.turn);
    let cols = put(place);
    let at = [cols[9], cols[10], cols[11]];
    room.f64s("u_put", &cols);
    room.f64s("u_foot", &[now.foot.foot[0], now.foot.foot[1], now.foot.foot[2], place.y]);
    room.f64s("u_aged", &now.foot.aged);
    room.f64s("u_moss", &now.foot.moss);
    room.f64s("u_eye", &to_head(turn, [eye[0] - at[0], eye[1] - at[1], eye[2] - at[2]]));
    room.tell("u_keys", now.lights.keys.iter().copied());
    room.tell("u_place", now.places.iter().copied());
    room.tell("u_dome", now.lights.dome.iter().copied());
    // (As the characters are lit, dark bronze a little more.)
    let open = [0.2 * sin(turn), 1.0, 0.2 * cos(turn)];
    let way: V3 = std::array::from_fn(|i| open[i] * (1.0 - strong) + light.from[i] * 1.6 * strong);
    let long = length(way);
    room.f64s("u_from", &to_head(turn, way.map(|c| c / long)));
    room.f64s("u_light", &whole.map(|c| c * 1.3));
    // (Its shade the sky's light and the sunlit ground's, half of it, as its faces turn on the whole.)
    let ground = light.ground.unwrap_or([0.0; 3]);
    let shade: V3 = std::array::from_fn(|i| (light.ambient[i] + 0.5 * ground[i]) * 1.2);
    room.f64s("u_shade", &shade);
    // (The gate's light on it is the place's lamps', at each pixel.)
    room.f64s("u_horizon", &[0.0; 3]);
    room.f64s("u_shine", &[0.0, 1.0, 0.0]);
    room.f64s("u_lights", &[if kind == Kind::Lights { 1.0 } else { 0.0 }]);
    let [a, b] = if kind == Kind::Lights { now.ranges.dial } else { [0, now.ranges.solid] };
    sink(kind, a, b - a, &room.table);
}
