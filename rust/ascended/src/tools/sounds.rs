//! The Audio Tuner's tab (docs/ascended-editor-plan/10-the-audio-tuner.md): which place the View's ear is in, at what hour, in what wind and air; which of
//! the layers it hears; by which ears.
use egui::Ui;
use sound::ears::HEADS;
use sound::layers::Layers;
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, number, pick, ticks, words};
use crate::sounds::Sounds as Heard;
use crate::sounds::asked::OPENED;
use crate::sounds::look::{GUST, LAYERS, Look, RANGES, WARM, recorded};
use crate::sounds::map::{REACH, hour, said};
use crate::sounds::places::{AIRS, LIVES, SEASONS, TIMES, WINDS, biome_of, biomes, hour_of, names};
use crate::tab::{Group, Host, Tab};

pub struct Sounds {
    /// How it was last heard: kept for next time.
    heard: serde_json::Value,
    /// Which of the recordings its button plays.
    recording: usize,
}

/// What is asked, as kept, by its words; and asked so again.
fn heard_of(l: &Look) -> serde_json::Value {
    let named = |b| words(&format!("{b:?}"));
    serde_json::json!({
        "cover": l.cover.map(|k| names().swap_remove(k)), "biome": l.biome.map(named), "water": [l.shore, l.brook, l.pond], "hour": l.hour, "season": SEASONS[l.season].0,
        "wind": l.wind, "celsius": l.celsius, "life": LIVES[l.life].0, "air": AIRS[l.air].0, "seed": l.seed,
        "out": LAYERS.into_iter().filter(|o| !l.layers.has(*o)).map(|o| format!("{o:?}")).collect::<Vec<_>>(), "alone": l.alone.map(|o| format!("{o:?}")),
        "also": [l.steps, l.gate, l.jumper], "turned": l.turned, "reach": l.reach, "ears": l.out, "range": RANGES[l.range].0, "whole": l.whole, "on": l.on,
    })
}
fn heard_as(k: &serde_json::Value) -> Look {
    let text = |n: &str| k.get(n).and_then(|v| v.as_str());
    let figure = |n: &str, own: f64, [low, high]: [f64; 2]| k.get(n).and_then(serde_json::Value::as_f64).unwrap_or(own).clamp(low, high);
    let boxes = |n: &str| k.get(n).and_then(|v| serde_json::from_value::<[bool; 3]>(v.clone()).ok());
    let layer = |n: &str| LAYERS.into_iter().find(|l| format!("{l:?}") == n);
    let one = |n: &str, own: usize, of: &[&str]| text(n).and_then(|w| of.iter().position(|o| *o == w)).unwrap_or(own);
    let mut l = Look::default();
    if let Some(cover) = text("cover").and_then(|n| names().iter().position(|c| c == n)) {
        l.placed(cover);
    } else if k.get("cover").is_some_and(serde_json::Value::is_null) {
        l.cover = None;
    }
    l.biome = text("biome").and_then(|n| biomes().find(|b| words(&format!("{b:?}")) == n));
    [l.shore, l.brook, l.pond] = boxes("water").unwrap_or([l.shore, l.brook, l.pond]);
    [l.steps, l.gate, l.jumper] = boxes("also").unwrap_or_default();
    l.hour = figure("hour", l.hour, [0.0, 24.0]);
    l.season = one("season", l.season, &SEASONS.map(|s| s.0));
    l.wind = figure("wind", l.wind.into(), [0.0, GUST]) as f32;
    l.celsius = figure("celsius", l.celsius.into(), WARM) as f32;
    (l.life, l.air, l.range) = (one("life", l.life, &LIVES.map(|v| v.0)), one("air", l.air, &AIRS.map(|v| v.0)), one("range", l.range, &RANGES.map(|r| r.0)));
    l.seed = k.get("seed").and_then(serde_json::Value::as_u64).and_then(|s| u32::try_from(s).ok());
    for n in k.get("out").and_then(|v| v.as_array()).into_iter().flatten().filter_map(|v| v.as_str()).filter_map(layer) {
        l.layers.set(n, false);
    }
    l.alone = text("alone").and_then(layer);
    (l.turned, l.reach) = (figure("turned", 0.0, [0.0, 360.0]), figure("reach", l.reach, REACH));
    l.out = k.get("ears").and_then(serde_json::Value::as_u64).map_or(l.out, |v| (v as usize).min(HEADS.len()));
    l.whole = figure("whole", l.whole.into(), [0.0, 1.0]) as f32;
    l.on = k.get("on").and_then(serde_json::Value::as_bool).unwrap_or(true);
    l
}

impl Tab for Sounds {
    const NAME: &'static str = "Audio Tuner";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "The game's own sound in a place of its own: any cover, any hour, one layer of it alone, each sound drawn where it comes from. It changes nothing in the game.",
        parts: &[
            Part { name: "Place", does: "One of the game's 32 covers, flat ground all round and one's ear 1.7 m over it; or the world opened, where its view's eye was left, by its own hour and air." },
            Part {
                name: "Heard as",
                does: "Its own cover: what stands, grows, lives and lies underfoot there is that cover's own, as the game asks it of its land. A biome: all of the place is heard as that one. The one \"as before\" is what the game took from a gate on this cover, for its whole world, until its sound was told the land: 13 biomes for the 32 covers.",
            },
            Part { name: "Water", does: "A sea from 60 m to the east on (there to begin with where the cover lies by the sea), a brook 4 m wide, 25 m to the north, a pond to the south-west. Heard by its cover, they are ice and silent in the cold, as in the game: the fresh ones under 0.5 °C, the sea under -1.7. Heard as a biome they never freeze." },
            Part { name: "Time of day", does: "Dawn is the sun 2° up, when most birds sing; dusk, 1° under the horizon. Any other hour by the bar under it. The place lies 45° north." },
            Part { name: "Season", does: "The game tells its living things no season, only how warm it is there now: insects and frogs call while it is mild, birds but in a hard frost. A season can be tried." },
            Part { name: "Wind", does: "Over open ground, 10 m up. The game's is 6 m/s everywhere, always. What reaches the ear is less, much less under trees." },
            Part { name: "Life", does: "How habitable its world is: how many kinds call, and how often. None: a world with nothing that calls." },
            Part { name: "Air", does: "The denser, the louder and the farther everything is heard; without any, only what comes through one's own body." },
            Part { name: "Voices", does: "Which animals those are, and how each sings, is dealt by the world's seed: the opened world's, or others." },
            Part { name: "Alone", does: "One layer without the others, exactly as loud as among them: the ear stays used to all of it." },
            Part { name: "Heard", does: "The layers that are, when none is alone." },
            Part { name: "Also", does: "What one's own presence adds: one's steps on this ground, a gate with its wormhole open 25 m to the north, a jumper with its engine running 16 m away. In the world opened, its own gate where it stands." },
            Part { name: "Recording", does: "One of the game's recordings, played once from where it is heard in the game: the gate, the dialling device, or one's own ear." },
            Part { name: "Ears", does: "Headphones, by the size of one's head: the one by which what is ahead sounds ahead is right. Or speakers." },
            Part { name: "Range", does: "How far apart the quiet and the loud are: Night brings them together, Cinema leaves them nearly as they are." },
            Part {
                name: "The map",
                does: "In the View: the place from above, the head in its middle, what it looks at up the map. A sound at a place is a dot, larger when louder, gone a second after it ends; past the edge, a point at the rim. A sound of all round is an arc at the rim, brighter on the sides more of it comes from. Hollow or faint: not played. At the left, each layer's level: one clicked is heard alone.",
            },
        ],
        keys: &[
            Key { key: "Space", verb: Verb::Press, does: "Silenced, or heard again" },
            Key { key: "1 to 4", verb: Verb::Press, does: "Dawn, noon, dusk, midnight" },
            Key { key: "Left mouse", verb: Verb::Hold, does: "In its view: turns one's head" },
            Key { key: "Wheel", verb: Verb::Turn, does: "In its view: how far the map reaches" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Sounds {
        let s = host.views.want_sounds();
        if let Some(k) = kept.filter(|_| !s.asked) {
            s.look = heard_as(k);
        }
        Sounds { heard: heard_of(&s.look), recording: 0 }
    }

    fn kept(&self) -> Option<serde_json::Value> {
        Some(self.heard.clone())
    }

    fn ui(&mut self, ui: &mut Ui, host: &mut Host<'_>) {
        if host.views.sounds.is_none() || host.views.shown != crate::views::Shown::Sounds {
            look::heading(ui, "The sound");
            if look::button(ui, "Hear the place", true, false).clicked() {
                host.views.want_sounds();
            }
            return;
        }
        let looks = host.views.world.flown.at.in_sky();
        let Some(s) = &mut host.views.sounds else { return };
        look::heading(ui, "The place");
        let on = s.look.on;
        buttons(ui, |ui| {
            if look::button(ui, if on { "Silence it" } else { "Hear it" }, on, false).clicked() {
                s.look.on = !on;
            }
        });
        if on && !s.played() {
            fact(ui, "Played", "by no device", look::AMBER);
        }
        place(ui, &mut s.look, looks);
        layers(ui, &mut s.look);
        self.also(ui, s);
        out(ui, &mut s.look);
        self.heard = heard_of(&s.look);
    }
}

fn help(name: &str) -> &'static str {
    Sounds::HELP.part(name)
}
fn all<T, const N: usize>(of: &[(&str, T); N]) -> Vec<String> {
    of.iter().map(|o| o.0.to_string()).collect()
}
/// A figure by its bar, between two; gives it moved.
fn between(ui: &mut Ui, name: &str, (said, own): (&str, &str), (now, [low, high]): (f64, [f64; 2])) -> Option<f64> {
    number(ui, name, (said, own, look::TEXT), (now - low) / (high - low)).map(|to| low + to * (high - low))
}

/// The cover, its hour, its wind and its air; `looks`: where the world's view looks.
fn place(ui: &mut Ui, l: &mut Look, looks: [f64; 3]) {
    let places: Vec<String> = std::iter::once(OPENED.to_string()).chain(names()).collect();
    if let Some(k) = pick(ui, ("sounds place", "Place"), &places, l.cover.map_or(0, |k| k + 1), help("Place")) {
        match k.checked_sub(1) {
            Some(cover) => l.placed(cover),
            None => (l.cover, l.turned) = (None, looks[0].atan2(looks[2]).to_degrees().rem_euclid(360.0)),
        }
    }
    if let Some(k) = l.cover {
        let own = biome_of(world::numbers::covers::COVERS[k]);
        let mut heard: Vec<String> = biomes().map(|b| words(&format!("{b:?}"))).collect();
        if let Some(k) = biomes().position(|b| b == own) {
            heard[k] += ", as before";
        }
        heard.insert(0, "Its own cover".into());
        let at = l.biome.and_then(|b| biomes().position(|o| o == b)).map_or(0, |k| k + 1);
        if let Some(k) = pick(ui, ("sounds biome", "Heard as"), &heard, at, help("Heard as")) {
            l.biome = k.checked_sub(1).and_then(|k| biomes().nth(k));
        }
        ticks(ui, "Water", &mut [("A shore", Some(&mut l.shore)), ("A brook", Some(&mut l.brook)), ("A pond", Some(&mut l.pond))], help("Water"));
        look::heading(ui, "Its hour and its air");
        let season = SEASONS[l.season].1;
        let mut times = all(&TIMES);
        let at = (0..TIMES.len()).find(|k| (hour_of(*k, season) - l.hour).abs() < 1e-6).unwrap_or(times.len());
        if at == times.len() {
            times.push(format!("At {}", hour(l.hour)));
        }
        if let Some(k) = pick(ui, ("sounds time", "Time of day"), &times, at, help("Time of day")).filter(|k| *k < TIMES.len()) {
            l.hour = hour_of(k, season);
        }
        if let Some(to) = between(ui, "Its hour", (&hour(l.hour), ""), (l.hour, [0.0, 24.0])) {
            l.hour = (to * 12.0).round() / 12.0;
        }
    } else {
        look::heading(ui, "Its hour and its air");
    }
    if let Some(k) = pick(ui, ("sounds season", "Season"), &all(&SEASONS), l.season, help("Season")) {
        // (A named hour stays that: the sun keeps another time.)
        let named = (0..TIMES.len()).find(|t| (hour_of(*t, SEASONS[l.season].1) - l.hour).abs() < 1e-6);
        l.season = k;
        l.hour = named.map_or(l.hour, |t| hour_of(t, SEASONS[k].1));
    }
    let mut winds = all(&WINDS);
    let at = WINDS.iter().position(|w| w.1 == l.wind).unwrap_or(winds.len());
    if at == winds.len() {
        winds.push("Another".into());
    }
    if let Some(k) = pick(ui, ("sounds wind", "Wind"), &winds, at, help("Wind")).filter(|k| *k < WINDS.len()) {
        l.wind = WINDS[k].1;
    }
    if let Some(to) = between(ui, "How hard", (&format!("{:.0} m/s", l.wind), "over open ground"), (l.wind.into(), [0.0, GUST])) {
        l.wind = to.round() as f32;
    }
    if l.cover.is_none() {
        return;
    }
    if let Some(to) = between(ui, "Warmth", (&format!("{:.0} °C", l.celsius), ""), (l.celsius.into(), WARM)) {
        l.celsius = to.round() as f32;
    }
    if let Some(k) = pick(ui, ("sounds life", "Life"), &all(&LIVES), l.life, help("Life")) {
        l.life = k;
    }
    if let Some(k) = pick(ui, ("sounds air", "Air"), &all(&AIRS), l.air, help("Air")) {
        l.air = k;
    }
}

fn layers(ui: &mut Ui, l: &mut Look) {
    look::heading(ui, "What is heard");
    let names: Vec<String> = LAYERS.iter().map(|o| words(&format!("{o:?}"))).collect();
    let alone: Vec<String> = std::iter::once("None: all of them".to_string()).chain(names.iter().cloned()).collect();
    let at = l.alone.and_then(|a| LAYERS.iter().position(|o| *o == a)).map_or(0, |k| k + 1);
    if let Some(k) = pick(ui, ("sounds alone", "Alone"), &alone, at, help("Alone")) {
        l.alone = k.checked_sub(1).map(|k| LAYERS[k]);
    }
    if l.alone.is_none() {
        let mut on = LAYERS.map(|o| l.layers.has(o));
        let mut boxes: Vec<(&str, Option<&mut bool>)> = names.iter().map(String::as_str).zip(on.iter_mut().map(Some)).collect();
        if ticks(ui, "Heard", &mut boxes, help("Heard")) {
            LAYERS.into_iter().zip(on).for_each(|(o, on)| l.layers.set(o, on));
        }
        if l.layers != Layers::ALL {
            buttons(ui, |ui| {
                if look::button(ui, "All of them", true, false).clicked() {
                    l.layers = Layers::ALL;
                }
            });
        }
    }
}

impl Sounds {
    fn also(&mut self, ui: &mut Ui, s: &mut Heard) {
        let l = &mut s.look;
        ticks(ui, "Also", &mut [("One's steps", Some(&mut l.steps)), ("A gate open", Some(&mut l.gate)), ("A jumper running", Some(&mut l.jumper))], help("Also"));
        fact(ui, "Voices", &l.seed.map_or("the world's own".into(), |s| format!("others, dealt by {s}")), look::TEXT);
        buttons(ui, |ui| {
            if look::button(ui, "Deal others", true, false).on_hover_text(help("Voices")).clicked() {
                l.seed = Some(base::stream::Stream::new(l.seed.unwrap_or(1), 5).whole() % 100_000);
            }
            if l.seed.is_some() && look::button(ui, "The world's own", true, false).clicked() {
                l.seed = None;
            }
        });
        let all: Vec<&'static sound::table::Row> = recorded().collect();
        let names: Vec<String> = all.iter().map(|r| said(r.name)).collect();
        if let Some(k) = pick(ui, ("sounds recording", "Recording"), &names, self.recording, help("Recording")) {
            self.recording = k;
        }
        buttons(ui, |ui| {
            if look::button(ui, "Play it", true, false).clicked() {
                s.asks = all.get(self.recording).copied();
            }
        });
    }
}

/// By which ears, how loud.
fn out(ui: &mut Ui, l: &mut Look) {
    look::heading(ui, "By which ears");
    let ears: Vec<String> = HEADS.iter().map(|h| format!("Headphones, {}", h.name)).chain(["Speakers".to_string()]).collect();
    if let Some(k) = pick(ui, ("sounds ears", "Ears"), &ears, l.out, help("Ears")) {
        l.out = k;
    }
    if let Some(k) = pick(ui, ("sounds range", "Range"), &all(&RANGES), l.range, help("Range")) {
        l.range = k;
    }
    if let Some(to) = between(ui, "Volume", (&format!("{:.0} %", 100.0 * l.whole), "the game's own is 80 % to begin with"), (l.whole.into(), [0.0, 1.0])) {
        l.whole = (to * 100.0).round() as f32 / 100.0;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::environment::Biome;
    use sound::layers::Layer;

    #[test]
    fn it_is_heard_again_as_it_was_kept() {
        let mut l = Look::default();
        l.placed(27);
        (l.biome, l.brook, l.shore, l.hour, l.season, l.wind, l.celsius) = (Some(Biome::Swamp), true, false, 21.5, 3, 11.0, -4.0);
        (l.life, l.air, l.seed, l.alone, l.gate, l.turned, l.reach) = (1, 3, Some(77), Some(Layer::Frogs), true, 200.0, 400.0);
        (l.out, l.range, l.whole, l.on) = (3, 2, 0.5, false);
        l.layers.set(Layer::Wind, false);
        assert_eq!(heard_as(&heard_of(&l)), l);
        let opened = Look { cover: None, ..Look::default() };
        assert_eq!(heard_as(&heard_of(&opened)).cover, None);
        let odd = heard_as(&serde_json::json!({ "cover": "Lava", "hour": 99.0, "wind": -5.0, "ears": 12, "life": "Teeming" }));
        assert_eq!((odd.cover, odd.hour, odd.wind, odd.out, odd.life), (Look::default().cover, 24.0, 0.0, 3, 3), "within its bounds");
    }
}
