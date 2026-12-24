//! Sounds proposed beside today's, for the owner to judge in the Audio Tuner: **none of it is in the game**, whose `Hearing::proposed` is always the default, today's
//! sounds (docs/rust-plan/21-the-sound/06-the-steps.md). A family at a time: what the wind blows through (`blown`), water (`flowing`, along its `banks`), what hides a sound (`hides`), the night's callers (`nights`). A
//! proposition is a few lines of text, so that one is made or changed with nothing built again: its family and its voice, then only the numbers that part from the
//! code's own. What reads the files, and shows them, is the tuner's.
//!
//! ```text
//! # A brook that babbles less, over a fuller rush.
//! water brook
//! runs 4
//! rush 0.7
//! ```
//! Under `own`, in place of a voice, the family is as the code has it: each cover its own wind, each beach its own wash.
use crate::blown::{self, Through};
use crate::flowing::{self, Voice};
use crate::hides::{self, Veil};
use crate::nights;

/// What is proposed now, a family each; none: as the game has it.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Proposed {
    pub wind: Option<Set<Through>>,
    pub water: Option<Set<Voice>>,
    pub hides: Option<Set<Veil>>,
    pub night: Option<Set<nights::Voice>>,
}
/// One family's proposition.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Proposition {
    Wind(Set<Through>),
    Water(Set<Voice>),
    Hides(Set<Veil>),
    Night(Set<nights::Voice>),
}
impl Proposed {
    /// All of what the code proposes.
    pub const ALL: Proposed = Proposed { wind: Some(Set::OWN), water: Some(Set::OWN), hides: Some(Set::OWN), night: Some(Set::OWN) };
    /// The same with one family's in it.
    pub fn with(self, p: Proposition) -> Proposed {
        match p {
            Proposition::Wind(s) => Proposed { wind: Some(s), ..self },
            Proposition::Water(s) => Proposed { water: Some(s), ..self },
            Proposition::Hides(s) => Proposed { hides: Some(s), ..self },
            Proposition::Night(s) => Proposed { night: Some(s), ..self },
        }
    }
}

/// A family's voices: their names, their numbers.
pub trait Voiced: Copy + PartialEq + core::fmt::Debug + 'static {
    type Nature: Copy + PartialEq + core::fmt::Debug;
    const ALL: &'static [Self];
    fn name(self) -> &'static str;
    fn nature(self) -> Self::Nature;
    /// Each of its numbers by its name.
    fn numbers(n: &mut Self::Nature, each: &mut dyn FnMut(&'static str, &mut [f32]));
}
/// A family as proposed: one voice of it, with its numbers, wherever there is something of its kind; none: each place its own, as the code has them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Set<V: Voiced>(pub Option<(V, V::Nature)>);
impl<V: Voiced> Set<V> {
    pub const OWN: Set<V> = Set(None);
    /// The voice asked for where `own` is what the place itself has, and its numbers.
    pub fn of(&self, own: V) -> (V, V::Nature) {
        self.0.unwrap_or_else(|| (own, own.nature()))
    }
    /// The same, but only if the one proposed is of the same kind.
    pub fn among(&self, own: V, alike: impl Fn(V) -> bool) -> (V, V::Nature) {
        self.0.filter(|(v, _)| alike(*v)).unwrap_or_else(|| (own, own.nature()))
    }
}

/// What a proposition's text says; else what is wrong in it, and on which line.
pub fn read(text: &str) -> Result<Proposition, String> {
    let said = |l: &str| l.split('#').next().unwrap_or("").split_whitespace().map(str::to_string).collect::<Vec<_>>();
    let lines: Vec<(usize, Vec<String>)> = text.lines().enumerate().map(|(k, l)| (k + 1, said(l))).filter(|(_, w)| !w.is_empty()).collect();
    let Some(((n, first), rest)) = lines.split_first() else { return Err("nothing in it: its first line says its family and its voice, as \"water brook\"".into()) };
    let voice = first[1..].join(" ");
    match first[0].as_str() {
        "wind" => set(*n, &voice, rest).map(Proposition::Wind),
        "water" => set(*n, &voice, rest).map(Proposition::Water),
        "hides" => set(*n, &voice, rest).map(Proposition::Hides),
        "night" => set(*n, &voice, rest).map(Proposition::Night),
        other => Err(format!("line {n}: no family \"{other}\": wind, water, hides or night")),
    }
}
fn set<V: Voiced>(n: usize, voice: &str, lines: &[(usize, Vec<String>)]) -> Result<Set<V>, String> {
    let names = || V::ALL.iter().map(|v| v.name()).collect::<Vec<_>>().join(", ");
    if voice == "own" {
        return lines.first().map_or(Ok(Set::OWN), |(n, _)| Err(format!("line {n}: \"own\" has no numbers: name one voice ({})", names())));
    }
    let Some(v) = V::ALL.iter().find(|v| v.name() == voice) else { return Err(format!("line {n}: no voice \"{voice}\": own, {}", names())) };
    let mut nature = v.nature();
    for (n, words) in lines {
        let values: Vec<f32> = words[1..]
            .iter()
            .map(|w| w.parse::<f32>().ok().filter(|x| x.is_finite() && *x >= 0.0).ok_or(format!("line {n}: \"{w}\" is not a number of 0 or more")))
            .collect::<Result<_, _>>()?;
        let (mut had, mut known) = (None, Vec::new());
        V::numbers(&mut nature, &mut |name, at| {
            known.push(name);
            if name == words[0] {
                had = Some(at.len());
                if at.len() == values.len() {
                    at.copy_from_slice(&values);
                }
            }
        });
        match had {
            None => return Err(format!("line {n}: {voice} has no \"{}\": {}", words[0], known.join(", "))),
            Some(many) if many != values.len() => return Err(format!("line {n}: \"{}\" is {many} number{}", words[0], if many > 1 { "s" } else { "" })),
            _ => {}
        }
    }
    Ok(Set(Some((*v, nature))))
}
/// A proposition as its text, all its numbers said.
pub fn written(p: &Proposition) -> String {
    match p {
        Proposition::Wind(s) => text("wind", s),
        Proposition::Water(s) => text("water", s),
        Proposition::Hides(s) => text("hides", s),
        Proposition::Night(s) => text("night", s),
    }
}
fn text<V: Voiced>(family: &str, s: &Set<V>) -> String {
    let Some((v, mut nature)) = s.0 else { return format!("{family} own\n") };
    let mut all = format!("{family} {}\n", v.name());
    V::numbers(&mut nature, &mut |name, at| {
        all += name;
        for x in at {
            all += &format!(" {x}");
        }
        all += "\n";
    });
    all
}

impl Voiced for Through {
    type Nature = blown::Nature;
    const ALL: &'static [Through] = &blown::ALL;
    fn name(self) -> &'static str {
        match self {
            Through::Needles => "needles",
            Through::BroadLeaves => "broad leaves",
            Through::BareTwigs => "bare twigs",
            Through::HardLeaves => "hard leaves",
            Through::Reeds => "reeds",
            Through::StiffGrass => "stiff grass",
            Through::Meadow => "soft grass",
            Through::Heather => "heather",
            Through::Sand => "sand",
            Through::Edges => "rock edges",
            Through::Gully => "gully",
        }
    }
    fn nature(self) -> blown::Nature {
        blown::nature(self)
    }
    fn numbers(n: &mut blown::Nature, each: &mut dyn FnMut(&'static str, &mut [f32])) {
        let one = core::slice::from_mut::<f32>;
        each("from", one(&mut n.from));
        if let Some(t) = &mut n.touch {
            each("band", &mut t.band);
            each("lasts", &mut t.lasts);
            each("scrape", one(&mut t.scrape));
            each("many", one(&mut t.many));
            each("trembles", &mut t.trembles);
        }
        if let Some(s) = &mut n.sough {
            each("thick", &mut s.mm);
            each("narrow", one(&mut s.q));
            each("sigh", one(&mut s.share));
        }
        each("level", one(&mut n.k));
    }
}
impl Voiced for Voice {
    type Nature = flowing::Nature;
    const ALL: &'static [Voice] = &flowing::ALL;
    fn name(self) -> &'static str {
        match self {
            Voice::Brook => "brook",
            Voice::Lap => "lapping",
            Voice::Sand => "sand",
            Voice::Shingle => "shingle",
            Voice::Rocks => "rocks",
        }
    }
    fn nature(self) -> flowing::Nature {
        flowing::nature(self)
    }
    fn numbers(n: &mut flowing::Nature, each: &mut dyn FnMut(&'static str, &mut [f32])) {
        let one = core::slice::from_mut::<f32>;
        each("runs", one(&mut n.runs));
        each("alone", one(&mut n.alone));
        each("size", &mut n.size);
        each("rings", one(&mut n.rings));
        each("splashes", one(&mut n.splashes));
        each("splash", one(&mut n.splash));
        each("rush", one(&mut n.rush));
        each("stones", one(&mut n.stones));
        each("level", one(&mut n.k));
    }
}
impl Voiced for Veil {
    type Nature = hides::Nature;
    const ALL: &'static [Veil] = &hides::ALL;
    fn name(self) -> &'static str {
        match self {
            Veil::Woods => "woods",
            Veil::Things => "things",
        }
    }
    fn nature(self) -> hides::Nature {
        hides::nature(self)
    }
    fn numbers(n: &mut hides::Nature, each: &mut dyn FnMut(&'static str, &mut [f32])) {
        let one = core::slice::from_mut::<f32>;
        each("loss", one(&mut n.loss));
        each("highs", one(&mut n.highs));
        each("most", one(&mut n.most));
    }
}
impl Voiced for nights::Voice {
    type Nature = nights::Nature;
    const ALL: &'static [nights::Voice] = &nights::ALL;
    fn name(self) -> &'static str {
        match self {
            nights::Voice::Cricket => "cricket",
            nights::Voice::BushCricket => "bush cricket",
            nights::Voice::Frog => "frog",
            nights::Voice::Owl => "owl",
            nights::Voice::Nightjar => "nightjar",
        }
    }
    fn nature(self) -> nights::Nature {
        nights::nature(self)
    }
    fn numbers(n: &mut nights::Nature, each: &mut dyn FnMut(&'static str, &mut [f32])) {
        let one = core::slice::from_mut::<f32>;
        if let Some(c) = &mut n.callers {
            each("many", one(&mut c.many));
            each("near", &mut c.near);
            each("rests", one(&mut c.rests));
            each("uneven", one(&mut c.uneven));
            each("hushes", one(&mut c.hushes));
            each("far", one(&mut c.far));
        }
        each("pitch", one(&mut n.pitch));
        each("body", one(&mut n.body));
        each("level", one(&mut n.k));
    }
}
