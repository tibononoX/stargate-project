// A tree as the game keeps it: each corner once, in 20 bytes in place of 48, and which three make each triangle. Its place 16 bits each way over the tree's
// own box, its own number with it (a leaf's); its normal 8 bits each way, what it is made of with them; its colour 10 bits each (a piece of bark's is the
// way its wood runs: -1 to 1); its place on its card two half floats.
use std::collections::HashMap;

use base::sums::{length, round};

use super::tree::{Made, Tree};
use super::{STRIDE, mat};
use crate::grow::V3;

/// A corner's bytes.
pub const CORNER: usize = 20;
/// A level: its corners; which makes each corner of each triangle; where its twigs begin among those (they are laid last).
pub struct Level {
    pub corners: Vec<u8>,
    pub index: Vec<u32>,
    pub twigs: usize,
}
/// `fit`: what its corners' places are over, its box's middle and half its longest side, m; `top`: how high it goes, m; `foot`: its trunk's radius at its
/// foot, m; `feet`: a bamboo's posts (`Made`);
/// `squash`: how it is stretched to fill its pictures; a dead one's: where the far end of what lies of it is, where a young tree may grow on it.
pub struct Packed {
    pub full: Level,
    pub mid: Level,
    pub far: Level,
    pub bark: V3,
    pub crown: V3,
    pub crown_size: V3,
    pub centre: V3,
    pub radius: f64,
    pub leaf: [f64; 12],
    pub barks: [f64; 12],
    pub fit: [f64; 4],
    pub top: f64,
    pub foot: f64,
    pub feet: Vec<[f64; 3]>,
    pub squash: V3,
    pub end: Option<V3>,
    pub perch: Option<V3>,
}

/// A number as a half float: the small and the plain ones a place on a card takes (-8 to 8); what is left over cut off, as today's.
fn half(v: f32) -> u16 {
    let b = v.to_bits();
    let (sign, e, m) = ((b >> 16) & 0x8000, ((b >> 23) & 255).cast_signed() - 112, b & 0x007f_ffff);
    let bits = match e {
        ..=0 => sign,
        31.. => sign | 0x7bff,
        _ => sign | (e.cast_unsigned() << 10) | (m >> 13),
    };
    bits as u16
}
fn short(v: f64) -> i16 {
    round(v.clamp(-1.0, 1.0) * 32767.0) as i16
}
fn level(data: &[f32], fit: [f64; 4]) -> Level {
    let n = data.len() / STRIDE;
    let (mut corners, mut index, mut twigs) = (Vec::with_capacity(n * CORNER), Vec::with_capacity(n), n);
    let mut seen: HashMap<[u8; CORNER], u32> = HashMap::new();
    for (c, corner) in data.chunks_exact(STRIDE).enumerate() {
        let at = |k: usize| f64::from(corner[k]);
        let of = at(9);
        let stuff = round(of);
        if stuff != mat::TWIG {
            twigs = c + 1;
        }
        let mut b = [0u8; CORNER];
        for k in 0..3 {
            b[2 * k..2 * k + 2].copy_from_slice(&short((at(k) - fit[k]) / fit[3]).to_le_bytes());
            b[8 + k] = (round(at(3 + k).clamp(-1.0, 1.0) * 127.0) as i8).cast_unsigned();
        }
        b[6..8].copy_from_slice(&short((of - stuff) / 0.449).to_le_bytes());
        b[11] = stuff as u8;
        let colour = |k: usize| round((at(6 + k).clamp(-1.0, 1.0) * 0.5 + 0.5) * 1023.0) as u32;
        b[12..16].copy_from_slice(&(colour(0) | (colour(1) << 10) | (colour(2) << 20)).to_le_bytes());
        b[16..18].copy_from_slice(&half(corner[10]).to_le_bytes());
        b[18..20].copy_from_slice(&half(corner[11]).to_le_bytes());
        let many = seen.len() as u32;
        index.push(*seen.entry(b).or_insert_with(|| {
            corners.extend(b);
            many
        }));
    }
    Level { corners, index, twigs }
}
/// How much to stretch a tree across and up round its middle as its pictures are made, so that it fills them: the least ellipsoid round its middle holding
/// every corner, made its sphere's.
fn squash_of(corners: &[f32], centre: V3, radius: f64) -> V3 {
    let (mut across, mut up) = (1e-3f64, 1e-3f64);
    let from = |c: &[f32]| [f64::from(c[0]) - centre[0], f64::from(c[1]) - centre[1], f64::from(c[2]) - centre[2]];
    for c in corners.chunks_exact(STRIDE) {
        let d = from(c);
        (across, up) = (across.max(length([d[0], d[2]])), up.max(d[1].abs()));
    }
    let most = corners.chunks_exact(STRIDE).map(from).fold(0f64, |most, d| most.max(length([d[0] / across, d[2] / across, d[1] / up])));
    let (a, b) = (radius / (across * most), radius / (up * most));
    [a, b, a]
}
impl Made {
    /// As the game keeps it.
    pub fn packed(&self) -> Packed {
        let Tree { full, mid, far, ends, bark, crown, crown_size, centre, radius, leaf, barks } = &self.tree;
        // (Its box is its first two levels': a spray of the far one that passes it by a hand's breadth ends at it.)
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for c in full.chunks_exact(STRIDE).chain(mid.chunks_exact(STRIDE)) {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(f64::from(c[k])), hi[k].max(f64::from(c[k])));
            }
        }
        let side = (0..3).fold(1e-3f64, |most, k| most.max((hi[k] - lo[k]) / 2.0));
        let fit = [(lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0, side];
        Packed {
            full: level(full, fit),
            mid: level(mid, fit),
            far: level(far, fit),
            bark: *bark,
            crown: *crown,
            crown_size: *crown_size,
            centre: *centre,
            radius: *radius,
            leaf: *leaf,
            barks: *barks,
            fit,
            top: hi[1],
            foot: self.foot,
            feet: self.feet.clone(),
            squash: squash_of(&full[ends[0] * STRIDE..], *centre, *radius),
            end: self.end,
            perch: self.perch,
        }
    }
}
