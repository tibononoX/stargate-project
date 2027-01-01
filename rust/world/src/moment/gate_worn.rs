//! What its place lays on the gate and its DHD, beside the ground at their foot (`gate_foot`): a green film and moss where it is damp and alive, thicker where a
//! plant climbs it and in that plant's green; dust or sand where the ground is bare, dry and the wind has it; rime where it is cold and there is air to bring it;
//! snow while its ground is under it. The owner, 2026-12-26: docs/rust-plan/22-how-plants-look/10-the-gate-s-wear.md.
use base::sums::smooth;
use rules::light::V3;

use super::gate_foot::Stands;
use crate::numbers::covers::COVERS;
use crate::sky::seasons::{Year, snow_on, warmth};

/// How much dust or sand the wind has to lay on what stands, 0 to 1, in `COVERS`' order.
const DUSTY: [f64; COVERS.len()] = [
    0.0, 0.12, 0.05, 0.0, 0.0, 0.03, 0.34, 0.42, 0.0, 0.85, 0.75, 0.1, 0.4, 0.12, 0.85, 1.0, 0.45, 0.3, 0.65, 0.0, 0.0, 0.2, 0.03, 0.0, 0.0, 0.0, 0.0, 0.0, 0.05, 0.15, 0.45, 0.2,
];
/// Of what the wind lays, how much lies where there is none: thrown there, never blown.
const STILL: f64 = 0.3;
/// Rime: none over so warm, all of it under so cold, °C; how much of it a world dry to its air has (a Mars's).
const RIMES: [f64; 2] = [-18.0, -3.0];
const DRY_RIME: f64 = 0.4;

/// What lies on them now: colours as the ground's are written, shares 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Lain {
    pub film: V3,
    pub filmed: f64,
    pub moss: V3,
    pub mossy: f64,
    pub dust: V3,
    pub dusty: f64,
    pub snow: f64,
    pub rime: f64,
}

/// What lies on them: `stands`, what stands still of its ground; its foot as it is coloured now; its year; whether it has no air; the green of what climbs it, if
/// anything does.
pub fn lain(stands: &Stands, foot: &forms::gate::told::Foot, year: Year, airless: bool, climbs: Option<V3>) -> Lain {
    let damp = foot.aged[0];
    // (Under an ice's own snow all year, whatever that ice is: the first of the covers.)
    let (snow, cold) = (snow_on(&stands.here, year).max(f64::from(stands.shares[0])), warmth(&stands.here, year));
    let blown = stands.shares.iter().zip(DUSTY).map(|(share, d)| f64::from(*share) * d).sum::<f64>();
    let rime = if airless { 0.0 } else { (1.0 - smooth(RIMES[0], RIMES[1], cold)) * if year.snows { 1.0 } else { DRY_RIME } };
    let grey = foot.foot[0] * 0.3 + foot.foot[1] * 0.55 + foot.foot[2] * 0.15;
    // (An old leaf's green, darker than it: what is left of it on the metal, and what lives there under it.)
    let film = climbs.map_or(foot.moss.map(|v| 0.92 * v), |c| std::array::from_fn(|k| 0.72 * c[k] + 0.12 * foot.moss[k]));
    let moss = climbs.map_or(foot.moss, |c| std::array::from_fn(|k| 0.5 * foot.moss[k] + 0.35 * c[k]));
    Lain {
        film,
        filmed: 0.55 * damp,
        moss,
        mossy: smooth(0.06, 0.4, damp),
        dust: foot.foot.map(|v| 1.1 * (0.88 * v + 0.12 * grey)),
        dusty: blown * if airless { STILL } else { 1.0 } * (1.0 - 0.8 * snow),
        snow,
        rime,
    }
}

/// What they keep for good, 0 to 1: how much they are rubbed smooth, stained, scuffed. All are old, and their metal hardly wears: each world its own share (`seed`), more rubbed and scuffed where sand blows, more
/// stained where it is damp, not at all where there is no air to bring rain.
pub fn kept(seed: u32, stands: &Stands, foot: &forms::gate::told::Foot, airless: bool) -> [f64; 3] {
    let own = |k: u32| {
        let mut h = seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
        for _ in 0..2 {
            h = (h ^ (h >> 16)).wrapping_mul(0x045D_9F3B);
        }
        f64::from((h ^ (h >> 16)) % 1000) / 1000.0
    };
    let blown = stands.shares.iter().zip(DUSTY).map(|(share, d)| f64::from(*share) * d).sum::<f64>() * if airless { STILL } else { 1.0 };
    let stained = if airless { 0.0 } else { 0.15 + 0.5 * foot.aged[0].clamp(0.0, 1.0) + 0.3 * own(2) };
    [0.35 + 0.3 * blown + 0.3 * own(1), stained, 0.35 + 0.3 * blown + 0.3 * own(3)]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::numbers::covers::Cover;
    use crate::worlds::Here;
    use forms::gate::told::Foot;
    use crate::map::covers::QuickBiome as Q;

    fn at(cover: Cover, summer: f32, half: f32, damp: f64) -> (Stands, Foot) {
        let shares = COVERS.map(|c| if c == cover { 1.0 } else { 0.0 });
        let here = Here { bed: 0.0, water: -5.0, salt: 0.0, gravel: 0.0, sea: false, summer, rain: 1.0, half, north: 0.7, term: 0.0, cover, slope: 0.0, stony: 0.0, cliff: 0.0, scree: 0.0, river: None };
        (Stands { shares, north: 1.0, high: 0.0, lives: 1.0, winter: 0.0, here }, Foot { foot: [0.4, 0.3, 0.2], high: 0.0, aged: [damp, 0.0, 0.0], moss: [0.2, 0.3, 0.1] })
    }
    /// Each place its own: sand and nothing green in a sand sea; green and no dust in a jungle, in its climber's green where one climbs; snow and rime in a
    /// taiga's winter, neither in its summer; no rime without air, and hardly any dust.
    #[test]
    fn each_place_lays_its_own() {
        let (summer, winter) = (Year::at(0.0, true), Year::at(0.5, true));
        let of = |(s, f): (Stands, Foot), year| lain(&s, &f, year, false, None);
        let sand = of(at(Cover::Map(Q::SandSea), 38.0, 4.0, 0.0), summer);
        assert!(sand.dusty > 0.9 && sand.filmed == 0.0 && sand.mossy == 0.0 && sand.snow == 0.0 && sand.rime == 0.0, "{sand:?}");
        let jungle = at(Cover::Map(Q::Jungle), 27.0, 1.0, 0.9);
        let (bare, grown) = (of(jungle, summer), lain(&jungle.0, &jungle.1, summer, false, Some([0.5, 0.2, 0.1])));
        assert!(bare.dusty == 0.0 && bare.filmed > 0.4 && bare.mossy > 0.9 && grown.film[0] > bare.film[0] && grown.film[1] < bare.film[1], "{bare:?} {grown:?}");
        let taiga = at(Cover::Map(Q::Taiga), 15.0, 20.0, 0.6);
        let (warm, cold) = (of(taiga, summer), of(taiga, winter));
        assert!(warm.snow == 0.0 && warm.rime == 0.0 && cold.snow == 1.0 && cold.rime > 0.8, "{warm:?} {cold:?}");
        let desert = at(Cover::Map(Q::ColdDesert), -20.0, 10.0, 0.0);
        let none = lain(&desert.0, &desert.1, Year::at(0.0, false), true, None);
        assert!(of(at(Cover::Map(Q::Ice), -60.0, 2.0, 0.0), Year::at(0.0, false)).snow == 1.0);
        assert!(none.rime == 0.0 && none.snow == 0.0 && none.dusty < 0.25, "{none:?}");
    }
    /// The owner, 2026-12-30: "its material is supposed to be very durable": never worn out, never as new; sand scuffs it, damp stains it, nothing does without air.
    #[test]
    fn each_keeps_its_own_for_good() {
        let (sand, jungle) = (at(Cover::Map(Q::SandSea), 38.0, 4.0, 0.0), at(Cover::Map(Q::Jungle), 27.0, 1.0, 0.9));
        for seed in 0..200 {
            let (s, j) = (kept(seed, &sand.0, &sand.1, false), kept(seed, &jungle.0, &jungle.1, false));
            assert!(s.iter().chain(&j).all(|v| (0.1..=0.97).contains(v)), "{seed}: {s:?} {j:?}");
            assert!(s[0] > j[0] && s[2] > j[2] && s[1] < j[1], "{seed}: {s:?} {j:?}");
            assert_eq!(kept(seed, &sand.0, &sand.1, true)[1], 0.0);
        }
        assert_ne!(kept(1, &sand.0, &sand.1, false), kept(2, &sand.0, &sand.1, false));
    }
}
