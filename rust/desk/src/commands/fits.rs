//! What may be typed next: the commands that begin as the line does, then what may come after that one, by what is there where one is. Only what can be done there is told.
use sim::craft::ALL;

use super::{TOLD, named, skies};
use crate::flown::Flown;

/// The whole line as it would be, and what it does.
pub type Fit = ui::console::Fit;
/// Those that go on as `line` begins, the likeliest first; and whether its first word is a command.
pub fn fits(f: &Flown, line: &str) -> (Vec<Fit>, bool) {
    let line = line.trim_start();
    let Some((word, rest)) = line.split_once(char::is_whitespace) else {
        let first = line.to_lowercase();
        #[cfg_attr(not(feature = "driven"), allow(unused_mut))]
        let mut all: Vec<Fit> = TOLD.iter().filter(|t| t.word.starts_with(&first) && there(f, t.word)).map(|t| word_of(t.word, t.after, t.does)).collect();
        #[cfg(feature = "driven")]
        all.extend(crate::driven::offered().filter(|(w, ..)| w.starts_with(&first) && TOLD.iter().all(|t| t.word != *w)).map(|(w, after, does)| word_of(w, after, does)));
        let whole = all.iter().any(|f| f.line.trim_end() == first);
        return (all, whole);
    };
    let word = word.to_lowercase();
    let Some(t) = TOLD.iter().find(|t| t.word == word && there(f, t.word)) else { return ordered(f, &word, rest) };
    let mut out = follow(&word, &after(f, t.word), rest);
    // (Nothing of a name fits, or it takes figures: what it takes is told still.)
    if out.is_empty() && !t.after.is_empty() {
        out.push(Fit { line: String::new(), as_in: format!("{} {}", t.word, t.after), says: t.does.into() });
    }
    (out, true)
}
/// The driving tool's orders, where they are taken: what may come after one.
#[cfg(feature = "driven")]
fn ordered(f: &Flown, word: &str, rest: &str) -> (Vec<Fit>, bool) {
    let Some((_, after, does)) = crate::driven::offered().find(|(w, ..)| *w == word) else { return (Vec::new(), false) };
    let names = match word {
        "sit" => self::after(f, "be").into_iter().filter(|n| n.name != "the gate").collect(),
        "face" => self::after(f, "near"),
        _ => Vec::new(),
    };
    // (Its names go in quotes there.)
    let quoted: Vec<Name> = names.into_iter().map(|n| Name { name: format!("\"{}\"", n.name), ..n }).collect();
    let mut out = follow(word, &quoted, rest);
    if out.is_empty() {
        out.push(Fit { line: String::new(), as_in: format!("{word} {after}"), says: does.into() });
    }
    (out, true)
}
#[cfg(not(feature = "driven"))]
fn ordered(_: &Flown, _: &str, _: &str) -> (Vec<Fit>, bool) {
    (Vec::new(), false)
}
/// A command's own word: a space after it where more is to come.
fn word_of(word: &str, after: &str, does: &str) -> Fit {
    Fit { line: if after.is_empty() { word.into() } else { format!("{word} ") }, as_in: format!("{word} {after}").trim_end().into(), says: does.into() }
}
fn follow(word: &str, all: &[Name], typed: &str) -> Vec<Fit> {
    likeliest(all, typed).into_iter().map(|n| Fit { line: format!("{word} {}", n.name), as_in: n.name.clone(), says: n.says.clone() }).collect()
}

/// What may be named after a command: its name, the code it is known by too, what is said of it.
#[derive(Clone, Default)]
struct Name {
    name: String,
    code: String,
    says: String,
}
impl Name {
    fn of(name: impl Into<String>, says: &str) -> Name {
        Name { name: name.into(), says: says.into(), ..Name::default() }
    }
    fn world(name: &str, seed: u32, about: Option<&str>) -> Name {
        let says = about.map_or_else(|| format!("World {seed}"), String::from);
        Name { name: name.into(), code: named::code(about).unwrap_or_default().into(), says }
    }
}
/// As it is compared: no capitals, no dashes, no quotes.
fn bare(s: &str) -> String {
    ui::console::bare(s).trim().into()
}
/// Those whose name begins so, then a word of it, then its code, then those that have it anywhere; none once one is written whole and no longer one begins so.
fn likeliest<'a>(all: &'a [Name], typed: &str) -> Vec<&'a Name> {
    let typed = bare(typed);
    let how = |n: &Name| {
        let name = bare(&n.name);
        match () {
            _ if name == typed => None,
            _ if name.starts_with(&typed) => Some(0),
            _ if name.split_whitespace().any(|w| w.starts_with(&typed)) => Some(1),
            _ if !n.code.is_empty() && bare(&n.code).starts_with(&typed) => Some(2),
            _ => name.contains(&typed).then_some(3),
        }
    };
    let mut out: Vec<(i32, &Name)> = all.iter().filter_map(|n| Some((how(n)?, n))).collect();
    if all.iter().any(|n| bare(&n.name) == typed) {
        out.retain(|o| o.0 == 0);
    }
    out.sort_by_key(|o| o.0);
    out.into_iter().map(|o| o.1).collect()
}
/// Whether a command can be done where one is.
fn there(f: &Flown, word: &str) -> bool {
    match word {
        "dial" => f.gated.as_ref().is_some_and(|g| g.dialled.is_some()),
        "land" => f.seated || !f.walks,
        "be" => !after(f, word).is_empty(),
        _ => true,
    }
}
/// The names that may come after it; none, where it takes figures or nothing.
fn after(f: &Flown, word: &str) -> Vec<Name> {
    let by_name = |mut all: Vec<Name>| {
        all.sort_by_cached_key(|n| n.name.to_lowercase());
        all
    };
    match word {
        "dev" => vec![Name::of("on", "The panel (F3) and its keys"), Name::of("off", "As a player has it")],
        "weather" => vec![Name::of("on", "The clouds back"), Name::of("off", "A clear sky")],
        "world" => by_name(rules::canon::CANON.iter().map(|c| Name::world(c.name, c.seed, c.about)).collect()),
        "dial" => {
            let Some(d) = f.gated.as_ref().and_then(|g| g.dialled.as_ref()) else { return Vec::new() };
            let m = &d.machine;
            by_name(
                (1..=m.count())
                    .filter(|id| *id != d.here)
                    .filter_map(|id| m.world(id).filter(|w| w.gone.is_none() && w.tried.is_none()))
                    .map(|w| Name::world(&w.name, w.seed, w.about))
                    .collect(),
            )
        }
        "near" => skies::names(f).into_iter().map(|n| Name::of(n, "")).collect(),
        "be" => {
            let gate = f.over.place().mapped.facts.which.body == world::other_world::Body::Gate;
            let ships = ALL.into_iter().filter(|c| f.vessel(*c).is_some_and(|v| v.1.is_some()));
            let seats = ships.flat_map(|c| (0..c.seats().len()).map(move |k| named::seat(c, k)));
            gate.then(|| "the gate".to_string()).into_iter().chain(seats).map(|n| Name::of(n, "")).collect()
        }
        _ => Vec::new(),
    }
}
/// A seat's or the gate's, as `be` is told it.
pub(super) fn places() -> Vec<(String, Option<(sim::craft::Craft, usize)>)> {
    let seats = ALL.into_iter().flat_map(|c| (0..c.seats().len()).map(move |k| (named::seat(c, k), Some((c, k)))));
    seats.chain([("the gate".into(), None)]).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(typed: &str, all: &[Name]) -> Vec<String> {
        likeliest(all, typed).into_iter().map(|n| n.name.clone()).collect()
    }
    #[test]
    fn what_begins_as_it_is_typed_comes_first() {
        let all = ["Chulak", "the gate", "Alaris", "the Tel'tak's pilot's seat", "the pilot's seat"].map(|n| Name::of(n, ""));
        assert_eq!(names("ch", &all), ["Chulak"]);
        assert_eq!(names("pil", &all), ["the Tel'tak's pilot's seat", "the pilot's seat"]);
        assert_eq!(names("the p", &all), ["the pilot's seat"]);
        assert_eq!(names("telt", &all), ["the Tel'tak's pilot's seat"]);
        assert_eq!(names("lari", &all), ["Alaris"], "anywhere in it, last");
        assert_eq!(names("", &all).len(), all.len());
        assert!(names("chulak", &all).is_empty(), "written whole: nothing more to tell");
    }
    /// The owner's own: P4X lists the P4X worlds there are, one known by another name too.
    #[test]
    fn a_worlds_code_finds_it() {
        let all: Vec<Name> = rules::canon::CANON.iter().map(|c| Name::world(c.name, c.seed, c.about)).collect();
        let found = names("p4x", &all);
        assert!(found.len() > 3 && found[0].starts_with("P4X-") && found.contains(&"P4X-639".into()) && found.contains(&"Velona".into()), "{found:?}");
        assert!(!found.contains(&"Alaris".into()), "another world's code in what is said of it is not its own");
        assert_eq!(names("P4X636", &all), ["Velona"]);
    }
}
