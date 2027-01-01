//! A model's corners (today's `modelOf`, its meshes): where its joints are, what binds them undone; then as the card is handed them.
use super::{Part, Place, Round};
use crate::person::glb::{Glb, Primitive, numbers};
use crate::person::math::{V3, add, least, most, scale, turn, unit};
use base::sums::{length, power, round};

/// How a number of a corner is held on the card.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// A 32-bit number.
    Float,
    /// A whole one of 8 bits with a sign, a share from -1 to 1 (normalized).
    ByteShare,
    /// A whole one of 8 bits, a share from 0 to 1 (normalized).
    UnsignedShare,
    /// A whole one of 16 bits, a share from 0 to 1 (normalized).
    WideShare,
    /// A whole one of 8 bits, as it is (an integer attribute: today's `vertexAttribIPointer`).
    UnsignedWhole,
}
/// One of the buffer's attributes: its name in the programs, its location, how many numbers, of what kind, where in a corner's bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Buffer {
    pub name: &'static str,
    pub location: u32,
    pub count: u32,
    pub kind: Kind,
    pub offset: usize,
}
/// A corner's bytes: place (3 floats), way out, colour, second colour and edge, looks, joints, their shares (today's `bodyOn`), where it is on the picture of what is worn.
pub const STRIDE: usize = 40;
pub const BUFFER: [Buffer; 8] = [
    Buffer { name: "a_at", location: 0, count: 3, kind: Kind::Float, offset: 0 },
    Buffer { name: "a_out", location: 1, count: 3, kind: Kind::ByteShare, offset: 12 },
    Buffer { name: "a_color", location: 2, count: 3, kind: Kind::UnsignedShare, offset: 16 },
    Buffer { name: "a_paint", location: 3, count: 4, kind: Kind::UnsignedShare, offset: 20 },
    Buffer { name: "a_look", location: 4, count: 2, kind: Kind::UnsignedShare, offset: 24 },
    Buffer { name: "a_joints", location: 5, count: 4, kind: Kind::UnsignedWhole, offset: 28 },
    Buffer { name: "a_shares", location: 6, count: 4, kind: Kind::UnsignedShare, offset: 32 },
    Buffer { name: "a_on", location: 7, count: 2, kind: Kind::WideShare, offset: 36 },
];

/// A corner's numbers: place, way out, colour, second colour and its edge, crease and shine, joints, their shares, its place on the picture of what is worn (`worn::Picture`; 0, 0: on none).
pub type Corner = [f64; 25];

/// What binds a mesh's corners to its joints, to undo.
pub(super) struct Bound<'a> {
    pub binds: Option<&'a [f32]>,
    pub joints: &'a [usize],
    pub places: &'a [Place],
}
impl Bound<'_> {
    /// A corner's place (or a way, `way`) where its joint is.
    fn of(&self, p: V3, joint: usize, way: bool) -> Option<V3> {
        let Some(binds) = self.binds else { return Some(p) };
        let m = binds.get(joint * 16..joint * 16 + 16)?;
        let at = |r: usize| f64::from(m[r]) * p[0] + f64::from(m[4 + r]) * p[1] + f64::from(m[8 + r]) * p[2] + if way { 0.0 } else { f64::from(m[12 + r]) };
        let j = self.places.get(*self.joints.get(joint)?)?;
        let local = [at(0), at(1), at(2)];
        Some(if way { turn(j.turn, local) } else { add(j.at, turn(j.turn, scale(local, j.grow))) })
    }
}

pub(super) struct Gathered {
    pub corners: Vec<Corner>,
    pub triangles: Vec<u32>,
    pub parts: Vec<Part>,
}
/// A primitive's own corners, read.
fn corners_of(glb: &Glb, p: &Primitive, bound: &Bound, out: &mut Vec<Corner>) -> Result<(), String> {
    let a = &p.attributes;
    let read = |name: &str| a.get(name).map(|at| numbers(glb, *at)).transpose();
    let [at, joints, shares] = ["POSITION", "JOINTS_0", "WEIGHTS_0"].map(|n| read(n).map(Option::unwrap_or_default));
    let (at, joints, shares) = (at?, joints?, shares?);
    let (ways, color, paint, look) = (read("NORMAL")?, read("COLOR_0")?, read("_PAINT")?, read("_LOOK")?);
    let count = at.len() / 3;
    let wide = color.as_ref().map_or(0, |c| c.len() / count.max(1));
    let material = p.material.and_then(|m| glb.json.materials.get(m)).and_then(|m| m.pbr.as_ref());
    if material.is_some_and(|m| m.texture.is_some()) {
        return Err("This model has textures: they are not read".into());
    }
    let factor = material.and_then(|m| m.factor.clone()).unwrap_or_else(|| vec![1.0; 3]);
    // (glTF's plain colours are in linear light; the game's own files, with their paint, hold the screen's.)
    let screen = |v: f64| if paint.is_some() { v } else if v <= 0.0031308 { v * 12.92 } else { 1.055 * power(v, 1.0 / 2.4) - 0.055 };
    let short = "glTF: a mesh's numbers cut short";
    let f = |list: &[f32], i: usize| list.get(i).map(|v| f64::from(*v)).ok_or(short);
    for c in 0..count {
        let mut corner: Corner = [0.0; 25];
        for k in 0..4 {
            corner[15 + k] = f(&joints, c * 4 + k)?;
            corner[19 + k] = f(&shares, c * 4 + k)?;
        }
        let heaviest = corner[19..23].iter().fold(f64::NEG_INFINITY, |m, w| most(m, *w));
        let joint = corner[15 + corner[19..23].iter().position(|w| *w == heaviest).ok_or(short)?] as usize;
        let place = bound.of([f(&at, c * 3)?, f(&at, c * 3 + 1)?, f(&at, c * 3 + 2)?], joint, false).ok_or(short)?;
        let way = match &ways {
            Some(w) => [f(w, c * 3)?, f(w, c * 3 + 1)?, f(w, c * 3 + 2)?],
            None => [0.0, 0.0, 1.0],
        };
        let way = unit(bound.of(way, joint, true).ok_or(short)?);
        corner[..3].copy_from_slice(&place);
        corner[3..6].copy_from_slice(&way);
        for k in 0..3 {
            let own = match &color {
                Some(c_) => f(c_, c * wide + k)?,
                None => 1.0,
            };
            corner[6 + k] = screen(own * factor.get(k).copied().ok_or(short)?);
        }
        for k in 0..4 {
            corner[9 + k] = match &paint {
                Some(p) => f(p, c * 4 + k)?,
                None if k < 3 => corner[6 + k],
                None => 1.0,
            };
        }
        corner[13] = look.as_ref().and_then(|l| l.get(c * 4)).map_or(0.0, |v| f64::from(*v));
        corner[14] = look.as_ref().and_then(|l| l.get(c * 4 + 1)).map_or_else(|| material.map_or(0.0, |m| 0.2 * (1.0 - m.roughness.unwrap_or(1.0))), |v| f64::from(*v));
        out.push(corner);
    }
    Ok(())
}
/// Every mesh bound to the skin: its corners (those of the same attributes once), its triangles, its parts.
pub(super) fn gathered(glb: &Glb, skin: Option<usize>, bound: &Bound) -> Result<Gathered, String> {
    let mut out = Gathered { corners: Vec::new(), triangles: Vec::new(), parts: Vec::new() };
    let mut shared: Vec<(String, usize)> = Vec::new();
    for node in glb.json.nodes.iter().filter(|n| n.mesh.is_some() && n.skin == skin) {
        let m = node.mesh.and_then(|m| glb.json.meshes.get(m)).ok_or("glTF: a mesh that is not there")?;
        for (i, p) in m.primitives.iter().enumerate() {
            let a = &p.attributes;
            if p.mode.unwrap_or(4) != 4 || !["POSITION", "JOINTS_0", "WEIGHTS_0"].iter().all(|n| a.contains_key(*n)) {
                continue;
            }
            let key = format!("{a:?}{:?}", p.material);
            let first = match shared.iter().find(|(k, _)| *k == key) {
                Some((_, first)) => *first,
                None => {
                    let first = out.corners.len();
                    shared.push((key, first));
                    corners_of(glb, p, bound, &mut out.corners)?;
                    first
                }
            };
            let order: Vec<u32> = match p.indices {
                None => (0..(out.corners.len() - first) as u32).collect(),
                Some(at) => numbers(glb, at)?.iter().map(|t| *t as u32).collect(),
            };
            let name = p.extras.as_ref().and_then(|e| e.get("part")).map(|part| part.as_str().map_or_else(|| part.to_string(), str::to_string));
            out.parts.push(Part { name: name.or(m.name.clone()).unwrap_or_else(|| format!("part {i}")), from: out.triangles.len(), count: order.len() });
            out.triangles.extend(order.iter().map(|t| t + first as u32));
        }
    }
    Ok(out)
}

/// The corners as the card holds them, `STRIDE` bytes each.
pub(in crate::person) fn packed(corners: &[Corner]) -> Vec<u8> {
    let byte = |x: f64| round(least(1.0, most(0.0, x)) * 255.0) as u8;
    let mut out = vec![0u8; corners.len() * STRIDE];
    for (c, to) in corners.iter().zip(out.chunks_exact_mut(STRIDE)) {
        for k in 0..3 {
            to[k * 4..k * 4 + 4].copy_from_slice(&(c[k] as f32).to_le_bytes());
            to[12 + k] = (round(least(1.0, most(-1.0, c[3 + k])) * 127.0) as i8) as u8;
            to[16 + k] = byte(c[6 + k]);
        }
        for k in 0..4 {
            to[20 + k] = byte(c[9 + k]);
            to[28 + k] = c[15 + k] as u8;
            to[32 + k] = byte(c[19 + k]);
        }
        for k in 0..2 {
            to[24 + k] = byte(c[13 + k]);
            to[36 + 2 * k..38 + 2 * k].copy_from_slice(&(round(least(1.0, most(0.0, c[23 + k])) * 65535.0) as u16).to_le_bytes());
        }
        // (Its shares make a whole one, the first taking what the rounding leaves: a 255th short, a corner far from the middle is drawn millimetres off.)
        let rest = to[33..36].iter().map(|b| i32::from(*b)).sum::<i32>();
        to[32] = (255 - rest).clamp(0, 255) as u8;
    }
    out
}
/// Such corners read back.
pub(in crate::person) fn read_back(bytes: &[u8]) -> Vec<Corner> {
    let corner = |b: &[u8; STRIDE]| {
        let mut c: Corner = [0.0; 25];
        for k in 0..3 {
            c[k] = f64::from(f32::from_le_bytes([b[k * 4], b[k * 4 + 1], b[k * 4 + 2], b[k * 4 + 3]]));
            c[3 + k] = f64::from(b[12 + k] as i8) / 127.0;
            c[6 + k] = f64::from(b[16 + k]) / 255.0;
        }
        for k in 0..4 {
            c[9 + k] = f64::from(b[20 + k]) / 255.0;
            c[15 + k] = f64::from(b[28 + k]);
            c[19 + k] = f64::from(b[32 + k]) / 255.0;
        }
        (c[13], c[14]) = (f64::from(b[24]) / 255.0, f64::from(b[25]) / 255.0);
        (c[23], c[24]) = (f64::from(u16::from_le_bytes([b[36], b[37]])) / 65535.0, f64::from(u16::from_le_bytes([b[38], b[39]])) / 65535.0);
        c
    };
    bytes.as_chunks::<STRIDE>().0.iter().map(corner).collect()
}
/// A ball round what each joint carries (more than a quarter of).
pub(in crate::person) fn rounds_of(corners: &[Corner], nodes: usize) -> Vec<Round> {
    (0..nodes)
        .filter_map(|node| {
            let held: Vec<&Corner> = corners.iter().filter(|c| (0..4).any(|k| c[15 + k] == node as f64 && c[19 + k] > 0.25)).collect();
            let first = held.first()?;
            let at: V3 = std::array::from_fn(|k| {
                let (lo, hi) = held.iter().fold((first[k], first[k]), |(lo, hi), c| (least(lo, c[k]), most(hi, c[k])));
                (lo + hi) / 2.0
            });
            let r = held.iter().fold(0.0, |r, c| most(r, length([c[0] - at[0], c[1] - at[1], c[2] - at[2]])));
            Some(Round { node, at, r })
        })
        .collect()
}
