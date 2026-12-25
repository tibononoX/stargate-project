//! What a trip through the wormhole is made and drawn by, where its owner saved it over the code's (docs/systems/the-wormhole-viewer.md): `rust/saved/wormhole/<thing>.json`, a
//! group of the Wormhole Viewer's tab a file, built in as the rest of what is saved. No world is made of them: they are the game's own, the same on every trip.
use std::path::Path;

use draw::through::{LOOK, Look};
use sim::trip::{LINES, Lines, WORMHOLE, WormholeParams};

use super::{FILES, file_of, files_under, numbers_of};

/// Its folder in `rust/saved/`.
pub const FAMILY: &str = "wormhole";

/// The tunnel's numbers; when one is drawn out into lines; the place behind the water.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Way {
    pub numbers: WormholeParams,
    pub lines: Lines,
    pub look: Look,
}
/// The code's own, nothing saved over it.
pub const CODE: Way = Way { numbers: WORMHOLE, lines: LINES, look: LOOK };

/// What a thing's numbers are of: the trip's, from the so-manieth of its names to before another; the lines'; the place's.
#[derive(Clone, Copy)]
enum Of {
    Trip([usize; 2]),
    Lines,
    Place,
}
/// The things, each a file, in the order of the viewer's tab.
const EACH: [(&str, Of); 6] = [
    ("drawn out into lines", Of::Lines),
    ("the place behind the water", Of::Place),
    ("the tube", Of::Trip([0, 11])),
    ("the bands of light", Of::Trip([11, 17])),
    ("the stars and the blue bands", Of::Trip([23, 34])),
    ("the wall", Of::Trip([17, 23])),
];
const INTO: [&str; 4] = ["begins", "all", "thin", "gone"];
const PLACE: [&str; 8] = ["deepens", "brightens", "over him", "edge", "its own", "its streaks", "its light", "the water's back"];
/// Their names.
pub const THINGS: [&str; 6] = [EACH[0].0, EACH[1].0, EACH[2].0, EACH[3].0, EACH[4].0, EACH[5].0];

/// One of the place's (`PLACE`): a strength, or a colour's three.
fn of_place(l: &mut Look, k: usize) -> &mut [f32] {
    match k {
        0 => std::slice::from_mut(&mut l.deepens),
        1 => std::slice::from_mut(&mut l.brightens),
        2 => std::slice::from_mut(&mut l.over_him),
        3 => std::slice::from_mut(&mut l.edge),
        4 => &mut l.pale,
        5 => &mut l.streak,
        6 => &mut l.bright,
        _ => &mut l.back,
    }
}
fn of_lines(l: &mut Lines) -> [&mut f64; 4] {
    [&mut l.begins, &mut l.all, &mut l.thin, &mut l.gone]
}

impl Way {
    /// A thing's numbers by name: a colour three, the others one. None: no such thing.
    pub fn of(&self, thing: &str) -> Option<Vec<(&'static str, Vec<f64>)>> {
        // (As they are written, not as a sum or a card left them: 0.3, not 0.30000000000000004.)
        let read = |v: f64| (v * 1e5).round() / 1e5;
        let (mut lines, mut look) = (self.lines, self.look);
        Some(match EACH.iter().find(|e| e.0 == thing)?.1 {
            Of::Trip([from, to]) => {
                let all = self.numbers.values();
                (from..to).map(|k| (WormholeParams::KEYS[k], vec![read(all[k])])).collect()
            }
            Of::Lines => INTO.into_iter().zip(of_lines(&mut lines)).map(|(n, v)| (n, vec![read(*v)])).collect(),
            Of::Place => (0..PLACE.len()).map(|k| (PLACE[k], of_place(&mut look, k).iter().map(|v| read((*v).into())).collect())).collect(),
        })
    }
    /// A thing's numbers laid over these; those that are none of its own are left out, each told why.
    pub fn lay(&mut self, thing: &str, numbers: &[(String, Vec<f64>)]) -> Vec<String> {
        let Some((_, of)) = EACH.iter().find(|e| e.0 == thing) else { return vec![format!("{thing}: not a thing of the wormhole's")] };
        let mut refused = Vec::new();
        for (name, v) in numbers {
            if !self.put(*of, name, v) {
                refused.push(format!("{name}: not a number of it, or not as many as it has"));
            }
        }
        refused
    }
    fn put(&mut self, of: Of, name: &str, v: &[f64]) -> bool {
        if v.iter().any(|v| !v.is_finite()) {
            return false;
        }
        match (of, v) {
            (Of::Trip([from, to]), [v]) => {
                let mut all = self.numbers.values();
                let Some(k) = (from..to).find(|k| WormholeParams::KEYS[*k] == name) else { return false };
                all[k] = *v;
                self.numbers = WormholeParams::from_values(&all).unwrap_or(self.numbers);
            }
            (Of::Lines, [v]) => match INTO.iter().position(|n| *n == name) {
                Some(k) => *of_lines(&mut self.lines)[k] = *v,
                None => return false,
            },
            (Of::Place, v) => match PLACE.iter().position(|n| *n == name).map(|k| of_place(&mut self.look, k)) {
                Some(to) if to.len() == v.len() => to.iter_mut().zip(v).for_each(|(to, v)| *to = *v as f32),
                _ => return false,
            },
            _ => return false,
        }
        true
    }
    /// One of its things as another has it, the rest as it is.
    pub fn with(mut self, thing: &str, from: &Way) -> Way {
        let numbers: Vec<_> = from.of(thing).into_iter().flatten().map(|(n, v)| (n.to_string(), v)).collect();
        self.lay(thing, &numbers);
        self
    }
}

/// The wormhole's among files read (each its family, its name, its text), over the code's; what could not be laid, in words.
pub fn way_in(files: &[(&str, &str, &str)]) -> (Way, Vec<String>) {
    let (mut way, mut refused) = (CODE, Vec::new());
    for (family, file, text) in files.iter().filter(|f| f.0 == FAMILY) {
        let said = |r: String| format!("{family}/{file}.json: {r}");
        match (THINGS.iter().find(|t| file_of(t) == *file), numbers_of(text)) {
            (None, _) => refused.push(said("not a thing the game has".into())),
            (_, Err(e)) => refused.push(said(e)),
            (Some(thing), Ok(numbers)) => refused.extend(way.lay(thing, &numbers).into_iter().map(said)),
        }
    }
    (way, refused)
}
/// What the game goes by: what was saved when it was built, over the code's. Read anew each time: once a trip, once a gate gone through, never a frame.
pub fn way() -> Way {
    let (way, refused) = way_in(FILES);
    for r in refused {
        eprintln!("saved, left out: {r}");
    }
    way
}
/// What is saved of it now under `root`.
pub fn way_on_disk(root: &Path) -> (Way, Vec<String>) {
    let files = files_under(root, [FAMILY].into_iter());
    way_in(&files.iter().map(|(f, n, t)| (f.as_str(), n.as_str(), t.as_str())).collect::<Vec<_>>())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every number a trip has is of one thing, once; what is saved of a thing is that thing's alone, read again the same; nothing saved, the code's.
    #[test]
    fn a_way_saved_is_read_again_the_same() {
        let mut named: Vec<&str> = THINGS[2..].iter().flat_map(|t| CODE.of(t).expect("a thing")).map(|n| n.0).collect();
        named.sort_unstable();
        let mut all = WormholeParams::KEYS.to_vec();
        all.sort_unstable();
        assert_eq!(named, all, "each of the trip's numbers in one group");
        assert_eq!(THINGS.iter().fold(CODE, |w, t| w.with(t, &CODE)), CODE, "read as they are written");
        assert_eq!(way_in(&[]), (CODE, Vec::new()));
        let files = [
            (FAMILY, "drawn-out-into-lines", r#"{"all": 2.0}"#),
            (FAMILY, "the-place-behind-the-water", r#"{"over him": 0.5, "its streaks": [0.1, 0.2, 0.3], "the water's back": [1, 1]}"#),
            (FAMILY, "the-tube", r#"{"speed": 30, "slitAt": 1}"#),
            (FAMILY, "the-sky", "{}"),
            ("sounds", "step", "{}"),
        ];
        let (way, refused) = way_in(&files);
        assert_eq!(refused.len(), 3, "a colour of two, another group's number, no such thing: {refused:?}");
        let mut own = CODE;
        (own.numbers.speed, own.lines.all, own.look.over_him, own.look.streak) = (30.0, 2.0, 0.5, [0.1, 0.2, 0.3]);
        assert_eq!(way, own, "the rest the code's");
        assert_eq!(CODE.with("the tube", &way).numbers, way.numbers);
    }

    /// Every file saved of it is laid whole.
    #[test]
    fn what_is_saved_of_the_way_is_the_games() {
        assert_eq!(way_in(FILES).1, Vec::<String>::new());
    }
}
