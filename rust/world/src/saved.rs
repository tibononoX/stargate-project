//! What the Ascended Editor saved, a thing at a time (docs/ascended-editor-plan/03-tabs.md §4, phase A5): laid over the code's numbers key by key as
//! a world is made (`Facts::saved`, from `Worlds::saved`), given to its makers as values. Read from `rust/saved/<family>/<thing>.json` by whoever
//! starts the game (desk), which tells each thing's numbers here by name. Where nothing is saved, the code's; what is not one of the game's things,
//! names or kinds is refused, each its words, never laid. A world held to today's game takes the code's alone (`Worlds::as_today`).
use crate::numbers::grass::{FORMS, Forms, NAMES};

/// Each family's things as they are made: the grass's forms.
#[derive(Clone, Debug, PartialEq)]
pub struct Saved {
    pub grass: Forms,
}
/// The code's own, nothing saved over it.
pub static CODE: Saved = Saved { grass: FORMS };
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
pub const FAMILIES: [(&str, &[&str]); 1] = [("grass", &NAMES)];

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
            _ => None,
        }
    }
}
