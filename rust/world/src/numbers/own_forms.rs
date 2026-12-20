use base::stream::Stream;
use base::sums;

/// Which of its plants' forms a world has, by its seed: a bit each.
pub const BEECH: i32 = 1;
pub const LARCH: i32 = 2;
pub const PINE: i32 = 4;
pub const BLOSSOM: i32 = 8;
pub const BAOBAB: i32 = 16;
pub const CACTUS: i32 = 32;
pub const THICKETS: i32 = 64;
/// How many worlds have each.
const OFTEN: [(i32, f64); 6] = [(BEECH, 0.67), (LARCH, 0.5), (PINE, 0.75), (BLOSSOM, 0.5), (BAOBAB, 0.4), (CACTUS, 0.5)];

pub fn forms_of(seed: u32) -> i32 {
    let mut random = Stream::new(seed, 4219);
    let drawn = OFTEN.iter().fold(0, |bits, (form, often)| if random.share() < *often { bits | form } else { bits });
    if Stream::new(seed, 4220).share() < 0.5 { drawn | THICKETS } else { drawn }
}
/// How much taller its trees stand than on the Earth: the same trunk holds them.
pub fn tall_of(gravity: f64) -> f64 {
    sums::cbrt(1.0 / 3f64.min(0.2f64.max(gravity)))
}
