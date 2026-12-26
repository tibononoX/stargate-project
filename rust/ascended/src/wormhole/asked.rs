//! What an order asks the Wormhole Viewer to show (`desk::driven` `Order::Wormhole`), by the words of its tab; and what it shows now, in words.
use super::clock::{Clock, PACES};
use super::numbers::{COLOURS, GROUPS, INTO, PLACE, Row, colour_of, colour_with, lines_of, lines_with, place_of, place_with, with};
use super::water::{PUT, SEEN, Seen, Water};
use super::{Asked, TAKES, Wormhole, first};
use sim::trip::slit::SLIT;

/// A number of light years as it is read, its thousands apart.
pub fn years(v: f64) -> String {
    let all = format!("{v:.0}");
    let mut out = String::new();
    for (k, c) in all.chars().enumerate() {
        if k > 0 && (all.len() - k).is_multiple_of(3) {
            out.push(',');
        }
        out.push(c);
    }
    out
}
/// A moment, "6.2 s" or "6.2"; before the wormhole takes one, "-0.5 s".
fn moment(w: &str) -> Option<f64> {
    w.strip_suffix('s').unwrap_or(w).trim().parse().ok().filter(|t: &f64| t.is_finite())
}
/// One of these numbers' rows, and what it is asked to be: "Speed 30".
fn row(rows: impl IntoIterator<Item = &'static Row>, low: &str) -> Result<Option<(&'static Row, f64)>, String> {
    let named = rows.into_iter().filter_map(|r| Some((r, low.strip_prefix(&r.name.to_lowercase())?.trim().parse().ok()?))).next();
    match named {
        Some((r, v)) if !(r.ends[0]..=r.ends[1]).contains(&v) && !(v == 0.0 && r.none.is_some()) => Err(format!("{}: from {} to {}", r.name, r.said(r.ends[0]), r.said(r.ends[1]))),
        named => Ok(named),
    }
}
/// Figures one after the other, as many as asked for.
fn figures<const N: usize>(words: &str) -> Option<[f64; N]> {
    let all: Vec<f64> = words.split_whitespace().map(str::parse).collect::<Result<_, _>>().ok()?;
    all.try_into().ok()
}
/// A colour, "#beecf7".
fn colour(w: &str) -> Option<[u8; 3]> {
    let of = |k: usize| u8::from_str_radix(w.get(k..k + 2)?, 16).ok();
    let w = Some(w).filter(|w| w.len() == 6 && w.is_ascii());
    w.and_then(|_| Some([of(0)?, of(2)?, of(4)?]))
}
/// The same told.
pub fn hex([r, g, b]: [u8; 3]) -> String {
    format!("#{r:02x}{g:02x}{b:02x}")
}
/// Whether a word is of the water: how one is seen there, the lines, the place behind it; that told.
fn wet(water: &mut Water, low: &str) -> Result<bool, String> {
    if let Some((_, seen)) = SEEN.iter().find(|s| s.0.to_lowercase() == low) {
        water.seen = *seen;
    } else if let Some(at) = low.strip_prefix("the eye at ") {
        let at = figures::<3>(at).filter(|at| at.iter().zip(PUT).all(|(v, (_, [from, to]))| (from..=to).contains(v)));
        water.eye.at = at.ok_or("the eye at where? so far aside, high and before the water, m: \"the eye at 2.6 1.7 -0.5\"")?;
        water.seen = Seen::Put;
    } else if let Some(way) = low.strip_prefix("looking ") {
        let [right, up] = figures::<2>(way).ok_or("looking where? degrees to the right and up: \"looking -40 5\"")?;
        let [x, y] = water.way();
        water.turns([right - x, y - up].map(f64::to_radians));
    } else if let Some((r, v)) = row(INTO.1, low)? {
        water.lines = lines_with(&water.lines, r.at, v);
    } else if let Some((r, v)) = row(PLACE.1, low)? {
        water.look = place_with(&water.look, r.at, v);
    } else if let Some((k, c)) = low.split_once(" #").and_then(|(name, c)| Some((COLOURS.iter().position(|n| n.to_lowercase() == name)?, colour(c)?))) {
        water.look = colour_with(&water.look, k, c);
    } else {
        return Ok(false);
    }
    Ok(true)
}

/// When it is to be, of a trip not worked out yet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum When {
    Plays,
    At(f64),
    /// The eye goes in through the water; out of it.
    In,
    Out,
    Stars,
    Bands,
    White,
    Piece(f64, f64),
}
impl When {
    /// A moment by its words: "6.2 s", "the stars".
    pub fn of(low: &str) -> Option<When> {
        Some(match low {
            "into the water" => When::In,
            "out of the water" => When::Out,
            "the stars" => When::Stars,
            "the blue bands" => When::Bands,
            "all white" => When::White,
            _ => When::At(moment(low)?),
        })
    }
}

/// What an order's words ask: the trip and the water, all else as the game has it; when in it; how fast.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Told {
    trip: Asked,
    water: Water,
    when: When,
    pace: usize,
}
fn told(worlds: &[&str], (own, water): (Asked, Water), words: &[String]) -> Result<Told, String> {
    let (mut a, mut water, mut when, mut pace, mut named) = (own, water, When::Plays, 0, 0);
    for w in words {
        let low = w.trim().to_lowercase();
        if let Some(k) = worlds.iter().position(|n| n.to_lowercase() == low) {
            match named {
                0 => a.from = k,
                1 => a.to = k,
                _ => return Err(format!("\"{w}\" is a third world: a trip has two")),
            }
            named += 1;
        } else if let Some(t) = low.strip_prefix("takes ").and_then(moment) {
            a.takes = t.min(TAKES);
        } else if let Some((from, to)) = low.strip_prefix("from ").and_then(|r| r.split_once(" to ")) {
            let (Some(from), Some(to)) = (moment(from), moment(to)) else { return Err(format!("\"{w}\": from when to when? \"from 3 s to 5 s\"")) };
            when = When::Piece(from, to);
        } else if let Some(k) = PACES.iter().position(|p| p.0.to_lowercase() == low) {
            pace = k;
        } else if let Some(at) = When::of(&low) {
            when = at;
        } else if let Some((r, v)) = row(GROUPS.iter().flat_map(|g| g.1), &low)? {
            a.numbers = with(&a.numbers, r.at, v);
        } else if !wet(&mut water, &low)? {
            match &*low {
                "less motion" => a.calm = true,
                _ => {
                    return Err(format!(
                        "\"{w}\" is none of what the Wormhole Viewer's tab says: two canon worlds with a place in the galaxy, a moment (\"6.2 s\", \"-0.5 s\", \"into the water\", \"the stars\", \"the blue bands\", \"all white\", \
                         \"out of the water\"), \"from 3 s to 5 s\", \"takes 12 s\", a pace (\"Half as fast\"), \"less motion\", how one is seen at the water (\"from behind\", \"looking -40 5\", \
                         \"the eye at 2.6 1.7 -0.5\"), or one of its numbers (\"Speed 30\", \"its streaks #80ccea\")"
                    ));
                }
            }
        }
    }
    if a.from == a.to {
        return Err("from a world to itself: name two".into());
    }
    Ok(Told { trip: a, water, when, pace })
}

/// Nobody takes longer to come out, from all white on, s.
const OUT: f64 = 6.0;
/// The blue bands are whole so long after the last of the stars, s.
const WHOLE: f64 = 0.8;

impl Wormhole {
    /// Asked by an order's words, all else as the game has it: held at a moment told, else played from its start.
    pub fn ask(&mut self, words: &[String]) -> Result<(), String> {
        let names: Vec<&str> = self.worlds.iter().map(|w| w.0.name).collect();
        let Told { trip, water, when, pace } = told(&names, (first(&self.worlds, &self.game), Water::of(&self.game)), words)?;
        (self.asked, self.water) = (trip, water);
        self.clock = Clock { pace, ..Clock::default() };
        self.taken_to(when)?;
        // (Again once it is known how long going in and coming out take, seen so.)
        self.wanted = Some(when);
        Ok(())
    }
    /// Its clock taken there.
    pub(super) fn taken_to(&mut self, when: When) -> Result<(), String> {
        let (m, span, [into, out]) = (self.way().moments, self.span(), self.ways);
        match when {
            When::Plays => self.clock.at = span[0],
            When::At(t) if t > m.white + OUT => return Err(format!("that trip is over after {:.1} s", m.over)),
            When::At(t) => self.clock.goes(t, span),
            When::In => self.clock.goes(into.water - into.all, span),
            When::Out => self.clock.goes(m.white + out.water, span),
            When::Stars => self.clock.goes(m.stars.ok_or("no stars close in on that trip")?, span),
            When::Bands => {
                let pace = self.asked.numbers.slit_pace;
                let at = m.stars.map(|s| s + SLIT.ends / pace + WHOLE).filter(|t| *t < m.white);
                self.clock.goes(at.ok_or("no blue bands come on that trip")?, span);
            }
            When::White => self.clock.goes(m.white, span),
            When::Piece(a, b) => self.clock.loops(a, b, span),
        }
        Ok(())
    }
    /// What it shows, in words.
    pub fn said(&mut self) -> String {
        let ([from, to], a, c, stands) = (self.names(), self.asked, self.clock, self.stands());
        let (far, long, m) = {
            let w = self.way();
            (w.apart, w.long, w.moments)
        };
        let how = if !c.plays { "held".into() } else { format!("played {}", PACES[c.pace].0.to_lowercase()) };
        let mut out = format!("{from} to {to}: {} light years apart, {} by the way it takes\n{how}, at {:.2} s of {:.1}: {stands}", years(far), years(long), c.at, m.over);
        out += &format!(
            "\nthe eye in the tunnel at {:.1} s{}; its world there at {:.1} s; all white at {:.1} s",
            m.within,
            m.stars.map_or("; no stars".into(), |s| format!("; the stars at {s:.1} s")),
            m.there,
            m.white
        );
        if self.gate {
            let [into, back] = self.ways;
            out += &format!("\ninto the water at {:.2} s, taken at 0; out of it at {:.2} s, standing before it at {:.2} s", into.water - into.all, m.white + back.water, m.white + back.all);
        }
        if let Some(h) = self.to_hour.or(self.hour) {
            out += &format!("\nthe hour at that gate: {}", crate::editor::day::told(h));
        }
        if let Some(w) = self.stood {
            let far = |z: f64| format!("{:.2} m {}", z.abs(), if z < 0.0 { "past the water" } else { "before the water" });
            out += &format!("\none is {}, the eye {}, {:.2} m aside, {:.2} m high", far(w.body), far(w.eye.at[2]), w.eye.at[0], w.eye.at[1]);
        }
        let ((l, p), (own_l, own_p)) = ((lines_of(&self.water.lines), place_of(&self.water.look)), (lines_of(&self.game.lines), place_of(&self.game.look)));
        for (r, now, own) in INTO.1.iter().map(|r| (r, l[r.at], own_l[r.at])).chain(PLACE.1.iter().map(|r| (r, p[r.at], own_p[r.at]))).filter(|(_, now, own)| now != own) {
            out += &format!("\n{}: {}, the game's {}", r.name, r.said(now), r.said(own));
        }
        for (k, name) in COLOURS.iter().enumerate() {
            let [now, own] = [&self.water.look, &self.game.look].map(|l| colour_of(l, k));
            if now != own {
                out += &format!("\n{name}: {}, the game's {}", hex(now), hex(own));
            }
        }
        if let Some([from, to]) = c.piece {
            out += &format!("\nover and over from {from:.1} s to {to:.1} s");
        }
        if a.calm {
            out += "\nfor who asks for less motion";
        }
        let (now, own) = (a.numbers.values(), self.game.numbers.values());
        for r in GROUPS.iter().flat_map(|g| g.1).filter(|r| now[r.at] != own[r.at]) {
            out += &format!("\n{}: {}, the game's {}", r.name, r.said(now[r.at]), r.said(own[r.at]));
        }
        out
    }
}

#[cfg(test)]
mod tests {
    use sim::trip::WORMHOLE;

    use super::*;

    const WORLDS: [&str; 3] = ["Abydos", "Chulak", "Earth"];
    const OWN: Asked = Asked { from: 2, to: 1, takes: 8.0, calm: false, numbers: WORMHOLE };
    fn own() -> Water {
        Water::of(&desk::saved::WAY)
    }
    fn of(words: &[&str]) -> Result<Told, String> {
        told(&WORLDS, (OWN, own()), &words.iter().map(|w| w.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn a_trip_is_asked_by_the_words_of_its_tab() {
        assert_eq!(of(&[]), Ok(Told { trip: OWN, water: own(), when: When::Plays, pace: 0 }), "as the game has it");
        let Told { trip: a, when, pace, water } = of(&["chulak", "Abydos", "6.2 s", "takes 12 s", "less motion", "speed 30", "The first star 0", "A quarter"]).expect("its tab's own words");
        assert_eq!((a.from, a.to, a.takes, a.calm, when, pace), (1, 0, 12.0, true, When::At(6.2), 2));
        assert_eq!((a.numbers.speed, a.numbers.slit_at, a.numbers.least), (30.0, 0.0, WORMHOLE.least));
        assert_eq!(water, own());
        assert_eq!(of(&["from -0.5 s to 5"]).map(|t| t.when), Ok(When::Piece(-0.5, 5.0)));
        assert_eq!(["the stars", "Into the water", "-2 s", "The blue bands"].map(|w| of(&[w]).map(|t| t.when)), [Ok(When::Stars), Ok(When::In), Ok(When::At(-2.0)), Ok(When::Bands)]);
        let w = of(&["from behind", "looking -40 5", "all is lines at 2", "Its streaks #80CCEA", "over whoever is in it 0.5"]).expect("the water's").water;
        assert_eq!((w.seen, w.way().map(|v| v.round()), w.lines.all, colour_of(&w.look, 1), w.look.over_him), (Seen::Behind, [-40.0, 5.0], 2.0, [128, 204, 234], 0.5));
        let w = of(&["the eye at 2 1.7 -0.5", "looking 90 0"]).expect("an eye put there").water;
        assert_eq!((w.seen, w.eye.at, w.turned), (Seen::Put, [2.0, 1.7, -0.5], [0.0; 2]));
        assert!((w.way()[0] - 90.0).abs() < 1e-9);
        assert!(["Speed 400", "Vulcan", "from 3", "the eye at 2 1.7", "the eye at 2 1.7 90", "looking up", "its streaks #80cc", "all is lines at 9"].iter().all(|w| of(&[w]).is_err()));
        assert!(of(&["Earth", "Chulak", "Abydos"]).is_err() && of(&["Chulak"]).is_err(), "three worlds; one to itself");
    }
    #[test]
    fn light_years_are_read_by_thousands() {
        assert_eq!([999.6, 27_760.2, 12.0].map(years), ["1,000", "27,760", "12"]);
    }
}
