//! One line, one picture (docs/ascended-editor-plan/13-driving-better.md, DG6): `look a.png "20 76.8N 23.4E" 30 m north down 16 at 13`, the place, how
//! high, which way, the hour; gone to, waited for, taken. Several at once make a sheet: by hours, by how far, all round; `film`, a picture every so often.
use std::path::PathBuf;

use world::other_world::Which;

use crate::commands::words::Words;

/// Where the eye is put: on a world (none named: the one it is on), at a latitude and a longitude; or by a thing that stands there, by its name.
#[derive(Clone, Debug, PartialEq)]
pub enum Where {
    On(Option<Which>, [f64; 2]),
    By(String),
    /// The same on another world than one is on: found there (`finds`).
    In(Which, String),
}
/// Which side of a thing, by its own front.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Side {
    Front,
    Behind,
    Left,
    Right,
}
/// An eye put somewhere: what is not said is as it was, or by itself (`Over::looks`).
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Eye {
    pub place: Option<Where>,
    /// Over the ground, m.
    pub high: Option<f64>,
    /// From a thing, m, and on which side of it; so many degrees more round it.
    pub far: Option<f64>,
    pub side: Option<Side>,
    pub round: f64,
    /// Degrees by the compass, and up.
    pub way: Option<f64>,
    pub up: Option<f64>,
    pub hour: Option<f64>,
    /// Its weather as it is; else held clear, so that no two pictures differ by a cloud.
    pub weather: bool,
    /// Filmed: what moves by itself goes on.
    pub moves: bool,
    /// Its own spot told, to be pasted (`find`).
    pub told: bool,
}
impl Eye {
    pub fn which(&self) -> Option<Which> {
        match &self.place {
            Some(Where::On(which, _)) => *which,
            Some(Where::In(which, _)) => Some(*which),
            _ => None,
        }
    }
    /// Its latitude and longitude, if it is a place said so.
    pub fn on(&self) -> Option<[f64; 2]> {
        if let Some(Where::On(_, on)) = &self.place { Some(*on) } else { None }
    }
}
/// A look: into which file, the view alone or the whole window; each of its eyes, by a name of its own if they are several; so many pictures, so many s apart.
#[derive(Clone, Debug, PartialEq)]
pub struct Look {
    pub to: PathBuf,
    pub view: bool,
    pub eyes: Vec<(String, Eye)>,
    pub film: Option<(u32, f64)>,
}
/// So many pictures of one look at the most.
const MOST: usize = 24;

const WAYS: [(&str, &str); 8] =
    [("north", "n"), ("north-east", "ne"), ("east", "e"), ("south-east", "se"), ("south", "s"), ("south-west", "sw"), ("west", "w"), ("north-west", "nw")];

/// A place in words: "20 76.806N 23.375E", its world first or none; 30m after it. None: it is a thing's name.
fn on(text: &str) -> Option<(Where, Option<f64>)> {
    let (mut which, mut at, mut high) = (None, [None; 2], None);
    for (k, w) in text.split_whitespace().enumerate() {
        let low = w.to_lowercase();
        let ends = |c: char| low.strip_suffix(c).and_then(|v| v.parse::<f64>().ok());
        if let Some(v) = ends('n').or(ends('s').map(|v| -v)) {
            at[0] = Some(v);
        } else if let Some(v) = ends('e').or(ends('w').map(|v| -v)) {
            at[1] = Some(v);
        } else if let (0, Some(w)) = (k, crate::spot::which(&low)) {
            which = Some(w);
        } else {
            high = Some(ends('m')?);
        }
    }
    Some((Where::On(which, [at[0]?, at[1]?]), high))
}

/// A name of what is there; its world's number first: of what is found on that one ("20 a lake").
fn named(text: &str) -> Where {
    let world = text.split_once(' ').filter(|(w, rest)| w.parse::<u32>().is_ok() && !rest.trim().is_empty());
    match world.and_then(|(w, rest)| Some((crate::spot::which(w)?, rest))) {
        Some((which, rest)) => Where::In(which, rest.trim().into()),
        None => Where::By(text.into()),
    }
}
/// The words after `find`: what, in quotes or not, and how it is to be.
pub(super) fn find(words: Vec<String>) -> Result<Look, String> {
    let place = named(&words.join(" "));
    if let Where::By(name) | Where::In(_, name) = &place {
        super::finds::Sought::read(name)?;
    }
    Ok(Look { to: PathBuf::new(), view: false, eyes: vec![(String::new(), Eye { place: Some(place), told: true, ..Eye::default() })], film: None })
}
/// What is looked at from several places, or at several times.
enum Several {
    Hours(Vec<f64>),
    Fars(Vec<f64>),
    Round(u32),
}

/// The words after `look` or `film`.
pub(super) fn read(w: &mut Words, film: bool) -> Result<Look, String> {
    let to: PathBuf = w.text("into which file")?.into();
    let (mut eye, mut view, mut several, mut every) = (Eye::default(), false, Vec::new(), None);
    let many = if film { Some(w.needed("how many pictures")?.clamp(1.0, MOST as f64) as u32) } else { None };
    while let Some((word, quoted)) = w.next() {
        let way = WAYS.iter().position(|k| k.0 == word || k.1 == word);
        match &*word {
            _ if quoted => match on(&word) {
                Some((place, high)) => (eye.place, eye.high) = (Some(place), high.or(eye.high)),
                // (A whole spot, as the developer's panel tells one: its place, its look.)
                None => match crate::spot::Spot::read(&word) {
                    Ok(s) => eye = Eye { place: Some(Where::On(Some(s.which), s.on)), high: Some(s.high), way: Some(s.facing), up: Some(s.up), ..eye },
                    Err(_) => eye.place = Some(named(&word)),
                },
            },
            "view" => view = true,
            "weather" => eye.weather = true,
            "clear" => eye.weather = false,
            "at" => eye.hour = Some(w.needed("at which hour")?),
            "way" | "facing" => eye.way = Some(w.needed("which way, degrees from the north")?),
            "high" => {
                eye.high = Some(w.needed("how high, m")?);
                w.word("m");
            }
            "down" => eye.up = Some(-w.number().unwrap_or(10.0)),
            "up" => eye.up = Some(w.number().unwrap_or(10.0)),
            "every" => every = Some(w.needed("every how many seconds")?),
            "hours" => several.push(Several::Hours(some(w, "which hours")?)),
            "round" => several.push(Several::Round(w.needed("how many, all round")?.clamp(1.0, MOST as f64) as u32)),
            "from" => {
                let fars = some(w, "from how far, m")?;
                w.word("m");
                match fars[..] {
                    [one] => eye.far = Some(one),
                    _ => several.push(Several::Fars(fars)),
                }
            }
            "left" | "right" | "behind" | "front" => {
                eye.side = Some(match &*word {
                    "left" => Side::Left,
                    "right" => Side::Right,
                    "behind" => Side::Behind,
                    _ => Side::Front,
                });
            }
            _ if way.is_some() => eye.way = way.map(|k| 45.0 * k as f64),
            _ => {
                if let Some(at) = crate::commands::words::pair(&word) {
                    eye.place = Some(Where::On(None, at));
                } else if let Ok(v) = word.trim_end_matches('m').parse::<f64>() {
                    // (30 m, or 30m: how high.)
                    if !word.ends_with('m') && !w.word("m") {
                        return Err(format!("{word} what? ({word} m high, at {word}, way {word})"));
                    }
                    eye.high = Some(v);
                } else {
                    return Err(format!("\"{word}\"? (\"a place\" 30 m, north, down 10, at 13, from 20 m left, hours 6 13 19, round 4)"));
                }
            }
        }
    }
    eye.moves = film;
    let by = matches!(eye.place, Some(Where::By(_) | Where::In(..)));
    // (A place on the land has no side: from how far is how high.)
    if !by && eye.far.is_some() {
        eye.high = eye.far.take();
    }
    if !by && eye.side.is_some() {
        return Err("on which side of what? (\"the jumper\" from 20 m left)".into());
    }
    let eyes = each_of(several, eye, by);
    if eyes.len() > MOST || film && eyes.len() > 1 {
        return Err(if film { "one place, for a film".into() } else { format!("{} pictures, {MOST} at the most", eyes.len()) });
    }
    let eyes = eyes.into_iter().enumerate().map(|(k, (name, eye))| (format!("{} {}", k + 1, name.join(" ")), eye)).collect();
    Ok(Look { to, view, eyes, film: many.map(|n| (n, every.unwrap_or(0.5))) })
}
/// An eye seen from each of these, or at each: with its name. `by`: it looks at a thing.
fn each_of(several: Vec<Several>, eye: Eye, by: bool) -> Vec<(Vec<String>, Eye)> {
    let mut eyes = vec![(Vec::<String>::new(), eye)];
    for s in several {
        let each: Vec<(String, Box<dyn Fn(&mut Eye)>)> = match s {
            Several::Hours(all) => all.into_iter().map(|h| (format!("{h} h"), Box::new(move |e: &mut Eye| e.hour = Some(h)) as Box<dyn Fn(&mut Eye)>)).collect(),
            Several::Fars(all) => {
                let far = move |v: f64| move |e: &mut Eye| if by { e.far = Some(v) } else { e.high = Some(v) };
                all.into_iter().map(|v| (format!("{v} m"), Box::new(far(v)) as Box<dyn Fn(&mut Eye)>)).collect()
            }
            Several::Round(n) => {
                let turn = move |k: u32| 360.0 / f64::from(n) * f64::from(k);
                let one = move |k: u32| {
                    move |e: &mut Eye| {
                        if by { e.round = turn(k) } else { e.way = Some(e.way.unwrap_or(0.0) + turn(k)) }
                    }
                };
                (0..n).map(|k| (format!("{:.0} round", turn(k)), Box::new(one(k)) as Box<dyn Fn(&mut Eye)>)).collect()
            }
        };
        eyes = eyes
            .into_iter()
            .flat_map(|(name, eye)| {
                each.iter().map(move |(more, does)| {
                    let (mut name, mut eye) = (name.clone(), eye.clone());
                    name.push(more.clone());
                    does(&mut eye);
                    (name, eye)
                }).collect::<Vec<_>>()
            })
            .collect();
    }
    eyes
}
fn some(w: &mut Words, what: &str) -> Result<Vec<f64>, String> {
    let mut all = vec![w.needed(what)?];
    all.extend(std::iter::from_fn(|| w.number()));
    Ok(all)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::driven::Order;

    fn look(line: &str) -> Look {
        match crate::driven::orders::read(line) {
            Ok(Some(Order::Look(l))) => *l,
            o => panic!("{line}: {o:?}"),
        }
    }

    #[test]
    fn a_look_is_read_in_any_order_of_its_words() {
        let l = look("look k1.png \"20 76.806N 23.375W\" 30 m north-east down 16 at 13 view");
        let eye = Eye { place: Some(Where::On(Some(Which::gate(20)), [76.806, -23.375])), high: Some(30.0), way: Some(45.0), up: Some(-16.0), hour: Some(13.0), ..Eye::default() };
        assert_eq!(l, Look { to: "k1.png".into(), view: true, eyes: vec![("1 ".into(), eye.clone())], film: None });
        assert_eq!(look("look k1.png at 13 view down 16 ne \"20 76.806N 23.375W 30m\"").eyes[0].1, eye);
        assert_eq!(look("look k1.png 5,6.5 from 40 m").eyes[0].1, Eye { place: Some(Where::On(None, [5.0, 6.5])), high: Some(40.0), ..Eye::default() });
        let by = look("look a.png \"the jumper\" from 20 m left").eyes.remove(0).1;
        assert_eq!(by, Eye { place: Some(Where::By("the jumper".into())), far: Some(20.0), side: Some(Side::Left), ..Eye::default() });
        for (line, why) in [("look", "which file"), ("look a.png 30", "30 what"), ("look a.png sideways", "sideways"), ("look a.png left", "side of what"), ("look a.png round 5 hours 1 2 3 4 5", "at the most"), ("film a.png", "how many")] {
            let e = crate::driven::orders::read(line).expect_err(line);
            assert!(e.contains(why), "{line}: {e}");
        }
    }

    /// A place by what it is: here, or on a world named first; for a look and for `find` alone.
    #[test]
    fn a_place_is_asked_for_by_what_it_is() {
        assert_eq!(look("look a.png \"a lake 2\" at 13").eyes[0].1.place, Some(Where::By("a lake 2".into())));
        let on = look("look a.png \"20 a river 5 m wide\" from 30 m").eyes.remove(0).1;
        assert_eq!((on.which(), on.place, on.far), (Some(Which::gate(20)), Some(Where::In(Which::gate(20), "a river 5 m wide".into())), Some(30.0)));
        let Ok(Some(Order::Find(l))) = crate::driven::orders::read("find \"a river\" 5 m wide") else { panic!("no find") };
        assert_eq!((l.eyes[0].1.place.clone(), l.eyes[0].1.told), (Some(Where::By("a river 5 m wide".into())), true));
        for (line, why) in [("find", "what?"), ("find \"a river\" very wide", "very"), ("what is it", "what is")] {
            let e = crate::driven::orders::read(line).expect_err(line);
            assert!(e.contains(why), "{line}: {e}");
        }
    }

    #[test]
    fn several_at_once_are_a_picture_each_by_what_differs() {
        let l = look("look a.png 5,6 hours 6 13 round 2");
        let of: Vec<_> = l.eyes.iter().map(|(n, e)| (n.as_str(), e.hour, e.way)).collect();
        assert_eq!(of, [("1 6 h 0 round", Some(6.0), Some(0.0)), ("2 6 h 180 round", Some(6.0), Some(180.0)), ("3 13 h 0 round", Some(13.0), Some(0.0)), ("4 13 h 180 round", Some(13.0), Some(180.0))]);
        assert_eq!(look("look a.png \"the gate\" from 5 20 100 m").eyes.iter().map(|e| e.1.far).collect::<Vec<_>>(), [Some(5.0), Some(20.0), Some(100.0)]);
        assert_eq!(look("look a.png \"the gate\" round 3").eyes[1].1.round, 120.0);
        assert_eq!(look("film a.png 8 every 0.25 \"the gate\"").film, Some((8, 0.25)));
    }
}
