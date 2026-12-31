//! What a run's frames had the card make of the land one comes to, beside drawing it, told in its log (`land`): the pieces made, their pages of finer relief,
//! the land baked for afar, the tiles of the near ground, the land drawn again for its own shadows. Counts, not times: with how long the frames
//! took, they say which of it a slow stretch goes with (ticket 258).
use serde_json::{Value, json};

/// What is counted: pieces; pages; the bakes of far land, in thousands of places its rule is worked out at; tiles; the shadows' quarters of land.
const KINDS: [&str; 5] = ["pieces", "pages", "far", "tiles", "shadow"];

/// Frames counted together: how many, the sum of each kind, the most of it in one of them.
#[derive(Default)]
pub struct Made {
    frames: u32,
    sums: [f64; KINDS.len()],
    most: [f64; KINDS.len()],
}
impl Made {
    /// A frame's, in the order of `KINDS`.
    pub fn frame(&mut self, now: [f64; KINDS.len()]) {
        self.frames += 1;
        for (k, n) in now.into_iter().enumerate() {
            self.sums[k] += n;
            self.most[k] = self.most[k].max(n);
        }
    }
    /// `[[kind, a frame's mean, the most in one], …]`, those there were none of left out, and all counted anew.
    pub fn told(&mut self) -> Value {
        let was = std::mem::take(self);
        let by = f64::from(was.frames.max(1));
        KINDS.iter().enumerate().filter(|(k, _)| was.most[*k] > 0.0).map(|(k, name)| json!([name, (was.sums[k] / by * 100.0).round() / 100.0, was.most[k].round()])).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_was_made_is_told_by_its_mean_and_its_most() {
        let mut m = Made::default();
        m.frame([16.0, 4.0, 0.0, 0.0, 300.0]);
        m.frame([0.0, 4.0, 0.0, 0.0, 0.0]);
        assert_eq!(m.told(), json!([["pieces", 8.0, 16.0], ["pages", 4.0, 4.0], ["shadow", 150.0, 300.0]]));
        assert_eq!(m.told(), json!([]), "counted anew");
    }
}
