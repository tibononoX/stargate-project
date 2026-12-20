//! The skeleton every character moves by (today's `lib/character/rig/skeleton.ts`): a person's bones, by the names glTF avatars use. A pose is how
//! far each bone is turned from him standing straight, arms down, facing the viewer (x to his left, y up, z ahead). Pure.
use super::math::V3;

/// How many bones; each one's name, a parent always before its children: his trunk's, his left side's, then his right's.
pub const BONES: usize = 28;
const TRUNK: [&str; 6] = ["hips", "spine", "chest", "upperChest", "neck", "head"];
const SIDED: [&str; 11] = ["Shoulder", "UpperArm", "LowerArm", "Hand", "Thumb", "Fingers", "Fingertips", "UpperLeg", "LowerLeg", "Foot", "Toes"];
/// A bone's name, by its number.
pub fn bone_name(b: usize) -> String {
    match b {
        0..6 => TRUNK[b].to_string(),
        6..17 => format!("left{}", SIDED[b - 6]),
        _ => format!("right{}", SIDED[b - 17]),
    }
}
/// A bone's number, by its name (today's `BONE`).
pub fn bone_of(name: &str) -> Option<usize> {
    (0..BONES).find(|b| bone_name(*b) == name)
}
/// The trunk's bones' numbers.
pub mod bone {
    pub const HIPS: usize = 0;
    pub const SPINE: usize = 1;
    pub const CHEST: usize = 2;
    pub const UPPER_CHEST: usize = 3;
    pub const NECK: usize = 4;
    pub const HEAD: usize = 5;
}
/// A limb's bone, on either side.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Sided {
    Shoulder,
    UpperArm,
    LowerArm,
    Hand,
    Thumb,
    Fingers,
    Fingertips,
    UpperLeg,
    LowerLeg,
    Foot,
    Toes,
}
/// A limb's bone on a side: 0 his left, 1 his right.
pub const fn sided(b: Sided, side: usize) -> usize {
    6 + b as usize + if side == 0 { 0 } else { 11 }
}
/// Each bone's parent, by number; the hips': none (today's `PARENTS`, its -1).
pub const fn parent(b: usize) -> Option<usize> {
    const TRUNK: [usize; 6] = [0, 0, 1, 2, 3, 4];
    // (Of a side's own, counted from its shoulder; 11: the upper chest; 12: the hips.)
    const SIDE: [usize; 11] = [11, 0, 1, 2, 3, 3, 5, 12, 7, 8, 9];
    if b == 0 {
        return None;
    }
    if b < 6 {
        return Some(TRUNK[b]);
    }
    let first = if b < 17 { 6 } else { 17 };
    Some(match SIDE[b - first] {
        11 => bone::UPPER_CHEST,
        12 => bone::HIPS,
        p => first + p,
    })
}

/// An average man's joints, m, 1.80 m tall with his boots on, standing straight, arms down: his trunk's, then his left side's.
const REF: [V3; 17] = [
    [0.0, 0.97, 0.0],
    [0.0, 1.07, -0.012],
    [0.0, 1.2, -0.02],
    [0.0, 1.34, -0.025],
    [0.0, 1.512, -0.03],
    [0.0, 1.598, -0.012],
    [0.03, 1.462, -0.01],
    [0.177, 1.432, -0.024],
    [0.177, 1.132, -0.024],
    [0.177, 0.868, -0.024],
    [0.169, 0.84, 0.005],
    [0.177, 0.776, -0.021],
    [0.177, 0.734, -0.021],
    [0.092, 0.95, 0.0],
    [0.092, 0.52, 0.0],
    [0.092, 0.095, 0.0],
    [0.092, 0.02, 0.155],
];
/// Every joint of the average man (today's `REFERENCE_JOINTS`).
pub const fn reference(b: usize) -> V3 {
    if b < 17 {
        return REF[b];
    }
    let [x, y, z] = REF[b - 11];
    [-x, y, z]
}
