//! A ship's plain numbers, apart from the rest of what it is (`Spec`): how it flies, its size and what of it meets the ground, the room it takes, where it is parked, its pilot's eyes, how it is
//! seen from outside. Its own file tells them (`Spec::numbers`); what the Ascended Editor's Spaceship editor saved is laid over them once, as the game begins (`saved`), a figure at a time by its
//! name (`FIGURES`). A ship out there carries those it goes by (`ship::Body::numbers`), so that one may be tried by others beside the game's own. Pure: it reads no file.
use std::sync::OnceLock;

use base::sums::length;

use super::{ALL, Craft, FromOutside, Shape};
use crate::ship::{Flight, V3};

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Numbers {
    pub flight: Flight,
    pub shape: Shape,
    /// The room it takes on the ground as it lands, its wings or its pods in, m: across, up, along.
    pub room: V3,
    /// Where it is parked by a gate: on the gate's chart, m, and how it is turned, radians about the upright.
    pub spot: ([f64; 2], f64),
    /// The pilot's eyes in its own frame (port, up, nose; m, over its foot as it stands parked: `ship::STANDS` under that frame).
    pub eyes: V3,
    /// How far from its foot any of it reaches, m, all of it out.
    pub reach: f64,
    /// How it is seen from outside.
    pub outside: FromOutside,
    /// It in small on a HUD (`Little`): how much of its size it is drawn at, so as to look as large as the jumper, and how much lower, m.
    pub small: [f64; 2],
}

/// Where a figure is among them: a number; or whether something is so, 1 or 0 in a file.
pub enum Of {
    One(fn(&mut Numbers) -> &mut f64),
    Yes(fn(&mut Numbers) -> &mut bool),
}
/// One that may be saved over a ship's own: its name in a file, its unit, where it is.
pub struct Figure {
    pub key: &'static str,
    pub unit: &'static str,
    pub of: Of,
}
const fn one(key: &'static str, unit: &'static str, of: fn(&mut Numbers) -> &mut f64) -> Figure {
    Figure { key, unit, of: Of::One(of) }
}
/// Its speeds in hover and flying, how it turns, how it feels (`Flight` says each), how it is seen from outside (`FromOutside`).
pub const FIGURES: [Figure; 43] = [
    one("hover up", "m/s", |n| &mut n.flight.closed.up),
    one("hover down", "m/s", |n| &mut n.flight.closed.down),
    one("hover ahead", "m/s", |n| &mut n.flight.closed.forward),
    one("hover back", "m/s", |n| &mut n.flight.closed.back),
    one("hover aside", "m/s", |n| &mut n.flight.closed.side),
    one("hover yaw", "\u{b0}/s", |n| &mut n.flight.closed.yaw),
    one("hover pitch", "\u{b0}/s", |n| &mut n.flight.closed.pitch),
    one("hover roll", "\u{b0}/s", |n| &mut n.flight.closed.roll),
    one("flying up", "m/s", |n| &mut n.flight.open.up),
    one("flying down", "m/s", |n| &mut n.flight.open.down),
    one("flying ahead", "m/s", |n| &mut n.flight.open.forward),
    one("flying back", "m/s", |n| &mut n.flight.open.back),
    one("flying aside", "m/s", |n| &mut n.flight.open.side),
    one("flying yaw", "\u{b0}/s", |n| &mut n.flight.open.yaw),
    one("flying pitch", "\u{b0}/s", |n| &mut n.flight.open.pitch),
    one("flying roll", "\u{b0}/s", |n| &mut n.flight.open.roll),
    one("least", "m/s", |n| &mut n.flight.least),
    one("mass", "kg", |n| &mut n.flight.mass),
    one("hover answers", "s", |n| &mut n.flight.reach),
    one("hover eases", "s", |n| &mut n.flight.ease),
    one("flying answers", "s", |n| &mut n.flight.open_reach),
    one("flying eases", "s", |n| &mut n.flight.open_ease),
    one("turns answer", "s", |n| &mut n.flight.turn_reach),
    one("settles", "s", |n| &mut n.flight.settles),
    one("grip", "", |n| &mut n.flight.grip),
    one("powers up", "s", |n| &mut n.flight.power_up),
    one("grows", "", |n| &mut n.flight.grows),
    one("speeds up from rest", "m/s\u{b2}", |n| &mut n.flight.builds[0]),
    one("speeds up as it goes", "s", |n| &mut n.flight.builds[1]),
    one("speeds up at most", "m/s\u{b2}", |n| &mut n.flight.builds[2]),
    one("slows at most", "m/s\u{b2}", |n| &mut n.flight.builds[3]),
    one("turns less by", "m/s", |n| &mut n.flight.turns[0]),
    one("turns left", "", |n| &mut n.flight.turns[1]),
    one("trails", "s", |n| &mut n.flight.trails),
    one("shifts", "m/s\u{b3}", |n| &mut n.flight.shifts),
    one("keeps high", "m", |n| &mut n.flight.high[0]),
    one("keeps high at speed", "m", |n| &mut n.flight.high[1]),
    one("bears", "m/s\u{b2}", |n| &mut n.flight.bear),
    Figure { key: "avoids", unit: "", of: Of::Yes(|n| &mut n.flight.avoids) },
    one("outside far", "", |n| &mut n.outside.far),
    one("outside low", "", |n| &mut n.outside.low),
    one("outside down", "rad", |n| &mut n.outside.down),
    one("small", "", |n| &mut n.small[0]),
];
impl Figure {
    pub fn get(&self, mut n: Numbers) -> f64 {
        match self.of {
            Of::One(of) => *of(&mut n),
            Of::Yes(of) => f64::from(u8::from(*of(&mut n))),
        }
    }
    pub fn set(&self, n: &mut Numbers, v: f64) {
        match self.of {
            Of::One(of) => *of(n) = v,
            Of::Yes(of) => *of(n) = v >= 0.5,
        }
    }
}

impl Numbers {
    /// These with a file's laid over, each by its name; and what of it could not be, in words.
    pub fn laid(mut self, over: &[(String, Vec<f64>)]) -> (Numbers, Vec<String>) {
        let mut refused = Vec::new();
        for (name, v) in over {
            match (FIGURES.iter().find(|f| f.key == name), v[..]) {
                (Some(f), [v]) if v.is_finite() => f.set(&mut self, v),
                (Some(_), _) => refused.push(format!("{name}: not one number, {v:?}")),
                (None, _) => refused.push(format!("{name}: not a number a ship has")),
            }
        }
        (self, refused)
    }
    /// What of these is not those of another, by its name: what a file holds of a ship changed.
    pub fn changed(&self, from: &Numbers) -> Vec<(&'static str, f64)> {
        FIGURES.iter().filter(|f| f.get(*self) != f.get(*from)).map(|f| (f.key, f.get(*self))).collect()
    }
    /// What a ship by these would not hold together for, in words: none, and it does. Its feet lie under its middle; its weight over what it stands on; its hull within what its balls are looked for
    /// in; it goes, turns and answers.
    pub fn wrong(&self) -> Vec<&'static str> {
        let (s, f) = (&self.shape, &self.flight);
        let out = |k: usize| s.feet.iter().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], f| [a.min(f[k]), b.max(f[k])]);
        let limits = |l: &crate::ship::Limits| [l.up, l.down, l.forward, l.back, l.side, l.yaw, l.pitch, l.roll].iter().all(|v| v.is_finite() && *v >= 0.0);
        let holds = [
            (s.stands > 0.0 && s.feet.iter().all(|f| (f[1] + s.stands).abs() < 0.05), "its feet are not where it stands"),
            ([0, 2].iter().all(|k| (out(*k)[0]..out(*k)[1]).contains(&s.heavy[*k])), "its weight is past its feet"),
            (s.balls.iter().all(|b| length(*b) + s.ball <= s.hull + 0.6), "its hull goes out of its round"),
            (limits(&f.closed) && limits(&f.open) && f.closed.forward > 0.0 && f.open.forward > 0.0, "it has a speed under nothing, or none ahead"),
            ((0.0..=f.open.forward).contains(&f.least), "its least speed is not one it goes at"),
            ([f.mass, f.reach, f.ease, f.open_reach, f.open_ease, f.turn_reach, f.power_up, f.grows, f.settles].iter().all(|v| *v > 0.0), "it weighs nothing, or answers at once"),
            (f.builds.iter().all(|v| *v > 0.0) && f.shifts > 0.0, "it cannot speed up or slow"),
            (self.outside.far > 0.0 && self.small[0] > 0.0, "it is seen from no distance, or has no size in small"),
        ];
        holds.into_iter().filter(|(so, _)| !so).map(|(_, what)| what).collect()
    }
}

/// The game's, each ship's in its place (`Craft::number`), as they were laid when it began.
static SAVED: OnceLock<[Numbers; ALL.len()]> = OnceLock::new();
/// What was saved of the ships laid over their own, a file a ship, named by its key: once, before any is made, for as long as the game runs. What of it is not theirs, or what no ship would hold
/// together by, is left out and said.
pub fn saved(files: &[(&str, Vec<(String, Vec<f64>)>)]) -> Vec<String> {
    let mut said = Vec::new();
    let all = over(files, &mut said);
    if SAVED.set(all).is_err() && SAVED.get() != Some(&all) {
        said.push("ships: laid already, and otherwise".into());
    }
    said
}
/// Each ship's own with its file's laid over.
pub fn over(files: &[(&str, Vec<(String, Vec<f64>)>)], said: &mut Vec<String>) -> [Numbers; ALL.len()] {
    let mut all = ALL.map(|c| c.spec().numbers);
    for (key, numbers) in files {
        let Some(craft) = Craft::keyed(key) else {
            said.push(format!("ships/{key}.json: not a ship the game has"));
            continue;
        };
        let (to, refused) = all[craft.number()].laid(numbers);
        said.extend(refused.into_iter().map(|r| format!("ships/{key}.json: {r}")));
        match to.wrong()[..] {
            [] => all[craft.number()] = to,
            [what, ..] => said.push(format!("ships/{key}.json: left out, {what}")),
        }
    }
    all
}
impl Craft {
    /// A ship's numbers in this game: its own file's, what was saved laid over. One out there goes by those it carries (`Body::numbers`).
    pub fn numbers(self) -> &'static Numbers {
        SAVED.get().map_or(&self.spec().numbers, |all| &all[self.number()])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::ship::Body;

    fn file(numbers: &[(&str, f64)]) -> Vec<(String, Vec<f64>)> {
        numbers.iter().map(|(k, v)| ((*k).to_string(), vec![*v])).collect()
    }

    /// A ship saved goes by its file's figures and its own for the rest, the others by theirs; what is not a ship's, or would not hold together, is said and left out.
    #[test]
    fn what_was_saved_is_laid_over_a_ships_own() {
        let mut said = Vec::new();
        let all = over(&[("teltak", file(&[("flying ahead", 300.0), ("avoids", 1.0), ("wings", 2.0)])), ("jumper", file(&[("mass", -1.0)])), ("raft", vec![])], &mut said);
        let [jumper, teltak] = [Craft::Jumper, Craft::Teltak].map(|c| (all[c.number()], c.spec().numbers));
        assert_eq!(teltak.0.changed(&teltak.1), [("flying ahead", 300.0), ("avoids", 1.0)]);
        assert_eq!(jumper.0, jumper.1);
        assert_eq!(
            said,
            ["ships/teltak.json: wings: not a number a ship has", "ships/jumper.json: left out, it weighs nothing, or answers at once", "ships/raft.json: not a ship the game has"]
        );
    }

    /// Each has its own name and its own place: set, it alone is changed, and is read again as it was set.
    #[test]
    fn each_figure_is_one_of_a_ships_numbers() {
        for c in ALL {
            let own = c.spec().numbers;
            for f in &FIGURES {
                let (mut n, v) = (own, if matches!(f.of, Of::Yes(_)) { 1.0 - f.get(own) } else { 7.25 });
                f.set(&mut n, v);
                assert_eq!(n.changed(&own), [(f.key, v)], "{}", f.key);
            }
        }
    }

    /// One tried by other numbers goes by them, the others by the game's.
    #[test]
    fn a_ship_goes_by_the_numbers_it_carries() {
        let mut n = *Craft::Teltak.numbers();
        n.flight.mass = 5.0;
        let tried: &'static Numbers = Box::leak(Box::new(n));
        let b = Body { numbers: tried, ..Body::parked_as(Craft::Teltak, [0.0; 3], 0.0) };
        assert_eq!((b.flight().mass, Body::parked_as(Craft::Teltak, [0.0; 3], 0.0).flight().mass), (5.0, 120_000.0));
        assert_eq!(b.running(true).flight().mass, 5.0);
    }
}
