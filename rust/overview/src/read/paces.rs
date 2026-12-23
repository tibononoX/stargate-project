//! How long frames took, counted: how many a second in the mean, in the slowest hundredth of them and in the slowest thousandth, which tell of the
//! stutters a mean hides.
use serde_json::{Value, json};

/// Frames by the time they took: `(tenths of a ms, how many)`, the shortest first.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Times(Vec<(u32, u32)>);

/// What a frame's time is counted in, a ms: the same the game tells it by.
const TENTHS: f64 = 10.0;
/// The steps the frames are shared among, by the frames a second they make: the least of each, and the longest a frame of it takes, ms (a tenth or so
/// over, since a screen's own beat is never told to the hair).
pub const STEPS: [(u32, f32); 5] = [(60, 17.5), (45, 22.5), (30, 33.8), (10, 100.0), (0, f32::MAX)];

impl Times {
    /// `[[ms, frames], …]`, as the game writes them and as they are kept.
    pub fn of(v: Option<&Value>) -> Times {
        let one = |p: &Value| Some(((p.get(0)?.as_f64()? * TENTHS).round() as u32, p.get(1)?.as_u64()? as u32));
        let mut all: Vec<(u32, u32)> = v.and_then(Value::as_array).map(|a| a.iter().filter_map(one).collect()).unwrap_or_default();
        all.sort_unstable();
        Times(all)
    }
    pub fn told(&self) -> Value {
        self.0.iter().map(|(t, n)| json!([f64::from(*t) / TENTHS, n])).collect()
    }
    /// Those of many runs together.
    pub fn all<'a>(of: impl Iterator<Item = &'a Times>) -> Times {
        let mut by: Vec<u32> = Vec::new();
        for (t, n) in of.flat_map(|t| &t.0) {
            let t = *t as usize;
            if by.len() <= t {
                by.resize(t + 1, 0);
            }
            by[t] += n;
        }
        Times(by.iter().enumerate().filter(|p| *p.1 > 0).map(|(t, n)| (t as u32, *n)).collect())
    }
    pub fn add(&mut self, more: &Times) {
        for (t, n) in &more.0 {
            match self.0.binary_search_by_key(t, |p| p.0) {
                Ok(k) => self.0[k].1 += n,
                Err(k) => self.0.insert(k, (*t, *n)),
            }
        }
    }
    /// How many frames took from `lo` to `hi` ms.
    pub fn within(&self, lo: f32, hi: f32) -> u32 {
        self.0.iter().filter(|p| Self::between(p.0, lo, hi)).map(|p| p.1).sum()
    }
    /// Up to so many of those taken out: how many were, the ms they took.
    pub fn taken(&mut self, lo: f32, hi: f32, most: u32) -> (u32, f32) {
        let (mut n, mut ms) = (0, 0.0);
        for (t, many) in self.0.iter_mut().filter(|p| Self::between(p.0, lo, hi)) {
            let out = (*many).min(most - n);
            *many -= out;
            n += out;
            ms += *t as f32 / TENTHS as f32 * out as f32;
        }
        self.0.retain(|p| p.1 > 0);
        (n, ms)
    }
    fn between(t: u32, lo: f32, hi: f32) -> bool {
        (lo..=hi).contains(&(t as f32 / TENTHS as f32))
    }
    /// The longest, ms.
    pub fn longest(&self) -> Option<f32> {
        self.0.last().map(|p| p.0 as f32 / TENTHS as f32)
    }
    pub fn frames(&self) -> u64 {
        self.0.iter().map(|p| u64::from(p.1)).sum()
    }
    /// The frames a second over the slowest of them, one in `of`, one at least. None, where no frame's time is known.
    pub fn slowest(&self, of: u64) -> Option<f32> {
        let many = self.frames().div_ceil(of);
        let (mut left, mut took) = (many, 0.0);
        for (t, n) in self.0.iter().rev() {
            let n = left.min(u64::from(*n));
            took += f64::from(*t) / TENTHS * n as f64;
            left -= n;
        }
        (took > 0.0).then(|| (1000.0 * many as f64 / took) as f32)
    }
    /// The share of the frames in each of the steps.
    pub fn shares(&self) -> [f32; STEPS.len()] {
        let mut many = [0u64; STEPS.len()];
        for (t, n) in &self.0 {
            let ms = *t as f32 / TENTHS as f32;
            many[STEPS.iter().position(|s| ms <= s.1).unwrap_or(STEPS.len() - 1)] += u64::from(*n);
        }
        many.map(|n| n as f32 / self.frames().max(1) as f32)
    }
}
