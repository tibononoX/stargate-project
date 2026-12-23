// A culm's internodes: how long each is, added up, so that a place along it tells how many lie below it. Short at its foot, longest a little under its
// middle, shorter again to its tip (F160: 29 to 58 of them, the longest at 0.4 to 0.5 of their count, their sum a skewed S; the foot's few 1 to 10 cm ~).
use base::sums::{exp, log, power, round};

/// How short its foot's short ones are, against its longest: under this.
pub const SHORT: f64 = 0.35;
/// The least one is, against the longest: a centimetre or so.
const LEAST: f64 = 0.04;
/// How steeply they shorten over its longest, to a third of it or so at its tip.
const FALLS: f64 = 1.9;

/// A culm's nodes, foot to tip: each one's place, a share of its length, 0 first and 1 last (so one more than its internodes); how many are its foot's.
#[derive(Clone, Debug, PartialEq)]
pub struct Joints {
    pub nodes: Vec<f64>,
    pub short: u32,
}
impl Joints {
    /// So many internodes, the longest so far up their count, its foot's first so many short (fewer where
    /// it has few: never past two fifths of the way to its longest, or they would jump from nothing to all).
    pub fn of(many: u32, peak: f64, short: u32) -> Joints {
        let short = short.min((0.4 * peak * f64::from(many)).floor() as u32).max(1);
        // (Rising from its foot as steeply as makes its last short one just short; one smooth top, whatever its two sides.)
        let hump = |u: f64| log(u) + 1.0 - u;
        let rises = log((SHORT - LEAST) / (1.0 - LEAST)) / hump(f64::from(short) / f64::from(many) / peak);
        let long = |k: u32| {
            let u = (f64::from(k) + 0.5) / f64::from(many) / peak;
            LEAST + (1.0 - LEAST) * exp(if u < 1.0 { rises } else { FALLS } * hump(u))
        };
        let sum: f64 = (0..many).map(long).sum();
        let mut nodes = Vec::with_capacity(many as usize + 1);
        let mut at = 0.0;
        nodes.push(0.0);
        for k in 0..many {
            at += long(k) / sum;
            nodes.push(at);
        }
        nodes[many as usize] = 1.0;
        Joints { nodes, short }
    }
    pub fn many(&self) -> u32 {
        self.nodes.len() as u32 - 1
    }
    /// How many internodes lie below a place (a share of its length): a whole number at each node, between two as far as it is from one to the other.
    pub fn below(&self, up: f64) -> f64 {
        let k = self.nodes.partition_point(|n| *n <= up).clamp(1, self.nodes.len() - 1);
        let (a, b) = (self.nodes[k - 1], self.nodes[k]);
        (k - 1) as f64 + ((up - a) / (b - a)).clamp(0.0, 1.0)
    }
    /// What is taken off that number in a corner's place on its card: an even one near half of them, so that a half float keeps it fine, and which side a
    /// node's groove is on (odd or even) is told still.
    pub fn less(&self) -> f64 {
        2.0 * round(0.25 * f64::from(self.many()))
    }
}

/// How thick a culm is so far up, against its foot: little thinner to two thirds of it, then to a whip's tip.
pub fn thins(up: f64) -> f64 {
    const WHIP: f64 = 0.66;
    if up < WHIP { 1.0 - 0.34 * up / WHIP } else { 0.66 * (1.0 - 0.92 * power((up - WHIP) / (1.0 - WHIP), 1.25)) }
}
