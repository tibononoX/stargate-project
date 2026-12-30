//! A low sun's light through a world's air, in its true colours: what the land, the far hills, the sky and the eye all read it by (docs/rust-plan/15-the-new-light, part 12).
//! By day the airs' three numbers give the sky a true one has; with the sun low they miss how ozone takes orange light, and a dusk's deep blue came out lilac. There the
//! four of the rim are taken (`rim.rs`), summed by what this air is made of and how thick it is, its light's way bent; between the two by degrees, where they are alike.
use base::num::V4;
use base::sums::{exp, log, smooth};

use super::V3;
use super::air::{AirLayers, SUN_WIDE, TABLE, high_of, sun_of, sun_path};
use super::rim::{Turns, colour};

/// The sines of a sun's height between which the one gives way to the other: 5 and 15 degrees. Worked out for four airs, neither is further than 3 (CIELAB) from the true sky
/// at 10. `lowSun.wgsl` `rimLow_` has the same.
const LOW: [f64; 2] = [0.087, 0.259];
/// The deepest a colour is told: nothing of it is left.
const DARK: f64 = 60.0;
/// How much of the four's sum is taken at that height of a sun (its sine).
pub fn low(sine: f64) -> f64 {
    1.0 - smooth(LOW[0], LOW[1], sine)
}

impl Turns {
    /// `sun_path` in its true colours: from so high towards a sun, its height's sine `sine`, what this air (`a`: the one these are of) takes, as its optical depth, and how much
    /// of the disc shows.
    pub fn path(&self, a: &AirLayers, high: f64, sine: f64) -> (V3, f64) {
        let much = low(sine);
        if much <= 0.0 {
            return sun_path(a, high, sine, SUN_WIDE);
        }
        let (deep, shows) = self.0.deep(high.max(0.0), sine);
        let new = colour(deep.map(|d| exp(-d))).map(|c| if c > 0.0 { (-log(c)).clamp(0.0, DARK) } else { DARK });
        if much >= 1.0 {
            return (new, shows);
        }
        let (old, was) = sun_path(a, high, sine, SUN_WIDE);
        (core::array::from_fn(|c| old[c] + (new[c] - old[c]) * much), was + (shows - was) * much)
    }
    /// What is left of its light there (`sun_left`).
    pub fn left(&self, a: &AirLayers, high: f64, sine: f64) -> V3 {
        let (depth, shows) = self.path(a, high, sine);
        depth.map(|d| shows * exp(-d))
    }
    /// On the land (`sun_on_land`): a world without water's heights are over its lowest ground, whose horizon its sun sets at.
    pub fn on_land(&self, a: &AirLayers, high: f64, sine: f64, dry: bool) -> V3 {
        let left = self.left(a, high, sine);
        if !dry {
            return left;
        }
        let shows = self.path(a, 0.0, sine).1;
        left.map(|c| c * shows)
    }
    /// The card's table of it (`air_mass_table`; `sunThrough`): a row a height, by the sine of the sun's.
    pub fn table(&self, a: &AirLayers) -> Vec<V4<f32>> {
        let at = |k: usize| {
            let (high, sine) = (high_of((k / TABLE[0]) as f64 / (TABLE[1] - 1) as f64, a.top), sun_of((k % TABLE[0]) as f64 / (TABLE[0] - 1) as f64));
            let (depth, shows) = self.path(a, high, sine);
            let d = depth.map(|d| d.min(6e4) as f32);
            V4::new(d[0], d[1], d[2], shows as f32)
        };
        (0..TABLE[0] * TABLE[1]).map(at).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::{Atmosphere, Gases};
    use crate::light::air::{densities, sun_left, takes_at};
    use crate::light::atmosphere::{EARTH_DAY, optics};
    use crate::light::{each, lum};

    /// An air's layers over 6,371 km, as `air_layers` makes the Earth's.
    fn layers(of: &Atmosphere) -> AirLayers {
        let (r, o) = (6.371e6, optics(of));
        let (gas, dust, haze, ozone) = (8000.0 / r, 1500.0 / r, 4000.0 / r, [25_000.0 / r, 15_000.0 / r]);
        AirLayers {
            gas,
            dust,
            haze,
            ozone,
            top: 115_000.0 / r,
            glow: [95_000.0 / r, 10_000.0 / r],
            gas_scatters: o.rayleigh.map(|c| c / gas),
            gas_takes: each(|c| (o.rayleigh[c] + o.absorb[c] - o.ozone[c]) / gas),
            ozone_takes: [0.85, 1.0, 0.06].map(|c| o.ozone[1] * c / ozone[1]),
            dust_scatters: each(|c| o.dust[c] * [0.97, 0.85, 0.6][c] / dust),
            dust_takes: o.dust.map(|c| c / dust),
            haze_scatters: o.haze.map(|c| 0.95 * c / haze),
            haze_takes: o.haze.map(|c| c / haze),
            dust_g: [0.62, 0.7, 0.8],
            haze_g: 0.75,
        }
    }
    struct World(AirLayers, Turns);
    fn world(change: impl Fn(&mut Atmosphere)) -> World {
        let mut air = EARTH_DAY;
        change(&mut air);
        let a = layers(&air);
        World(a, Turns::of(&a, 1.0))
    }
    impl World {
        /// A sun so high, degrees, as the ground has its light.
        fn sun(&self, up: f64) -> V3 {
            self.1.left(&self.0, 0.0, up.to_radians().sin())
        }
        /// The sky overhead, its sun so high, degrees: scattered once, as `airLight` sums it.
        fn overhead(&self, up: f64) -> V3 {
            let (a, mut thr, mut sum) = (&self.0, [1.0; 3], [0.0; 3]);
            let dt = a.top / 200.0;
            for k in 0..200 {
                let high = (f64::from(k) + 0.5) * dt;
                let (n, sun) = (densities(a, high), self.1.left(a, high, up.to_radians().sin()));
                let takes = takes_at(a, n);
                for c in 0..3 {
                    sum[c] += thr[c] * sun[c] * (a.gas_scatters[c] * n[0] + a.dust_scatters[c] * n[1] + a.haze_scatters[c] * n[2]) * dt;
                    thr[c] *= exp(-takes[c] * dt);
                }
            }
            sum
        }
    }
    fn hue(c: V3) -> V3 {
        let l = lum(c);
        c.map(|v| v / l)
    }

    /// The day is as it was, to the last bit; from there down to a sun that has set, no step.
    #[test]
    fn the_day_is_as_it_was_and_the_dusk_comes_by_degrees() {
        let w = world(|_| ());
        for up in [15.1, 20.0, 45.0, 90.0f64] {
            assert_eq!(w.sun(up), sun_left(&w.0, 0.0, up.to_radians().sin()));
        }
        let all: Vec<V3> = (0..1800).map(|k| w.sun(17.0 - 0.01 * f64::from(k))).collect();
        assert!(all.windows(2).all(|p| (0..3).all(|c| (p[0][c] - p[1][c]).abs() < 0.012)), "a hundredth of a degree is never seen");
        assert!(all.iter().flatten().all(|c| c.is_finite() && (0.0..=1.0).contains(c)) && all[1799] == [0.0; 3]);
        // (Between the two sums, where one gives way to the other, they are alike.)
        let (old, new) = (sun_left(&w.0, 0.0, 0.1736), colour(w.1.0.deep(0.0, 0.1736).0.map(|d| exp(-d))));
        assert!((lum(new) / lum(old) - 1.0).abs() < 0.06, "{old:?} {new:?}");
    }
    /// Every colour of a dusk is its own air's (the owner, 2026-12-30: "make sure the actual colors you see are tied to atmosphere composition and density").
    #[test]
    fn a_dusks_colours_are_its_airs() {
        let earth = world(|_| ());
        let say = |name: &str, w: &World| println!("{name}: sun 1 degree up {:.3?}, overhead at 4 under {:.2?}", w.sun(1.0), hue(w.overhead(-4.0)));
        let red = |c: V3| c[0] / c[2].max(1e-9);
        // How dense it is: a thin air's sun sets near white, a thick one's red and dim.
        let (thin, thick) = (world(|a| a.pressure = 0.1), world(|a| a.pressure = 3.0));
        assert!(red(thin.sun(1.0)) < red(earth.sun(1.0)) && red(earth.sun(3.0)) < red(thick.sun(3.0)));
        assert!(lum(thin.sun(1.0)) > 1.5 * lum(earth.sun(1.0)) && lum(earth.sun(1.0)) > 3.0 * lum(thick.sun(1.0)));
        // Its oxygen makes its ozone, whose blue is the dusk's overhead: without it, paler and redder.
        let no_ozone = world(|a| a.gases = Gases { n2: 0.99, ar: 0.01, o2: 0.0, ..a.gases });
        let (with, none) = (hue(earth.overhead(-4.0)), hue(no_ozone.overhead(-4.0)));
        assert!(with[0] < 0.8 * none[0] && with[2] > 1.5 * none[2], "{with:?} {none:?}");
        // Methane takes red, sulphur dioxide blue; dust and haze redden.
        let methane = world(|a| a.gases.ch4 = 0.03);
        assert!(methane.sun(3.0)[0] / methane.sun(3.0)[1] < 0.9 * earth.sun(3.0)[0] / earth.sun(3.0)[1]);
        let sulphur = world(|a| a.gases.so2 = 0.02);
        assert!(red(sulphur.sun(5.0)) > 1.5 * red(earth.sun(5.0)) && red(sulphur.overhead(0.0)) > red(earth.overhead(0.0)));
        let (dusty, hazy) = (world(|a| a.dust = 0.3), world(|a| a.haze = 0.2));
        assert!(lum(dusty.sun(3.0)) < 0.6 * lum(earth.sun(3.0)) && red(hazy.sun(3.0)) > 1.5 * red(earth.sun(3.0)));
        for (name, w) in [("Earth's", &earth), ("a tenth as thick", &thin), ("three times", &thick), ("no oxygen", &no_ozone), ("methane", &methane), ("sulphur", &sulphur), ("dust", &dusty), ("haze", &hazy)] {
            say(name, w);
        }
    }
    /// No air: nothing taken, at any height of its sun.
    #[test]
    fn no_air_takes_nothing() {
        let w = world(|a| a.pressure = 0.0);
        assert!([0.5, 3.0, 10.0, 60.0].iter().all(|up| w.sun(*up).iter().all(|c| (c - 1.0).abs() < 1e-3)), "{:?}", w.sun(3.0));
    }
}
