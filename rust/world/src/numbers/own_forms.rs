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
/// Its bamboo is a mountain's, in its cloud forests, not in its monsoon forests: not its seed's, its land's (`trees::forms_on`).
pub const CLOUDED: i32 = 128;
/// How many worlds have each.
const OFTEN: [(i32, f64); 6] = [(BEECH, 0.67), (LARCH, 0.5), (PINE, 0.75), (BLOSSOM, 0.5), (BAOBAB, 0.4), (CACTUS, 0.5)];

pub fn forms_of(seed: u32) -> i32 {
    let mut random = Stream::new(seed, 4219);
    let drawn = OFTEN.iter().fold(0, |bits, (form, often)| if random.share() < *often { bits | form } else { bits });
    if Stream::new(seed, 4220).share() < 0.5 { drawn | THICKETS } else { drawn }
}
/// Its flowers' colours: its cups', its globes', its umbels', its blossoming trees', each one of those a world may have (after its forms, its
/// autumn and its bark are drawn, as today's `formsOf` draws them).
pub fn blooms_of(seed: u32) -> forms::flora::year::Blooms {
    let mut random = Stream::new(seed, 4219);
    for _ in 0..OFTEN.len() + 3 {
        random.share();
    }
    forms::flora::year::BLOOMS.map(|of| of[(of.len() - 1).min((random.share() * of.len() as f64).floor() as usize)])
}
/// How much taller its trees stand than on the Earth: the same trunk holds them.
pub fn tall_of(gravity: f64) -> f64 {
    sums::cbrt(1.0 / 3f64.min(0.2f64.max(gravity)))
}
