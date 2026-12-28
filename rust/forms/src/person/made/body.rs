//! The pack a person is made of (`body.pack`, as `tools/body.mjs` lays it): its head (JSON), then its tables, one after the other.
use serde::Deserialize;

use super::{KINDS, Kind};
use crate::person::math::V3;
use crate::person::model::Extra;
use crate::person::pack::unpacked;
use crate::person::skeleton::bone_of;

static PACK: &[u8] = include_bytes!("body.pack");

#[derive(Deserialize)]
struct Told {
    name: String,
    parent: Option<String>,
    cubes: Vec<Vec<usize>>,
    twist: Option<String>,
    bends: Option<String>,
    #[serde(default)]
    share: f64,
}
#[derive(Deserialize)]
pub(super) struct Drawn {
    pub name: String,
    pub from: usize,
    pub count: usize,
}
#[derive(Deserialize)]
struct Head {
    units: f64,
    joints: Vec<Told>,
    parts: Vec<Drawn>,
    shapes: Vec<String>,
    points: usize,
    corners: usize,
}
/// A joint of ours: the points it is in the middle of.
pub(super) struct Joint {
    pub name: String,
    pub parent: Option<usize>,
    pub cubes: Vec<Vec<usize>>,
    pub extra: Option<Extra>,
}
/// A corner of what is drawn: the two points it lies between and how far from the first; how far out of them, m; what it is of, what is past its edge, and how far inside that edge it is (0 to 1,
/// the edge at a half) or, of a shoe, how much of it is the sole; of the shirt, how much of it hangs; how red he is there, how much beard grows, how shut in it is (0 to 1).
pub(super) struct Drawing {
    pub a: usize,
    pub b: usize,
    pub share: f64,
    pub out: f64,
    pub of: Kind,
    pub past: Kind,
    pub edge: f64,
    pub red: f64,
    pub beard: f64,
    pub dark: f64,
}
pub(super) struct Body {
    pub joints: Vec<Joint>,
    pub parts: Vec<Drawn>,
    pub shapes: Vec<String>,
    pub corners: Vec<Drawing>,
    pub triangles: Vec<u16>,
    file: Vec<u8>,
    /// Where its points begin, where their joints, their shares, where the shapes; how many points; how many of its units a metre holds.
    at: [usize; 4],
    points: usize,
    metre: f64,
}
const SHORT: &str = "the body's pack is cut short";

impl Body {
    pub fn read() -> Result<Body, String> {
        let file = unpacked(PACK).ok_or("the body's pack cannot be opened")?;
        let long = u32::from_le_bytes(file.get(..4).and_then(|b| b.try_into().ok()).ok_or(SHORT)?) as usize;
        let head: Head = serde_json::from_slice(file.get(4..4 + long).ok_or(SHORT)?).map_err(|e| format!("the body's pack: {e}"))?;
        let bone = |n: &str| bone_of(n).ok_or_else(|| format!("{n} is no bone"));
        let mut joints: Vec<Joint> = Vec::with_capacity(head.joints.len());
        for t in head.joints {
            let parent = t.parent.map(|p| joints.iter().position(|j| j.name == p).ok_or_else(|| format!("{p} comes after its child"))).transpose()?;
            let extra = match (&t.twist, &t.bends) {
                (Some(b), _) => Some(Extra::Twist { bone: bone(b)?, share: t.share }),
                (_, Some(b)) => Some(Extra::Bends { bone: bone(b)?, share: t.share }),
                _ => None,
            };
            joints.push(Joint { name: t.name, parent, cubes: t.cubes, extra });
        }
        let (n, m) = (head.points, head.corners);
        let count = head.parts.iter().map(|p| p.count).sum::<usize>();
        let points = 4 + long;
        let (held, shares) = (points + 6 * n, points + 10 * n);
        let between = shares + 4 * n;
        let drawn = between + 4 * m;
        let triangles = drawn + 8 * m;
        let shapes = triangles + 2 * count;
        if file.len() != shapes + head.shapes.len() * 6 * n {
            return Err(SHORT.into());
        }
        let u16_at = |o: usize| u16::from_le_bytes([file[o], file[o + 1]]);
        let kind = |k: u8| KINDS.get(usize::from(k)).copied().ok_or("the body's pack: no such kind");
        let corners = (0..m)
            .map(|i| {
                let d = &file[drawn + 8 * i..][..8];
                let part = |v: u8| f64::from(v) / 255.0;
                Ok(Drawing { a: u16_at(between + 4 * i).into(), b: u16_at(between + 4 * i + 2).into(), share: part(d[0]), out: f64::from(d[1]) * 1e-4, of: kind(d[2])?, past: kind(d[3])?, edge: part(d[4]), red: part(d[5]), beard: part(d[6]), dark: part(d[7]) })
            })
            .collect::<Result<Vec<_>, &str>>()?;
        let triangles = (0..count).map(|i| u16_at(triangles + 2 * i)).collect::<Vec<_>>();
        let cubes = joints.iter().flat_map(|j| j.cubes.iter().flatten());
        if corners.iter().any(|c| c.a >= n || c.b >= n) || triangles.iter().any(|t| usize::from(*t) >= m) || cubes.clone().any(|i| *i >= n) {
            return Err("the body's pack: a point that is not there".into());
        }
        Ok(Body { joints, parts: head.parts, shapes: head.shapes, corners, triangles, file, at: [points, held, shares, shapes], points: n, metre: head.units * 10.0 })
    }
    /// Its points, m, so much of each named shape added.
    pub fn shaped(&self, shapes: &[(String, f64)]) -> Result<Vec<V3>, String> {
        let table = |at: usize| self.file[at..at + 6 * self.points].as_chunks::<6>().0.iter().map(|b| [0, 2, 4].map(|k| f64::from(i16::from_le_bytes([b[k], b[k + 1]])) / self.metre));
        let mut out: Vec<V3> = table(self.at[0]).collect();
        for (name, share) in shapes {
            let k = self.shapes.iter().position(|s| s == name).ok_or_else(|| format!("the body has no shape {name}"))?;
            for (p, by) in out.iter_mut().zip(table(self.at[3] + k * 6 * self.points)) {
                *p = std::array::from_fn(|c| p[c] + by[c] * share);
            }
        }
        Ok(out)
    }
    /// The joints that hold a corner and their shares, four at the most, the first the most, together 1.
    pub fn held(&self, c: &Drawing) -> [(usize, f64); 4] {
        let mut all = [(0usize, 0.0f64); 8];
        for (p, by) in [(c.a, 1.0 - c.share), (c.b, c.share)] {
            for k in 0..4 {
                let (joint, share) = (usize::from(self.file[self.at[1] + 4 * p + k]), f64::from(self.file[self.at[2] + 4 * p + k]) / 255.0 * by);
                if share > 0.0
                    && let Some(to) = all.iter_mut().find(|a| a.1 == 0.0 || a.0 == joint)
                {
                    *to = (joint, to.1 + share);
                }
            }
        }
        all.sort_by(|a, b| b.1.total_cmp(&a.1));
        let sum = all[..4].iter().map(|a| a.1).sum::<f64>();
        [0, 1, 2, 3].map(|k| (all[k].0, all[k].1 / sum))
    }
    /// Each corner's neighbours along its triangles' sides.
    pub fn neighbours(&self) -> Vec<Vec<u32>> {
        let mut out = vec![Vec::new(); self.corners.len()];
        for t in self.triangles.as_chunks::<3>().0 {
            for (i, j) in [(0, 1), (1, 2), (2, 0)] {
                for (i, j) in [(t[i], t[j]), (t[j], t[i])] {
                    let of: &mut Vec<u32> = &mut out[usize::from(i)];
                    if !of.contains(&u32::from(j)) {
                        of.push(j.into());
                    }
                }
            }
        }
        out
    }
}
