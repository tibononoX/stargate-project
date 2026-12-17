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

#[cfg(test)]
mod tests {
    use super::*;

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
