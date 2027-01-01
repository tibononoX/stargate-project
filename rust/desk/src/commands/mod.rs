//! What is asked of the game in words (docs/rust-plan/36-the-console.md): a line typed in its console, or one of a list given to a copy driven by orders (`driven`). Read and done here
//! alone, the same for both, in every build: a command acts on the world itself, and needs neither a hand nor a file.
pub mod be;
pub mod dial;
mod done;
pub mod fits;
pub mod named;
pub mod skies;
pub mod words;

pub use done::{Doer, NO_GROUND, lands};
pub use fits::{Fit, fits};

use rules::canon::CANON;
use world::worlds::Which;

use words::Words;

#[derive(Clone, Debug, PartialEq)]
pub enum Command {
    /// What the commands are, a line each.
    Help,
    /// The developer's panel and its keys: whose game it is does it, no world has a part in it.
    Dev(bool),
    World(Which),
    /// The game begun again, as by the pause menu's Respawn.
    Respawn,
    /// Latitude, longitude, degrees; how high, m.
    Go([f64; 2], f64),
    /// By a body of the sky, by its name, so many of its radii from it.
    NearBody(String, f64),
    /// Put at once in a seat, or before the gate.
    Be(String),
    Hour(f64),
    /// The weather's switch.
    Weather(bool),
    /// The gate here dials that world by itself, nobody at its DHD.
    Dial(String),
    /// The ship one flies stood on the ground under it, or one on foot there.
    Land,
}

/// A command as it is offered: its word, what comes after it, what it does.
pub struct Told {
    pub word: &'static str,
    pub after: &'static str,
    pub does: &'static str,
}
/// All of them, as the console tells them.
pub const TOLD: [Told; 11] = [
    Told { word: "help", after: "", does: "The commands there are" },
    Told { word: "world", after: "643809", does: "Another world, by its number or its name" },
    Told { word: "dial", after: "Chulak", does: "The gate here dials that world by itself" },
    Told { word: "go", after: "25.9,41.3 60", does: "Over a latitude and a longitude, so many metres high" },
    Told { word: "near", after: "4b 3", does: "By a body of the sky, so many of its radii from it" },
    Told { word: "be", after: "the pilot's seat", does: "Put in a seat, or before the gate" },
    Told { word: "land", after: "", does: "On the ground under you, in your ship or on foot" },
    Told { word: "hour", after: "18", does: "The hour where you are" },
    Told { word: "weather", after: "off", does: "The clouds away, or back" },
    Told { word: "respawn", after: "", does: "The game begun again, where it first began" },
    Told { word: "dev", after: "on", does: "The developer's panel (F3) and its keys" },
];

/// A word that begins a command, and those after it. None: no command begins so.
pub fn read(first: &str, w: &mut Words) -> Option<Result<Command, String>> {
    let on = |w: &mut Words| w.on();
    Some(match first {
        "help" => Ok(Command::Help),
        "dev" => on(w).map(Command::Dev),
        "world" => named(w, "which world").and_then(|n| which(&n)).map(Command::World),
        "respawn" => Ok(Command::Respawn),
        "go" => {
            let named = w.all.peek().map_or(String::new(), |w| w.0.clone());
            w.pair().ok_or(format!("{named}: a latitude and a longitude, degrees: 25.871,41.296")).map(|on| Command::Go(on, w.number().unwrap_or(60.0)))
        }
        "near" => w.text("which body").map(|b| Command::NearBody(b, w.number().unwrap_or(3.0))),
        "be" => named(w, "where").map(Command::Be),
        "hour" => w.needed("which hour").map(Command::Hour),
        "weather" => on(w).map(Command::Weather),
        "dial" => named(w, "which world").map(Command::Dial),
        "land" => Ok(Command::Land),
        _ => return None,
    })
}
/// A name of one word or several, in quotes or not.
fn named(w: &mut Words, what: &str) -> Result<String, String> {
    let all = w.rest().join(" ");
    if all.trim().is_empty() { Err(format!("{what}?")) } else { Ok(all) }
}
/// A whole line typed; none: nothing on it.
pub fn line(text: &str) -> Result<Option<Command>, String> {
    let mut words = words::cut(text)?.into_iter();
    let Some((first, _)) = words.next() else { return Ok(None) };
    let mut w = Words::of(words);
    let command = read(&first.to_lowercase(), &mut w).ok_or(format!("There is no command \"{first}\": help tells them"))??;
    match w.next() {
        None => Ok(Some(command)),
        Some((more, _)) => Err(format!("\"{more}\" is one word too many")),
    }
}
/// A world by its number (its body after it, if it is not its gate's), or by the name the show gives it.
fn which(typed: &str) -> Result<Which, String> {
    let known = || CANON.iter().find(|c| [Some(c.name), named::code(c.about)].into_iter().flatten().any(|n| n.eq_ignore_ascii_case(typed.trim()))).map(|c| Which::gate(c.seed));
    crate::told::which(typed.trim()).or_else(known).ok_or(format!("no world named {typed}"))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_line_typed_is_read_as_it_is_written() {
        let abydos = CANON.iter().find(|c| c.name == "Abydos").expect("Abydos").seed;
        for (typed, command) in [
            ("help", Command::Help),
            ("dev on", Command::Dev(true)),
            ("DEV off", Command::Dev(false)),
            ("world 643809", Command::World(Which::gate(643_809))),
            ("world abydos", Command::World(Which::gate(abydos))),
            ("world p4x-636", Command::World(Which::gate(1_700_022_259))),
            ("respawn", Command::Respawn),
            ("go 25.9,41.3", Command::Go([25.9, 41.3], 60.0)),
            ("go 10 84.9 20", Command::Go([10.0, 84.9], 20.0)),
            ("near 4b", Command::NearBody("4b".into(), 3.0)),
            ("near \"the sun\" 5", Command::NearBody("the sun".into(), 5.0)),
            ("be the pilot's seat", Command::Be("the pilot's seat".into())),
            ("be \"the gate\"", Command::Be("the gate".into())),
            ("hour 18", Command::Hour(18.0)),
            ("weather off", Command::Weather(false)),
            ("dial 75", Command::Dial("75".into())),
            ("land", Command::Land),
        ] {
            assert_eq!(line(typed), Ok(Some(command)), "{typed}");
        }
        assert_eq!(line("   "), Ok(None));
    }
    #[test]
    fn what_is_no_command_says_why() {
        for (typed, why) in [
            ("shot a.png", "no command \"shot\""),
            ("dev", "on, or off?"),
            ("world", "which world?"),
            ("world Nowhere", "no world named"),
            ("go north", "a latitude"),
            ("hour", "which hour?"),
            ("land here", "one word too many"),
            ("dial \"Chu", "not closed"),
        ] {
            assert!(line(typed).is_err_and(|e| e.contains(why)), "{typed}: {:?}", line(typed));
        }
    }
    /// Each is told, and what it is told by is read.
    #[test]
    fn each_command_is_told_as_it_is_typed() {
        for t in &TOLD {
            let typed = format!("{} {}", t.word, t.after);
            assert!(matches!(line(&typed), Ok(Some(_))), "{typed}: {:?}", line(&typed));
        }
    }
}
