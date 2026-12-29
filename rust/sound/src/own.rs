//! What a hearing is heard by, over the table's and the code's own (docs/systems/what-is-heard.md): a sound's figures (its level at a metre, how wide it is, its
//! shares of air, body, deep, echo and the air round it), the wind's voices, water's, what hides a sound, the night's callers. The game's are what its owner saved, a thing at a
//! time (`rust/saved/<family>/`: desk reads them); a tool's, what it tries. Empty, all is as the code has it.
use crate::blown::{ALL, Nature, Through, VOICES};
use crate::calls::ChorusKind;
use crate::craft::Ship;
use crate::craft::voice::{CONTROLS, Voice};
use crate::table::{Row, TABLE};
use crate::voiced::{self, Voiced};
use crate::{flowing, hides, nights};

/// A row's figures: what of it may be tried and saved.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Figures {
    /// dB SPL at a metre.
    pub spl: f32,
    /// m.
    pub width: f32,
    /// How much of it comes by the air, by one's own body, to the deep way, back from the place, back at once from the air round it.
    pub air: f32,
    pub body: f32,
    pub low: f32,
    pub echo: f32,
    pub bloom: f32,
}
/// A figure as it is saved and shown: its name, what it says, between what it may be, by what step, its unit.
pub struct Figure {
    pub key: &'static str,
    pub name: &'static str,
    pub ends: [f64; 2],
    pub step: f64,
    pub unit: &'static str,
}
pub const FIGURES: [Figure; 7] = [
    Figure { key: "level", name: "Its level at a metre", ends: [-20.0, 140.0], step: 0.5, unit: "dB" },
    Figure { key: "width", name: "How wide it is", ends: [0.0, 20.0], step: 0.1, unit: "m" },
    Figure { key: "air", name: "Through the air", ends: [0.0, 1.0], step: 0.01, unit: "" },
    Figure { key: "body", name: "Through one's body", ends: [0.0, 1.0], step: 0.01, unit: "" },
    Figure { key: "low", name: "To the deep way", ends: [0.0, 1.0], step: 0.01, unit: "" },
    Figure { key: "echo", name: "Sent back by the place", ends: [0.0, 1.0], step: 0.01, unit: "" },
    Figure { key: "bloom", name: "The air round it", ends: [0.0, 1.0], step: 0.01, unit: "" },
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
        Figures { spl: r.spl, width: r.width, air: r.ways.air, body: r.ways.body, low: r.low, echo: r.echo, bloom: r.bloom }
    }
    /// In `FIGURES`' order.
    pub fn values(&self) -> [f32; 7] {
        [self.spl, self.width, self.air, self.body, self.low, self.echo, self.bloom]
    }
    pub fn set(&mut self, k: usize, v: f32) {
        match k {
            0 => self.spl = v,
            1 => self.width = v,
            2 => self.air = v,
            3 => self.body = v,
            4 => self.low = v,
            5 => self.echo = v,
            _ => self.bloom = v,
        }
    }
}

/// Where a row is in the table.
pub fn place_of(row: &Row) -> usize {
    TABLE.iter().position(|r| r.name == row.name).unwrap_or(0)
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Own {
    pub rows: [Figures; TABLE.len()],
    /// The wind's voices by what it blows through, in `ALL`'s order, each in place of the one hiss there is for all of it; none: that hiss.
    pub voices: [Option<Nature>; ALL.len()],
    /// Water's voices, what hides a sound, the night's callers (`voiced`), each family in its `ALL`'s order; none: that one as it is today.
    pub water: [Option<flowing::Nature>; flowing::ALL.len()],
    pub hides: [Option<hides::Nature>; hides::ALL.len()],
    pub night: [Option<nights::Nature>; nights::ALL.len()],
    /// Each ship's figures (`craft::voice`), in `Ship::ALL`'s order.
    pub ships: [Voice; Ship::ALL.len()],
    /// The day's birds each sing their own songs (`songs.rs`), the far beasts call by a throat (`beasts.rs`), not a phrase drawn from nothing.
    pub songs: bool,
}
impl Default for Own {
    fn default() -> Own {
        Own {
            rows: std::array::from_fn(|k| Figures::of(&TABLE[k])),
            voices: [None; ALL.len()],
            water: [None; flowing::ALL.len()],
            hides: [None; hides::ALL.len()],
            night: [None; nights::ALL.len()],
            ships: Ship::ALL.map(Ship::voice),
            songs: false,
        }
    }
}
/// The families saved, as folders: the table's rows, the wind's voices, water's, what hides a sound, the night's callers, the ships'.
pub const SOUNDS: &str = "sounds";
pub const VOICED: &str = "wind-voices";
pub const WATER: &str = "water-voices";
pub const HIDES: &str = "what-hides";
pub const NIGHT: &str = "night-callers";
pub const SHIPS: &str = "ship-voices";
pub const FAMILIES: [&str; 6] = [SOUNDS, VOICED, WATER, HIDES, NIGHT, SHIPS];
fn names<V: Voiced>() -> Vec<&'static str> {
    V::ALL.iter().map(|v| v.name()).collect()
}
/// What each of them is made of, by name.
pub fn things(family: &str) -> Vec<&'static str> {
    match family {
        SOUNDS => TABLE.iter().map(|r| r.name).collect(),
        VOICED => ALL.iter().map(|t| t.name()).collect(),
        WATER => names::<flowing::Voice>(),
        HIDES => names::<hides::Veil>(),
        NIGHT => names::<nights::Voice>(),
        SHIPS => Ship::ALL.iter().map(|s| s.key()).collect(),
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
        let refused = |name: &str, v: &[f64]| refused(thing, name, v);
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
            WATER => return laid::<flowing::Voice>(&mut self.water, (family, thing), numbers),
            HIDES => return laid::<hides::Veil>(&mut self.hides, (family, thing), numbers),
            NIGHT => return laid::<nights::Voice>(&mut self.night, (family, thing), numbers),
            SHIPS => {
                let Some(ship) = Ship::ALL.into_iter().find(|s| s.key() == thing) else { return vec![format!("no ship named {thing:?}")] };
                for (name, v) in numbers {
                    match (CONTROLS.iter().position(|c| c.key == name).filter(|k| ship.has(*k)), &v[..]) {
                        (Some(k), [v]) if (CONTROLS[k].ends[0]..=CONTROLS[k].ends[1]).contains(v) => self.set_ship(ship, k, *v as f32),
                        _ => all.push(refused(name, v)),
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
    /// A thing of any family's numbers by name, as a file holds them; none: no such thing, or a voice it does not have.
    pub fn numbers_of(&self, family: &str, thing: &str) -> Option<Vec<(&'static str, Vec<f64>)>> {
        fn its<V: Voiced>(all: &[Option<V::Nature>], k: usize) -> Option<Vec<(&'static str, Vec<f64>)>> {
            all[k].map(voiced::numbers::<V>)
        }
        let k = things(family).iter().position(|t| *t == thing)?;
        match family {
            SOUNDS => Some(self.numbers(k).into_iter().map(|(n, v)| (n, vec![v])).collect()),
            VOICED => self.voices[k].map(|n| n.numbers()),
            WATER => its::<flowing::Voice>(&self.water, k),
            HIDES => its::<hides::Veil>(&self.hides, k),
            SHIPS => Some(self.of_ship(Ship::ALL[k]).map(|(_, name, v)| (name, vec![v])).collect()),
            _ => its::<nights::Voice>(&self.night, k),
        }
    }
    /// A ship's figures: the code's, with what is set of them over those.
    pub fn ship(&self, ship: Ship) -> Voice {
        self.ships[ship as usize]
    }
    pub fn set_ship(&mut self, ship: Ship, k: usize, v: f32) {
        self.ships[ship as usize].set(k, v);
    }
    /// Those it has: each one's place among `CONTROLS`, its name, itself as its bar shows it.
    fn of_ship(&self, ship: Ship) -> impl Iterator<Item = (usize, &'static str, f64)> {
        let v = self.ship(ship).values();
        // (As it was typed, not as a number half as long holds it.)
        (0..CONTROLS.len()).filter(move |k| ship.has(*k)).map(move |k| (k, CONTROLS[k].key, (f64::from(v[k]) * 1e4).round() / 1e4))
    }
    /// What is not as the code has it, by name: what a ship's file is to hold; empty: no file.
    pub fn ship_changed(&self, ship: Ship) -> Vec<(&'static str, f64)> {
        let (now, code) = (self.ship(ship).values(), ship.voice().values());
        self.of_ship(ship).filter(|(k, ..)| now[*k] != code[*k]).map(|(_, name, v)| (name, v)).collect()
    }
    /// Whether a row is not as the table has it.
    pub fn changed(&self, k: usize) -> bool {
        self.rows[k] != Figures::of(&TABLE[k])
    }
    /// The voice the wind has through something, if it has one of its own.
    pub fn voice(&self, t: Through) -> Option<Nature> {
        ALL.iter().position(|o| *o == t).and_then(|k| self.voices[k])
    }
    /// The same of water's, of what hides a sound, of the night's.
    pub fn flows(&self, v: flowing::Voice) -> Option<flowing::Nature> {
        voiced::of(&self.water, v)
    }
    /// Whether a beach has a voice of its own, of whatever it is made: the sea beyond it has one then.
    pub fn beaches(&self) -> bool {
        [flowing::Voice::Sand, flowing::Voice::Shingle, flowing::Voice::Rocks].into_iter().any(|v| self.flows(v).is_some())
    }
    pub fn veils(&self, v: hides::Veil) -> Option<hides::Nature> {
        voiced::of(&self.hides, v)
    }
    pub fn calls(&self, v: nights::Voice) -> Option<nights::Nature> {
        voiced::of(&self.night, v)
    }
    /// Whether a chorus has a crowd of its own afar: those with callers of their own near, and an alien wood's, with the rest of the night.
    pub fn crowds(&self, kind: ChorusKind) -> bool {
        self.calls(nights::Voice::of(kind).unwrap_or(nights::Voice::Cricket)).is_some()
    }
    /// Every voice there is proposed for the wind.
    pub fn voiced() -> Own {
        Own::whole(VOICED)
    }
    /// A family with every voice the code has for it, the rest as today; the table's rows are as they are.
    pub fn whole(family: &str) -> Own {
        let own = Own::default();
        match family {
            VOICED => Own { voices: VOICES.map(Some), ..own },
            WATER => Own { water: voiced::whole::<flowing::Voice, _>(), ..own },
            HIDES => Own { hides: voiced::whole::<hides::Veil, _>(), ..own },
            NIGHT => Own { night: voiced::whole::<nights::Voice, _>(), ..own },
            _ => own,
        }
    }
    /// What the game is heard by before anything saved: every voice the code has.
    pub fn game() -> Own {
        Own { voices: Own::whole(VOICED).voices, water: Own::whole(WATER).water, hides: Own::whole(HIDES).hides, night: Own::whole(NIGHT).night, songs: true, ..Own::default() }
    }
}
fn refused(thing: &str, name: &str, v: &[f64]) -> String {
    format!("{thing}: {name} {v:?} is not one of its numbers as it has them")
}
/// A voice's numbers laid over those the code has for it: once named, it is heard in place of today's sound.
fn laid<V: Voiced>(all: &mut [Option<V::Nature>], (family, thing): (&str, &str), numbers: &[(String, Vec<f64>)]) -> Vec<String> {
    let Some(k) = V::ALL.iter().position(|v| v.name() == thing) else { return vec![format!("{family} has nothing named {thing:?}")] };
    let mut its = all[k].unwrap_or(V::ALL[k].nature());
    let mut wrong = Vec::new();
    for (name, v) in numbers {
        match voiced::with::<V>(its, name, v) {
            Some(n) => its = n,
            None => wrong.push(refused(thing, name, v)),
        }
    }
    all[k] = Some(its);
    wrong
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
        assert_eq!(o.voice(Through::Needles).and_then(|n| n.sough).map(|s| (s.share, s.q)), Some((5.0, 0.45)));
        for wrong in [number("touch Hz", &[900.0, 100.0]), number("touch Hz", &[900.0]), number("scrapes", &[2.0]), number("hum", &[1.0])] {
            assert_eq!(o.lay(VOICED, "needles", &[wrong]).len(), 1);
        }
        assert_eq!(o.lay(VOICED, "bamboo", &[]).len(), 1);
        // (One saved is that one's alone: the others stay the one hiss.)
        let mut one = Own::default();
        assert!(one.lay(VOICED, "reeds", &[]).is_empty());
        assert_eq!((one.voice(Through::Reeds), one.voice(Through::Needles)), (Some(VOICES[4]), None));
    }

    #[test]
    fn a_ship_saved_is_heard_by_its_own_figures_and_the_other_by_the_codes() {
        let mut o = Own::default();
        assert!(Ship::ALL.into_iter().all(|s| o.ship(s) == s.voice() && o.ship_changed(s).is_empty()));
        assert_eq!(things(SHIPS), ["jumper", "teltak"]);
        assert_eq!(o.lay(SHIPS, "jumper", &[number("engine", &[2.0]), number("depth", &[0.9])]), Vec::<String>::new());
        assert_eq!((o.ship(Ship::Jumper).engine, o.ship(Ship::Jumper).depth, o.ship(Ship::Teltak)), (2.0, 0.9, Ship::Teltak.voice()));
        assert_eq!(o.ship_changed(Ship::Jumper), [("engine", 2.0), ("depth", 0.9)]);
        // (What changed alone, or all of them, is read again the same.)
        for all in [
            o.ship_changed(Ship::Jumper).into_iter().map(|(n, v)| (n.to_string(), vec![v])).collect::<Vec<_>>(),
            o.numbers_of(SHIPS, "jumper").unwrap_or_default().into_iter().map(|(n, v)| (n.to_string(), v)).collect(),
        ] {
            let mut again = Own::default();
            assert!(again.lay(SHIPS, "jumper", &all).is_empty() && again == o);
        }
        // (The Tel'tak has no pods; what is past an end, or no figure, is refused.)
        let was = o;
        for (ship, wrong) in
            [("teltak", number("pods", &[1.0])), ("jumper", number("engine", &[40.0])), ("jumper", number("depth", &[f64::NAN])), ("jumper", number("wings", &[1.0]))]
        {
            assert_eq!(o.lay(SHIPS, ship, &[wrong]).len(), 1, "{ship}");
        }
        assert_eq!((o.lay(SHIPS, "glider", &[]).len(), o), (1, was));
    }

    /// The same of water's, of what hides a sound and of the night's: every number written and read again the same, a wrong one refused, one voice named alone.
    fn by_name<V: Voiced>(family: &str, of: fn(&Own) -> &[Option<V::Nature>]) {
        let mut all = Own::default();
        for v in V::ALL {
            let numbers: Vec<_> = voiced::numbers::<V>(v.nature()).into_iter().map(|(n, x)| number(n, &x)).collect();
            assert_eq!(all.lay(family, v.name(), &numbers), Vec::<String>::new(), "{v:?}");
            for (name, x) in &numbers {
                let (mut long, mut low) = (x.clone(), x.clone());
                long.push(1.0);
                low[0] = -1.0;
                for wrong in [long, low, vec![f64::NAN; x.len()]] {
                    assert_eq!(Own::default().lay(family, v.name(), &[number(name, &wrong)]).len(), 1, "{v:?}, {name} {wrong:?}");
                }
            }
            let mut one = Own::default();
            assert_eq!(one.numbers_of(family, v.name()), None);
            assert!(one.lay(family, v.name(), &[]).is_empty());
            assert_eq!(one.numbers_of(family, v.name()), Some(voiced::numbers::<V>(v.nature())));
            assert_eq!(of(&one).iter().flatten().collect::<Vec<_>>(), [&v.nature()], "{v:?} alone");
        }
        assert_eq!(all, Own::whole(family));
        assert_eq!(things(family), names::<V>());
        assert_eq!(all.lay(family, "bamboo", &[]).len(), 1);
        assert_eq!(all.lay(family, V::ALL[0].name(), &[number("hum", &[1.0])]).len(), 1);
    }
    #[test]
    fn water_what_hides_and_the_night_are_their_numbers_by_name() {
        by_name::<flowing::Voice>(WATER, |o| &o.water);
        by_name::<hides::Veil>(HIDES, |o| &o.hides);
        by_name::<nights::Voice>(NIGHT, |o| &o.night);
        // (The lowest first; a bird has none of the callers' numbers.)
        assert_eq!(Own::default().lay(WATER, "running water", &[number("bubbles mm", &[4.0, 1.0])]).len(), 1);
        assert_eq!(Own::default().lay(NIGHT, "owl", &[number("near m", &[4.0, 16.0])]).len(), 1);
    }
}
