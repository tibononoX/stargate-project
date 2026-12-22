//! What the Ascended Editor saved, a thing at a time (docs/ascended-editor-plan/03-tabs.md §4, phase A5): laid over the code's numbers key by key as
//! a world is made (`Facts::saved`, from `Worlds::saved`), given to its makers as values. Read from `rust/saved/<family>/<thing>.json` by whoever
//! starts the game (desk), which tells each thing's numbers here by name. Where nothing is saved, the code's; what is not one of the game's things,
//! names or kinds is refused, each its words, never laid. A world held to today's game takes the code's alone (`Worlds::as_today`).
use ::forms::flora::cacti::{Lows, RANGES};
use ::forms::flora::ribbed::{Columns, FORMS as COLUMNS};

use crate::numbers::cacti_rows::{COLUMN_NAMES, LOW_NAMES, column_numbers, column_with, low_numbers, low_with};
use crate::numbers::grass::{FORMS, Forms, NAMES};

/// Each family's things as they are made: the grass's forms, the column cacti's, the low cacti's (A6).
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub grass: Forms,
    pub columns: Columns,
    pub lows: Lows,
}
/// The code's own, nothing saved over it.
pub static CODE: Saved = Saved { grass: FORMS, columns: COLUMNS, lows: RANGES };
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
pub const FAMILIES: [(&str, &[&str]); 3] = [("grass", &NAMES), ("column-cacti", &COLUMN_NAMES), ("low-cacti", &LOW_NAMES)];
/// A family's rows, each number of its things in order (`Saved::of`'s): grass's forms' (`numbers::grass::FORM_ROWS`), the cacti's
/// (`numbers::cacti_rows`).
pub fn rows_of(family: &str) -> &'static [Row] {
    match family {
        "grass" => &crate::numbers::grass::FORM_ROWS,
        "column-cacti" => &crate::numbers::cacti_rows::COLUMN_ROWS,
        "low-cacti" => &crate::numbers::cacti_rows::LOW_ROWS,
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

impl Saved {
    /// A thing's numbers laid over: its family, its name, each number by its name (a range two numbers, lowest first; the others one). What is
    /// refused, each in words: a family or a thing the game has not, a name not its, numbers not as many as it has, not finite, a range upside down.
    pub fn lay(&mut self, family: &str, thing: &str, numbers: &[(String, Vec<f64>)]) -> Vec<String> {
        let mut refused = Vec::new();
        match family {
            "grass" => {
                let Some(k) = NAMES.iter().position(|n| *n == thing) else { return vec![format!("grass: no form named {thing:?}")] };
                for (name, v) in numbers {
                    match self.grass[k].with(name, v) {
                        Some(f) => self.grass[k] = f,
                        None => refused.push(format!("grass, {thing}: {name} {v:?} is not one of its numbers as it has them")),
                    }
                }
            }
            "column-cacti" | "low-cacti" => {
                let names: &[&str] = if family == "column-cacti" { &COLUMN_NAMES } else { &LOW_NAMES };
                let Some(k) = names.iter().position(|n| *n == thing) else { return vec![format!("{family}: no form named {thing:?}")] };
                for (name, v) in numbers {
                    let laid = match family {
                        "column-cacti" => column_with(&self.columns[k], name, v).map(|f| self.columns[k] = f),
                        _ => low_with(&self.lows[k], name, v).map(|f| self.lows[k] = f),
                    };
                    if laid.is_none() {
                        refused.push(format!("{family}, {thing}: {name} {v:?} is not one of its numbers as it has them"));
                    }
                }
            }
            _ => refused.push(format!("{family}: not a family the game saves")),
        }
        refused
    }
    /// A thing's numbers by name as they are now, the code's or saved: none where the game has no such thing.
    pub fn of(&self, family: &str, thing: &str) -> Option<Vec<(&'static str, Vec<f64>)>> {
        match family {
            "grass" => {
                let k = NAMES.iter().position(|n| *n == thing)?;
                Some(crate::numbers::grass::Form::NUMBERS.into_iter().zip(self.grass[k].values()).collect())
            }
            "column-cacti" => Some(column_numbers(&self.columns[COLUMN_NAMES.iter().position(|n| *n == thing)?])),
            "low-cacti" => Some(low_numbers(&self.lows[LOW_NAMES.iter().position(|n| *n == thing)?])),
            _ => None,
        }
    }
}
