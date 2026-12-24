//! Places to hear a family of propositions in, each by a name: the cover, the hour and the wind that let it out, the animals that have it, what stands before the
//! ear. Each is no more than what the tab asks for, in an order's own words (`asked`): so whoever compares hears what is compared, and the same as the next one.
use sound::calls::ChorusKind;
use sound::layers::Layer;

use super::asked::read;
use super::look::{Look, Whose};

pub struct Scene {
    pub whose: Whose,
    pub name: &'static str,
    /// A place and what is asked of it, as an order has them.
    words: &'static [&'static str],
    /// The one kind of the night's that calls there, and the seed that deals it so (`dealt`, its test).
    calls: Option<(ChorusKind, u32)>,
    /// How far its map reaches, m.
    reach: f64,
}
const fn leaves(name: &'static str, words: &'static [&'static str]) -> Scene {
    Scene { whose: Whose::Of(Layer::Leaves), name, words, calls: None, reach: 150.0 }
}
const fn water(name: &'static str, words: &'static [&'static str]) -> Scene {
    Scene { whose: Whose::Of(Layer::Water), name, words, calls: None, reach: 60.0 }
}
const fn hides(name: &'static str, words: &'static [&'static str], reach: f64) -> Scene {
    Scene { whose: Whose::Hides, name, words, calls: None, reach }
}
const fn night(name: &'static str, words: &'static [&'static str], calls: Option<(ChorusKind, u32)>) -> Scene {
    Scene { whose: Whose::Night, name, words, calls, reach: 40.0 }
}
pub const SCENES: [Scene; 29] = [
    leaves("Needles, in a taiga", &["Taiga", "Noon", "A wind", "life None"]),
    leaves("Broad leaves, in a wood", &["Woods", "Noon", "A wind", "life None"]),
    leaves("Bare twigs, in a winter wood", &["Woods", "Noon", "A wind", "Winter", "2 °C", "life None"]),
    leaves("Hard leaves, in an evergreen forest", &["Evergreen forest", "Noon", "A wind", "life None"]),
    leaves("Reeds, in a marsh", &["Marsh", "Noon", "A wind", "life None"]),
    leaves("Stiff grass, on a steppe", &["Steppe", "Noon", "A wind", "life None"]),
    leaves("Soft grass, in a meadow", &["Meadows", "Noon", "A wind", "life None"]),
    leaves("Heather, on a heath", &["Heath and moor", "Noon", "A wind", "life None"]),
    leaves("Blown sand, in a sand sea", &["Sand sea", "Noon", "A gale", "life None"]),
    leaves("Rock edges, on bare rock", &["Bare rock", "Noon", "A gale", "life None"]),
    leaves("A gully, in badlands", &["Badlands", "Noon", "A gale", "life None"]),
    water("A brook, five steps off", &["Meadows", "Noon", "a brook", "at 0,19", "life None"]),
    water("A lake's edge, in a breeze", &["Meadows", "Noon", "2 m/s", "a lake", "at -10,-10", "life None"]),
    water("A sand beach", &["Beach", "Noon", "at 46,0", "life None"]),
    water("A shingle beach", &["High ground", "Noon", "a shore", "at 46,0", "life None"]),
    water("A rocky shore", &["Bare rock", "Noon", "a shore", "at 46,0", "life None"]),
    hides("Past an open gate", &["Meadows", "Noon", "2 m/s", "life None", "behind an open gate", "walks"], 30.0),
    hides("Past a gate at rest", &["Meadows", "Noon", "2 m/s", "life None", "behind a gate at rest", "walks"], 30.0),
    hides("Past a jumper", &["Meadows", "Noon", "2 m/s", "life None", "behind a jumper", "walks"], 30.0),
    hides("Past a great boulder", &["Meadows", "Noon", "2 m/s", "life None", "behind a great boulder", "walks"], 30.0),
    hides("Past a small boulder", &["Meadows", "Noon", "2 m/s", "life None", "behind a small boulder", "walks"], 30.0),
    hides("Past a DHD", &["Meadows", "Noon", "2 m/s", "life None", "behind a DHD", "walks"], 30.0),
    hides("A bird deep in a wood", &["Woods", "Noon", "2 m/s", "life None", "a bird 90 m off"], 120.0),
    night("A meadow's crickets", &["Meadows", "Midnight", "2 m/s", "22 °C"], Some((ChorusKind::Crickets, 4))),
    night("The same, in the cool", &["Meadows", "Midnight", "2 m/s", "13 °C"], Some((ChorusKind::Crickets, 4))),
    night("A pond's frogs", &["Meadows", "Midnight", "2 m/s", "20 °C", "a pond", "at -8,-8"], Some((ChorusKind::Frogs, 28))),
    night("A jungle's bush crickets", &["Jungle", "Midnight", "2 m/s", "26 °C"], Some((ChorusKind::Katydids, 22))),
    night("An owl, in a wood", &["Woods", "Midnight", "2 m/s", "12 °C", "life None", "an owl"], None),
    night("A nightjar, on a heath", &["Heath and moor", "Midnight", "2 m/s", "16 °C", "life None", "a nightjar"], None),
];

impl Scene {
    /// What the tab asks for there.
    pub fn look(&self) -> Look {
        let words: Vec<String> = self.words.iter().map(|w| w.to_string()).collect();
        // (Its words are the tuner's own, as its test says of each.)
        Look { seed: self.calls.map(|c| c.1), reach: self.reach, ..read(&words).unwrap_or_default() }
    }
}
/// A family's.
pub fn of(whose: Whose) -> impl Iterator<Item = &'static Scene> {
    SCENES.iter().filter(move |s| s.whose == whose)
}
/// Whether what is asked is this one still: one may turn one's head there, walk, and hear one layer alone.
pub fn is(l: &Look, s: &Scene) -> bool {
    let still = |l: &Look| Look { stands: [0.0; 2], walks: false, turned: 0.0, reach: 0.0, alone: None, layers: Look::default().layers, ..*l };
    still(&s.look().listened(l)) == still(l)
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::system::Life;
    use sound::blown;
    use sound::covers::lot_of;
    use sound::score::World;
    use world::numbers::covers::COVERS;

    use super::super::places::{LIVES, biome_of};

    /// The first world whose life on a cover has that one of the night's and no other; where it never is alone (a jungle's), with as few others as there are.
    fn dealt(cover: usize, kind: ChorusKind, habitability: f32) -> Option<u32> {
        let night = |k: ChorusKind| matches!(k, ChorusKind::Crickets | ChorusKind::Katydids | ChorusKind::Frogs);
        let others = |seed: u32| {
            let w = World { biome: biome_of(COVERS[cover]), variant: None, lives: Life::Complex, habitability, seed };
            let its: Vec<ChorusKind> = lot_of(cover, &w).crowds.into_iter().flatten().map(|c| c.0.kind).filter(|k| night(*k)).collect();
            its.contains(&kind).then(|| its.iter().filter(|k| **k != kind).count())
        };
        (1..1000).filter_map(|seed| others(seed).map(|n| (n, seed))).min().map(|f| f.1)
    }
    #[test]
    fn a_night_s_place_has_the_caller_it_is_for() {
        let nights = || SCENES.iter().filter_map(|s| s.calls.map(|c| (s, c)));
        let found = |s: &Scene, kind| s.look().cover.and_then(|c| dealt(c, kind, LIVES[s.look().life].1.unwrap_or(0.0))).unwrap_or(0);
        let found: Vec<_> = nights().map(|(s, (kind, _))| (s.name, found(s, kind))).collect();
        assert_eq!(nights().map(|(s, c)| (s.name, c.1)).collect::<Vec<_>>(), found);
    }

    #[test]
    fn every_scene_is_words_the_tuner_has_and_is_known_again() {
        for s in &SCENES {
            let words: Vec<String> = s.words.iter().map(|w| w.to_string()).collect();
            read(&words).unwrap_or_else(|e| panic!("{}: {e}", s.name));
            let l = s.look();
            assert_eq!(l.seed.is_some(), s.calls.is_some(), "{}", s.name);
            assert!(is(&Look { turned: 90.0, stands: [3.0, 1.0], whole: 0.2, ..l }, s) && !is(&Look { wind: 17.0, ..l }, s), "{}", s.name);
            assert_eq!(of(s.whose).filter(|o| is(&l, o)).map(|o| o.name).collect::<Vec<_>>(), [s.name]);
        }
    }

    /// Each of the wind's voices has a place where it is the one heard.
    #[test]
    fn each_voice_of_the_winds_has_its_place() {
        let heard: Vec<_> = of(Whose::Of(Layer::Leaves))
            .map(|s| {
                let l = s.look();
                let ring = sound::beds::ring(&super::super::places::of(&l, 1).land);
                blown::most(&ring).map(|t| t.in_season(super::super::places::SEASONS[l.season].1)).unwrap_or_else(|| panic!("{}: nothing", s.name))
            })
            .collect();
        for t in blown::ALL {
            assert_eq!(heard.iter().filter(|o| **o == t).count(), 1, "{}", t.name());
        }
    }
}
