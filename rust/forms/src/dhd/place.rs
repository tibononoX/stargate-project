//! The DHD standing in front of the gate (today's `dhd/place.ts`): where, in the ground's metres (x to the right from the gate's middle, y up, z
//! towards the viewer), how it is seen there, what keeps clear of it, what the characters bump into and are hidden by. With it the line round its
//! head (today's `dhd/view.ts` `HEAD_OUTLINE`).
use std::f64::consts::PI;

use base::sums::{cos, length, sin};
use serde::Serialize;

use super::layout::{DhdKey, HEAD, OVAL_DISH, on_oval};
use super::mesh::{ARM_END, DHD_CORNER, LEAN, PART, STANDS, dhd_mesh, feet_at, rim_at, upright};
use super::pose::{Pose, Rect, pose_from, posed};
use super::{V3, least, most};

/// To the left of the steps and in front of them, past the wormhole's vortex; `turn`: how far it looks aside from the viewer, radians.
const SPOT: [f64; 3] = [-2.8, 5.0, 0.22];
/// Half its width with a little room, m; never nearer the way to the gate than this.
const HALF: f64 = 0.8;
const NEAREST: f64 = 1.1;
/// The menu's buttons down the side of the window, px.
const MENU: f64 = 40.0;

/// The 2D game's eye (today's `character/ground.ts` `Eye`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Eye {
    pub cx: f64,
    pub horizon: f64,
    pub focal: f64,
    pub eye: f64,
    pub distance: f64,
}
fn scale_at(eye: &Eye, z: f64) -> f64 {
    eye.focal / (eye.distance - z)
}

/// Where it stands; `y` the ground's height there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DhdPlace {
    pub x: f64,
    pub y: f64,
    pub z: f64,
    pub turn: f64,
}

pub fn dhd_place(eye: &Eye, earth: impl Fn(f64, f64) -> f64) -> DhdPlace {
    let [spot_x, spot_z, turn] = SPOT;
    let x = -least(-spot_x, most(NEAREST, (eye.cx - MENU) / scale_at(eye, spot_z) - HALF));
    DhdPlace { x, y: earth(x, spot_z), z: spot_z, turn }
}

/// A way in the world, in the head's frame.
pub fn to_head(turn: f64, [x, y, z]: V3) -> V3 {
    let (c, s) = (cos(turn), sin(turn));
    upright([x * c - z * s, y, x * s + z * c])
}

/// A place of the DHD's in the world.
pub fn to_world(place: &DhdPlace, [hx, hy, hz]: V3) -> V3 {
    let up = hy * cos(LEAN) - hz * sin(LEAN);
    let out = hy * sin(LEAN) + hz * cos(LEAN);
    let (c, s) = (cos(place.turn), sin(place.turn));
    [place.x + hx * c + out * s, place.y + STANDS + up, place.z - hx * s + out * c]
}

/// How the scene's eye sees it there.
pub fn standing_pose(eye: &Eye, place: &DhdPlace) -> Pose {
    let way = |v: V3| to_head(place.turn, v);
    let from = way([-place.x, eye.eye - place.y - STANDS, eye.distance - place.z]);
    pose_from(from, way([1.0, 0.0, 0.0]), way([0.0, 1.0, 0.0]), way([0.0, 0.0, -1.0]), eye.cx, eye.horizon, eye.focal)
}

/// The line round the head: the rim's outline and the arms', from one arm's end to the other's; the dish's edge between them; the dome's top.
pub fn head_outline() -> Vec<V3> {
    let mut all = Vec::new();
    for i in 0..61 {
        let r = rim_at((PI - ARM_END) * (f64::from(i) / 30.0 - 1.0));
        let out = 1.0 + r.across / length([r.x, r.z]);
        all.extend([0.6, -0.6].map(|v| [r.x * out, r.y + v * r.up, r.z * out]));
    }
    all.extend((0..13).map(|i| {
        let [x, z] = on_oval(OVAL_DISH, PI - 0.6 + f64::from(i) / 10.0);
        [x, 0.0, z * 1.03]
    }));
    all.push([0.0, HEAD.inner.y0 + 0.09, 0.0]);
    all
}
/// What it takes of the screen: its head's line, its feet's.
pub fn standing_outline() -> Vec<V3> {
    let mut all = head_outline();
    all.extend((0..12).map(|i| feet_at((f64::from(i) / 12.0) * 2.0 * PI)));
    all
}

/// What keeps clear of it, px: nothing grows or lies from behind its feet (`foot`) to where one stands at it (`bottom`), and nothing nearer than its
/// feet rises before it (`shape`, what is seen of it).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct DhdClear {
    pub x0: f64,
    pub x1: f64,
    pub foot: f64,
    pub bottom: f64,
    pub shape: Rect,
}

pub fn dhd_clear(eye: &Eye, place: &DhdPlace) -> DhdClear {
    let pose = standing_pose(eye, place);
    let (mut x0, mut x1, mut y0, mut y1) = (f64::INFINITY, f64::NEG_INFINITY, f64::INFINITY, f64::NEG_INFINITY);
    for p in standing_outline() {
        let [x, y] = posed(&pose, p);
        (x0, x1, y0, y1) = (least(x0, x), most(x1, x), least(y0, y), most(y1, y));
    }
    let ground = |z: f64| eye.horizon + (eye.eye - place.y) * scale_at(eye, z);
    DhdClear { x0, x1, foot: ground(place.z - 0.5), bottom: ground(place.z + 1.2), shape: Rect { x: x0, y: y0, w: x1 - x0, h: y1 - y0 } }
}

/// What someone bumps into (nobody gets up on it): x from and to, z from and to, its top at either end.
pub fn dhd_block(place: &DhdPlace) -> [f64; 6] {
    [place.x - 0.6, place.x + 0.6, place.z - 0.45, place.z + 0.5, 9.0, 9.0]
}

/// What can stand in front of someone, and take their shade: its corners (x, y, z, how much shade each takes).
#[derive(Clone, Debug, PartialEq)]
pub struct Cover {
    pub corners: Vec<f32>,
    pub triangles: Vec<u16>,
}
/// What of it hides someone behind it, and takes their shadow.
pub fn dhd_cover(place: &DhdPlace, keys: &[DhdKey]) -> Result<Cover, String> {
    let mesh = dhd_mesh(keys)?;
    let mut corners = Vec::with_capacity(mesh.corners.len() / DHD_CORNER * 4);
    for c in mesh.corners.chunks_exact(DHD_CORNER) {
        let part = f64::from(c[6]);
        let at = to_world(place, [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]);
        let shade = if part == PART.leg || part == PART.core || part == PART.under { 0.2 } else { 1.0 };
        corners.extend([at[0], at[1], at[2], shade].map(|v| v as f32));
    }
    Ok(Cover { corners, triangles: mesh.triangles[..mesh.solid].to_vec() })
}

/// Whether someone there (x, y, z) can use it: within reach, on any side.
pub fn at_dhd(place: &DhdPlace, p: V3) -> bool {
    p[1] < 0.6 && length([p[0] - place.x, (p[2] - place.z) * 1.1]) < 1.35
}
