//! A world's mosses as the paints proposed for its stones are told them (`faced.rs`, ascended/shaders/faced.wgsl).
use forms::pigment::mosses;
use forms::place::TreeWorld;
use world::worlds::Facts;

/// A world's two mosses, in mats and in tufts (`forms::pigment::mosses`), each colour in one number, 8 bits a channel, red the lowest.
pub fn moss_of(f: &Facts) -> [i32; 2] {
    let in_one = |c: [f64; 3]| c.iter().rev().fold(0, |n, v| n * 256 + (255.0 * v.clamp(0.0, 1.0)).round() as i32);
    mosses(f.seed, &TreeWorld::of(&f.env, &f.system, &f.body)).map(in_one)
}

#[cfg(test)]
mod tests {
    use super::*;
    use world::worlds::Which;

    /// A world's two mosses are its own, by its seed and its star, never neon nor black; a red star's less green than a yellow one's.
    #[test]
    fn a_worlds_mosses_are_its_own() {
        let (mut all, mut red, mut yellow) = (Vec::new(), Vec::new(), Vec::new());
        for f in (1..240).chain([3000]).filter_map(|s| Facts::new(Which::gate(s))) {
            let c = moss_of(&f).map(|m| [m & 255, (m >> 8) & 255, m >> 16]);
            let star = f.env.star.temperature;
            for m in c {
                assert!(m.iter().max().is_some_and(|v| (60..=170).contains(v)), "{} {m:?}", f.seed);
                let green = f64::from(m[1]) / f64::from(m.iter().sum::<i32>());
                if star < 3600.0 {
                    red.push(green);
                } else if star > 5000.0 {
                    yellow.push(green);
                }
            }
            all.push(c);
        }
        let mean = |v: &[f64]| v.iter().sum::<f64>() / v.len().max(1) as f64;
        assert!(red.len() > 20 && yellow.len() > 20 && mean(&red) < mean(&yellow) - 0.04, "{} {}, {} {}", red.len(), mean(&red), yellow.len(), mean(&yellow));
        let many = all.len();
        all.sort_unstable();
        all.dedup();
        assert_eq!(all.len(), many, "two worlds with the same mosses");
    }
}
