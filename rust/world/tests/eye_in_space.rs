//! How open the eye is out in space, by the light that comes there (docs/rust-plan/15-the-new-light, part 12).
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;

use frame::sky_of;
use rules::light::lum;
use rules::light::sky_light::SkyLight;
use world::sky::eye::{Read, Round};
use world::sky::{Eye, Hour};

/// As the sun comes up past the world's edge, what flies out there is no brighter to the eye than in the same sunrise lower down: the eye opens to the light that comes, no further.
#[test]
fn a_ship_in_a_rising_sun_is_as_bright_from_every_height() {
    let sky = sky_of(3000);
    let table = SkyLight { values: vec![[0.0; 3]; 1024], top: sky.air.top };
    let round = Round { reflects: 0.2, lamps: [0.0; 3], sun_seen: 1.0, look: None, room: None };
    let mut h = Hour::default();
    let mut low_down = None;
    for y in [99_000.0, 101_000.0, 150_000.0, 201_000.0, 400_000.0, 2_000_000.0] {
        let eye = Eye { y, high: y, aloft: Some(1.0), ..Eye::GATE };
        let mut seen = |time: f64| {
            sky.at(time, None, &eye, &mut h);
            let comes = lum(sky.sun_out_there(&h, 0, y));
            (h.sun.at[1], comes, comes * sky.wanted(&h, &eye, &table, Some(Read { sky: 1e-6, below: 1e-6 }), &round).open)
        };
        // (Found by quarters of an hour, then the rise by seconds.)
        let start = 1.7972e12;
        let steps: Vec<_> = (0..400).map(|n| start + f64::from(n) * 900_000.0).collect();
        let dark = steps.windows(2).find(|w| seen(w[0]).1 < 1e-9 && seen(w[1]).1 > 1e-9).expect("a sunrise")[0];
        let (mut most, mut told) = ((0.0, 0.0, 0.0), Vec::new());
        for n in 0..450 {
            let at = seen(dark + f64::from(n) * 4000.0);
            if at.2 > most.2 {
                most = at;
            }
            for part in [0.01, 0.05, 0.2, 0.5, 0.9] {
                if at.1 >= part && told.len() < 5 && !told.iter().any(|(p, _): &(f64, f64)| *p == part) {
                    told.push((part, at.2));
                }
            }
        }
        println!("{:4} km: brightest {:.3} where {:.3} comes; {told:.2?}", y / 1000.0, most.2, most.1);
        let low = *low_down.get_or_insert(most.2);
        assert!(most.2 < 1.1 * low, "{y}: {:.3}, {low:.3} from under", most.2);
    }
}
