use std::fmt;

use base::sums::round;
use serde::{Deserialize, Deserializer, Serialize, Serializer, de::Error};

/// From 0 to 255 each, whole or not.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Rgb {
    pub r: f64,
    pub g: f64,
    pub b: f64,
}
pub const fn rgb(r: f64, g: f64, b: f64) -> Rgb {
    Rgb { r, g, b }
}

/// `0xrrggbb`; told as `#rrggbb`.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Hex(pub u32);

impl Hex {
    pub const fn rgb(self) -> Rgb {
        Rgb { r: ((self.0 >> 16) & 255) as f64, g: ((self.0 >> 8) & 255) as f64, b: (self.0 & 255) as f64 }
    }
    /// The nearest whole colour.
    pub fn of(c: Rgb) -> Hex {
        let one = |n: f64| round(0f64.max(255f64.min(n))) as u32;
        Hex(one(c.r) << 16 | one(c.g) << 8 | one(c.b))
    }
}
impl fmt::Display for Hex {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "#{:06x}", self.0)
    }
}
impl Serialize for Hex {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        to.collect_str(self)
    }
}
impl<'de> Deserialize<'de> for Hex {
    fn deserialize<D: Deserializer<'de>>(from: D) -> Result<Hex, D::Error> {
        let s = String::deserialize(from)?;
        s.strip_prefix('#').filter(|d| d.len() == 6).and_then(|d| u32::from_str_radix(d, 16).ok()).map(Hex).ok_or_else(|| D::Error::custom("not #rrggbb"))
    }
}

/// Hue in degrees, from 0 to under 360; saturation and lightness from 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Hsl {
    pub h: f64,
    pub s: f64,
    pub l: f64,
}
pub fn to_hsl(c: Rgb) -> Hsl {
    let (r, g, b) = (c.r / 255.0, c.g / 255.0, c.b / 255.0);
    let (max, min) = (r.max(g).max(b), r.min(g).min(b));
    let l = (max + min) / 2.0;
    let d = max - min;
    if d == 0.0 {
        return Hsl { h: 0.0, s: 0.0, l };
    }
    let s = d / (1.0 - (2.0 * l - 1.0).abs());
    let h = 60.0
        * if max == r {
            ((g - b) / d) % 6.0
        } else if max == g {
            (b - r) / d + 2.0
        } else {
            (r - g) / d + 4.0
        };
    Hsl { h: if h < 0.0 { h + 360.0 } else { h }, s, l }
}
