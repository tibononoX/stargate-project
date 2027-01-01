//! The garments' own files (`man.pack`, `woman.pack` here), each garment of one cut in one of them: as they sit on the body they were cut on, each corner held by three corners of that body.
//! Written by `tools/garments.mjs` (`cut.rs` makes them), read here. A file: how long its head is, its head (JSON), then its tables, one after the other.
use serde::{Deserialize, Serialize};

use super::super::math::V3;
use super::super::model::corners::Corner;
use super::super::model::{Extra, ModelNode, Part, SpringLook};
use super::super::skeleton::{bone_name, bone_of};
use super::stood::Legs;

/// A corner of a garment: where it is and how it looks (`Corner`, its joints by their number in `Cut::joints`); the three corners of the body that hold it and how much each; the stiff piece it is of
/// (0: of none, it is cloth).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stitch {
    pub corner: Corner,
    pub on: [usize; 3],
    pub by: [f64; 3],
    pub piece: usize,
}
/// Every garment of one cut.
#[derive(Clone, Debug, PartialEq)]
pub struct Cut {
    pub legs: Legs,
    pub joints: Vec<ModelNode>,
    pub parts: Vec<Part>,
    pub corners: Vec<Stitch>,
    pub triangles: Vec<u16>,
}
#[derive(Serialize, Deserialize)]
struct Joint {
    name: String,
    parent: Option<usize>,
    at: V3,
    half: Option<String>,
    twist: Option<(String, f64)>,
    spring: Option<([f64; 4], V3)>,
}
/// A table: how many numbers a row, how many bytes each, whether they number corners (what packs them reads this too).
#[derive(Serialize, Deserialize)]
struct Table(usize, usize, bool);
#[derive(Serialize, Deserialize)]
struct Head {
    legs: Legs,
    joints: Vec<Joint>,
    parts: Vec<(String, usize)>,
    corners: usize,
    tables: Vec<Table>,
}
/// Places are kept in tenths of a millimetre.
const PLACE: f64 = 1e-4;
/// At; ways out; colours, their edge, how dark, how it shines; joints; shares; the body's corners; how much the second and the third hold; the stiff piece; its place on the picture (a file with none before the clothes had one).
const TABLES: [(usize, usize); 9] = [(3, 2), (3, 1), (9, 1), (4, 1), (4, 1), (3, 2), (2, 1), (1, 1), (2, 2)];
const SHORT: &str = "a garment's file is cut short";

impl Cut {
    pub fn file(&self) -> Result<Vec<u8>, String> {
        let joint = |n: &ModelNode| {
            let mut to = Joint { name: n.name.clone(), parent: n.parent, at: n.at, half: None, twist: None, spring: None };
            match n.extra {
                Some(Extra::Half(b)) => to.half = Some(bone_name(b)),
                Some(Extra::Twist { bone, share }) => to.twist = Some((bone_name(bone), share)),
                Some(Extra::Spring(s)) => to.spring = Some(([s.stiff, s.slow, s.most, s.weight], s.end)),
                _ => {}
            }
            to
        };
        let tables = TABLES.iter().map(|t| Table(t.0, t.1, false)).chain([Table(1, 2, true)]).collect();
        let head = Head { legs: self.legs.clone(), joints: self.joints.iter().map(joint).collect(), parts: self.parts.iter().map(|p| (p.name.clone(), p.count)).collect(), corners: self.corners.len(), tables };
        let mut json = serde_json::to_vec(&head).map_err(|e| e.to_string())?;
        json.resize(json.len().next_multiple_of(4), b' ');
        let mut out = (json.len() as u32).to_le_bytes().to_vec();
        out.extend(json);
        let byte = |v: f64| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
        let each = |out: &mut Vec<u8>, of: &dyn Fn(&Stitch, &mut Vec<u8>)| self.corners.iter().for_each(|c| of(c, out));
        each(&mut out, &|c, out| c.corner[..3].iter().for_each(|v| out.extend(((v / PLACE).round() as i16).to_le_bytes())));
        each(&mut out, &|c, out| out.extend(c.corner[3..6].iter().map(|v| (v.clamp(-1.0, 1.0) * 127.0).round() as i8 as u8)));
        each(&mut out, &|c, out| out.extend(c.corner[6..15].iter().map(|v| byte(*v))));
        each(&mut out, &|c, out| out.extend(c.corner[15..19].iter().map(|v| *v as u8)));
        each(&mut out, &|c, out| out.extend(c.corner[19..23].iter().map(|v| byte(*v))));
        each(&mut out, &|c, out| c.on.iter().for_each(|i| out.extend((*i as u16).to_le_bytes())));
        each(&mut out, &|c, out| out.extend(c.by[1..].iter().map(|v| byte(*v))));
        each(&mut out, &|c, out| out.push(c.piece as u8));
        each(&mut out, &|c, out| c.corner[23..].iter().for_each(|v| out.extend(((v.clamp(0.0, 1.0) * 65535.0).round() as u16).to_le_bytes())));
        self.triangles.iter().for_each(|t| out.extend(t.to_le_bytes()));
        Ok(out)
    }
    /// A file as it was before it was packed, read.
    pub fn read(file: &[u8]) -> Result<Cut, String> {
        let long = u32::from_le_bytes(file.get(..4).and_then(|b| b.try_into().ok()).ok_or(SHORT)?) as usize;
        let head: Head = serde_json::from_slice(file.get(4..4 + long).ok_or(SHORT)?).map_err(|e| format!("a garment's file: {e}"))?;
        let bone = |n: &str| bone_of(n).ok_or_else(|| format!("{n} is no bone"));
        let joint = |j: Joint| {
            let extra = match (&j.half, &j.twist, j.spring) {
                (Some(b), ..) => Some(Extra::Half(bone(b)?)),
                (_, Some((b, share)), _) => Some(Extra::Twist { bone: bone(b)?, share: *share }),
                (.., Some(([stiff, slow, most, weight], end))) => Some(Extra::Spring(SpringLook { stiff, slow, most, weight, end })),
                _ => None,
            };
            Ok::<_, String>(ModelNode { by: if extra.is_some() { None } else { bone_of(&j.name) }, name: j.name, parent: j.parent, at: j.at, extra })
        };
        let joints = head.joints.into_iter().map(joint).collect::<Result<Vec<_>, _>>()?;
        let n = head.corners;
        let mut from = 4 + long;
        let pictured = head.tables.len() > TABLES.len();
        let at = TABLES.map(|(width, bytes)| {
            let here = from;
            from += if (width, bytes) == (2, 2) && !pictured { 0 } else { n * width * bytes };
            here
        });
        let count = head.parts.iter().map(|p| p.1).sum::<usize>();
        if file.len() != from + 2 * count {
            return Err(SHORT.into());
        }
        let u16_at = |o: usize| u16::from_le_bytes([file[o], file[o + 1]]);
        let part = |o: usize| f64::from(file[o]) / 255.0;
        let corners = (0..n)
            .map(|i| {
                let mut c: Corner = [0.0; 25];
                (0..3).for_each(|k| c[k] = f64::from(u16_at(at[0] + 6 * i + 2 * k) as i16) * PLACE);
                (0..3).for_each(|k| c[3 + k] = f64::from(file[at[1] + 3 * i + k] as i8) / 127.0);
                (0..9).for_each(|k| c[6 + k] = part(at[2] + 9 * i + k));
                (0..4).for_each(|k| (c[15 + k], c[19 + k]) = (file[at[3] + 4 * i + k].into(), part(at[4] + 4 * i + k)));
                if pictured {
                    (0..2).for_each(|k| c[23 + k] = f64::from(u16_at(at[8] + 4 * i + 2 * k)) / 65535.0);
                }
                let [b, d] = [part(at[6] + 2 * i), part(at[6] + 2 * i + 1)];
                Stitch { corner: c, on: [0, 1, 2].map(|k| u16_at(at[5] + 6 * i + 2 * k).into()), by: [1.0 - b - d, b, d], piece: file[at[7] + i].into() }
            })
            .collect::<Vec<_>>();
        let triangles: Vec<u16> = (0..count).map(|i| u16_at(from + 2 * i)).collect();
        if triangles.iter().any(|t| usize::from(*t) >= n) || corners.iter().any(|c| c.corner[15..19].iter().any(|j| *j as usize >= joints.len())) {
            return Err("a garment's file: a corner or a joint that is not there".into());
        }
        let mut from = 0;
        let parts = head.parts.into_iter().map(|(name, count)| {
            from += count;
            Part { name, from: from - count, count }
        });
        Ok(Cut { legs: head.legs, joints, parts: parts.collect(), corners, triangles })
    }
}
