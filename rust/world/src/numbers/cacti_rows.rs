//! The cacti's numbers as the Ascended Editor saves them (docs/ascended-editor-plan/04-the-phases.md, A6; `world::saved`): the five column forms'
//! ranges (`forms::flora::ribbed::Range`) and the four low forms' (`forms::flora::cacti::Ranges`), each number by name, its row (its bar's ends
//! and step), read out and laid back. Their colours, flowers' and spines' choices and their fruit are their own, never saved.
use ::forms::flora::cacti::{LOW_FORMS, Ranges};
use ::forms::flora::ribbed::{COLUMN_FORMS, Range, Ribs};

use crate::saved::Row;

/// The column forms by name, as their files are (`file_of`), in `COLUMN_FORMS`' order.
pub const COLUMN_NAMES: [&str; 5] = ["saguaro", "cardon", "organ pipe", "tree cactus", "woolly column"];
/// The low forms by name, as `LOW_FORMS` names them.
pub const LOW_NAMES: [&str; 4] = [LOW_FORMS[0].0, LOW_FORMS[1].0, LOW_FORMS[2].0, LOW_FORMS[3].0];
const _: () = assert!(COLUMN_FORMS.len() == COLUMN_NAMES.len());

/// A column form's numbers, in its rows' order.
pub const COLUMN_ROWS: [Row; 14] = [
    Row::range("tall", "Height", "How tall it grows, m, the least to the most a seed draws (its world's pull and rain shift it).", [1.0, 25.0], 0.1, "m"),
    Row::range("trunk", "Trunk", "Its trunk's radius at its foot, m.", [0.05, 0.6], 0.01, "m"),
    Row::range("stem", "Arms' girth", "An arm's or a stem's girth against its trunk's.", [0.2, 1.0], 0.01, ""),
    Row::range("part", "Arms from", "How high its arms or stems part from its trunk, m (none for a woolly column's, from the ground).", [0.0, 10.0], 0.1, "m"),
    Row::range("stems", "Arms", "How many arms or stems it grows (all of a woolly column's).", [0.0, 16.0], 1.0, ""),
    Row::one("most", "Arms, old", "The most it may have when old.", [0.0, 20.0], 1.0, ""),
    Row::one("ribs at", "Ribs at", "The girth, m round, at which it has its first count of ribs.", [0.1, 1.5], 0.01, "m"),
    Row::one("ribs", "Ribs", "Its ribs at that girth.", [2.0, 40.0], 1.0, ""),
    Row::one("ribs each", "A rib more", "One rib more for each so much more girth, m.", [0.01, 0.5], 0.005, "m"),
    Row::one("ribs least", "Fewest ribs", "Never fewer ribs.", [2.0, 40.0], 1.0, ""),
    Row::one("ribs most", "Most ribs", "Never more ribs.", [2.0, 40.0], 1.0, ""),
    Row::range("spines", "Spines", "Its spines' length, m.", [0.0, 0.12], 0.005, "m"),
    Row::one("deep", "Ribs' depth", "How deep its ribs are against the other forms'.", [0.2, 2.5], 0.05, ""),
    Row::one("odds", "Odds", "How likely a world's seed draws it among the five.", [0.0, 1.0], 0.01, ""),
];
/// A low form's numbers, in its rows' order.
pub const LOW_ROWS: [Row; 11] = [
    Row::range("tall", "Height", "Its model's height, m, under the Earth's pull (it stands from half of it to a fifth over).", [0.01, 6.0], 0.01, "m"),
    Row::range("part", "A part", "A part's size, m: a barrel's width, a head's, a joint's length, a pad's.", [0.01, 1.5], 0.01, "m"),
    Row::range("parts", "Parts", "How many parts: a barrel's 1, its heads, the most joints or pads.", [1.0, 300.0], 1.0, ""),
    Row::range(
        "shape",
        "Shape",
        "An old barrel's length over its width, a head's height over its width, a joint's thickness over its length, a pad's width over its length.",
        [0.01, 8.0],
        0.01,
        "",
    ),
    Row::range("rib every", "A rib each", "Its girth a rib, m (none: no ribs).", [0.0, 0.3], 0.005, "m"),
    Row::range("ribs", "Ribs", "Its ribs, the fewest and the most.", [0.0, 40.0], 1.0, ""),
    Row::range("spines", "Spines", "Its spines' cover: 0 green, stars on its crests; 0.7 a white or golden fuzz.", [0.0, 0.7], 0.05, ""),
    Row::range("lean", "Lean", "How far it leans to the sun's side, radians.", [0.0, 0.8], 0.01, "rad"),
    Row::range("cold", "Cold", "The coldest hours its kinds live through, °C: the hardiest's and the tenderest's.", [-40.0, 5.0], 1.0, "°C"),
    Row::range("straw", "Straw", "The straw in its green under the Sun.", [0.0, 0.6], 0.01, ""),
    Row::one("kept", "Fruit kept", "How much of its fruit it keeps a season after.", [0.0, 1.0], 0.05, ""),
];

/// A table's figures by name: each range two, lowest first; each one alone.
fn told(rows: &[Row], v: Vec<Vec<f64>>) -> Vec<(&'static str, Vec<f64>)> {
    rows.iter().map(|r| r.key).zip(v).collect()
}
/// Two figures as a range, lowest first, both finite.
fn two(v: &[f64]) -> Option<[f64; 2]> {
    (v.len() == 2 && v.iter().all(|x| x.is_finite()) && v[0] <= v[1]).then(|| [v[0], v[1]])
}
fn one(v: &[f64]) -> Option<f64> {
    (v.len() == 1 && v[0].is_finite()).then(|| v[0])
}
/// A count from a figure: none under 0.
fn count(x: f64) -> Option<u32> {
    (x >= 0.0).then(|| x.round() as u32)
}

/// A column form's numbers by name, as saved.
pub fn column_numbers(f: &Range) -> Vec<(&'static str, Vec<f64>)> {
    let r = f.ribs;
    let v = vec![
        f.tall.to_vec(),
        f.trunk.to_vec(),
        f.stem.to_vec(),
        f.part.to_vec(),
        f.stems.map(f64::from).to_vec(),
        vec![f64::from(f.most)],
        vec![r.at],
        vec![r.first],
        vec![r.each],
        vec![r.least],
        vec![r.most],
        f.spines.to_vec(),
        vec![f.deep],
        vec![f.odds],
    ];
    told(&COLUMN_ROWS, v)
}
/// The same with one of its numbers told by name; none where the name is not one of its, or the figures are not as many as it has, finite, a
/// range the right way up, a count under 0.
pub fn column_with(f: &Range, name: &str, v: &[f64]) -> Option<Range> {
    let mut f = *f;
    let ribs = |r: &mut Ribs, to: fn(&mut Ribs) -> &mut f64| one(v).map(|x| *to(r) = x);
    match name {
        "tall" => f.tall = two(v)?,
        "trunk" => f.trunk = two(v)?,
        "stem" => f.stem = two(v)?,
        "part" => f.part = two(v)?,
        "stems" => {
            let [a, b] = two(v)?;
            f.stems = [count(a)?, count(b)?];
        }
        "most" => f.most = count(one(v)?)?,
        "ribs at" => ribs(&mut f.ribs, |r| &mut r.at)?,
        "ribs" => ribs(&mut f.ribs, |r| &mut r.first)?,
        "ribs each" => ribs(&mut f.ribs, |r| &mut r.each)?,
        "ribs least" => ribs(&mut f.ribs, |r| &mut r.least)?,
        "ribs most" => ribs(&mut f.ribs, |r| &mut r.most)?,
        "spines" => f.spines = two(v)?,
        "deep" => f.deep = one(v)?,
        "odds" => f.odds = one(v)?,
        _ => return None,
    }
    Some(f)
}

/// A low form's numbers by name, as saved.
pub fn low_numbers(f: &Ranges) -> Vec<(&'static str, Vec<f64>)> {
    let v = vec![
        f.tall.to_vec(),
        f.part.to_vec(),
        f.parts.to_vec(),
        f.shape.to_vec(),
        f.rib_every.to_vec(),
        f.ribs.map(f64::from).to_vec(),
        f.spines.to_vec(),
        f.lean.to_vec(),
        f.cold.to_vec(),
        f.straw.to_vec(),
        vec![f.kept],
    ];
    told(&LOW_ROWS, v)
}
/// The same with one of its numbers told by name (as `column_with`).
pub fn low_with(f: &Ranges, name: &str, v: &[f64]) -> Option<Ranges> {
    let mut f = *f;
    match name {
        "tall" => f.tall = two(v)?,
        "part" => f.part = two(v)?,
        "parts" => f.parts = two(v)?,
        "shape" => f.shape = two(v)?,
        "rib every" => f.rib_every = two(v)?,
        "ribs" => {
            let [a, b] = two(v)?;
            f.ribs = [count(a)?, count(b)?];
        }
        "spines" => f.spines = two(v)?,
        "lean" => f.lean = two(v)?,
        "cold" => f.cold = two(v)?,
        "straw" => f.straw = two(v)?,
        "kept" => f.kept = one(v)?,
        _ => return None,
    }
    Some(f)
}
