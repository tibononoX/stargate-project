pub use libm::{acos, asin, asinh, atan, atan2, cbrt, cos, cosh, exp, expm1, hypot, log, log1p, log2, log10, pow, sin, sinh, tan, tanh};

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

/// How far apart two lie, one so far along each of two ways: by a plain square root. For what is worked out by the thousand in a frame, of things near one
/// another: `hypot` holds for any numbers there are and to the last bit, and in a page, which has no instruction for what it is made of, took a fifth
/// of the frame.
pub fn far(x: f64, y: f64) -> f64 {
    (x * x + y * y).sqrt()
}

/// The length of so many, to the bit as V8's `Math.hypot` makes it.
pub fn length<const N: usize>(of: [f64; N]) -> f64 {
    let most = of.iter().fold(0f64, |most, v| most.max(v.abs()));
    if most == 0.0 {
        return 0.0;
    }
    let (mut sum, mut lost) = (0.0, 0.0);
    for v in of {
        let n = v.abs() / most;
        let more = n * n - lost;
        let next = sum + more;
        lost = (next - sum) - more;
        sum = next;
    }
    f64::sqrt(sum) * most
}

/// A number and what it leaves out: their sum is told to some 106 bits.
type Two = (f64, f64);
const fn sum2(a: f64, b: f64) -> Two {
    let s = a + b;
    let t = s - a;
    (s, (a - (s - t)) + (b - t))
}
const fn product2(a: f64, b: f64) -> Two {
    const fn halves(a: f64) -> Two {
        let c = 134_217_729.0 * a;
        let hi = c - (c - a);
        (hi, a - hi)
    }
    let p = a * b;
    let ((ah, al), (bh, bl)) = (halves(a), halves(b));
    (p, ((ah * bh - p) + ah * bl + al * bh) + al * bl)
}
const fn plus(a: Two, b: Two) -> Two {
    let (s, e) = sum2(a.0, b.0);
    let (t, f) = sum2(a.1, b.1);
    let (s, e) = sum2(s, e + t);
    sum2(s, e + f)
}
const fn times(a: Two, b: Two) -> Two {
    let (p, e) = product2(a.0, b.0);
    sum2(p, e + (a.0 * b.1 + a.1 * b.0))
}
const fn over(a: Two, b: Two) -> Two {
    let q = a.0 / b.0;
    let r = plus(a, times((-q, 0.0), b));
    let q2 = r.0 / b.0;
    let r = plus(r, times((-q2, 0.0), b));
    plus(sum2(q, q2), (r.0 / b.0, 0.0))
}
const fn one_over(n: f64) -> Two {
    over((1.0, 0.0), (n, 0.0))
}
const LN2: Two = (std::f64::consts::LN_2, 2.319_046_813_846_299_6e-17);

/// A whole power of 2 with what is left of the number, from 0.71 to 1.41.
fn parted(x: f64) -> (f64, f64) {
    let bits = x.to_bits();
    let (power, part) = (f64::from((bits >> 52) as u32) - 1023.0, f64::from_bits(bits & 0x000f_ffff_ffff_ffff | 0x3ff0_0000_0000_0000));
    if part > std::f64::consts::SQRT_2 { (power + 1.0, part / 2.0) } else { (power, part) }
}
fn log2two(x: f64) -> Two {
    const ODD: [Two; 5] = [(1.0, 0.0), one_over(3.0), one_over(5.0), one_over(7.0), one_over(9.0)];
    let (power, m) = parted(x);
    let s = over((m - 1.0, 0.0), sum2(m, 1.0));
    let z = times(s, s);
    let rest = (5..17).rev().fold(0.0, |sum, k| sum * z.0 + 1.0 / f64::from(2 * k + 1));
    let sum = ODD.iter().rev().fold((rest, 0.0), |sum, odd| plus(*odd, times(z, sum)));
    let part = times(s, sum);
    plus(times((power, 0.0), LN2), (2.0 * part.0, 2.0 * part.1))
}
fn exp2two(t: Two) -> f64 {
    const FACTORIALS: [Two; 4] = [(1.0, 0.0), (0.5, 0.0), one_over(6.0), one_over(24.0)];
    let k = round(t.0 / LN2.0);
    let r = plus(t, times((-k, 0.0), LN2));
    let r = (r.0 / 16.0, r.1 / 16.0);
    let rest = (6..13).rev().fold(1.0, |sum, n| 1.0 + sum * r.0 / f64::from(n)) / 120.0;
    let mut q = times(r, FACTORIALS.iter().rev().fold((rest, 0.0), |sum, f| plus(*f, times(r, sum))));
    for _ in 0..4 {
        q = plus((2.0 * q.0, 2.0 * q.1), times(q, q));
    }
    plus((1.0, 0.0), q).0 * f64::from_bits(((k as i64 + 1023) as u64) << 52)
}
/// `x` to the `y`th, the nearest number there is to it, as V8's is (but in some 4 of 10,000); `pow` is another in 6 of 100.
/// What is rounded to so many figures, or goes round for a million years, needs it.
pub fn power(x: f64, y: f64) -> f64 {
    if y == 2.0 {
        return x * x;
    }
    if !(1e-300..1e300).contains(&x) || !y.is_finite() {
        return pow(x, y);
    }
    let t = times(log2two(x), (y, 0.0));
    if t.0.abs() < 690.0 { exp2two(t) } else { pow(x, y) }
}

/// The nearest whole number, a half up: JavaScript's `Math.round`.
pub fn round(x: f64) -> f64 {
    let down = x.floor();
    if x - down >= 0.5 { down + 1.0 } else { down }
}
/// A hair away from 0, where it stands halfway between two: JavaScript takes the farther from 0, the text of here the even one.
fn off_the_half(x: f64, half: bool) -> f64 {
    if half && x.is_finite() { f64::from_bits(x.to_bits() + 1) } else { x }
}
/// Rounded to so many places after the point, as `Number(x.toFixed(places))`: by what the number is, not by what it was meant to be.
pub fn fixed(x: f64, places: usize) -> f64 {
    // (Halfway between two is an odd number of the 2^(places + 1)th parts of 1, and none else.)
    let parts = x * 2f64.powi(places as i32 + 1);
    let half = parts.fract() == 0.0 && parts % 2.0 != 0.0;
    let (mut told, x_off) = (Figures { all: [0; 400], n: 0 }, off_the_half(x, half));
    // (Written in place, so that a frame may ask it: no number is so long but by its places.)
    match core::fmt::Write::write_fmt(&mut told, format_args!("{x_off:.places$}")) {
        Ok(()) => core::str::from_utf8(&told.all[..told.n]).ok().and_then(|t| t.parse().ok()).unwrap_or(x),
        Err(_) => format!("{x_off:.places$}").parse().unwrap_or(x),
    }
}
/// A number's figures as they are written, asking for no memory.
struct Figures {
    all: [u8; 400],
    n: usize,
}
impl core::fmt::Write for Figures {
    fn write_str(&mut self, s: &str) -> core::fmt::Result {
        let to = self.all.get_mut(self.n..self.n + s.len()).ok_or(core::fmt::Error)?;
        to.copy_from_slice(s.as_bytes());
        self.n += s.len();
        Ok(())
    }
}
/// So many figures, as `Number(x.toPrecision(figures))`.
pub fn precise(x: f64, figures: usize) -> f64 {
    let after = figures.saturating_sub(1);
    // (Only a number of few parts of 1 can stand halfway: all its figures are told, and read.)
    let half = (x * 2f64.powi(24)).fract() == 0.0 && {
        let all = format!("{:.60e}", x.abs());
        let rest = all.split('e').next().and_then(|d| d.get(after + 2..)).unwrap_or("");
        rest.starts_with('5') && rest[1..].bytes().all(|d| d == b'0')
    };
    format!("{:.after$e}", off_the_half(x, half)).parse().unwrap_or(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rounded_as_today() {
        assert_eq!([round(2.5), round(-2.5), round(0.499_999_999_999_999_94), round(-0.2)], [3.0, -2.0, 0.0, -0.0]);
        assert_eq!([fixed(1.005, 2), fixed(2.5, 0), fixed(-2.5, 0), fixed(0.125, 2), fixed(8.345, 2)], [1.0, 3.0, -3.0, 0.13, 8.35]);
        assert_eq!([fixed(0.975, 2), fixed(0.185, 2), fixed(1.155, 2), fixed(-0.375, 2), fixed(0.0, 2)], [0.97, 0.18, 1.16, -0.38, 0.0]);
        assert_eq!([precise(123.456, 3), precise(0.001_234_5, 2), precise(1e21, 3)], [123.0, 0.0012, 1e21]);
        assert_eq!([precise(2.5, 1), precise(-0.125, 2), precise(1.155, 3), precise(1250.0, 2), precise(0.0, 3)], [3.0, -0.13, 1.16, 1300.0, 0.0]);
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
