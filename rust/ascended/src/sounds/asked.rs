//! What an order asks the audio tuner to have heard (`desk::driven` `Order::Sound`), by the words its dropdowns say; and what is heard there now, in words.
use sound::layers::{Layer, Layers, Place};

use super::Sounds;
use super::look::{GUST, LAYERS, Look, RANGES, WARM};
use super::map::{LEANS, far, hour, in_head, lean, name, side, title};
use super::places::{AIRS, LIVES, SEASONS, STRAYS, TIMES, WINDS, hour_of, names};
use super::scenes::SCENES;
use super::stands::{BETWEEN, SINGERS};

pub const OPENED: &str = "The world opened";
/// The first of some names that begins so, whatever its capitals; a letter alone is no name's beginning.
fn begun<'a>(names: impl IntoIterator<Item = &'a str>, word: &str) -> Option<usize> {
    let word = word.trim().to_lowercase();
    names.into_iter().position(|n| word.len() > 1 && n.to_lowercase().starts_with(&word))
}
fn layer(word: &str) -> Option<Layer> {
    LAYERS.into_iter().find(|l| format!("{l:?}").eq_ignore_ascii_case(word.trim()))
}
/// A number before `unit`: "6.5 h", "facing"'s own.
fn figure(word: &str, unit: &str) -> Option<f64> {
    word.trim().strip_suffix(unit)?.trim().parse().ok().filter(|n: &f64| n.is_finite())
}

/// So far east and north of the place's middle, m.
fn stood(word: &str) -> Option<[f32; 2]> {
    let (e, n) = word.split_once(',')?;
    let of = |w: &str| w.trim().parse::<f32>().ok().filter(|v| v.abs() <= STRAYS);
    Some([of(e)?, of(n)?])
}
/// What is asked, in a line: the place, the hour, the wind, what of it.
pub fn phrase(l: &Look) -> String {
    let mut all = vec![l.cover.map_or(OPENED.to_string(), |k| names().swap_remove(k))];
    all.extend(l.beyond.filter(|_| l.cover.is_some()).map(|k| format!("beyond it {}", names().swap_remove(k))));
    all.extend(l.cover.map(|_| hour(l.hour)));
    all.extend((l.season > 0).then(|| SEASONS[l.season].0.to_lowercase()));
    all.push(format!("{:.0} m/s of wind", l.wind));
    all.extend([(l.brook, "a brook"), (l.pond, "a pond"), (l.lake, "a lake")].into_iter().filter(|w| w.0).map(|w| w.1.to_string()));
    all.extend(l.between.map(|k| format!("water running behind {}", BETWEEN[k].to_lowercase())));
    all.extend(l.sings.map(|k| SINGERS[k].name.to_lowercase()));
    all.extend(l.walks.then(|| if l.between.is_some() { "walking past it" } else { "walking across" }.to_string()));
    match l.alone {
        Some(o) => all.push(format!("only {}", format!("{o:?}").to_lowercase())),
        None if l.layers != Layers::ALL => all.push(format!("without {}", LAYERS.into_iter().filter(|o| !l.layers.has(*o)).map(|o| format!("{o:?}").to_lowercase()).collect::<Vec<_>>().join(", "))),
        None => {}
    }
    all.join(", ")
}

/// One of the places to hear one thing in, by its name.
fn scene(word: &str) -> Option<&'static super::scenes::Scene> {
    SCENES.iter().find(|s| s.name.eq_ignore_ascii_case(word.trim()))
}
/// The first word, a place: a cover, the world opened, one of those to hear one thing in.
fn place(first: &str) -> Result<Look, String> {
    if let Some(k) = names().iter().position(|n| n.eq_ignore_ascii_case(first.trim())) {
        let mut l = Look::default();
        l.placed(k);
        return Ok(l);
    }
    if first.eq_ignore_ascii_case(OPENED) {
        return Ok(Look { cover: None, ..Look::default() });
    }
    let its = scene(first).ok_or_else(|| format!("no place \"{first}\": {OPENED}, {}; or, to hear one thing in, {}", names().join(", "), SCENES.iter().map(|s| format!("\"{}\"", s.name)).collect::<Vec<_>>().join(", ")))?;
    Ok(its.look())
}
/// What stands before the ear, who sings, by an order's words; whether these are any.
fn put(l: &mut Look, low: &str) -> bool {
    if let Some(k) = low.strip_prefix("behind ").and_then(|n| BETWEEN.iter().position(|b| b.eq_ignore_ascii_case(n.trim()))) {
        l.between = Some(k);
    } else if let Some(k) = SINGERS.iter().position(|s| s.name.eq_ignore_ascii_case(low)) {
        l.sings = Some(k);
    } else if let Some(n) = low.strip_prefix("seed ").and_then(|n| n.trim().parse().ok()) {
        l.seed = Some(n);
    } else {
        return false;
    }
    true
}

/// What the words ask for: a place first, then as many as wanted, all else as it is when the tuner opens (in a place to hear one thing in, as it has it).
pub fn read(all: &[String]) -> Result<Look, String> {
    let first = all.first().ok_or_else(|| format!("where? {OPENED}, {}", names().join(", ")))?;
    let mut l = place(first)?;
    let mut time = scene(first).is_none().then_some(0);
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
        } else if put(&mut l, &low) {
        } else if let Some(k) = low.strip_prefix("life ").and_then(|n| begun(LIVES.iter().map(|v| v.0), n)) {
            l.life = k;
        } else if let Some(k) = low.strip_prefix("air ").and_then(|n| begun(AIRS.iter().map(|v| v.0), n)) {
            l.air = k;
        } else if let Some(o) = low.strip_prefix("only ").and_then(layer) {
            l.alone = Some(o);
        } else if let Some(o) = low.strip_prefix("no ").and_then(layer) {
            l.layers.set(o, false);
        } else if let Some(k) = low.strip_prefix("beyond ").and_then(|n| names().iter().position(|c| c.eq_ignore_ascii_case(n.trim()))) {
            l.beyond = Some(k);
        } else if let Some(at) = low.strip_prefix("at ").and_then(stood) {
            l.stands = at;
        } else if let Some(t) = low.strip_prefix("facing ").and_then(|n| figure(n, "")) {
            l.turned = t.rem_euclid(360.0);
        } else {
            match &*low {
                "a shore" => l.shore = true,
                "no shore" => l.shore = false,
                "a brook" => l.brook = true,
                "a pond" => l.pond = true,
                "a lake" => l.lake = true,
                "steps" => l.steps = true,
                "a gate" => l.gate = true,
                "a jumper" => l.jumper = true,
                "walks" => l.walks = true,
                _ => return Err(format!("\"{w}\" is none of what the Audio Tuner's tab says: an hour (Dawn, Noon, Dusk, Midnight, \"6.5 h\"), a wind (Still, \"A gale\", \"8 m/s\"), \"12 °C\", a season, \"life Poor\", \"air Thick\", \"only Birds\", \"no Wind\", \"facing 90\", a shore, a brook, a pond, a lake, \"beyond Meadows\", \"at -20,5\", walks, \"behind a jumper\" (water running behind it; {}), who sings there ({}), \"seed 12\" (its voices), steps, a gate, a jumper", BETWEEN.join(", ").to_lowercase(), SINGERS.each_ref().map(|s| s.name).join(", ").to_lowercase())),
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
        let (was, asked) = (self.look, read(words)?);
        // (A place to hear one thing in has its own voices, and its own reach.)
        let (reach, seed) = if words.first().is_some_and(|w| scene(w).is_some()) { (asked.reach, asked.seed) } else { (was.reach, asked.seed.or(was.seed)) };
        self.look = Look { out: was.out, range: was.range, whole: was.whole, on: was.on, measured: was.measured, held: was.held, reach, seed, ..asked };
        self.asked = true;
        self.walk(self.look.walks);
        self.again();
        Ok(())
    }
    /// What is heard now, in words: the place, the ear, each layer's level, each sound's own and where it is.
    pub fn said(&self) -> String {
        let Some(f) = self.figures else { return "nothing heard yet".into() };
        let l = &self.look;
        let [place, when] = title(l, &f, self.lives());
        let heard = match l.alone {
            _ if !l.on => "silenced".to_string(),
            Some(o) => format!("{o:?} alone"),
            None if l.layers == Layers::ALL => "all of it".into(),
            None => format!("without {}", LAYERS.into_iter().filter(|o| !l.layers.has(*o)).map(|o| format!("{o:?}")).collect::<Vec<_>>().join(", ")),
        };
        let facing = ((l.turned - self.north).rem_euclid(360.0).round() % 360.0).abs();
        let mut out = format!("{place}\n{when}; facing {:.0}°\n{heard}, {} range; {:.0} dB at the ear, used to {:.0}; {} with no voice", facing, RANGES[l.range].0, f.lasting, f.used, f.unplayed);
        if !self.played() {
            out += "; no device plays it";
        }
        out.extend(self.tried.refused.iter().map(|r| format!("\nsaved, left out: {r}")));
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
        if let Some(m) = &self.measured {
            out += &m.told(l.held);
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asked(all: &[&str]) -> Result<Look, String> {
        read(&all.iter().map(|w| w.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn its_words_are_its_dropdowns() {
        let l = asked(&["mangrove", "Dusk", "a gale", "summer", "life poor", "air thin", "only frogs", "facing 90", "a brook", "gate"]);
        assert!(l.is_err_and(|e| e.contains("\"gate\"")));
        let l = asked(&["mangrove", "Dusk", "a gale", "summer", "life poor", "air thin", "only frogs", "facing 90", "a brook", "a gate"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.wind, l.season, l.life, l.air, l.alone, l.turned), (19.0, 2, 1, 1, Some(Layer::Frogs), 90.0));
        assert!(l.shore && l.brook && !l.pond && l.gate && !l.steps && l.hour > 19.0, "{l:?}");
        let l = asked(&["Woods", "6.5 h", "8 m/s", "-3 °C", "no wind"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.hour, l.wind, l.celsius, l.layers.has(Layer::Wind), l.layers.has(Layer::Birds)), (6.5, 8.0, -3.0, false, true));
        let l = asked(&["Meadows", "behind a jumper", "an owl", "seed 12"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.between, l.sings, l.seed), (Some(2), Some(1), Some(12)));
        // (There is the game's sound alone: no other to ask for.)
        assert!(["a", "B", "today's", "as before", "of water", "own loudness"].iter().all(|w| asked(&["Woods", w]).is_err()));
        // (A place to hear one thing in has its own hour, and more may be asked of it.)
        let l = asked(&["past a jumper", "11 m/s"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.between, l.hour, l.wind, l.walks), (Some(2), 12.0, 11.0, true));
        assert!(asked(&["the world opened"]).is_ok_and(|l| l.cover.is_none()));
        assert!(asked(&["Lava"]).is_err() && asked(&[]).is_err());
        let l = asked(&["Woods", "beyond meadows", "at -20, 5", "walks"]).unwrap_or_else(|e| panic!("{e}"));
        assert_eq!((l.beyond, l.stands, l.walks), (Some(5), [-20.0, 5.0], true));
        assert_eq!(phrase(&asked(&["Woods", "Noon", "a gale", "winter", "only leaves"]).unwrap_or_default()), "Woods, 12:00, winter, 19 m/s of wind, only leaves");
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
        for n in names() {
            assert!(asked(&[&n]).is_ok(), "{n}");
        }
        for (k, n) in BETWEEN.iter().enumerate() {
            assert_eq!(one(&format!("behind {n}")).between, Some(k), "{n}");
        }
        for (k, s) in SINGERS.iter().enumerate() {
            assert_eq!(one(s.name).sings, Some(k), "{}", s.name);
        }
        for s in &SCENES {
            assert!(asked(&[s.name]).is_ok_and(|l| super::super::scenes::is(&l, s)), "{}", s.name);
        }
    }
}
