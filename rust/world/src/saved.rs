//! What the Ascended Editor saved, a thing at a time (docs/ascended-editor-plan/03-tabs.md §4, phase A5): laid over the code's numbers key by key as
//! a world is made (`Facts::saved`, from `Worlds::saved`), given to its makers as values. Read from `rust/saved/<family>/<thing>.json` by whoever
//! starts the game (desk), which tells each thing's numbers here by name. Where nothing is saved, the code's; what is not one of the game's things,
//! names or kinds is refused, each its words, never laid. A world held to today's game takes the code's alone (`Worlds::as_today`).
use ::forms::climbers::{Climbing, RANGES as CLIMBING};
use ::forms::flora::cacti::{Lows, RANGES};
use ::forms::flora::culms::{Bamboos, FORMS as BAMBOOS};
use ::forms::flora::fungi::{Fungi, RANGES as FUNGI};
use ::forms::flora::herbs::{Herbs, RANGES as HERBS};
use ::forms::flora::ribbed::{Columns, FORMS as COLUMNS};
use ::forms::flora::shrubs::{RANGES as SHRUBS, Shrubs};
use ::forms::rocks::families::{RANGES as ROCKS, Rocks};
use base::bytemuck;

use crate::numbers::cacti_rows::{COLUMN_NAMES, COLUMN_ROWS, LOW_NAMES, LOW_ROWS, column_numbers, column_with, low_numbers, low_with};
use crate::numbers::family_rows as rows;
use crate::numbers::grass::{FORM_ROWS, FORMS, Form, Forms, NAMES};
use crate::numbers::{self, Whose};
use crate::worlds::Mapped;

/// Each family's things as they are made: the grass's forms, the column cacti's, the low cacti's (A6), the bamboos', the mushrooms', the small
/// plants', the stones' rocks, what climbs its trees, the bushes'.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub grass: Forms,
    pub columns: Columns,
    pub lows: Lows,
    pub bamboos: Bamboos,
    pub fungi: Fungi,
    pub herbs: Herbs,
    pub rocks: Rocks,
    pub climbers: Climbing,
    pub shrubs: Shrubs,
}
/// The code's own, nothing saved over it.
pub static CODE: Saved = Saved { grass: FORMS, columns: COLUMNS, lows: RANGES, bamboos: BAMBOOS, fungi: FUNGI, herbs: HERBS, rocks: ROCKS, climbers: CLIMBING, shrubs: SHRUBS };
impl Default for Saved {
    fn default() -> Saved {
        CODE.clone()
    }
}
/// A thing's file's name, without `.json`: its name with a dash for each space, no apostrophe (`the shade's`, `the-shades`).
pub fn file_of(thing: &str) -> String {
    thing.chars().filter(|c| *c != '\'').map(|c| if c == ' ' { '-' } else { c }).collect()
}
/// The families the game saves, and each one's things by name.
pub const FAMILIES: [(&str, &[&str]); 9] = [
    ("grass", &NAMES),
    ("column-cacti", &COLUMN_NAMES),
    ("low-cacti", &LOW_NAMES),
    ("bamboo", &rows::BAMBOO_NAMES),
    ("mushrooms", &rows::MUSHROOM_NAMES),
    ("small-plants", &rows::HERB_NAMES),
    ("stones", &rows::ROCK_NAMES),
    ("climbers", &rows::CLIMBER_NAMES),
    ("bushes", &rows::BUSH_NAMES),
];
/// A family's rows, each number of its things in order (`Saved::of`'s): grass's forms' (`numbers::grass::FORM_ROWS`), the cacti's
/// (`numbers::cacti_rows`), the others' (`numbers::family_rows`).
pub fn rows_of(family: &str) -> &'static [Row] {
    match family {
        "grass" => &FORM_ROWS,
        "column-cacti" => &COLUMN_ROWS,
        "low-cacti" => &LOW_ROWS,
        "bamboo" => rows::BAMBOO_ROWS,
        "mushrooms" => rows::MUSHROOM_ROWS,
        "small-plants" => rows::HERB_ROWS,
        "stones" => rows::ROCK_ROWS,
        "climbers" => rows::CLIMBER_ROWS,
        "bushes" => rows::BUSH_ROWS,
        _ => &[],
    }
}

/// A number of a thing as the Ascended Editor's bars try it and its Saved writes it (docs/ascended-editor-plan/03-tabs.md §3): its key (the
/// file's), its name and its "?", its bar's ends, its step, its unit; whether it is a range (two numbers, lowest first) or one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub key: &'static str,
    pub name: &'static str,
    pub help: &'static str,
    pub ends: [f64; 2],
    pub step: f64,
    pub unit: &'static str,
    pub range: bool,
}
impl Row {
    pub const fn range(key: &'static str, name: &'static str, help: &'static str, ends: [f64; 2], step: f64, unit: &'static str) -> Row {
        Row { key, name, help, ends, step, unit, range: true }
    }
    pub const fn one(key: &'static str, name: &'static str, help: &'static str, ends: [f64; 2], step: f64, unit: &'static str) -> Row {
        Row { key, name, help, ends, step, unit, range: false }
    }
    /// A figure within its ends and on its step, as it is written (no float's tail: 0.30000000000000004 is 0.3).
    pub fn snapped(&self, v: f64) -> f64 {
        let on = (v.clamp(self.ends[0], self.ends[1]) / self.step).round() * self.step;
        (on * 1e6).round() / 1e6
    }
    /// Its numbers as they may be: as many as it has, finite, on its step within its ends, a range lowest first.
    pub fn holds(&self, v: &[f64]) -> bool {
        let on = |x: f64| x.is_finite() && x >= self.ends[0] - 1e-9 && x <= self.ends[1] + 1e-9 && (self.snapped(x) - x).abs() < 1e-6;
        v.len() == if self.range { 2 } else { 1 } && v.iter().all(|x| on(*x)) && (!self.range || v[0] <= v[1])
    }
}

/// A thing of a table with its numbers laid over, each by its name: what is refused, in words.
fn laid<T>(table: &mut [T], with: impl Fn(&T, &str, &[f64]) -> Option<T>, (family, thing, k): (&str, &str, usize), numbers: &[(String, Vec<f64>)]) -> Vec<String> {
    let mut refused = Vec::new();
    for (name, v) in numbers {
        match with(&table[k], name, v) {
            Some(f) => table[k] = f,
            None => refused.push(format!("{family}, {thing}: {name} {v:?} is not one of its numbers as it has them")),
        }
    }
    refused
}

impl Saved {
    /// A thing's numbers laid over: its family, its name, each number by its name (a range two numbers, lowest first; the others one). What is
    /// refused, each in words: a family or a thing the game has not, a name not its, numbers not as many as it has, not finite, a range upside down.
    pub fn lay(&mut self, family: &str, thing: &str, numbers: &[(String, Vec<f64>)]) -> Vec<String> {
        let Some((_, names)) = FAMILIES.iter().find(|f| f.0 == family) else { return vec![format!("{family}: not a family the game saves")] };
        let Some(k) = names.iter().position(|n| *n == thing) else { return vec![format!("{family}: no form named {thing:?}")] };
        let its = (family, thing, k);
        match family {
            "grass" => laid(&mut self.grass, Form::with, its, numbers),
            "column-cacti" => laid(&mut self.columns, column_with, its, numbers),
            "low-cacti" => laid(&mut self.lows, low_with, its, numbers),
            "bamboo" => laid(&mut self.bamboos, rows::bamboo_with, its, numbers),
            "mushrooms" => laid(&mut self.fungi, rows::mushroom_with, its, numbers),
            "small-plants" => laid(&mut self.herbs, rows::herb_with, its, numbers),
            "stones" => laid(&mut self.rocks, rows::rock_with, its, numbers),
            "climbers" => laid(&mut self.climbers, rows::climber_with, its, numbers),
            "bushes" => laid(&mut self.shrubs, rows::bush_with, its, numbers),
            _ => vec![format!("{family}: its numbers are laid nowhere")],
        }
    }
    /// A thing's numbers by name as they are now, the code's or saved: none where the game has no such thing.
    pub fn of(&self, family: &str, thing: &str) -> Option<Vec<(&'static str, Vec<f64>)>> {
        let k = FAMILIES.iter().find(|f| f.0 == family)?.1.iter().position(|n| *n == thing)?;
        Some(match family {
            "grass" => Form::NUMBERS.into_iter().zip(self.grass[k].values()).collect(),
            "column-cacti" => column_numbers(&self.columns[k]),
            "low-cacti" => low_numbers(&self.lows[k]),
            "bamboo" => rows::bamboo_numbers(&self.bamboos[k]),
            "mushrooms" => rows::mushroom_numbers(&self.fungi[k]),
            "small-plants" => rows::herb_numbers(&self.herbs[k]),
            "stones" => rows::rock_numbers(&self.rocks[k]),
            "climbers" => rows::climber_numbers(&self.climbers[k]),
            "bushes" => rows::bush_numbers(&self.shrubs[k]),
            _ => return None,
        })
    }
}
impl Mapped {
    /// Whether all of it but its grass would be the same, were `saved` what the Ascended Editor saved: its trees and what climbs them, its cacti,
    /// its bamboo, its bushes, its small plants, its mushrooms, its stones. (Its grass a running copy makes again by itself: `desk::remade`.)
    pub fn grows_the_same(&self, saved: &Saved) -> bool {
        let f = &self.facts;
        let but = Saved { grass: f.saved.grass, ..saved.clone() };
        let [now, then] = [&*f.saved, &but].map(|saved| Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved });
        let (map, trees) = (&self.map, |w: &Whose<'_>| numbers::trees(w, &self.map).map(|t| (t.species, t.wholes, t.low)));
        trees(&now) == trees(&then)
            && numbers::bushes::of_map(map, &now) == numbers::bushes::of_map(map, &then)
            && numbers::herbs::of_map(map, &now) == numbers::herbs::of_map(map, &then)
            && numbers::fungi::of_map(map, &now) == numbers::fungi::of_map(map, &then)
            && numbers::stones::of_map(map, &now) == numbers::stones::of_map(map, &then)
            && bytemuck::bytes_of(&numbers::of(&now, map)) == bytemuck::bytes_of(&numbers::of(&then, map))
    }
}
