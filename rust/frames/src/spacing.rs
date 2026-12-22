//! Which frames are tiles, a frame's time and back, a time written, a saved frame's name, the cuts among the scene scores. Pure.

/// A video's frame rate as ffprobe gives it, a fraction (24000/1001).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Rate {
    pub num: u32,
    pub den: u32,
}

impl Rate {
    pub fn per_second(self) -> f64 {
        f64::from(self.num) / f64::from(self.den.max(1))
    }
    /// When a frame starts, from the first frame.
    pub fn time_of(self, frame: u64) -> f64 {
        frame as f64 * f64::from(self.den) / f64::from(self.num.max(1))
    }
    /// The frame shown at a time (a frame's own time, or any within its span; a millisecond's rounding below it is its, up to 100 fps).
    pub fn frame_at(self, t: f64) -> u64 {
        (t * self.per_second() + 0.06).floor().max(0.0) as u64
    }
    /// Where to seek for a frame to come first: half a frame before it, so neither rounding nor a millisecond's timestamps lands on its neighbour.
    pub fn seek_to(self, frame: u64) -> f64 {
        ((frame as f64 - 0.5) / self.per_second()).max(0.0)
    }
    /// The frames of a video so long (its last partly shown one left out).
    pub fn frames_in(self, duration: f64) -> u64 {
        ((duration * self.per_second() + 0.01).floor() as u64).max(1)
    }
    /// As written: 23.976, 25, 29.97.
    pub fn written(self) -> String {
        let r = self.per_second();
        if (r - r.round()).abs() < 1e-6 { format!("{}", r.round()) } else { format!("{:.3}", r).trim_end_matches('0').to_string() }
    }
}

/// Every N frames (1: every frame), every N seconds, or the first frame of each shot.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spacing {
    Frames(u64),
    Seconds(f64),
    Shots,
}

/// The tiles of a spacing: the frame of each, in order.
pub struct Tiles {
    every: Every,
    count: u64,
}

enum Every {
    Frames(u64),
    Seconds(f64, Rate, u64),
    Listed(Vec<u64>),
}

impl Tiles {
    /// For a video of `frames` frames; the shots' tiles are the first frame and those of the cuts (`cuts`, frame numbers).
    pub fn new(spacing: Spacing, frames: u64, rate: Rate, cuts: &[u64]) -> Tiles {
        match spacing {
            Spacing::Frames(n) => {
                let n = n.max(1);
                Tiles { every: Every::Frames(n), count: frames.div_ceil(n) }
            }
            Spacing::Seconds(s) => {
                let s = s.max(0.04);
                let duration = rate.time_of(frames);
                let count = ((duration / s - 1e-9).floor() as u64 + 1).min(frames);
                Tiles { every: Every::Seconds(s, rate, frames), count }
            }
            Spacing::Shots => {
                let mut listed: Vec<u64> = std::iter::once(0).chain(cuts.iter().copied()).filter(|f| *f < frames).collect();
                listed.sort_unstable();
                listed.dedup();
                Tiles { count: listed.len() as u64, every: Every::Listed(listed) }
            }
        }
    }
    pub fn count(&self) -> u64 {
        self.count
    }
    pub fn frame_of(&self, i: u64) -> u64 {
        match &self.every {
            Every::Frames(n) => i * n,
            Every::Seconds(s, rate, frames) => rate.frame_at(i as f64 * s).min(frames.saturating_sub(1)),
            Every::Listed(l) => l.get(i as usize).copied().unwrap_or(0),
        }
    }
    /// The first tile at or after a frame (its own, or the next): `count` past the last.
    pub fn from(&self, frame: u64) -> u64 {
        let (mut lo, mut hi) = (0, self.count);
        while lo < hi {
            let mid = (lo + hi) / 2;
            if self.frame_of(mid) < frame {
                lo = mid + 1;
            } else {
                hi = mid;
            }
        }
        lo
    }
}

/// A time as written: 1:02:03.456, or 02:03.456 under an hour; `sep` between its parts (a file's name can't hold ":").
pub fn time_written(t: f64, sep: char) -> String {
    let ms = (t.max(0.0) * 1000.0).round() as u64;
    let (h, m, s) = (ms / 3_600_000, ms / 60_000 % 60, ms / 1000 % 60);
    let rest = format!("{m:02}{sep}{s:02}.{:03}", ms % 1000);
    if h > 0 { format!("{h}{sep}{rest}") } else { rest }
}

/// The chosen frames' times, a line each, to paste in notes.
pub fn times_text(video: &str, frames: &[u64], rate: Rate) -> String {
    let mut f = frames.to_vec();
    f.sort_unstable();
    f.iter().map(|n| format!("{video}  {}  frame {n}", time_written(rate.time_of(*n), ':'))).collect::<Vec<_>>().join("\n")
}

/// A frame's scene score, as ffmpeg gives it (0 the same as the one before, 1 all changed).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Score {
    pub frame: u64,
    pub score: f32,
}

/// The cut threshold's range and its first value: ffmpeg's `scene`, a lower one finds more.
pub const THRESHOLD: (f32, f32, f32) = (0.1, 0.8, 0.3);
/// Two cuts this close (s) are one (a flash, a whip pan): the first kept.
pub const MIN_SHOT: f64 = 0.4;

/// The cuts: each frame scored over the threshold, MIN_SHOT after the last cut.
pub fn cuts_of(scores: &[Score], threshold: f32, rate: Rate) -> Vec<u64> {
    let gap = (MIN_SHOT * rate.per_second()).ceil() as u64;
    let mut cuts: Vec<u64> = Vec::new();
    for s in scores {
        if s.score >= threshold && cuts.last().is_none_or(|c| s.frame >= c + gap) && s.frame > 0 {
            cuts.push(s.frame);
        }
    }
    cuts
}

/// Runs of tiles to decode together: frames near each other (`near` apart at most, `most` a run) come from one pass of ffmpeg, which reads
/// between them rather than seeking back to a key frame for each. In the order given.
pub fn runs(frames: &[u64], near: u64, most: usize) -> Vec<Vec<u64>> {
    let mut out: Vec<Vec<u64>> = Vec::new();
    for &f in frames {
        match out.last_mut() {
            Some(run) if run.len() < most && run.last().is_some_and(|l| f > *l && f - l <= near) => run.push(f),
            _ => out.push(vec![f]),
        }
    }
    out
}

/// The tiles in view spread over `parts` processes, to be made at once: runs as `runs` makes them, each no longer than a part of their
/// span, nor shorter than `near` (reading on from one is cheaper than another seeking).
pub fn spread(frames: &[u64], near: u64, parts: usize, most: usize) -> Vec<Vec<u64>> {
    let (Some(first), Some(last)) = (frames.first(), frames.last()) else { return Vec::new() };
    let span = (last.saturating_sub(*first) / parts.max(1) as u64).max(near);
    let mut out: Vec<Vec<u64>> = Vec::new();
    for &f in frames {
        match out.last_mut() {
            Some(run) if run.len() < most && run.last().is_some_and(|l| f > *l && f - l <= near) && f - run[0] <= span => run.push(f),
            _ => out.push(vec![f]),
        }
    }
    out
}

/// The tiles Shift+click chooses: from the one last chosen or opened to this one, either way, both kept; a thousand at most, from this one.
pub fn run_of(from: u64, to: u64) -> std::ops::RangeInclusive<u64> {
    if from <= to { from.max(to.saturating_sub(999))..=to } else { to..=from.min(to + 999) }
}
