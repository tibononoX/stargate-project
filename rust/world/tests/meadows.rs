//! A meadow's dry valleys (`rules/meadows.wgsl`): no crest under its turf like a knife's, green low and pale high.
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::other_world::way_on_planet;
use world::worlds::{Eye, Ground, Which, Worlds};

/// Points a metre and a quarter apart, 150 m a side, on two meadows and a steppe of world 3000. (Wound too tight, a valley's side fell 6 m in 5 to a crest,
/// bent by up to 1.2 m from one point to the next, 2026-12-30.) And points 25 m apart over 1.5 km: the lowest third of them against the highest, round each.
#[test]
fn a_meadow_s_valleys_are_round_and_green() {
    const APART: f64 = 1.25;
    const SIDE: usize = 121;
    let pool = Pool::for_this_computer();
    let mut ground = Ground::new(96);
    let mut worlds = Worlds::new(1, 512, pool.threads());
    let id = worlds.ask(Which::gate(3000), Need::Ahead, &pool).expect("a slot");
    for (lat, lon) in [(38.9903, -26.8894), (38.92589, -29.14496), (37.52682, -68.66083)] {
        let since = Instant::now();
        // (How high it stands there, how much of it is dry grass and how much green.)
        let mut there = |east: f64, north: f64| loop {
            let w = worlds.get(id).expect("asked for");
            let mut at = way_on_planet(3000, lat, lon);
            if let Some(p) = w.placed().filter(|_| w.ready()) {
                let a_metre = (1.0 / f64::from(p.numbers.R_)).to_degrees();
                at = way_on_planet(3000, lat + north * a_metre, lon + east * a_metre / lat.to_radians().cos());
                let d = p.globe.from_map(at);
                if ground.hold(p, d, |k| w.squares.get(k)) {
                    let of = ground.covers(p, d, 1.0).shares;
                    return (ground.here(p, d).bed, of[6], of[5]);
                }
            }
            assert!(since.elapsed() < Duration::from_secs(90), "{lat} {lon}: its squares never came");
            worlds.beat(&[(id, Eye { at, high: 0.0, reach: 0.4 })], &pool);
            std::thread::sleep(Duration::from_millis(1));
        };
        let off = |k: usize, n: usize, apart: f64| (k as f64 - n as f64 / 2.0) * apart;
        let high: Vec<f64> = (0..SIDE * SIDE).map(|k| there(off(k % SIDE, SIDE, APART), off(k / SIDE, SIDE, APART)).0).collect();
        let bend = |k: usize, step: usize| (high[k - step] - 2.0 * high[k] + high[k + step]).abs();
        let most = (SIDE..SIDE * (SIDE - 1)).filter(|k| (1..SIDE - 1).contains(&(k % SIDE))).map(|k| bend(k, 1).max(bend(k, SIDE))).fold(0.0, f64::max);

        const WIDE: usize = 60;
        const ROUND: usize = 6;
        let far: Vec<(f64, f32, f32)> = (0..WIDE * WIDE).map(|k| there(off(k % WIDE, WIDE, 25.0), off(k / WIDE, WIDE, 25.0))).collect();
        // (How far over the mean of the 300 m round it: its valleys, not its country's slope.)
        let mut over: Vec<(f64, f32, f32)> = Vec::new();
        for j in ROUND..WIDE - ROUND {
            for i in ROUND..WIDE - ROUND {
                let round = (j - ROUND..=j + ROUND).flat_map(|y| (i - ROUND..=i + ROUND).map(move |x| y * WIDE + x));
                let mean = round.map(|k| far[k].0).sum::<f64>() / ((2 * ROUND + 1) * (2 * ROUND + 1)) as f64;
                let one = far[j * WIDE + i];
                over.push((one.0 - mean, one.1, one.2));
            }
        }
        over.sort_by(|a, b| a.0.total_cmp(&b.0));
        let third = over.len() / 3;
        let green = |v: &[(f64, f32, f32)]| v.iter().map(|o| f64::from(o.2)).sum::<f64>() / v.iter().map(|o| f64::from(o.1 + o.2)).sum::<f64>();
        let (low, top, all) = (green(&over[..third]), green(&over[2 * third..]), green(&over));
        println!("{lat} {lon}: bent by {most:.2} m at the most; green in {low:.2} of its low grass, {top:.2} of its high, {all:.3} of it all");
        assert!(most < 0.4, "a crest like a knife's at {lat} {lon}: bent by {most:.2} m within {APART}");
        assert!(low > top + 0.1, "{lat} {lon}: its valleys no greener than its tops, {low:.2} and {top:.2}");
    }
}
