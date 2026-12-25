//! What an order asks the Wormhole Viewer to show (`desk::driven` `Order::Wormhole`), by the words of its tab; and what it shows now, in words.
use super::clock::{Clock, PACES};
use super::numbers::{GROUPS, Row, with};
use super::{Asked, TAKES, Wormhole, first};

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
/// A moment, "6.2 s" or "6.2".
fn moment(w: &str) -> Option<f64> {
    w.strip_suffix('s').unwrap_or(w).trim().parse().ok().filter(|t: &f64| t.is_finite() && *t >= 0.0)
}
/// One of its numbers' rows, and what it is asked to be: "Speed 30".
fn row(low: &str) -> Option<(&'static Row, f64)> {
    let all = GROUPS.iter().flat_map(|g| g.1);
    all.filter_map(|r| Some((r, low.strip_prefix(&r.name.to_lowercase())?.trim().parse().ok()?))).next()
}

/// When it is to be, of a trip not worked out yet.
#[derive(Clone, Copy, Debug, PartialEq)]
enum When {
    Plays,
    At(f64),
    Stars,
    White,
    Piece(f64, f64),
}

/// The trip those words ask, all else as the game has it; when in it; how fast.
fn told(worlds: &[&str], own: Asked, words: &[String]) -> Result<(Asked, When, usize), String> {
    let (mut a, mut when, mut pace, mut named) = (own, When::Plays, 0, 0);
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
        } else if let Some(t) = moment(&low) {
            when = When::At(t);
        } else if let Some((r, v)) = row(&low) {
            if !(r.ends[0]..=r.ends[1]).contains(&v) && !(v == 0.0 && r.none.is_some()) {
                return Err(format!("{}: from {} to {}", r.name, r.said(r.ends[0]), r.said(r.ends[1])));
            }
            a.numbers = with(&a.numbers, r.at, v);
        } else {
            match &*low {
                "less motion" => a.calm = true,
                "the stars" => when = When::Stars,
                "all white" => when = When::White,
                _ => {
                    return Err(format!(
                        "\"{w}\" is none of what the Wormhole Viewer's tab says: two canon worlds with a place in the galaxy, a moment (\"6.2 s\", \"the stars\", \"all white\"), \"from 3 s to 5 s\", \
                         \"takes 12 s\", a pace (\"Half as fast\"), \"less motion\", or one of its numbers (\"Speed 30\")"
                    ));
                }
            }
        }
    }
    if a.from == a.to {
        return Err("from a world to itself: name two".into());
    }
    Ok((a, when, pace))
}

impl Wormhole {
    /// Asked by an order's words, all else as the game has it: held at a moment told, else played from its start.
    pub fn ask(&mut self, words: &[String]) -> Result<(), String> {
        let names: Vec<&str> = self.worlds.iter().map(|w| w.0.name).collect();
        let (asked, when, pace) = told(&names, first(&self.worlds), words)?;
        self.asked = asked;
        self.clock = Clock { pace, ..Clock::default() };
        let m = self.way().moments;
        match when {
            When::Plays => {}
            When::At(t) if t > m.span() => return Err(format!("that trip is over after {:.1} s", m.over)),
            When::At(t) => self.clock.goes(t, m.span()),
            When::Stars => self.clock.goes(m.stars.ok_or("no stars close in on that trip")?, m.span()),
            When::White => self.clock.goes(m.white, m.span()),
            When::Piece(a, b) => self.clock.loops(a, b, m.span()),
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
        if let Some([from, to]) = c.piece {
            out += &format!("\nover and over from {from:.1} s to {to:.1} s");
        }
        if a.calm {
            out += "\nfor who asks for less motion";
        }
        let (now, own) = (a.numbers.values(), sim::trip::WORMHOLE.values());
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
    fn of(words: &[&str]) -> Result<(Asked, When, usize), String> {
        told(&WORLDS, OWN, &words.iter().map(|w| w.to_string()).collect::<Vec<_>>())
    }

    #[test]
    fn a_trip_is_asked_by_the_words_of_its_tab() {
        assert_eq!(of(&[]), Ok((OWN, When::Plays, 0)), "as the game has it");
        let (a, when, pace) = of(&["chulak", "Abydos", "6.2 s", "takes 12 s", "less motion", "speed 30", "The first star 0", "A quarter"]).expect("its tab's own words");
        assert_eq!((a.from, a.to, a.takes, a.calm, when, pace), (1, 0, 12.0, true, When::At(6.2), 2));
        assert_eq!((a.numbers.speed, a.numbers.slit_at, a.numbers.least), (30.0, 0.0, WORMHOLE.least));
        assert_eq!(of(&["from 3 s to 5"]).map(|t| t.1), Ok(When::Piece(3.0, 5.0)));
        assert_eq!(of(&["the stars"]).map(|t| t.1), Ok(When::Stars));
        assert!(["Speed 400", "Vulcan", "from 3", "-2 s"].iter().all(|w| of(&[w]).is_err()));
        assert!(of(&["Earth", "Chulak", "Abydos"]).is_err() && of(&["Chulak"]).is_err(), "three worlds; one to itself");
    }
    #[test]
    fn light_years_are_read_by_thousands() {
        assert_eq!([999.6, 27_760.2, 12.0].map(years), ["1,000", "27,760", "12"]);
    }
}
