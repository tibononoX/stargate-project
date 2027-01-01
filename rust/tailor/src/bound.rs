//! The sheets made into the garments' own file (`forms::person::worn::cloth`): what each corner bends with, which three corners of him hold it, where it is on the picture.
use forms::person::model::Part;
use forms::person::model::corners::Corner;
use forms::person::worn::cloth::{Cut, Stitch};

use crate::atlas::SIDE;
use crate::body::Body;
use crate::measured::Measured;
use crate::sheet::{Sheet, Stuff};
use crate::v::{P, Q, add_k, dot, length, nearest, sub, unit};

/// What of him a place is: his trunk, his head, an arm, a leg (each side its own).
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Of {
    Trunk,
    Head,
    Arm(bool),
    Leg(bool),
}
fn of_joint(name: &str) -> Of {
    let left = name.starts_with("left");
    match name.trim_start_matches("left").trim_start_matches("right") {
        "UpperArm" | "LowerArm" | "ForearmTwist" | "Hand" | "HalfShoulder" | "HalfElbow" => Of::Arm(left),
        "UpperLeg" | "LowerLeg" | "Foot" | "Toes" | "HalfKnee" | "HalfHip" => Of::Leg(left),
        "neck" | "head" | "jaw" | "Eye" | "Lid" => Of::Head,
        n if n.contains("Finger") || n.contains("Thumb") || n.contains("Index") || n.contains("Middle") || n.contains("Ring") || n.contains("Little") => Of::Arm(left),
        _ => Of::Trunk,
    }
}
/// How much of each joint of the garments' a place goes with.
type Holds = Vec<f32>;
pub struct Binder<'a> {
    b: &'a Body,
    m: &'a Measured,
    /// What of him each of his triangles is; what each of his corners goes with, in the garments' joints.
    of: Vec<Of>,
    holds: Vec<Holds>,
    names: Vec<String>,
}
/// Something to be bound: a sheet, what of it is dark where something is over it, and which of its triangles are kept.
pub struct Given<'a, 'b> {
    pub part: &'static str,
    pub sheet: &'b Sheet<'a>,
    /// Its lower left corner on the picture.
    pub on: Q,
    pub dark: Vec<f32>,
    pub kept: Vec<bool>,
}
impl<'a> Binder<'a> {
    pub fn of(b: &'a Body, m: &'a Measured, joints: &[forms::person::model::ModelNode]) -> Binder<'a> {
        let names: Vec<String> = joints.iter().map(|n| n.name.clone()).collect();
        // (A joint of his that the garments have not goes with what carries it.)
        let number = |mut i: usize| loop {
            let n = &b.stood.nodes[i];
            if let Some(k) = names.iter().position(|o| *o == n.name) {
                return k;
            }
            match n.parent {
                Some(up) => i = up,
                None => return 0,
            }
        };
        let numbers: Vec<usize> = (0..b.stood.nodes.len()).map(number).collect();
        let holds: Vec<Holds> = b
            .stood
            .corners
            .iter()
            .map(|c| {
                let mut h = vec![0.0; names.len()];
                (0..4).for_each(|k| h[numbers[c[15 + k] as usize]] += c[19 + k] as f32);
                h
            })
            .collect();
        let of = b
            .triangles
            .iter()
            .map(|t| {
                let sum = t.iter().fold(vec![0.0; names.len()], |s: Holds, i| s.iter().zip(&holds[*i as usize]).map(|(a, b)| a + b).collect());
                of_joint(&names[(0..names.len()).max_by(|a, b| sum[*a].total_cmp(&sum[*b])).unwrap_or(0)])
            })
            .collect();
        Binder { b, m, of, holds, names }
    }
    /// The place of him nearest to `p` among what of him is allowed: its three corners and how much of each.
    fn held(&self, p: P, may: &dyn Fn(Of) -> bool) -> ([u32; 3], [f32; 3]) {
        let mut best = (f32::INFINITY, [0; 3], [1.0, 0.0, 0.0]);
        for (t, of) in self.b.triangles.iter().zip(&self.of) {
            if !may(*of) {
                continue;
            }
            let q = t.map(|i| self.b.at[i as usize]);
            let far = (0..3).map(|k| length(sub(q[0], q[k]))).fold(0.0, f32::max);
            if length(sub(q[0], p)) - far > best.0 {
                continue;
            }
            let by = nearest(q, p);
            let d = length(sub(p, (0..3).fold([0.0; 3], |s, k| add_k(s, q[k], by[k]))));
            if d < best.0 {
                best = (d, *t, by);
            }
        }
        (best.1, best.2)
    }
    /// What a corner of a garment may be held by: a sleeve by its arm, and at its head by the trunk too; a trouser leg by its own side.
    fn may(&self, part: &str, p: P) -> impl Fn(Of) -> bool + use<> {
        let left = p[0] > 0.0;
        let [shoulder, elbow, _] = self.m.arm;
        let down = { let a = unit(sub(elbow, shoulder)); let q = [p[0].abs(), p[1], p[2]]; dot(sub(q, shoulder), a) };
        let (arm, crotch) = (down, p[1] < self.m.leg[0][1] - 0.02);
        let part = part.to_string();
        move |o| match part.as_str() {
            "sleeve" => o == Of::Arm(left) || (arm < 0.05 && o == Of::Trunk),
            "jacket" | "vest" | "pack" | "belt" => o == Of::Trunk,
            "trousers" => o == Of::Leg(left) || (!crotch && matches!(o, Of::Trunk | Of::Leg(_))),
            "boots" => o == Of::Leg(left),
            "undershirt" => matches!(o, Of::Trunk | Of::Head),
            "holster" => o == Of::Leg(false) || (!crotch && o == Of::Trunk),
            "gdo" => o == Of::Arm(true),
            "cap" => o == Of::Head,
            _ => true,
        }
    }
    /// A knee or an elbow bent by what is half way round it, over a hand's breadth: a limb's joint, the half way one, the next.
    fn bent(&self, h: &mut Holds, p: P) {
        let at = |n: &str| self.names.iter().position(|o| o == n);
        for side in ["left", "right"] {
            for (over, half, under, reach) in [("UpperLeg", "HalfKnee", "LowerLeg", 0.085), ("UpperArm", "HalfElbow", "LowerArm", 0.055)] {
                let (Some(a), Some(m), Some(b)) = (at(&format!("{side}{over}")), at(&format!("{side}{half}")), at(&format!("{side}{under}"))) else { continue };
                let all = h[a] + h[b];
                if all <= 0.0 {
                    continue;
                }
                let (top, joint) = (self.b.joint(&format!("{side}{over}")), self.b.joint(&format!("{side}{under}")));
                let up = dot(sub(p, joint), unit(sub(top, joint))) / self.m.size;
                let t = ((reach - up) / (2.0 * reach)).clamp(0.0, 1.0);
                let way = 1.0 - (2.0 * t - 1.0).abs();
                h[a] = all * (1.0 - 2.0 * t).max(0.0);
                h[b] = all * (2.0 * t - 1.0).max(0.0);
                h[m] += all * way;
            }
        }
    }
    /// A sleeve's head goes over from his collar bone to his arm along more of it than his skin does: with his arms down it slopes, where it stood out as wide as his shoulders are thick.
    fn shouldered(&self, h: &mut Holds, p: P) {
        let at = |n: &str| self.names.iter().position(|o| o == n);
        let side = if p[0] > 0.0 { "left" } else { "right" };
        let (Some(collar), Some(arm)) = (at(&format!("{side}Shoulder")), at(&format!("{side}UpperArm"))) else { return };
        let [shoulder, elbow, _] = self.m.arm;
        let along = dot(sub([p[0].abs(), p[1], p[2]], shoulder), unit(sub(elbow, shoulder))) / self.m.size;
        let t = ((along + 0.05) / 0.23).clamp(0.0, 1.0);
        let most = t * t * (3.0 - 2.0 * t);
        if h[arm] > most {
            h[collar] += h[arm] - most;
            h[arm] = most;
        }
    }
    fn stitched(&self, out: &mut Cut, g: &Given, piece: &mut usize, each: f32) {
        let s = g.sheet;
        let mut parts: Vec<&str> = vec![g.part; s.at.len()];
        if g.part.starts_with("jacket") {
            // (Which of it is a sleeve: what is out past the arm's own joint.)
            let [shoulder, elbow, _] = self.m.arm;
            let a = unit(sub(elbow, shoulder));
            for (p, to) in s.at.iter().zip(&mut parts) {
                let q = sub([p[0].abs(), p[1], p[2]], shoulder);
                let along = dot(q, a);
                *to = if along > -0.03 && length(add_k(q, a, -along)) < 0.13 && p[0].abs() > shoulder[0] - 0.02 { "sleeve" } else { "jacket" };
            }
        }
        // (Under the band of the boots nobody sees the trousers' own edge: they are held by the shin.)
        let (held, mut holds): (Vec<_>, Vec<Holds>) = if let Some(at) = s.stiff {
            *piece += usize::from(g.part != "cap");
            let (on, by) = self.held(at, &self.may(parts[0], at));
            let h = self.mixed(on, by);
            // (The cap goes as his skull does place by place, for a short man's head is large for him; it turns as one all the same.)
            let held = if g.part == "cap" { s.at.iter().map(|p| self.held(*p, &self.may(g.part, *p))).collect() } else { vec![(on, by); s.at.len()] };
            (held, vec![h; s.at.len()])
        } else {
            let mut all = Vec::new();
            for (p, part) in s.at.iter().zip(&parts) {
                let (on, by) = self.held(*p, &self.may(part, *p));
                all.push(((on, by), self.mixed(on, by)));
            }
            all.into_iter().unzip()
        };
        if s.stiff.is_none() && g.part != "boots" {
            self.evened(&mut holds, s);
            for (h, p) in holds.iter_mut().zip(&s.at) {
                if g.part.starts_with("jacket") {
                    self.shouldered(h, *p);
                }
                self.bent(h, *p);
            }
        }
        let [lo, _] = s.ends();
        let mut number = vec![usize::MAX; s.at.len()];
        for (k, t) in s.flat.triangles.iter().enumerate() {
            if !g.kept[k] {
                continue;
            }
            for i in t.map(|i| i as usize) {
                if number[i] == usize::MAX {
                    number[i] = out.corners.len();
                    let q = s.flat.at[i];
                    let on: Q = std::array::from_fn(|c| (g.on[c] + (q[c] - lo[c]) * each) / SIDE as f32);
                    out.corners.push(corner(s, i, g.dark[i], on, &holds[i], held[i], if s.stiff.is_some() && g.part != "cap" { *piece } else { 0 }));
                }
                out.triangles.push(number[i] as u16);
            }
        }
        assert!(out.corners.len() < 65_536, "too many corners");
    }
    fn mixed(&self, on: [u32; 3], by: [f32; 3]) -> Holds {
        (0..self.names.len()).map(|j| (0..3).map(|k| self.holds[on[k] as usize][j] * by[k]).sum()).collect()
    }
    /// What a cloth's corners go with evened along it: it does not turn as sharply as the skin under it.
    fn evened(&self, holds: &mut Vec<Holds>, s: &Sheet) {
        let mut beside: Vec<Vec<u32>> = vec![Vec::new(); s.at.len()];
        for t in &s.flat.triangles {
            for k in 0..3 {
                beside[t[k] as usize].push(t[(k + 1) % 3]);
                beside[t[(k + 1) % 3] as usize].push(t[k]);
            }
        }
        for _ in 0..3 {
            let was = holds.clone();
            for (i, b) in beside.iter().enumerate().filter(|(_, b)| !b.is_empty()) {
                for j in 0..holds[i].len() {
                    let mean = b.iter().map(|k| was[*k as usize][j]).sum::<f32>() / b.len() as f32;
                    holds[i][j] = 0.5 * was[i][j] + 0.5 * mean;
                }
            }
        }
    }
    /// Every garment, each a part of its name, in the order given; `kept`: what of the old file goes on in it (his hair).
    pub fn cut(&self, old: &Cut, given: &[Given], names: &[&'static str], each: f32) -> Cut {
        let mut out = Cut { legs: old.legs.clone(), joints: old.joints.clone(), parts: Vec::new(), corners: Vec::new(), triangles: Vec::new() };
        for p in old.parts.iter().filter(|p| p.name == "hair") {
            let mut number = std::collections::HashMap::new();
            for t in &old.triangles[p.from..p.from + p.count] {
                let i = *number.entry(*t).or_insert_with(|| {
                    out.corners.push(old.corners[usize::from(*t)]);
                    out.corners.len() - 1
                });
                out.triangles.push(i as u16);
            }
            out.parts.push(Part { name: "hair".into(), from: 0, count: out.triangles.len() });
        }
        let mut piece = 0;
        for name in names {
            let from = out.triangles.len();
            given.iter().filter(|g| g.part == *name).for_each(|g| self.stitched(&mut out, g, &mut piece, each));
            out.parts.push(Part { name: (*name).into(), from, count: out.triangles.len() - from });
        }
        joined(&mut out, from_hair(old));
        out
    }
}
fn from_hair(old: &Cut) -> usize {
    old.parts.iter().filter(|p| p.name == "hair").map(|p| p.count).sum()
}
/// Corners at one place (two pieces sewn together) go with the same joints: a seam never opens.
fn joined(c: &mut Cut, past: usize) {
    let first = c.triangles.get(past).map_or(0, |i| usize::from(*i));
    let key = |s: &Stitch| [0, 1, 2].map(|k| (s.corner[k] * 5000.0).round() as i64);
    let mut at: std::collections::HashMap<[i64; 3], Vec<usize>> = std::collections::HashMap::new();
    for (i, s) in c.corners.iter().enumerate().skip(first).filter(|(_, s)| s.piece == 0) {
        at.entry(key(s)).or_default().push(i);
    }
    for of in at.values().filter(|v| v.len() > 1) {
        let mut sum = std::collections::BTreeMap::new();
        for i in of {
            (0..4).for_each(|k| *sum.entry(c.corners[*i].corner[15 + k] as usize).or_insert(0.0) += c.corners[*i].corner[19 + k]);
        }
        let mut top: Vec<(usize, f64)> = sum.into_iter().collect();
        top.sort_by(|a, b| b.1.total_cmp(&a.1));
        top.resize(4, (top[0].0, 0.0));
        let all: f64 = top.iter().map(|t| t.1).sum();
        let (on, by) = (c.corners[of[0]].on, c.corners[of[0]].by);
        for i in of {
            let s = &mut c.corners[*i];
            (0..4).for_each(|k| (s.corner[15 + k], s.corner[19 + k]) = (top[k].0 as f64, top[k].1 / all));
            (s.on, s.by) = (on, by);
        }
    }
}
fn corner(s: &Sheet, i: usize, dark: f32, on: Q, holds: &Holds, (at, by): ([u32; 3], [f32; 3]), piece: usize) -> Stitch {
    let mut c: Corner = [0.0; 25];
    for k in 0..3 {
        c[k] = s.at[i][k].into();
        c[3 + k] = s.out[i][k].into();
        c[6 + k] = s.colours[1][k].into();
        c[9 + k] = s.colours[0][k].into();
    }
    c[12] = (f64::from(number(s.stuff)) * 16.0 + 8.0) / 255.0;
    c[13] = dark.into();
    let mut top: Vec<usize> = (0..holds.len()).collect();
    top.sort_by(|a, b| holds[*b].total_cmp(&holds[*a]));
    let all: f32 = top[..4].iter().map(|j| holds[*j]).sum();
    for k in 0..4 {
        (c[15 + k], c[19 + k]) = (top[k] as f64, f64::from(holds[top[k]] / all.max(1e-6)));
    }
    (c[23], c[24]) = (on[0].into(), on[1].into());
    Stitch { corner: c, on: at.map(|i| i as usize), by: by.map(f64::from), piece }
}
/// Its number in the shader (`draw/shaders/clothes.wgsl`, `weave_`).
fn number(s: Stuff) -> u8 {
    s as u8
}
