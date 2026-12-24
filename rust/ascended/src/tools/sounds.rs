//! The Audio Tuner's tab (docs/ascended-editor-plan/10-the-audio-tuner.md): which place the View's ear is in, at what hour, in what wind and air; which of
//! the layers it hears; by which ears. Beside today's: a proposition (`ways`), one sound's figures tried (`one`).
use egui::Ui;
use sound::ears::HEADS;
use sound::layers::Layers;
use ui::help::{Key, Page, Part, Verb};
use ui::look;

use crate::families::rows::{buttons, fact, fact_helped, lasting, number, offered, pick, ticks, words};
use crate::sounds::Sounds as Heard;
use crate::sounds::asked::OPENED;
use crate::sounds::look::{GUST, HELD, LAYERS, Look, RANGES, WARM, Whose, recorded};
use crate::sounds::map::{REACH, hour, said};
use crate::sounds::places::{AIRS, LIVES, SEASONS, TIMES, WINDS, biome_of, biomes, hour_of, names};
use crate::sounds::stands::{BETWEEN, SINGERS};
use crate::tab::{Group, Host, Tab};

mod one;
mod ways;

pub struct Sounds {
    /// How it was last heard: kept for next time.
    heard: serde_json::Value,
    /// Which of the recordings its button plays.
    recording: usize,
    one: one::One,
    /// What the last proposition chosen for the game said.
    note: Option<(bool, String)>,
}

/// What is asked, as kept, by its words; and asked so again.
fn heard_of(l: &Look) -> serde_json::Value {
    let named = |b| words(&format!("{b:?}"));
    serde_json::json!({
        "cover": l.cover.map(|k| names().swap_remove(k)), "biome": l.biome.map(named), "water": l.waters(), "hour": l.hour, "season": SEASONS[l.season].0,
        "wind": l.wind, "celsius": l.celsius, "life": LIVES[l.life].0, "air": AIRS[l.air].0, "seed": l.seed,
        "out": LAYERS.into_iter().filter(|o| !l.layers.has(*o)).map(|o| format!("{o:?}")).collect::<Vec<_>>(), "alone": l.alone.map(|o| format!("{o:?}")),
        "also": [l.steps, l.gate, l.jumper], "turned": l.turned, "reach": l.reach, "ears": l.out, "range": RANGES[l.range].0, "whole": l.whole, "on": l.on,
        "beyond": l.beyond.map(|k| names().swap_remove(k)), "whose": l.family.folder(), "between": l.between.map(|k| BETWEEN[k]), "sings": l.sings.map(|k| SINGERS[k].name), "proposed": l.proposed, "other": l.other, "matched": l.matched,
        "measured": l.measured, "held": l.held, "volumes": l.kinds,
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
    // (Kept without its lake, before there was one.)
    let wet = |n: usize, own: bool| k["water"].get(n).and_then(serde_json::Value::as_bool).unwrap_or(own);
    let own = l.waters();
    l.wet(std::array::from_fn(|n| wet(n, own[n])));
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
    let ticked = |n: &str, own: bool| k.get(n).and_then(serde_json::Value::as_bool).unwrap_or(own);
    (l.on, l.other, l.matched, l.measured) = (ticked("on", l.on), ticked("other", l.other), ticked("matched", l.matched), ticked("measured", l.measured));
    l.beyond = text("beyond").and_then(|n| names().iter().position(|c| c == n));
    l.family = text("whose").and_then(|n| Whose::all().find(|w| w.folder().eq_ignore_ascii_case(n))).unwrap_or(l.family);
    l.between = text("between").and_then(|n| BETWEEN.iter().position(|b| *b == n));
    l.sings = text("sings").and_then(|n| SINGERS.iter().position(|o| o.name == n));
    l.proposed = text("proposed").and_then(|c| c.chars().next());
    l.held = figure("held", l.held, HELD);
    l.kinds = k.get("volumes").and_then(|v| serde_json::from_value::<[f32; 5]>(v.clone()).ok()).unwrap_or(l.kinds).map(|v| v.clamp(0.0, 1.0));
    l
}

impl Tab for Sounds {
    const NAME: &'static str = "Audio Tuner";
    const GROUP: Group = Group::Tools;
    const HELP: Page = Page {
        about: "The game's own sound in a place of its own: any cover, any hour, one layer of it alone, each sound drawn where it comes from, today's beside another. The game changes only by what is Saved.",
        parts: &[
            Part { name: "Place", does: "One of the game's 32 covers, flat ground all round and one's ear 1.7 m over it; or the world opened, where its view's eye was left, by its own hour and air." },
            Part {
                name: "Heard as",
                does: "Its own cover: what stands, grows, lives and lies underfoot there is that cover's own, as the game asks it of its land. A biome: all of the place is heard as that one. The one \"as before\" is what the game took from a gate on this cover, for its whole world, until its sound was told the land: 13 biomes for the 32 covers.",
            },
            Part {
                name: "Water",
                does: "A sea from 60 m to the east on (there to begin with where the cover lies by the sea), a brook 4 m wide, 25 m to the north, a pond to the south-west, 24 m across, or a lake there, 400 m across, on which the wind raises waves that lap. Heard by its cover, they are ice and silent in the cold, as in the game: the fresh ones under 0.5 °C, the sea under -1.7. Heard as a biome they never freeze.",
            },
            Part { name: "Beyond", does: "Another cover from 30 m to the west on, to hear one give way to the other: the leaves and the wind are each side's own, what calls is the place's. Walk crosses the edge and comes back, at a walking pace; or move the ear by hand." },
            Part { name: "Before one", does: "A thing 5 m to the north (the DHD 2 m), and a brook's sound 10 m behind it, always the same: what stands between takes some of it. Walk goes past it, 10 m to each side, and back: its shadow is where the sound sinks." },
            Part { name: "Who sings", does: "One bird from a place of its own, again and again: a whistle 90 m off, through a wood if one stands in it; or an owl or a nightjar, 35 m off, for which one would wait long." },
            Part { name: "Time of day", does: "Dawn is the sun 2° up, when most birds sing; dusk, 1° under the horizon. Any other hour by the bar under it. The place lies 45° north." },
            Part { name: "Season", does: "Its own: the opened world's, as the game tells it to what lives there. A cover's own place has no year, so none: insects and frogs call while it is mild, birds but in a hard frost. Any other can be tried." },
            Part { name: "Wind", does: "Over open ground, 10 m up. The game's is 6 m/s everywhere, by gusts. What reaches the ear is less, much less under trees." },
            Part { name: "Life", does: "How habitable its world is: how many kinds call, and how often. None: a world with nothing that calls." },
            Part { name: "Air", does: "The denser, the louder and the farther everything is heard; without any, only what comes through one's own body." },
            Part { name: "Voices", does: "Which animals those are, and how each sings, is dealt by the world's seed: the opened world's, or others." },
            Part { name: "Alone", does: "One layer without the others, exactly as loud as among them: the ear stays used to all of it." },
            Part { name: "Heard", does: "The layers that are, when none is alone." },
            Part { name: "Also", does: "What one's own presence adds: one's steps on this ground, a gate with its wormhole open 25 m to the north, a jumper with its engine running 16 m away. In the world opened, its own gate where it stands." },
            Part { name: "Whose", does: "The layer whose propositions are heard beside today's, with the letters there are: only what is that layer's is measured to bring the two to one loudness. Beside the layers: what hides a sound; and the night's callers, the insects, the frogs and the birds at once." },
            Part { name: "Where to hear it", does: "Places where that family is what one hears: the cover, the hour, the wind and the animals that let it out. X there swaps the proposition with today's." },
            Part {
                name: "Proposition",
                does: "That layer by other numbers, by a recording, or as it was before the game had its voices (A of the leaves, the water, what hides, the night), from a file of the editor's: ascended/sounds/<layer>/a.json (hides and night beside the layers). Heard again within a second or two of its being saved; one that is wrong stays as it last was. X swaps it with today's, at the same moment of the same wind and the same calls.",
            },
            Part { name: "Loudness", does: "The louder of two sounds passes for the better one. Each is heard by itself first and measured, and the softer brought up to the louder. Not ticked: each as loud as it would be in the game. What hides a sound is never brought to today's: how much softer it is, is what one judges." },
            Part { name: "For the game", does: "Writes it to rust/saved/, for the game to be built with: a game that is open hears it once it is built and opened again. A recording is not written this way: it has to be shipped with the game's own first. Nor is one that leaves voices out: it is there to compare with." },
            Part { name: "Which sound", does: "One row of the game's table of sounds. Its bars change what is heard on the other side, not today's: X swaps them. A sound of all round has its level alone: the land says the rest." },
            Part { name: "Voice", does: "One of those the place has. Each square is half an hour of a day in one season, the lighter the more often it calls in this wind and warmth; the line is the hour heard." },
            Part { name: "Measures", does: "Under the map: how loud what comes out is, as broadcasters measure it (LUFS); how much of it at each pitch, held over some seconds; and the last twenty seconds as a picture, low at the bottom, louder lighter. A loop shows in it as a pattern, a click as a line." },
            Part { name: "Checks", does: "Of the last twenty seconds, every two: the longest silence; the worst click, over the mean step from a sample to the next; how alike two stretches of it are, 1 being the same twice (a loop); how much louder the left is than the right." },
            Part { name: "Recording", does: "One of the game's recordings, played once from where it is heard in the game: the gate, the dialling device, or one's own ear." },
            Part { name: "Ears", does: "Headphones, by the size of one's head: the one by which what is ahead sounds ahead is right. Or speakers." },
            Part { name: "Range", does: "How far apart the quiet and the loud are: Night brings them together, Cinema leaves them nearly as they are." },
            Part {
                name: "The map",
                does: "In the View: the place from above, the head in its middle, what it looks at up the map. A sound at a place is a dot, larger when louder, gone a second after it ends; past the edge, a point at the rim. A sound of all round is an arc at the rim, brighter on the sides more of it comes from. Hollow or faint: not played. What stands there is drawn by its outline. At the left, each layer's level: one clicked is heard alone.",
            },
        ],
        keys: &[
            Key { key: "Space", verb: Verb::Press, does: "Silenced, or heard again" },
            Key { key: "X", verb: Verb::Press, does: "Today's, or the other" },
            Key { key: "W A S D", verb: Verb::Hold, does: "Walks, where one looks" },
            Key { key: "1 to 4", verb: Verb::Press, does: "Dawn, noon, dusk, midnight" },
            Key { key: "Left mouse", verb: Verb::Hold, does: "In its view: turns one's head" },
            Key { key: "Right mouse", verb: Verb::Hold, does: "In its view: moves one's ear over the land" },
            Key { key: "Wheel", verb: Verb::Turn, does: "In its view: how far the map reaches" },
        ],
    };

    fn opened(host: &mut Host<'_>, kept: Option<&serde_json::Value>) -> Sounds {
        let s = host.views.want_sounds();
        if let Some(k) = kept.filter(|_| !s.asked) {
            s.look = heard_as(k);
        }
        Sounds { heard: heard_of(&s.look), recording: 0, one: one::One::default(), note: None }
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
        beyond(ui, s);
        layers(ui, &mut s.look);
        ways::beside(ui, s, host.root, &mut self.note);
        measures(ui, s);
        self.also(ui, s);
        self.one.ui(ui, s, host.root);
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
/// A dropdown's names after "none".
fn or_none(of: &[&str]) -> Vec<String> {
    std::iter::once("None").chain(of.iter().copied()).map(String::from).collect()
}
/// A figure by its bar, between two; gives it moved.
fn between(ui: &mut Ui, name: &str, (said, own): (&str, &str), (now, [low, high]): (f64, [f64; 2])) -> Option<f64> {
    lasting(ui, name, |ui| number(ui, name, (said, own, look::TEXT), (now - low) / (high - low))).map(|to| low + to * (high - low))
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
        let named = |b| words(&format!("{b:?}")) + if b == own { ", as before" } else { "" };
        let heard: Vec<String> = std::iter::once("Its own cover".to_string()).chain(biomes().map(named)).collect();
        let at = l.biome.and_then(|b| biomes().position(|o| o == b)).map_or(0, |k| k + 1);
        if let Some(k) = pick(ui, ("sounds biome", "Heard as"), &heard, at, help("Heard as")) {
            l.biome = k.checked_sub(1).and_then(|k| biomes().nth(k));
        }
        ticks(ui, "Water", &mut [("A shore", Some(&mut l.shore)), ("A brook", Some(&mut l.brook)), ("A pond", Some(&mut l.pond)), ("A lake", Some(&mut l.lake))], help("Water"));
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

/// Where the ear is, and what is before it: the land past an edge, a thing with water running behind it, one who sings.
fn beyond(ui: &mut Ui, s: &mut Heard) {
    let Some(own) = s.look.cover else { return };
    look::heading(ui, "Where one stands");
    let mut covers: Vec<String> = names();
    covers.insert(0, "None: the same all round".into());
    if let Some(k) = pick(ui, ("sounds beyond", "Beyond"), &covers, s.look.beyond.map_or(0, |k| k + 1), help("Beyond")) {
        s.look.beyond = k.checked_sub(1).filter(|k| *k != own);
    }
    if let Some(k) = pick(ui, ("sounds between", "Before one"), &or_none(&BETWEEN), s.look.between.map_or(0, |k| k + 1), help("Before one")) {
        s.look.between = k.checked_sub(1);
    }
    if let Some(k) = pick(ui, ("sounds sings", "Who sings"), &or_none(&SINGERS.each_ref().map(|o| o.name)), s.look.sings.map_or(0, |k| k + 1), help("Who sings")) {
        s.look.sings = k.checked_sub(1);
    }
    let [east, north] = s.look.stands;
    let way = |v: f32, on: &str, back: &str| format!("{:.0} m {}", v.abs(), if v < 0.0 { back } else { on });
    let middle = east.hypot(north) < 0.5;
    fact(ui, "One stands", &if middle { "in its middle".into() } else { format!("{}, {}", way(east, "east", "west"), way(north, "north", "south")) }, look::TEXT);
    let walks = s.look.walks;
    let walk = if s.look.between.is_some() { "Walk past it" } else { "Walk across" };
    buttons(ui, |ui| {
        if look::button(ui, if walks { "Stand still" } else { walk }, true, walks).clicked() {
            s.walk(!walks);
        }
        if offered(ui, "Back to the middle", !middle || walks).clicked() {
            s.walk(false);
            s.look.stands = [0.0; 2];
        }
    });
}

/// What comes out, measured: drawn under the map; checked.
fn measures(ui: &mut Ui, s: &mut Heard) {
    look::heading(ui, "What comes out");
    ticks(ui, "Measures", &mut [("Under the map", Some(&mut s.look.measured))], help("Measures"));
    if let Some(to) = between(ui, "Held over", (&format!("{:.0} s", s.look.held), "its spectrum"), (s.look.held, HELD)) {
        s.look.held = to.round();
    }
    let Some(c) = s.measured[usize::from(s.other)].as_ref().and_then(|m| m.checks) else { return };
    // (What none of the game's sounds has when nothing is wrong with it: amber past it.)
    let ink = |wrong: bool| if wrong { look::AMBER } else { look::TEXT };
    fact(ui, "Longest gap", &format!("{:.2} s", c.gap), ink(false));
    fact(ui, "Worst click", &format!("{:.0} dB over its mean step", c.click), ink(c.click > CLICKS));
    fact_helped(ui, "Most alike", (&format!("{:.2}, {:.1} s apart", c.alike.0, c.alike.1), ink(c.alike.0 > ALIKE)), help("Checks"));
    fact(ui, "Left over right", &format!("{:+.1} dB", c.left), ink(false));
}
/// dB over its mean step a click is heard from; how alike two stretches are of what turns round.
const CLICKS: f32 = 40.0;
const ALIKE: f32 = 0.7;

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
            if look::button(ui, "A kawoosh", true, false).clicked() {
                s.asks = all.iter().find(|r| r.name == "kawoosh").copied();
            }
            if look::button(ui, "A jumper overhead", true, false).clicked() {
                s.overhead = true;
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
        (l.beyond, l.family, l.proposed, l.other, l.matched, l.measured, l.held) = (Some(5), Whose::Hides, Some('B'), true, false, false, 12.0);
        l.kinds[1] = 0.25;
        (l.between, l.sings) = (Some(2), Some(1));
        l.layers.set(Layer::Wind, false);
        assert_eq!(heard_as(&heard_of(&l)), l);
        let opened = Look { cover: None, ..Look::default() };
        assert_eq!(heard_as(&heard_of(&opened)).cover, None);
        let odd = heard_as(&serde_json::json!({ "cover": "Lava", "hour": 99.0, "wind": -5.0, "ears": 12, "life": "Teeming", "whose": "Leaves" }));
        assert_eq!((odd.cover, odd.hour, odd.wind, odd.out, odd.life), (Look::default().cover, 24.0, 0.0, 3, 3), "within its bounds");
        assert_eq!(odd.family, Whose::Of(Layer::Leaves), "as it was kept before there were more than layers");
    }
}
