//! From which season on each tree has snow on it, from a world's seed alone.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::woods::Woods;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// Each tree is told from which season on snow lies on it (draw/shaders/snowed.wgsl): none round a jungle's gate; in the middle of a taiga, what its place's year says,
/// to a tenth of the way from its winter to its summer once each one's own part of a step is taken off.
#[test]
fn snow_is_told_by_the_cold() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let mut round_the_gate = Woods::new(p.mapped.map.size);
    assert!(round_the_gate.hold(&p, [0.0, 1.0, 0.0], 60.0, 9));
    assert!(round_the_gate.standing().count() > 10 && round_the_gate.standing().all(|t| t.snow == 0), "snow at a gate that has none");
    let (map, n) = (&p.mapped.map, p.mapped.map.size);
    let taiga = world::numbers::covers::covers_of(map);
    let cells = (0..taiga.len()).filter(|i| taiga[*i] == Some(world::map::covers::QuickBiome::Taiga));
    let (mut found, mut off) = (0, 0f64);
    for cell in cells.step_by(29) {
        let middle = |v: usize| (v as f64 + 0.5) / n as f64;
        let up = p.globe.from_map(world::map::ways::face_way(cell / (n * n), middle(cell % n), middle(cell / n % n)));
        let mut woods = Woods::new(n);
        assert!(woods.hold(&p, up, 60.0, 9));
        let told: Vec<f64> = woods.standing().filter(|t| (1..15).contains(&t.snow)).map(|t| {
            let share = ((t.turn / std::f64::consts::FRAC_PI_2).fract() - 0.15) / 0.7;
            (f64::from(t.snow) - 0.5 - share) * 2.2 / 14.0 - 1.1
        }).collect();
        if told.len() < 10 {
            continue;
        }
        let mean = told.iter().sum::<f64>() / told.len() as f64;
        assert!(told.iter().all(|t| (t - mean).abs() < 0.3), "a wood that whitens all at odds: {told:?}");
        let says = (-1.0 - f64::from(map.cells[4 * cell + 1])) / f64::from(map.climate[4 * cell]).abs();
        (found, off) = (found + 1, off + (mean - says).abs());
    }
    println!("{found} taigas, their snow {:.3} of a season off their places' own", off / f64::from(found));
    assert!(found > 1 && off / f64::from(found) < 0.25);
}
