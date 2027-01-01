//! What is searched for, in every entry: its names, and all that is told of it. Accents, capitals and the strokes in Goa'uld names count for nothing.
use super::all::{Lore, words};

/// Letters and figures alone, small and bare; a word's strokes and points are left out.
pub fn bare(t: &str) -> String {
    let plain = |c: char| match c {
        '\'' | '\u{2019}' | '.' | '-' => None,
        'à' | 'á' | 'â' | 'ä' | 'ã' | 'å' => Some('a'),
        'ç' => Some('c'),
        'è' | 'é' | 'ê' | 'ë' => Some('e'),
        'ì' | 'í' | 'î' | 'ï' => Some('i'),
        'ñ' => Some('n'),
        'ò' | 'ó' | 'ô' | 'ö' | 'õ' => Some('o'),
        'ù' | 'ú' | 'û' | 'ü' => Some('u'),
        c => Some(c),
    };
    t.to_lowercase().chars().filter_map(plain).collect()
}

struct Held {
    name: String,
    also: Vec<String>,
    /// Its words one by one, each after a space, those of "half-ascended" too: a word asked for is the start of one, or "Ra" would be found in "during".
    all: String,
}
/// Every entry made ready to be searched.
pub struct Sought(Vec<Held>);

impl Sought {
    pub fn of(l: &Lore) -> Sought {
        let held = |e: &super::all::Entry| {
            let mut all = String::new();
            for line in e.told().map(words).chain(e.more.iter().map(|m| m.0.clone())) {
                for word in line.split(|c: char| !(c.is_alphanumeric() || "'\u{2019}.-".contains(c))) {
                    let whole = bare(word);
                    let parts = word.contains('-').then(|| word.split('-').map(bare)).into_iter().flatten();
                    for w in std::iter::once(whole).chain(parts).filter(|w| !w.is_empty()) {
                        all.push(' ');
                        all.push_str(&w);
                    }
                }
            }
            Held { name: bare(&e.name), also: e.also.iter().chain(&e.marks).map(|a| bare(a)).collect(), all }
        };
        Sought(l.entries.iter().map(held).collect())
    }
    /// What answers, the best first: its name, the start of its name, a part of it, its other names, what is told of it; then, of two alike, the one more is told of.
    pub fn found(&self, l: &Lore, query: &str) -> Vec<usize> {
        let asked = asked(query);
        let whole = asked.join(" ");
        if whole.is_empty() {
            return Vec::new();
        }
        let rank = |h: &Held| {
            let starts = |text: &str, w: &str| text.starts_with(w) || text.contains(&format!(" {w}"));
            if h.name == whole || h.also.contains(&whole) {
                Some(0)
            } else if h.name.strip_prefix("the ").unwrap_or(&h.name).starts_with(&whole) {
                Some(1)
            } else if asked.iter().all(|w| starts(&h.name, w)) {
                Some(2)
            } else if h.name.contains(&whole) || h.also.iter().any(|a| a.contains(&whole)) {
                Some(3)
            } else {
                asked.iter().all(|w| h.name.contains(w) || h.also.iter().any(|a| a.contains(w)) || h.all.contains(&format!(" {w}"))).then_some(4)
            }
        };
        let mut all: Vec<(u8, usize)> = self.0.iter().enumerate().filter_map(|(i, h)| Some((rank(h)?, i))).collect();
        all.sort_by_key(|&(r, i)| (r, std::cmp::Reverse(l.entries[i].by.len())));
        all.into_iter().map(|a| a.1).collect()
    }
}
/// The words asked for.
fn asked(query: &str) -> Vec<String> {
    query.split_whitespace().map(bare).filter(|w| !w.is_empty()).collect()
}

/// The first line of an entry that holds a word asked for, cut round it: before it, the word, after it.
pub fn place(l: &Lore, i: usize, query: &str) -> Option<[String; 3]> {
    let asked = asked(query);
    for line in l.entries[i].told().map(words) {
        let mut at = 0;
        for word in line.split_inclusive(|c: char| !(c.is_alphanumeric() || "'\u{2019}.-".contains(c))) {
            let own = word.trim_end_matches(|c: char| !c.is_alphanumeric());
            let here = std::iter::once(own).chain(own.split('-')).map(bare).any(|t| asked.iter().any(|w| t.starts_with(w)));
            if here && !own.is_empty() {
                // (From the start of a word, some forty letters before it.)
                let from = if line[..at].chars().count() < 46 {
                    0
                } else {
                    line[..at].char_indices().rev().nth(40).and_then(|(k, _)| line[k..at].find(' ').map(|s| k + s + 1)).unwrap_or(at)
                };
                let after = line[at + own.len()..].chars().take(90).collect();
                return Some([format!("{}{}", if from > 0 { "\u{2026} " } else { "" }, &line[from..at]), own.to_string(), after]);
            }
            at += word.len();
        }
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_name_is_found_however_it_is_written_and_before_what_only_speaks_of_it() {
        let l = Lore::ours();
        let s = Sought::of(&l);
        let first = |q: &str| s.found(&l, q).first().map(|i| l.entries[*i].name.clone()).unwrap_or_default();
        assert_eq!(
            [first("goauld"), first("GOA'ULD"), first("thor"), first("4.01")].map(|n| bare(&n)),
            ["goauld".to_string(), "goauld".into(), "thor".into(), bare(&l.entries[l.episodes["4.01"]].name)]
        );
        // (The start of a word alone: "ra" is not found in "during".)
        let ra = s.found(&l, "ra");
        assert_eq!(l.entries[ra[0]].name, "Ra");
        assert!(ra.len() < l.entries.len() / 2);
        assert!(s.found(&l, "  ").is_empty() && s.found(&l, "zzzqq").is_empty());
        // (On words of its own: ours are mended.)
        let text = r#"{"volumes":[{"key":"earth","name":"Earth","holds":"","sections":[""]}],
            "entries":[{"id":"a","name":"One thing","kind":"thing","volume":0,"section":0,"facts":[["He slept long in a pod."]]}],
            "episodes":{},"lines":[],"times":[],"ages":[],"races":[],"map":{},"drawings":[]}"#;
        let own = Lore::read(text).expect("a small lore");
        assert_eq!(Sought::of(&own).found(&own, "slept pod"), [0]);
        let [before, word, after] = place(&own, 0, "slept pod").expect("its line");
        assert!(["slept", "pod"].iter().any(|w| bare(&word).starts_with(w)), "{before}|{word}|{after}");
    }
}
