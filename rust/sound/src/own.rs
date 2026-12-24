//! What a hearing is heard by, over the table's and the code's own (docs/systems/what-is-heard.md): a sound's figures (its level at a metre, how wide it is, its
//! shares of air, body, deep and echo), the wind's voices, a recording in the place of a wide sound. The game's are what its owner saved, a thing at a
//! time (`rust/saved/sounds/`, `rust/saved/wind-voices/`: desk reads them); a tool's, what it tries. Empty, all is as the code has it.
use crate::blown::{ALL, Nature, Through, VOICES};
use crate::layers::Layer;
use crate::table::{Row, TABLE};

/// A row's figures: what of it may be tried and saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figures {
    /// dB SPL at a metre.
    pub spl: f32,
    /// m.
    pub width: f32,
    /// How much of it comes by the air, by one's own body, to the deep way, back from the place.
    pub air: f32,
    pub body: f32,
    pub low: f32,
    pub echo: f32,
}
/// A figure as it is saved and shown: its name, what it says, between what it may be, by what step, its unit.
pub struct Figure {
    pub key: &'static str,
    pub name: &'static str,
    pub ends: [f64; 2],
    pub step: f64,
    pub unit: &'static str,
}
pub const FIGURES: [Figure; 6] = [
    Figure { key: "level", name: "Its level at a metre", ends: [-20.0, 140.0], step: 0.5, unit: "dB" },
    Figure { key: "width", name: "How wide it is", ends: [0.0, 20.0], step: 0.1, unit: "m" },
    Figure { key: "air", name: "Through the air", ends: [0.0, 1.0], step: 0.01, unit: "" },
    Figure { key: "body", name: "Through one's body", ends: [0.0, 1.0], step: 0.01, unit: "" },
    Figure { key: "low", name: "To the deep way", ends: [0.0, 1.0], step: 0.01, unit: "" },
    Figure { key: "echo", name: "Sent back by the place", ends: [0.0, 1.0], step: 0.01, unit: "" },
];
impl Figure {
    /// On its step, between its ends.
    pub fn snapped(&self, v: f64) -> f64 {
        let on = (v.clamp(self.ends[0], self.ends[1]) / self.step).round() * self.step;
        (on * 1e6).round() / 1e6
    }
}
/// What is round the ear on every side has its level alone: the rest is the land's to say.
pub fn wide(row: &Row) -> bool {
    row.width > 1e6
}
/// So many of `FIGURES` a row has.
pub fn figures_of(row: &Row) -> usize {
    if wide(row) { 1 } else { FIGURES.len() }
}
impl Figures {
    pub const fn of(r: &Row) -> Figures {
        Figures { spl: r.spl, width: r.width, air: r.ways.air, body: r.ways.body, low: r.low, echo: r.echo }
    }
    /// In `FIGURES`' order.
    pub fn values(&self) -> [f32; 6] {
        [self.spl, self.width, self.air, self.body, self.low, self.echo]
    }
    pub fn set(&mut self, k: usize, v: f32) {
        match k {
            0 => self.spl = v,
            1 => self.width = v,
            2 => self.air = v,
            3 => self.body = v,
            4 => self.low = v,
            _ => self.echo = v,
        }
    }
}

/// Where a row is in the table.
pub fn place_of(row: &Row) -> usize {
    TABLE.iter().position(|r| r.name == row.name).unwrap_or(0)
}
/// The wide sounds a recording may take the place of, by their rows, in the mixer's beds' order.
pub const WIDE: [&str; 5] = ["wind", "leaves", "surf", "sea", "river"];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    pub rows: [Figures; TABLE.len()],
    /// The wind's voices by what it blows through, in `ALL`'s order, each in place of the one hiss there is for all of it; none: that hiss.
    pub voices: [Option<Nature>; ALL.len()],
    /// A recording of the hearing's clips for one of `WIDE`.
    pub recorded: [Option<usize>; WIDE.len()],
    /// A layer let out louder or softer by so many dB, the ear used to what it was: how two ways are brought to one loudness.
    pub brought: Option<(Layer, f32)>,
}
impl Default for Own {
    fn default() -> Own {
        Own { rows: std::array::from_fn(|k| Figures::of(&TABLE[k])), voices: [None; ALL.len()], recorded: [None; WIDE.len()], brought: None }
    }
}
/// The families saved, as folders: the table's rows, the wind's voices.
pub const SOUNDS: &str = "sounds";
pub const VOICED: &str = "wind-voices";
pub const FAMILIES: [&str; 2] = [SOUNDS, VOICED];
/// What each of them is made of, by name.
pub fn things(family: &str) -> Vec<&'static str> {
    match family {
        SOUNDS => TABLE.iter().map(|r| r.name).collect(),
        VOICED => ALL.iter().map(|t| t.name()).collect(),
        _ => Vec::new(),
    }
}

impl Own {
    pub fn row(&self, k: usize) -> Figures {
        self.rows[k]
    }
    pub fn named(&self, name: &str) -> Figures {
        TABLE.iter().position(|r| r.name == name).map_or(self.rows[0], |k| self.rows[k])
    }
    pub fn set(&mut self, k: usize, of: usize, v: f32) {
        self.rows[k].set(of, v);
    }
    /// A thing's numbers laid over: its family, its name, each number by its name. What is refused, each in words.
    pub fn lay(&mut self, family: &str, thing: &str, numbers: &[(String, Vec<f64>)]) -> Vec<String> {
        let refused = |name: &str, v: &[f64]| format!("{thing}: {name} {v:?} is not one of its numbers as it has them");
        let mut all = Vec::new();
        match family {
            SOUNDS => {
                let Some(k) = TABLE.iter().position(|r| r.name == thing) else { return vec![format!("no sound named {thing:?}")] };
                for (name, v) in numbers {
                    match (FIGURES[..figures_of(&TABLE[k])].iter().position(|f| f.key == name), &v[..]) {
                        (Some(of), [v]) if (FIGURES[of].ends[0]..=FIGURES[of].ends[1]).contains(v) => self.rows[k].set(of, *v as f32),
                        _ => all.push(refused(name, v)),
                    }
                }
            }
            VOICED => {
                let Some(k) = ALL.iter().position(|t| t.name() == thing) else { return vec![format!("the wind has no voice named {thing:?}")] };
                let voice = self.voices[k].get_or_insert(VOICES[k]);
                for (name, v) in numbers {
                    match voice.with(name, v) {
                        Some(n) => *voice = n,
                        None => all.push(refused(name, v)),
                    }
                }
            }
            _ => all.push(format!("{family}: not a family of the sound's")),
        }
        all
    }
    /// A sound's figures by name, as they are saved.
    pub fn numbers(&self, k: usize) -> Vec<(&'static str, f64)> {
        let v = self.rows[k].values();
        FIGURES[..figures_of(&TABLE[k])].iter().zip(v).map(|(f, v)| (f.key, f.snapped(v.into()))).collect()
    }
    /// Whether a row is not as the table has it.
    pub fn changed(&self, k: usize) -> bool {
        self.rows[k] != Figures::of(&TABLE[k])
    }
    /// The voice the wind has through something, if it has one of its own.
    pub fn voice(&self, t: Through) -> Option<Nature> {
        ALL.iter().position(|o| *o == t).and_then(|k| self.voices[k])
    }
    /// Every voice there is proposed for the wind.
    pub fn voiced() -> Own {
        Own { voices: VOICES.map(Some), ..Own::default() }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn number(name: &str, v: &[f64]) -> (String, Vec<f64>) {
        (name.to_string(), v.to_vec())
    }

    #[test]
    fn a_sound_saved_is_heard_by_its_own_figures_and_the_others_by_the_tables() {
        let mut o = Own::default();
        let step = place_of(crate::table::row("step").unwrap_or(&TABLE[0]));
        assert!((0..TABLE.len()).all(|k| !o.changed(k)));
        assert_eq!(o.lay(SOUNDS, "step", &[number("level", &[60.0]), number("body", &[0.5])]), Vec::<String>::new());
        assert_eq!((o.named("step").spl, o.named("step").body, o.named("step").low), (60.0, 0.5, TABLE[step].low));
        assert_eq!((0..TABLE.len()).filter(|k| o.changed(*k)).collect::<Vec<_>>(), [step]);
        // (As it is written, it is read again.)
        let mut again = Own::default();
        let numbers: Vec<_> = o.numbers(step).into_iter().map(|(n, v)| number(n, &[v])).collect();
        assert!(again.lay(SOUNDS, "step", &numbers).is_empty() && again == o);
    }

    #[test]
    fn what_is_not_the_sounds_is_refused_and_nothing_of_it_laid() {
        let mut o = Own::default();
        assert_eq!(o.lay(SOUNDS, "thunder", &[]).len(), 1);
        assert_eq!(o.lay("grass", "step", &[]).len(), 1);
        for wrong in [number("level", &[900.0]), number("level", &[f64::NAN]), number("width", &[1.0, 2.0]), number("colour", &[1.0])] {
            assert_eq!(o.lay(SOUNDS, "step", &[wrong]).len(), 1);
        }
        // (What is all round has its level alone.)
        assert_eq!(o.lay(SOUNDS, "river", &[number("width", &[3.0])]).len(), 1);
        assert_eq!(o, Own::default());
    }

    /// Every number of every voice as the code has it can be written and read again the same; a file that says one number alone keeps the others.
    #[test]
    fn a_voice_of_the_winds_is_its_numbers_by_name() {
        let mut o = Own::default();
        for (k, t) in ALL.into_iter().enumerate() {
            let numbers: Vec<_> = VOICES[k].numbers().into_iter().map(|(n, v)| (n.to_string(), v)).collect();
            assert_eq!(o.lay(VOICED, t.name(), &numbers), Vec::<String>::new(), "{t:?}");
        }
        let near = |a: f32, b: f32| (a - b).abs() <= 1e-6 * a.abs().max(b.abs());
        assert_eq!(o.voices.iter().flatten().count(), ALL.len());
        for (a, b) in o.voices.into_iter().flatten().zip(VOICES) {
            assert!(a.numbers().iter().zip(b.numbers()).all(|(a, b)| a.0 == b.0 && a.1.iter().zip(&b.1).all(|(x, y)| near(*x as f32, *y as f32))), "{a:?} {b:?}");
        }
        assert!(o.lay(VOICED, "needles", &[number("whirls", &[5.0])]).is_empty());
        assert_eq!(o.voice(Through::Needles).and_then(|n| n.sough).map(|s| (s.share, s.q)), Some((5.0, 0.9)));
        for wrong in [number("touch Hz", &[900.0, 100.0]), number("touch Hz", &[900.0]), number("scrapes", &[2.0]), number("hum", &[1.0])] {
            assert_eq!(o.lay(VOICED, "needles", &[wrong]).len(), 1);
        }
        assert_eq!(o.lay(VOICED, "bamboo", &[]).len(), 1);
        // (One saved is that one's alone: the others stay the one hiss.)
        let mut one = Own::default();
        assert!(one.lay(VOICED, "reeds", &[]).is_empty());
        assert_eq!((one.voice(Through::Reeds), one.voice(Through::Needles)), (Some(VOICES[4]), None));
    }
}
