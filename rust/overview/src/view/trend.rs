//! Whether the game gets faster (the owner, 2026-12-23: "stats of improved frames average etc, to highlight trends in performances"): of the runs of a
//! time, each place's later ones against its earlier ones, like for like: the same world, the same size of picture, on foot or not, played by the owner
//! or by a session. The runs of
//! all places thrown together would tell what was played, not what became faster.
use std::collections::BTreeMap;
use std::sync::Arc;

use super::Job;
use super::runs::{Ran, named};
use crate::read::runs::Run;

/// A run shorter than this says too little, s.
const SHORT: f32 = 20.0;
/// A change under this is none: two runs of the same thing differ by as much.
pub const STEADY: f32 = 0.03;

/// The average, the slowest hundredth, the slowest thousandth, frames a second.
pub type Rates = [Option<f32>; 3];

#[derive(Clone, Debug, Default, PartialEq)]
pub struct Mark {
    pub when: String,
    pub who: String,
    pub rates: Rates,
}
/// A place run at least twice: its runs, the oldest first, the first `earlier` of them against the others.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Place {
    pub name: String,
    pub marks: Vec<Mark>,
    pub earlier: usize,
    pub before: Rates,
    pub after: Rates,
}
/// A part of a frame, ms.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Part {
    pub name: String,
    pub before: f32,
    pub after: f32,
}
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Trend {
    /// How many runs are compared.
    pub runs: usize,
    /// All the places together, each by the frames it drew.
    pub before: Rates,
    pub after: Rates,
    /// The most run first.
    pub places: Vec<Place>,
    /// On the graphics card, on the processor: those that changed the most first.
    pub parts: [Vec<Part>; 2],
}

/// By how much a rate changed, of what it was: 0.15 is 15 % more frames.
pub fn change(before: Option<f32>, after: Option<f32>) -> Option<f32> {
    Some(after? / before.filter(|b| *b > 0.0)? - 1.0)
}
pub fn changes(before: Rates, after: Rates) -> Rates {
    [0, 1, 2].map(|k| change(before[k], after[k]))
}

/// The mean of rates, by the time their frames took: `(rate, weight)`.
fn mean(of: impl Iterator<Item = (f32, f32)>) -> Option<f32> {
    let (ms, all) = of.fold((0.0, 0.0), |s, (rate, w)| (s.0 + w / rate, s.1 + w));
    (ms > 0.0).then(|| all / ms)
}

pub fn trend(each: &[Ran]) -> Trend {
    let mut by: BTreeMap<String, Vec<&Ran>> = BTreeMap::new();
    for r in each.iter().filter(|r| !r.going && !r.run.old && r.run.size[0] > 0 && r.run.time >= SHORT) {
        let by_you = if r.job == Job::Yours { ", played by you" } else { "" };
        by.entry(format!("{}, {} x {}{by_you}", r.place, r.run.size[0], r.run.size[1])).or_default().push(r);
    }
    let (mut out, mut halves) = (Trend::default(), Vec::new());
    for (name, mut runs) in by {
        if runs.len() < 2 {
            continue;
        }
        runs.sort_by_key(|r| r.run.at);
        let earlier = runs.len().div_ceil(2);
        let whole = |of: &[&Ran]| Run::over(&of.iter().map(|r| r.run.clone()).collect::<Vec<Arc<Run>>>());
        let (first, last) = (whole(&runs[..earlier]), whole(&runs[earlier..]));
        let marks = runs.iter().map(|r| Mark { when: r.when.clone(), who: r.who.clone(), rates: r.run.rates() }).collect();
        out.runs += runs.len();
        out.places.push(Place { name, marks, earlier, before: first.rates(), after: last.rates() });
        halves.push((first, last));
    }
    let weights: Vec<f32> = halves.iter().map(|(a, b)| a.frames + b.frames).collect();
    for k in 0..3 {
        // (Only the places that tell both.)
        let both: Vec<(f32, f32, f32)> = out.places.iter().zip(&weights).filter_map(|(p, w)| Some((p.before[k]?, p.after[k]?, *w))).collect();
        out.before[k] = mean(both.iter().map(|b| (b.0, b.2)));
        out.after[k] = mean(both.iter().map(|b| (b.1, b.2)));
    }
    let all: f32 = weights.iter().sum::<f32>().max(1.0);
    for (k, of) in [(|r: &Run| &r.card) as fn(&Run) -> &Vec<(String, f32)>, |r| &r.cpu].into_iter().enumerate() {
        let mut parts: BTreeMap<&str, [f32; 2]> = BTreeMap::new();
        for ((first, last), w) in halves.iter().zip(&weights) {
            for (side, run) in [first, last].into_iter().enumerate() {
                for (name, ms) in of(run) {
                    parts.entry(name).or_default()[side] += ms * w / all;
                }
            }
        }
        out.parts[k] = parts.into_iter().map(|(name, [before, after])| Part { name: named(name).to_string(), before, after }).collect();
        out.parts[k].sort_by(|a, b| (b.after - b.before).abs().total_cmp(&(a.after - a.before).abs()));
    }
    out.places.sort_by_key(|p| std::cmp::Reverse(p.marks.len()));
    out
}
