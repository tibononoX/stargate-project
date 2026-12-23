//! The sine and the cosine as today's are, to the bit: V8's own (its `ieee754::sin` and `cos`, the first fdlibm's), which `base::sums`' (musl's)
//! are not in some 1 of 100: theirs is a later cosine between 0.3 and 0.79, and the model's corners hang on the last place (two that are the same
//! corner to the bit are sent to the card once). Past a million quarter turns, `base::sums`' own.
use base::sums;

fn bits(hex: u64) -> f64 {
    f64::from_bits(hex)
}
fn high(x: f64) -> u32 {
    (x.to_bits() >> 32) as u32
}
const S: [u64; 6] = [0xBFC5_5555_5555_5549, 0x3F81_1111_1110_F8A6, 0xBF2A_01A0_19C1_61D5, 0x3EC7_1DE3_57B1_FE7D, 0xBE5A_E5E6_8A2B_9CEB, 0x3DE5_D93A_5ACF_D57C];
const C: [u64; 6] = [0x3FA5_5555_5555_554C, 0xBF56_C16C_16C1_5177, 0x3EFA_01A0_19CB_1590, 0xBE92_7E4F_809C_52AD, 0x3E21_EE9E_BDB4_B1C4, 0xBDA8_FAE9_BE88_38D4];
/// The sine of `x + y` within an eighth of a turn of 0 (`y` what `x` leaves out, where there is any: `tail`).
fn kernel_sin(x: f64, y: f64, tail: bool) -> f64 {
    if high(x) & 0x7fff_ffff < 0x3e40_0000 && x as i32 == 0 {
        return x;
    }
    let z = x * x;
    let v = z * x;
    let r = bits(S[1]) + z * (bits(S[2]) + z * (bits(S[3]) + z * (bits(S[4]) + z * bits(S[5]))));
    if tail { x - ((z * (0.5 * y - v * r) - y) - v * bits(S[0])) } else { x + v * (bits(S[0]) + z * r) }
}
fn kernel_cos(x: f64, y: f64) -> f64 {
    let ix = high(x) & 0x7fff_ffff;
    if ix < 0x3e40_0000 && x as i32 == 0 {
        return 1.0;
    }
    let z = x * x;
    let r = z * (bits(C[0]) + z * (bits(C[1]) + z * (bits(C[2]) + z * (bits(C[3]) + z * (bits(C[4]) + z * bits(C[5]))))));
    if ix < 0x3FD3_3333 {
        return 1.0 - (0.5 * z - (z * r - x * y));
    }
    let qx = if ix > 0x3fe9_0000 { 0.28125 } else { f64::from_bits(u64::from(ix - 0x0020_0000) << 32) };
    let (iz, a) = (0.5 * z - qx, 1.0 - qx);
    a - (iz - (z * r - x * y))
}
/// The high halves of the first 32 quarter turns: by them a number is known to lie far enough from one.
const QUARTERS: [u32; 32] = [
    0x3FF9_21FB,
    0x4009_21FB,
    0x4012_D97C,
    0x4019_21FB,
    0x401F_6A7A,
    0x4022_D97C,
    0x4025_FDBB,
    0x4029_21FB,
    0x402C_463A,
    0x402F_6A7A,
    0x4031_475C,
    0x4032_D97C,
    0x4034_6B9C,
    0x4035_FDBB,
    0x4037_8FDB,
    0x4039_21FB,
    0x403A_B41B,
    0x403C_463A,
    0x403D_D85A,
    0x403F_6A7A,
    0x4040_7E4C,
    0x4041_475C,
    0x4042_106C,
    0x4042_D97C,
    0x4043_A28C,
    0x4044_6B9C,
    0x4045_34AC,
    0x4045_FDBB,
    0x4046_C6CB,
    0x4047_8FDB,
    0x4048_58EB,
    0x4049_21FB,
];
/// A quarter turn in three parts and what each leaves out.
const PARTS: [(u64, u64); 3] = [(0x3FF9_21FB_5440_0000, 0x3DD0_B461_1A62_6331), (0x3DD0_B461_1A60_0000, 0x3BA3_198A_2E03_7073), (0x3BA3_198A_2E00_0000, 0x397B_839A_2520_49C1)];
const PER_QUARTER: u64 = 0x3FE4_5F30_6DC9_C883;
/// How many quarter turns to take off, and what is left, in two numbers. Nothing where the number is too great for this way.
fn quarters(x: f64) -> Option<(i32, f64, f64)> {
    let ix = high(x) & 0x7fff_ffff;
    let part = |k: usize| (bits(PARTS[k].0), bits(PARTS[k].1));
    if ix <= 0x4002_d97c {
        let sign = if x > 0.0 { 1.0 } else { -1.0 };
        let mut z = x - sign * part(0).0;
        let t = if ix == 0x3ff9_21fb {
            z -= sign * part(1).0;
            part(1).1
        } else {
            part(0).1
        };
        let y0 = z - sign * t;
        return Some((sign as i32, y0, (z - y0) - sign * t));
    }
    if ix > 0x4139_21fb {
        return None;
    }
    let t = x.abs();
    let n = (t * bits(PER_QUARTER) + 0.5) as i32;
    let of = f64::from(n);
    let (mut r, mut w) = (t - of * part(0).0, of * part(0).1);
    let mut y0 = r - w;
    let lost = |y0: f64| (ix >> 20) as i32 - ((high(y0) >> 20) & 0x7ff) as i32;
    if !(n < 32 && ix != QUARTERS[(n - 1) as usize]) && lost(y0) > 16 {
        for (k, most) in [(1, 49), (2, i32::MAX)] {
            let was = r;
            w = of * part(k).0;
            r = was - w;
            w = of * part(k).1 - ((was - r) - w);
            y0 = r - w;
            if lost(y0) <= most {
                break;
            }
        }
    }
    let y1 = (r - y0) - w;
    Some(if x < 0.0 { (-n, -y0, -y1) } else { (n, y0, y1) })
}
/// JavaScript's `Math.sin`.
pub fn sin(x: f64) -> f64 {
    if high(x) & 0x7fff_ffff <= 0x3fe9_21fb {
        return kernel_sin(x, 0.0, false);
    }
    let Some((n, y0, y1)) = quarters(x) else { return sums::sin(x) };
    match n & 3 {
        0 => kernel_sin(y0, y1, true),
        1 => kernel_cos(y0, y1),
        2 => -kernel_sin(y0, y1, true),
        _ => -kernel_cos(y0, y1),
    }
}
/// JavaScript's `Math.cos`.
pub fn cos(x: f64) -> f64 {
    if high(x) & 0x7fff_ffff <= 0x3fe9_21fb {
        return kernel_cos(x, 0.0);
    }
    let Some((n, y0, y1)) = quarters(x) else { return sums::cos(x) };
    match n & 3 {
        0 => kernel_cos(y0, y1),
        1 => -kernel_sin(y0, y1, true),
        2 => -kernel_cos(y0, y1),
        _ => kernel_sin(y0, y1, true),
    }
}
