//! The puddle jumper put together (today's `ships/jumper.ts`): one tube, flat under; its nose cut aslant, a brow over its face, a cheek standing
//! forward of it either side; its rear leaning the other way, its roof and the plates beside it running on past that as a hood; its belly a tray
//! hanging under it; its ramp, its pods' and its weapon bays' moving parts, the leaves of the door between its rooms, its panes, each a mesh of
//! its own. Its floor at y = 0, its nose towards +z, its port side +x. Meshes as the card takes them: 16 floats a corner, triangles.
pub mod belly;
pub mod drawn;
pub mod face;
pub mod measures;
pub mod plates;
pub mod rear;
pub mod sides;
pub mod tube;

use super::V3;
use super::bulkhead::LEAF;
use super::cabin::{Rooms, cabin};
use super::mesh::{Level, Mesh, STRIDE, add, dot, mat, mul, sub};
use super::pods::{PARTS, Place, Pod, Ways, across, bay, facing, mirrored, pods, put};
use super::ramp::{hinge, ramp_at, ramp_down};
use super::relief::{least, most};
use super::shape::{Round, SHAPE, Shape, TRAY, section};
use super::side::flank_of;
use super::weapons::{WeaponPart, weapon_bay, weapon_moved, weapons};
use super::windshield::{PANE, glass};
use base::sums::length;
use measures::{CHEEK_TIP, Hull, SUNK, face_surface};

/// How far apart the corners round its section are at each level (m), the bends of all that lies on it with them.
pub const STEPS: [f64; 4] = [0.04, 0.08, 0.14, 0.25];
/// The pixels a metre of it covers from which each level serves (below the last, the coarsest), and how far past a bound it must be to change
/// (a share of the bound): today's `detail.ts` `SERVES`, `ROOM`.
pub const SERVES: [f64; 3] = [50.0, 18.0, 5.0];
const ROOM: f64 = 0.12;
/// The level for so many pixels a metre, the one it had kept while it is within `ROOM` of the bound between them (today's `levelFor`).
pub fn level_for(per_metre: f64, was: Level) -> Level {
    let want = SERVES.iter().position(|least| per_metre >= *least).unwrap_or(3);
    if want == was {
        return was;
    }
    // (Finer once past its own bound by that share, coarser once below its own by as much.)
    let changes = if want < was { per_metre >= SERVES[want] * (1.0 + ROOM) } else { per_metre < SERVES[was] * (1.0 - ROOM) };
    if changes { want } else { was }
}
/// One of the door's leaves: on which side (1 port, -1 starboard), its triangles, shut.
#[derive(Clone, Debug, PartialEq)]
pub struct Leaf {
    pub side: f64,
    pub data: Vec<f32>,
}
/// How far one of them is from where it is shut, the door so far open (0 shut, 1 open): slid into the wall on its side.
pub fn leaf_at(side: f64, open: f64) -> V3 {
    [side * LEAF.slide * least([1.0, open]).max(0.0), 0.0, 0.0]
}
/// The near side of its windshield's plane: what is not before it does not see through it (`n`·p < `d`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Window {
    pub n: V3,
    pub d: f64,
}
/// The puddle jumper at a level of detail. Its hull and all that is seen from outside (`outside`); what of its inside shows through its windshield,
/// the door between its rooms shut (`fore`); the rest of it, its aft cabin (`aft`); what holds its hull, its ramp shut (`lo`, `hi`); its ramp, shut,
/// to be turned down about its hinge; its pods' moving parts, shut; its weapon bays'; the two leaves of the door between its rooms, port and
/// starboard; its panes of glass (drawn after, see-through); a sphere that holds it, its ramp up or down, its pods in or out.
#[derive(Clone, Debug, PartialEq)]
pub struct Jumper {
    pub outside: Vec<f32>,
    pub fore: Vec<f32>,
    pub aft: Vec<f32>,
    pub lo: V3,
    pub hi: V3,
    pub window: Window,
    pub ramp: Vec<f32>,
    pub pods: Vec<Pod>,
    pub weapons: Vec<WeaponPart>,
    pub leaves: Vec<Leaf>,
    pub glass: Vec<f32>,
    /// The Tel'tak's wings and its hatch, each where it is made (`teltak::moves`): the jumper has none.
    pub moved: Vec<crate::teltak::moves::Moved>,
    /// What of its inside the sun can light, its least corner and its greatest; none: as the jumper's is (`told::placed::lightable`).
    pub lightable: Option<[V3; 2]>,
    pub centre: V3,
    pub radius: f64,
    /// The box round it all, in its own frame: its ramp up or down, its pods and weapons in or out, its least corner and its greatest.
    pub holds: [V3; 2],
}
/// A place on the windshield's pane, its inner face, by its outline's own reckoning (across, and up the face from its lip, m), in the model's frame.
pub fn on_glass(x: f64, v: f64) -> V3 {
    face_surface(&SHAPE).at(x, v, -SUNK - PANE)
}
/// Where the windshield is, for the light it lets in: the nose's plane's foot (the lip's middle), the way up it (today's `WINDSHIELD`).
pub fn windshield_at() -> (V3, V3) {
    ([0.0, SHAPE.lip, SHAPE.long / 2.0], super::mesh::unit([0.0, SHAPE.tall - SHAPE.lip, -SHAPE.nose_run]))
}

/// The puddle jumper (today's `makeJumper`), of a shape (`SHAPE`), at a level of detail (0 all of it, for close up, the coarser ones for further away).
pub fn make_jumper(s: &Shape, level: Level) -> Jumper {
    let (solid, door, pane) = (Mesh::new(level), Mesh::new(level), Mesh::new(level));
    let hull = Hull::new(s);
    let stops = hull.stops();
    let half = section(s, STEPS[level], &stops, &[CHEEK_TIP]);
    // Round the whole section: its port half, then its starboard half back down.
    let back = half[1..half.len() - 1].iter().rev().map(|c| Round { p: [-c.p[0], c.p[1]], n: [-c.n[0], c.n[1]], s: c.s });
    let ring: Vec<Round> = half.iter().copied().chain(back).collect();
    tube::tube(&solid, &hull, &ring);
    let flank = flank_of(s, &half);
    tube::skirt(&solid, &hull, &flank);
    face::face(&solid, &pane, &hull, &flank);
    belly::belly(&solid, &hull, &flank);
    sides::sides(&solid, &hull, &flank);
    rear::rear(&solid, &door, &hull, &ring.iter().map(|c| c.p).collect::<Vec<_>>(), &flank);
    for to in [solid.clone(), mirrored(&solid)] {
        bay(&to.folded(mat::IN_POD), s, &flank);
        weapon_bay(&to.folded(mat::IN_BAY), s, &flank);
    }
    let leaves = [Mesh::new(level), Mesh::new(level)];
    // (Its inside's outline from the finest section whatever the level: a few broad faces, the window cut in the one, which a coarser one could close.)
    let rooms = Rooms { fore: Mesh::new(level), aft: Mesh::new(level) };
    let finest = if level > 0 { section(s, STEPS[0], &stops, &[CHEEK_TIP]) } else { half };
    cabin(&rooms, s, &finest, &glass(), Some(&leaves));
    let mut j = Jumper {
        outside: solid.data(),
        fore: rooms.fore.data(),
        aft: rooms.aft.data(),
        lo: [0.0; 3],
        hi: [0.0; 3],
        window: Window { n: hull.e.face_out, d: 0.0 },
        ramp: door.data(),
        pods: pods(s, &flank, level),
        weapons: weapons(s, &flank, &plates::face_out(), level),
        leaves: leaves.iter().zip([1.0, -1.0]).map(|(m, side)| Leaf { side, data: m.data() }).collect(),
        glass: pane.data(),
        moved: Vec::new(),
        lightable: None,
        centre: [0.0; 3],
        radius: 0.0,
        holds: [[0.0; 3]; 2],
    };
    held(&mut j);
    j
}
fn corners(data: &[f32]) -> impl Iterator<Item = V3> + '_ {
    data.chunks_exact(STRIDE).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])])
}
/// The least and the greatest of some places, each way.
pub(crate) fn span(of: impl Iterator<Item = V3>) -> (V3, V3) {
    of.fold(([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]), |(lo, hi), p| (std::array::from_fn(|k| least([lo[k], p[k]])), std::array::from_fn(|k| most([hi[k], p[k]]))))
}
/// What holds it: a sphere round it all, its ramp shut or on its way down, to level with the ground it stands on, its pods in or on their way out;
/// what holds its hull; its windshield's plane, through the innermost of its panes, a centimetre further in.
fn held(j: &mut Jumper) {
    let down = ramp_down(TRAY.deep);
    let mut all: Vec<V3> = corners(&j.outside).chain(corners(&j.fore)).chain(corners(&j.aft)).map(|p| ramp_at(p, 0.0)).collect();
    all.extend(corners(&weapons_at(&j.weapons, 1.0)).map(|p| ramp_at(p, 0.0)));
    let ways = Ways::new();
    for k in [0.0, 0.25, 0.5, 0.75, 1.0] {
        all.extend(corners(&j.ramp).map(|p| ramp_at(p, down * k)));
        all.extend(corners(&pods_at(&j.pods, &ways, k)).map(|p| ramp_at(p, 0.0)));
    }
    let (lo, hi) = span(all.iter().copied());
    j.holds = [lo, hi];
    j.centre = mul(add(lo, hi), 0.5);
    j.radius = all.iter().fold(0.0, |r, p| most([r, length(sub(*p, j.centre))]));
    (j.lo, j.hi) = span(corners(&j.outside));
    j.window.d = dot(on_glass(0.0, 0.0), j.window.n) - 0.01;
}

/// Which of its rooms are drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Seen {
    pub fore: bool,
    pub aft: bool,
}
pub const ALL: Seen = Seen { fore: true, aft: true };
pub const NONE: Seen = Seen { fore: false, aft: false };
/// What of its inside can be seen from a place (in its own frame, its floor at 0): all of it from in what holds its hull, or through its ramp,
/// down; from outside, through its windshield, what is before the door between its rooms, and what is behind if that is open; nothing else.
pub fn seen(ship: &Jumper, at: V3, turn: f64, door: f64) -> Seen {
    let within = (0..3).all(|k| at[k] > ship.lo[k] - 0.05 && at[k] < ship.hi[k] + 0.05);
    if within || turn > 0.0 {
        return ALL;
    }
    let n = ship.window.n;
    let through = at[0] * n[0] + at[1] * n[1] + at[2] * n[2] > ship.window.d;
    Seen { fore: through, aft: through && door > 0.0 }
}

/// A part somewhere else: its triangles with each corner's place, and the way it faces, put there.
fn moved(data: &[f32], at: impl Fn(V3) -> V3, way: impl Fn(V3) -> V3) -> Vec<f32> {
    let mut out = data.to_vec();
    for c in out.chunks_exact_mut(STRIDE) {
        let (p, n) = (at([f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]), way([f64::from(c[3]), f64::from(c[4]), f64::from(c[5])]));
        for k in 0..3 {
            (c[k], c[3 + k]) = (p[k] as f32, n[k] as f32);
        }
    }
    out
}
/// Where one of its pods' parts is, so much of the way out (`places`: the port pod's, `Ways::places`).
pub fn pod_at(pod: &Pod, places: &[Place; PARTS]) -> Place {
    let place = places[pod.part as usize];
    if pod.side > 0.0 { place } else { across(&place) }
}
/// Its pods' parts in one, so much of the way out.
fn pods_at(parts: &[Pod], ways: &Ways, out: f64) -> Vec<f32> {
    let places = ways.places(out);
    parts.iter().flat_map(|pod| moved(&pod.data, |p| put(&pod_at(pod, &places), p), |n| facing(&pod_at(pod, &places), n))).collect()
}
/// Its weapon bays' moving parts in one, so much of the way out.
fn weapons_at(parts: &[WeaponPart], out: f64) -> Vec<f32> {
    parts.iter().flat_map(|w| moved(&w.data, |p| add(p, weapon_moved(w.part, w.side, out)), |n| n)).collect()
}
/// Some of its parts in one (today's `inOne` of a ship with only these): what never moves, a ramp turned down so far (radians), pods' parts so
/// much of the way out, weapon bays' so much of the way out, leaves of the door so far open.
pub struct Parts<'a> {
    pub solid: &'a [&'a [f32]],
    pub ramp: &'a [f32],
    pub pods: &'a [Pod],
    pub weapons: &'a [WeaponPart],
    pub leaves: &'a [Leaf],
}
pub fn parts_in_one(of: &Parts, turn: f64, out: f64, door: f64, armed: f64) -> Vec<f32> {
    let [high, far] = hinge();
    let mut all = of.solid.concat();
    if turn == 0.0 {
        all.extend(of.ramp);
    } else {
        all.extend(moved(of.ramp, |p| ramp_at(p, turn), |n| sub(ramp_at([n[0], high + n[1], far + n[2]], turn), [0.0, high, far])));
    }
    all.extend(pods_at(of.pods, &Ways::new(), out));
    all.extend(weapons_at(of.weapons, armed));
    for leaf in of.leaves {
        all.extend(moved(&leaf.data, |p| add(p, leaf_at(leaf.side, door)), |n| n));
    }
    all
}
/// Its hull, its cabin, its ramp, its pods, its weapon bays and its door in one, the ramp turned down so far (radians), the pods so much of the
/// way out, the door between its rooms so far open, the weapon bays so much of the way out (today's `inOne`).
pub fn in_one(j: &Jumper, turn: f64, out: f64, door: f64, armed: f64) -> Vec<f32> {
    let of = Parts { solid: &[&j.outside, &j.fore, &j.aft], ramp: &j.ramp, pods: &j.pods, weapons: &j.weapons, leaves: &j.leaves };
    parts_in_one(&of, turn, out, door, armed)
}
