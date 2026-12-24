//! What an order asks the Texture Viewer to show (`desk::driven` `Order::Ground`), by the words its dropdowns say; the views a kind's sheet has.
use std::path::Path;

use super::fallen::{FALLEN, SEASONS};
use super::kinds::{FROM, KINDS, LIGHTS, SHAPES, SHOWN, SIZES, STONES, THINGS, lands, named};
use super::look::{Eye, Look};
use super::{Textures, proposed};

/// A sheet's views: a picture's name, the words that ask for it after its kind.
pub const SHEET: [(&str, &[&str]); 12] = [
    ("standing, sun at 35°", &["Standing"]),
    ("noon", &["Standing", "Noon"]),
    ("low sun", &["Standing", "Low sun"]),
    ("overcast", &["Standing", "Overcast"]),
    ("shade", &["Standing", "Shade"]),
    ("at a boot", &["At a boot"]),
    ("10 m", &["10 m"]),
    ("60 m, from above", &["60 m"]),
    ("300 m, from above", &["300 m"]),
    ("a slope", &["A slope", "10 m"]),
    ("a hollow and a rise", &["A hollow", "10 m"]),
    ("its height", &["Standing", "Its height"]),
];

/// The first of some names that begins so, whatever its capitals.
fn begun<'a>(names: impl IntoIterator<Item = &'a str>, word: &str) -> Option<usize> {
    let word = word.trim().to_lowercase();
    names.into_iter().position(|n| n.to_lowercase().starts_with(&word))
}

/// What is laid on it: "Stones"; or how many of its small and of its large, in hundredths, and so many cm deeper in it: "Stones 30 60", "Stones 30 60 1.5".
fn laid(w: &str) -> Option<(usize, Option<([f64; 2], f64)>)> {
    let mut all = w.split_whitespace();
    let name = all.next()?;
    let k = THINGS.iter().position(|t| t.0.eq_ignore_ascii_case(name))?;
    let much: Vec<f64> = all.map(|n| n.parse::<f64>().ok().map(|n| (n / 100.0).clamp(0.0, 1.0))).collect::<Option<_>>()?;
    match much[..] {
        [] => Some((k, None)),
        [small, large] => Some((k, Some(([small, large], 0.0)))),
        [small, large, deep] => Some((k, Some(([small, large], deep)))),
        _ => None,
    }
}

/// What fell on it: "Broad leaves"; or under so much of a wood, in hundredths: "Broad leaves 60".
fn fell(w: &str) -> Option<(usize, f64)> {
    let w = w.trim().to_lowercase();
    let (k, rest) = FALLEN.iter().enumerate().find_map(|(k, f)| Some((k, w.strip_prefix(&f.0.to_lowercase())?)))?;
    let under = if rest.trim().is_empty() { 100.0 } else { rest.trim().parse::<f64>().ok()? };
    Some((k, (under / 100.0).clamp(0.0, 1.0)))
}

/// What the words ask for: a kind first, then as many as wanted, all else as it is when the viewer opens; the propositions named, today's as "today's".
pub fn read(words: &[String]) -> Result<(Look, Vec<String>), String> {
    let kinds = || KINDS.iter().map(|k| k.name).collect::<Vec<_>>().join(", ");
    let first = words.first().ok_or_else(|| format!("which kind? {}", kinds()))?;
    let kind = named(first).ok_or_else(|| format!("no kind \"{first}\": {}", kinds()))?;
    let (mut l, mut parts) = (Look { kind, ..Look::default() }, Vec::new());
    for w in &words[1..] {
        if let Some(k) = named(w) {
            l.meets = Some(k);
        } else if let Some((k, much)) = laid(w) {
            (l.on, (l.much, l.deep_in)) = (Some(k), much.unwrap_or((l.much, l.deep_in)));
        } else if let Some((k, under)) = fell(w) {
            (l.fell, l.under) = (Some(k), under);
        } else if let Some(k) = SEASONS.iter().position(|s| s.eq_ignore_ascii_case(w.trim())) {
            l.season = Some(k);
        } else if let Some(k) = STONES.iter().position(|s| s.0.eq_ignore_ascii_case(w.trim())) {
            l.stone = Some(k);
        } else if let Some(k) = lands().iter().position(|n| n.eq_ignore_ascii_case(w.trim())) {
            l.land = Some(k);
        } else if w.len() == 1 && w.chars().all(char::is_alphabetic) || w.eq_ignore_ascii_case("today's") {
            parts.push(w.to_uppercase());
        } else if let Some(k) = begun(LIGHTS.iter().map(|l| l.name).chain(["Turned by hand", "The world's own"]), w) {
            l.light = k;
        } else if let Some(k) = begun(FROM.iter().map(|f| f.0), w) {
            l.eye = Eye::from(FROM[k].1, FROM[k].2);
        } else if let Some(k) = begun(SHAPES, w) {
            l.shape = k;
        } else if let Some(k) = begun(SHOWN, w) {
            l.shown = k;
        } else if let Some(k) = begun(SIZES, w) {
            l.size = k;
        } else {
            match &*w.to_lowercase() {
                "grey" => l.grey = true,
                "a metre" => l.metre = true,
                "hexagons" => l.edges = true,
                "no relief" => l.deep = false,
                _ => return Err(format!("\"{w}\" is none of what the Texture Viewer's tab says: another kind that it meets, what is laid on it (\"Stones\", or \"Stones 30 60 1.5\": how many of the small and the large, %, how much deeper in it, cm), the stone it is of (\"Basalt\"), a land whose colours it is in, a light, a distance, a shape, what is shown, a size, a proposition's letter, today's, grey, a metre, hexagons, no relief")),
            }
        }
    }
    Ok((l, parts))
}

impl Textures {
    /// Shown so at once, its files looked at anew.
    pub fn ask(&mut self, root: &Path, words: &[String]) -> Result<(), String> {
        let (look, parts) = read(words)?;
        let there: Vec<String> = proposed::of(root, look.kind).into_iter().map(|p| p.name).collect();
        if let Some(none) = parts.iter().find(|p| *p != "TODAY'S" && !there.contains(p)) {
            return Err(format!("no proposition {none} of {}: ascended/textures/{}/ has {}", KINDS[look.kind].name, KINDS[look.kind].folder, if there.is_empty() { "none".into() } else { there.join(", ") }));
        }
        (self.look, self.asked) = (look, true);
        self.arrived();
        self.today = parts.is_empty() || parts.iter().any(|p| p == "TODAY'S");
        self.out = there.into_iter().filter(|p| !parts.is_empty() && !parts.contains(p)).collect();
        self.look_again();
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn words(all: &[&str]) -> Vec<String> {
        all.iter().map(|w| w.to_string()).collect()
    }

    #[test]
    fn its_words_are_its_dropdowns() {
        let (l, parts) = read(&words(&["sand", "low sun", "10 m", "a slope", "grass", "b", "today's"])).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.kind, l.meets, l.light, l.shape, l.eye.far), (6, Some(0), 2, 1, 10.0));
        assert_eq!(parts, ["B", "TODAY'S"]);
        let on = |w| read(&words(&["snow", w])).map(|(l, _)| (l.on, l.much, l.deep_in));
        assert_eq!((on("stones"), on("Stones 30 60")), (Ok((Some(0), [0.12, 0.1], 0.0)), Ok((Some(0), [0.3, 0.6], 0.0))));
        assert_eq!(on("stones 30 60 2"), Ok((Some(0), [0.3, 0.6], 0.02)));
        assert!(on("stones 30").is_err() && on("stones many few").is_err());
        let (l, _) = read(&words(&["earth", "broad leaves 60", "autumn"])).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.fell, l.under, l.season), (Some(0), 0.6, Some(1)));
        assert_eq!(read(&words(&["rock", "slate"])).map(|(l, _)| l.stone), Ok(Some(4)));
        assert!(read(&words(&["Sand", "moonlight"])).is_err_and(|e| e.contains("moonlight")));
        assert!(read(&words(&["Lava"])).is_err() && read(&[]).is_err());
    }

    /// Each of a sheet's views is asked for by words that are understood, and none twice.
    #[test]
    fn a_sheets_views_are_there() {
        let mut seen: Vec<Look> = Vec::new();
        for (name, asked) in SHEET {
            let all: Vec<&str> = ["Earth"].into_iter().chain(asked.iter().copied()).collect();
            let (l, _) = read(&words(&all)).unwrap_or_else(|e| panic!("{name}: {e}"));
            assert!(!seen.contains(&l), "{name} twice");
            seen.push(l);
        }
    }
}
