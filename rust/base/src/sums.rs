pub use libm::{acos, asin, atan, atan2, cbrt, cos, cosh, exp, expm1, hypot, log, log1p, log2, log10, pow, sin, sinh, tan, tanh};

pub fn sqrt(x: f64) -> f64 {
    x.sqrt()
}
pub fn sin_cos(x: f64) -> (f64, f64) {
    (sin(x), cos(x))
}
/// Between two, by a share from 0 to 1.
pub fn mix(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}
pub fn smooth(lo: f64, hi: f64, x: f64) -> f64 {
    let t = ((x - lo) / (hi - lo)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// The nearest whole number, a half up: JavaScript's `Math.round`.
pub fn round(x: f64) -> f64 {
    let down = x.floor();
    if x - down >= 0.5 { down + 1.0 } else { down }
}
/// Rounded to so many places after the point, as `Number(x.toFixed(places))`: by what the number is, not by what it was meant to be.
pub fn fixed(x: f64, places: usize) -> f64 {
    let near = format!("{x:.places$}").parse().unwrap_or(x);
    // (A half exactly goes away from 0 there, to the even here.)
    let step = 10f64.powi(-(places as i32));
    let other: f64 = format!("{:.places$}", near + step.copysign(x)).parse().unwrap_or(near);
    if x.abs() < 1e15 && (near - x).abs() == (other - x).abs() { other } else { near }
}
/// So many figures, as `Number(x.toPrecision(figures))`.
pub fn precise(x: f64, figures: usize) -> f64 {
    format!("{x:.*e}", figures.saturating_sub(1)).parse().unwrap_or(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_as_today() {
        assert_eq!([round(2.5), round(-2.5), round(0.499_999_999_999_999_94), round(-0.2)], [3.0, -2.0, 0.0, -0.0]);
        assert_eq!([fixed(1.005, 2), fixed(2.5, 0), fixed(-2.5, 0), fixed(0.125, 2), fixed(8.345, 2)], [1.0, 3.0, -3.0, 0.13, 8.35]);
        assert_eq!([precise(123.456, 3), precise(0.001_234_5, 2), precise(1e21, 3)], [123.0, 0.0012, 1e21]);
    }

    #[test]
    fn the_same_bits_everywhere() {
        let mut sum = 0u64;
        for k in 1..20_000 {
            let x = f64::from(k) * 0.001_37;
            for v in [sin(x), cos(x), exp(-x), log(x), pow(x, 1.7), acos(x % 1.0), atan2(x, 3.0 - x), cbrt(x), tanh(x), sqrt(x)] {
                sum = (sum ^ v.to_bits()).wrapping_mul(0x0100_0000_01b3).rotate_left(5);
            }
        }
        assert_eq!(sum, SUM, "{sum:#x}");
    }
    const SUM: u64 = 0x89c946700eaaf591;
}
