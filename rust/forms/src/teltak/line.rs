//! What the Tel'tak's shapes are drawn with: a smooth line through places, and the sheet stretched between four lines (Coons).
use crate::jumper::V3;
use crate::jumper::mesh::{add, mul, sub};
use base::sums::length;

pub fn mix(a: V3, b: V3, t: f64) -> V3 {
    add(mul(a, 1.0 - t), mul(b, t))
}

/// A smooth line through places, gone along by its length from the first to the last, 0 to 1.
#[derive(Clone, Debug)]
pub struct Line {
    places: Vec<V3>,
    /// How far along it each is, and the way it goes there.
    along: Vec<f64>,
    ways: Vec<V3>,
}
impl Line {
    pub fn through(places: &[V3]) -> Line {
        let n = places.len();
        let mut along = vec![0.0];
        for w in places.windows(2) {
            along.push(along[along.len() - 1] + length(sub(w[1], w[0])));
        }
        let leg = |i: usize| mul(sub(places[i + 1], places[i]), 1.0 / (along[i + 1] - along[i]));
        let ways = (0..n)
            .map(|i| match i {
                0 => leg(0),
                _ if i == n - 1 => leg(n - 2),
                _ => {
                    let (a, b) = (along[i] - along[i - 1], along[i + 1] - along[i]);
                    mix(leg(i - 1), leg(i), a / (a + b))
                }
            })
            .collect();
        Line { places: places.to_vec(), along, ways }
    }
    pub fn long(&self) -> f64 {
        self.along[self.along.len() - 1]
    }
    pub fn at(&self, t: f64) -> V3 {
        let s = t.clamp(0.0, 1.0) * self.long();
        let i = (1..self.along.len() - 1).find(|i| s <= self.along[*i]).unwrap_or(self.along.len() - 1);
        let h = self.along[i] - self.along[i - 1];
        let u = (s - self.along[i - 1]) / h;
        let (u2, u3) = (u * u, u * u * u);
        let parts = [
            mul(self.places[i - 1], 2.0 * u3 - 3.0 * u2 + 1.0),
            mul(self.ways[i - 1], (u3 - 2.0 * u2 + u) * h),
            mul(self.places[i], 3.0 * u2 - 2.0 * u3),
            mul(self.ways[i], (u3 - u2) * h),
        ];
        parts.into_iter().fold([0.0; 3], add)
    }
}

/// A line gone along from 0 to 1.
pub type Along = Box<dyn Fn(f64) -> V3>;
/// A sheet by its two numbers, 0 to 1 each: along its top and its foot, then from its top down to its foot.
pub type Over = Box<dyn Fn(f64, f64) -> V3>;

pub fn smooth(places: &[V3]) -> Along {
    let line = Line::through(places);
    Box::new(move |t| line.at(t))
}
pub fn straight(a: V3, b: V3) -> Along {
    Box::new(move |t| mix(a, b, t))
}
/// The sheet between four lines that meet at its corners: its top and its foot, both along it; its fore and its aft edge, both down it.
pub fn between(top: Along, foot: Along, fore: Along, aft: Along) -> Over {
    let ends = [top(0.0), top(1.0), foot(0.0), foot(1.0)];
    Box::new(move |u, v| {
        let (a, b) = (mix(top(u), foot(u), v), mix(fore(v), aft(v), u));
        let c = mix(mix(ends[0], ends[1], u), mix(ends[2], ends[3], u), v);
        sub(add(a, b), c)
    })
}
/// The sheet of straight lines from one line to another.
pub fn ruled(top: Along, foot: Along) -> Over {
    Box::new(move |u, v| mix(top(u), foot(u), v))
}
