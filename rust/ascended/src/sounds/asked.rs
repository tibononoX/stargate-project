//! What an order asks the audio tuner to have heard (`desk::driven` `Order::Sound`), by the words its dropdowns say; and what is heard there now, in words.
use sound::layers::{Layer, Layers, Place};

use super::Sounds;
use super::look::{GUST, LAYERS, Look, RANGES, WARM};
use super::map::{LEANS, far, in_head, lean, name, side, title};
use super::places::{AIRS, LIVES, SEASONS, TIMES, WINDS, biome_of, biomes, hour_of, names};
use crate::families::rows::words;
use world::numbers::covers::COVERS;

pub const OPENED: &str = "The world opened";

/// The first of some names that begins so, whatever its capitals.
fn begun<'a>(names: impl IntoIterator<Item = &'a str>, word: &str) -> Option<usize> {
    let word = word.trim().to_lowercase();
    names.into_iter().position(|n| n.to_lowercase().starts_with(&word))
}
fn layer(word: &str) -> Option<Layer> {
    LAYERS.into_iter().find(|l| format!("{l:?}").eq_ignore_ascii_case(word.trim()))
}
/// A number before `unit`: "6.5 h", "facing"'s own.
fn figure(word: &str, unit: &str) -> Option<f64> {
    word.trim().strip_suffix(unit)?.trim().parse().ok().filter(|n: &f64| n.is_finite())
}

/// What the words ask for: a cover first (or the world opened), then as many as wanted, all else as it is when the tuner opens.
pub fn read(all: &[String]) -> Result<Look, String> {
    let first = all.first().ok_or_else(|| format!("where? {OPENED}, {}", names().join(", ")))?;
    let mut l = Look::default();
    if first.eq_ignore_ascii_case(OPENED) {
        l.cover = None;
    } else {
        l.placed(names().iter().position(|n| n.eq_ignore_ascii_case(first.trim())).ok_or_else(|| format!("no cover \"{first}\": {OPENED}, {}", names().join(", ")))?);
    }
    let mut time = Some(0);
    for w in &all[1..] {
        let low = w.trim().to_lowercase();
        if let Some(k) = begun(TIMES.iter().map(|t| t.0), w) {
            time = Some(k);
        } else if let Some(h) = figure(&low, "h") {
            (l.hour, time) = (h.rem_euclid(24.0), None);
        } else if let Some(k) = begun(WINDS.iter().map(|v| v.0), w) {
            l.wind = WINDS[k].1;
        } else if let Some(v) = figure(&low, "m/s") {
            l.wind = v.clamp(0.0, GUST) as f32;
        } else if let Some(c) = figure(&low, "°c") {
            l.celsius = c.clamp(WARM[0], WARM[1]) as f32;
        } else if let Some(k) = SEASONS[1..].iter().position(|s| s.0.eq_ignore_ascii_case(&low)) {
            l.season = k + 1;
        } else if let ("as before", Some(k)) = (&*low, l.cover) {
            l.biome = Some(biome_of(COVERS[k]));
        } else if let Some(b) = low.strip_prefix("as ").and_then(|n| biomes().find(|b| words(&format!("{b:?}")).eq_ignore_ascii_case(n))) {
            l.biome = Some(b);
        } else if let Some(k) = low.strip_prefix("life ").and_then(|n| begun(LIVES.iter().map(|v| v.0), n)) {
            l.life = k;
        } else if let Some(k) = low.strip_prefix("air ").and_then(|n| begun(AIRS.iter().map(|v| v.0), n)) {
            l.air = k;
        } else if let Some(o) = low.strip_prefix("only ").and_then(layer) {
            l.alone = Some(o);
        } else if let Some(o) = low.strip_prefix("no ").and_then(layer) {
            l.layers.set(o, false);
        } else if let Some(t) = low.strip_prefix("facing ").and_then(|n| figure(n, "")) {
            l.turned = t.rem_euclid(360.0);
        } else {
            match &*low {
                "a shore" => l.shore = true,
                "no shore" => l.shore = false,
                "a brook" => l.brook = true,
                "a pond" => l.pond = true,
                "steps" => l.steps = true,
                "a gate" => l.gate = true,
                "a jumper" => l.jumper = true,
                _ => return Err(format!("\"{w}\" is none of what the Audio Tuner's tab says: an hour (Dawn, Noon, Dusk, Midnight, \"6.5 h\"), a wind (Still, \"A gale\", \"8 m/s\"), \"12 °C\", a season, \"as before\" (the biome of a gate there), \"as Swamp\", \"life Poor\", \"air Thick\", \"only Birds\", \"no Wind\", \"facing 90\", a shore, a brook, a pond, steps, a gate, a jumper")),
            }
        }
    }
    if let Some(k) = time {
        l.hour = hour_of(k, SEASONS[l.season].1);
    }
    Ok(l)
}

impl Sounds {
    /// Heard so at once, by the ears and as loud as it was.
    pub fn ask(&mut self, words: &[String]) -> Result<(), String> {
        let was = self.look;
        self.look = Look { out: was.out, range: was.range, whole: was.whole, on: was.on, reach: was.reach, seed: was.seed, ..read(words)? };
        self.asked = true;
        self.again();
        Ok(())
    }
    /// What is heard now, in words: the place, the ear, each layer's level, each sound's own and where it is.
    pub fn said(&self) -> String {
        let Some(f) = self.figures else { return "nothing heard yet".into() };
        let l = &self.look;
        let [place, when] = title(l, &f);
        let heard = match l.alone {
            _ if !l.on => "silenced".to_string(),
            Some(o) => format!("{o:?} alone"),
            None if l.layers == Layers::ALL => "all of it".into(),
            None => format!("without {}", LAYERS.into_iter().filter(|o| !l.layers.has(*o)).map(|o| format!("{o:?}")).collect::<Vec<_>>().join(", ")),
        };
        let mut out = format!("{place}\n{when}; facing {:.0}°\n{heard}, {} range; {:.0} dB at the ear, used to {:.0}; {} with no voice", l.turned, RANGES[l.range].0, f.lasting, f.used, f.unplayed);
        if !self.played() {
            out += "; no device plays it";
        }
        for (k, layer) in LAYERS.into_iter().enumerate().filter(|(k, _)| self.levels[*k] > 0.0) {
            let mut all: Vec<_> = self.marks.iter().filter(|m| m.told.layer == layer).collect();
            all.sort_by(|a, b| b.told.spl.total_cmp(&a.told.spl));
            out += &format!("\n{layer:?}, {:.0} dB{}", self.levels[k], if all.is_empty() { ", just over;" } else { ":" });
            for (t, over) in all.iter().map(|m| (&m.told, m.since > 0.0)) {
                let place = match t.place {
                    Place::Here => "at the ear".to_string(),
                    Place::At(at) => format!("{}, {}", far(at.length()), side(in_head(at, l.turned))),
                    Place::Round(s, ..) if lean(&s).length() > LEANS => format!("most of it {}", side(in_head(lean(&s), l.turned))),
                    Place::Round(..) => "all round".into(),
                };
                out += &format!(" {} {:.0} dB, {place}{}{};", name(t), t.spl, if over { ", just over" } else { "" }, if t.played { "" } else { ", not played" });
            }
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use rules::environment::Biome;

    fn asked(all: &[&str]) -> Result<Look, String> {
        read(&all.iter().map(|w| w.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn its_words_are_its_dropdowns() {
        let l = asked(&["mangrove", "Dusk", "a gale", "summer", "as swamp", "life poor", "air thin", "only frogs", "facing 90", "a brook", "gate"]);
        assert!(l.is_err_and(|e| e.contains("\"gate\"")));
        let l = asked(&["mangrove", "Dusk", "a gale", "summer", "as swamp", "life poor", "air thin", "only frogs", "facing 90", "a brook", "a gate"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.wind, l.season, l.biome, l.life, l.air, l.alone, l.turned), (19.0, 2, Some(Biome::Swamp), 1, 1, Some(Layer::Frogs), 90.0));
        assert!(l.shore && l.brook && !l.pond && l.gate && !l.steps && l.hour > 19.0, "{l:?}");
        let l = asked(&["Woods", "6.5 h", "8 m/s", "-3 °C", "no wind"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.hour, l.wind, l.celsius, l.layers.has(Layer::Wind), l.layers.has(Layer::Birds)), (6.5, 8.0, -3.0, false, true));
        assert!(asked(&["Woods", "as before"]).is_ok_and(|l| l.biome == Some(Biome::Forest)) && asked(&["Beach", "As before"]).is_ok_and(|l| l.biome == Some(Biome::Beach)));
        assert!(asked(&["the world opened", "as before"]).is_err(), "its land is all it is heard by");
        assert!(asked(&["the world opened"]).is_ok_and(|l| l.cover.is_none()));
        assert!(asked(&["Lava"]).is_err() && asked(&[]).is_err());
    }

    /// Every choice of the tab's dropdowns can be asked for by its own words, and none is taken for another.
    #[test]
    fn every_choice_has_its_words() {
        let one = |w: &str| asked(&["Woods", w]).unwrap_or_else(|e| panic!("{w}: {e}"));
        for (k, t) in TIMES.iter().enumerate() {
            assert_eq!(one(t.0).hour, hour_of(k, None), "{}", t.0);
        }
        for v in WINDS {
            assert_eq!(one(v.0).wind, v.1, "{}", v.0);
        }
        for (k, s) in SEASONS.iter().enumerate().skip(1) {
            assert_eq!(one(s.0).season, k, "{}", s.0);
        }
        for (k, v) in LIVES.iter().enumerate() {
            assert_eq!(one(&format!("life {}", v.0)).life, k);
        }
        for (k, v) in AIRS.iter().enumerate() {
            assert_eq!(one(&format!("air {}", v.0)).air, k);
        }
        for b in biomes() {
            assert_eq!(one(&format!("as {}", words(&format!("{b:?}")))).biome, Some(b));
        }
        for n in names() {
            assert!(asked(&[&n]).is_ok(), "{n}");
        }
    }
}
