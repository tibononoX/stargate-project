//! A quick map for what a frame looks up thousands of times: small keys of our own (places, numbers), none of which anyone from outside chooses, so that
//! the standard map's guard against chosen keys, most of what a look-up took, is not needed.
use std::collections::{HashMap, HashSet};
use std::hash::{BuildHasherDefault, Hasher};

pub type QuickMap<K, V> = HashMap<K, V, BuildHasherDefault<Quick>>;
pub type QuickSet<K> = HashSet<K, BuildHasherDefault<Quick>>;

/// Each word mixed in by a multiplication; its high bits, the best mixed, brought low at the end, where a map looks first.
#[derive(Clone, Copy, Debug, Default)]
pub struct Quick(u64);
const BY: u64 = 0xf135_7aea_2e62_a9c5;
impl Quick {
    fn mix(&mut self, word: u64) {
        self.0 = self.0.wrapping_add(word).wrapping_mul(BY);
    }
}
impl Hasher for Quick {
    fn write(&mut self, bytes: &[u8]) {
        for part in bytes.chunks(8) {
            let mut word = [0; 8];
            word[..part.len()].copy_from_slice(part);
            self.mix(u64::from_le_bytes(word));
        }
    }
    fn write_u8(&mut self, v: u8) {
        self.mix(v.into());
    }
    fn write_u16(&mut self, v: u16) {
        self.mix(v.into());
    }
    fn write_u32(&mut self, v: u32) {
        self.mix(v.into());
    }
    fn write_u64(&mut self, v: u64) {
        self.mix(v);
    }
    fn write_usize(&mut self, v: usize) {
        self.mix(v as u64);
    }
    fn write_i32(&mut self, v: i32) {
        self.mix(v.cast_unsigned().into());
    }
    fn write_isize(&mut self, v: isize) {
        self.mix(v as u64);
    }
    fn finish(&self) -> u64 {
        self.0.rotate_left(26)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::hash::Hash;

    /// Places side by side, as a frame's are, fall in as many places of a map as if by chance: neither the low bits a map picks its place by nor the
    /// seven it knows a key by crowd.
    #[test]
    fn places_side_by_side_spread() {
        let (mut low, mut high) = (vec![0u32; 4096], [0u32; 128]);
        for (face, depth) in [(0u8, 9u8), (3, 12)] {
            for i in 700..732u32 {
                for j in -16..48i32 {
                    let mut q = Quick::default();
                    (face, depth, i, j).hash(&mut q);
                    low[(q.finish() & 4095) as usize] += 1;
                    high[(q.finish() >> 57) as usize] += 1;
                }
            }
        }
        // (4,096 in as many places by chance: some 1,507 left empty, none with ten; 32 in each of the 128.)
        let empty = low.iter().filter(|n| **n == 0).count();
        assert!(empty < 1700 && low.iter().all(|n| *n < 10), "{empty} empty, {:?} in one", low.iter().max());
        assert!(high.iter().all(|n| (8..80).contains(n)), "{high:?}");
    }
}
