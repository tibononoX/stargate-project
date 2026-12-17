/// A seed's own run of numbers, one for each rule that draws (`salt`): the next never hangs on what another rule drew.
#[derive(Clone, Debug)]
pub struct Stream {
    at: u32,
}

impl Stream {
    pub fn new(seed: u32, salt: u32) -> Stream {
        Stream { at: seed.wrapping_mul(0x9e37_79b1) ^ salt.wrapping_add(1).wrapping_mul(0x85eb_ca77) }
    }

    pub fn whole(&mut self) -> u32 {
        self.at = self.at.wrapping_add(0x6d2b_79f5);
        let mut t = self.at;
        t = (t ^ (t >> 15)).wrapping_mul(t | 1);
        t ^= t.wrapping_add((t ^ (t >> 7)).wrapping_mul(t | 61));
        t ^ (t >> 14)
    }
    /// From 0 to under 1.
    pub fn share(&mut self) -> f64 {
        f64::from(self.whole()) / 4_294_967_296.0
    }
    pub fn between(&mut self, lo: f64, hi: f64) -> f64 {
        lo + (hi - lo) * self.share()
    }
    pub fn pick<'a, T>(&mut self, from: &'a [T]) -> Option<&'a T> {
        from.get((self.share() * from.len() as f64) as usize)
    }
}

/// A cell's own number for one rule, as the land's rules on the card have it (`world/rules/hash.wgsl`): its bits, to be taken over 2^32.
pub fn cell(x: i32, y: i32, z: i32, salt: i32) -> u32 {
    let one = |v: i32, k: u32| v.cast_unsigned().wrapping_mul(k);
    let mut h = one(x, 374_761_393) ^ one(y, 668_265_263) ^ one(z, 2_246_822_519) ^ one(salt, 1_274_126_177);
    h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
    h ^ (h >> 16)
}

/// A name's number, the same for ever: for what is kept by name.
pub const fn named(name: &str) -> u64 {
    let b = name.as_bytes();
    let (mut h, mut k) = (0xcbf2_9ce4_8422_2325u64, 0);
    while k < b.len() {
        h = (h ^ b[k] as u64).wrapping_mul(0x0100_0000_01b3);
        k += 1;
    }
    h
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_stream_is_its_seeds_and_its_rules_own() {
        let first = |seed, salt| Stream::new(seed, salt).whole();
        assert_ne!(first(3000, 1), first(3000, 2));
        assert_ne!(first(3000, 1), first(3001, 1));
        let (mut a, mut b) = (Stream::new(7, 3), Stream::new(7, 3));
        assert!((0..1000).all(|_| a.whole() == b.whole()));
        assert!((0..1000).all(|_| (0.0..1.0).contains(&a.share())));
    }
}
