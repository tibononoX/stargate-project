//! Many pictures from one start (`--views=<file>`; docs/WORKFLOW.md, 5, the owner's rule, 2026-12-23: never the game opened again to look at its next
//! view): each view of a list seen in its turn, all of it there first, as `--shot` waits for its one. Where more stands in one than its place (`With`), or for all of
//! them with `--alike`, it begins as if it were alone: its world opened anew, its clock at the moment the start was told, its gate dialled or not, its jumper there
//! or not, so that its picture is the same whatever was seen before it (the new light's 16 views: tools/today/light.mjs).
use base::jobs::Pool;
use draw::scene::Scene;
use world::moment::At;
use world::other_world::way_on_planet;
use world::worlds::Which;

use crate::bench;
use crate::card::Card;
use crate::flown::Flown;
use crate::told::which;

mod alone;
#[cfg(feature = "driven")]
pub(crate) use alone::put_flown;
#[cfg(feature = "watch")]
pub(crate) use alone::slid;
use alone::{anew, boarded, by_its_sun, drawn, held, near_told, parked, ridden, stood};

/// A view: its name, where (latitude and longitude, degrees; none: by the gate), the hour its gate's clock shows, how high over its ground (m), turned
/// left and down (degrees); `stone` in the place of left: 2.5 m from the sunk stone near there whose soil shows best, looking at it (`lips.rs`).
#[derive(Clone, Debug, PartialEq)]
pub struct View {
    pub name: String,
    pub on: Option<[f64; 2]>,
    pub by_gate: [f64; 2],
    pub hour: f64,
    pub high: f64,
    pub turned: [f64; 2],
    pub stone: bool,
    pub with: With,
}
/// What there is in a view past its place and its hour: its line's words after them.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct With {
    /// `world=12`: another than the start's.
    pub world: Option<Which>,
    /// `on=foot`: one stands there, as the game is mostly played: its air, its near shadows and what it draws of the sky are others than in flight.
    pub foot: bool,
    /// `cave=45`: so far in the cave nearest to the place, m, his flashlight on, turned from the way in.
    pub cave: Option<f64>,
    /// `worlds=beside`: those near enough waited for, each drawn by its own land (`beside.rs`), the jumper parked by the gate.
    pub beside: bool,
    /// `dialled=9000`: the first address of its gate's book dialled so long ago, ms, a key each 1.5 s.
    pub dialled: Option<f64>,
    /// `fires=30`: so many fires' light laid before the gate (`Flown::camp`), with the new light.
    pub fires: usize,
    /// `jumper=inside`, `jumper=31`: one in its pilot's seat there, its engine on, looking from it (0) or from outside it, so far off, m.
    pub jumper: Option<f64>,
    /// `trip=2.5`: so many seconds after one stepped into the open gate.
    pub trip: Option<f64>,
    /// `near=3000`: out in space, so many of its sun's radii from that sun's middle, at that hour, looking up at it with -88.8 down.
    pub near: Option<f64>,
    /// `slides=1.4`: the eye carried to its right so fast, m/s (`slides=1.4:40`: and turned right so fast, degrees a second), for a second before its picture, no other time gone by: what is kept from frame to frame, seen on the move.
    pub slides: Option<[f64; 2]>,
}

/// The views a list holds, one a line: `name latitude,longitude hour metres,left,down`, or `name gate hour metres,left,down` (`gate:2.5,14`: so far to its side
/// and before it, m), then what else is there (`With`). A line begun by # says nothing.
pub fn listed(text: &str) -> Result<Vec<View>, String> {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| view(l).map_err(|e| format!("{l}: {e}"))).collect()
}
fn view(line: &str) -> Result<View, String> {
    let words: Vec<_> = line.split_whitespace().collect();
    let placed = |on: &str, hour: &str, from: &str| {
        let numbers = |v: &str| v.split(',').map(str::parse).collect::<Result<Vec<f64>, _>>().ok();
        let [high, left, down] = numbers(&from.replace(",stone,", ",0,"))?.try_into().ok()?;
        let by_gate = match on.strip_prefix("gate:") {
            Some(at) => Some(numbers(at)?.try_into().ok()?),
            None => (on == "gate").then_some([0.0; 2]),
        };
        let on = if by_gate.is_some() { None } else { Some(numbers(on)?.try_into().ok()?) };
        Some(View { name: String::new(), on, by_gate: by_gate.unwrap_or_default(), hour: hour.parse().ok()?, high, turned: [left, down], stone: from.contains(",stone,"), with: With::default() })
    };
    let wrong = "not a view (name latitude,longitude hour metres,left,down)";
    let [name, on, hour, from, with @ ..] = &words[..] else { return Err(wrong.into()) };
    Ok(View { name: (*name).into(), with: with_of(with)?, ..placed(on, hour, from).ok_or(wrong)? })
}
/// What may be told of a view after its first four words.
const WORDS: &str = "on=foot, cave=45 (m in), world=12, worlds=beside, dialled=9000 (ms), fires=30, jumper=inside or jumper=31 (m), trip=2.5 (s, a minute at the most), slides=1.4 or 1.4:40 (m/s, and degrees a second), near=12 (radii from its sun)";
fn with_of(words: &[&str]) -> Result<With, String> {
    let mut w = With::default();
    let number = |v: &str| v.parse::<f64>().ok().filter(|n| n.is_finite() && *n >= 0.0);
    for word in words {
        let (name, value) = word.split_once('=').unwrap_or_default();
        let known = match (name, value) {
            ("on", "foot") => {
                w.foot = true;
                true
            }
            ("cave", v) => {
                w.cave = number(v);
                w.cave.is_some()
            }
            ("worlds", "beside") => {
                w.beside = true;
                true
            }
            ("world", v) => {
                w.world = which(v);
                w.world.is_some()
            }
            ("dialled", v) => {
                w.dialled = number(v);
                w.dialled.is_some()
            }
            ("fires", v) => {
                w.fires = v.parse().unwrap_or(0);
                w.fires > 0
            }
            ("jumper", v) => {
                w.jumper = if v == "inside" { Some(0.0) } else { number(v).filter(|far| *far > 0.0) };
                w.jumper.is_some()
            }
            ("near", v) => {
                w.near = number(v).filter(|radii| *radii > 1.0);
                w.near.is_some()
            }
            ("slides", v) => {
                let (by, turns) = v.split_once(':').unwrap_or((v, "0"));
                w.slides = number(by).zip(number(turns)).map(|(b, t)| [b, t]);
                w.slides.is_some()
            }
            ("trip", v) => {
                w.trip = number(v).filter(|s| *s <= 60.0);
                w.trip.is_some()
            }
            _ => false,
        };
        if !known {
            return Err(format!("{word}: not one of {WORDS}"));
        }
    }
    if w.trip.is_some() && w.jumper.is_some() {
        return Err("a trip is gone into on foot: no jumper= with trip=".into());
    }
    Ok(w)
}

/// How a list is gone through: what its pictures' names begin with; so many frames of each timed in the place of its picture; each begun as if alone (`--alike`).
pub struct Asks<'a> {
    pub to: &'a str,
    pub time: Option<usize>,
    pub alike: bool,
    /// Each gone through with each version of the shaders in that folder (`tries`), in the place of its picture: its times, or `to`-name-version.rgba.
    pub tries: Option<&'a std::path::Path>,
}
/// Each seen: its picture written to `to`-name.rgba, and, `alike`, the frame after it to `to`-name.next.rgba (the eye and the clock still, what differs is what
/// flickers); or, `time` frames asked for, what each pass takes the card, to `to`-name.json.
pub fn seen(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, views: &[View], asks: &Asks) -> Result<(), String> {
    let (home, now, dialled, to) = (f.over.place().mapped.facts.which, f.now(), f.dialled, asks.to);
    let mut left = With::default();
    for v in views {
        let from = web_time::Instant::now();
        // (A view of its place alone, after one of its place alone: nothing to put back, and half the time.)
        let alone = asks.alike || v.with != With::default() || left != With::default();
        left = v.with.clone();
        if alone {
            anew(card, pool, f, scene, (v.with.world.unwrap_or(home), v.with.dialled.or(dialled), now))?;
            if v.with.beside {
                parked(card, pool, f, scene)?;
            }
        }
        let place = f.over.place().clone();
        let up = v.on.map_or([0.0, 1.0, 0.0], |[latitude, longitude]| place.globe.from_map(way_on_planet(place.mapped.facts.seed, latitude, longitude)));
        let [yaw, pitch] = v.turned.map(f64::to_radians);
        if v.by_gate == [0.0; 2] {
            f.at = At { up, y: v.high, yaw, pitch, roll: 0.0 };
        } else {
            f.put_by_gate(v.by_gate, 0.0);
            f.over.follow(&mut f.at);
            (f.at.y, f.at.yaw, f.at.pitch) = (v.high, yaw, pitch);
        }
        f.over.follow(&mut f.at);
        // (On the day it is at the start's moment, whatever was seen before.)
        f.put_at(rules::environment::time_at(&place.gate.env.day, v.hour, 0.0, now));
        crate::clocked::at_hour(&mut f.over, &mut f.when, Some(v.hour));
        // (Put at its height over its ground once that is read there, as a start by `--at` is; then again, by its finest squares.)
        for _ in 0..2 {
            f.landing = Some(v.high);
            f.settled(card, pool, scene)?;
        }
        if v.stone {
            let (chart, r) = (f.over.under.chart, f.over.radius());
            let eye = chart.flat(f.at.up, r);
            match f.forest.things().lips.best(eye) {
                Some(at) => {
                    let (x, z) = (at[0] - eye[0], at[1] - eye[1]);
                    let off = 2.5 / x.hypot(z).max(1e-6);
                    f.at = At::on_chart(&chart, [at[0] - x * off, at[1] - z * off], f.at.y, (-x).atan2(-z), f.at.pitch, r);
                    f.landing = Some(v.high);
                    f.settled(card, pool, scene)?;
                }
                None => println!("{}: no sunk stone near", v.name),
            }
        }
        if v.with.fires > 0 {
            f.camp(v.with.fires);
        }
        if v.with.foot || v.with.cave.is_some() {
            stood(f, (v.with.cave, v.turned))?;
            f.settled(card, pool, scene)?;
        }
        if let Some(far) = v.with.jumper {
            boarded(f, far);
            f.settled(card, pool, scene)?;
        }
        by_its_sun(card, pool, (f, scene), v.with.near)?;
        if v.with.beside {
            // (Told where they are now, by the jumper's own beat.)
            near_told(f);
        }
        if alone {
            held(card, pool, f, scene, asks.time.is_some())?;
        }
        if v.with.beside && f.laid_beside().next().is_none() {
            return Err(format!("{}: no world beside is in its view, near enough for its own land", v.name));
        }
        if let Some(s) = v.with.trip {
            ridden(card, pool, f, scene, s)?;
        }
        let write = |end: &str, what: &[u8]| {
            let name = format!("{to}-{}{end}", v.name);
            std::fs::write(&name, what).map_err(|e| format!("{name}: {e}"))
        };
        #[cfg(feature = "watch")]
        if let Some(folder) = asks.tries {
            println!("{}:", v.name);
            let shot = format!("{to}-{}", v.name);
            crate::tries::gone_through(card, pool, (f, scene), folder, (asks.time, asks.time.is_none().then_some(&shot), v.with.slides))?;
            continue;
        }
        if let Some(n) = asks.time {
            let t = bench::timed(card, scene, n)?;
            write(".json", t.written().as_bytes())?;
            println!("{}: {}", v.name, t.told());
        } else {
            // (Alone, as its last frame was drawn, the jumper and the worlds beside each in its own picture as in play; then one frame more, no time gone by.)
            write(".rgba", &if alone { bench::seen(card, scene) } else { bench::picture(card, scene) }?)?;
            if asks.alike {
                // (Of the trip, all of it on the move, the same one drawn again.)
                let next = if v.with.trip.is_none() && drawn(card, pool, f, scene, 0.0)? { bench::seen(card, scene) } else { bench::next(card, scene) };
                write(".next.rgba", &next?)?;
            }
        }
        println!("{to}-{}: {:.1} m over its ground, {:.1} s; {}", v.name, f.high(), from.elapsed().as_secs_f64(), f.over.land.told());
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_list_s_views_are_read_and_a_wrong_line_refused() {
        let views = listed("# the shelf\nshelf-100 1.16,41.2 14 100000,0,90\n\n river 5.0829,29.9374 15.5 1.7,-20,10 \nhome gate 14 30,0,90");
        let river = View { name: "river".into(), on: Some([5.0829, 29.9374]), hour: 15.5, high: 1.7, turned: [-20.0, 10.0], stone: false, by_gate: [0.0; 2], with: With::default() };
        assert!(views.is_ok_and(|v| v.len() == 3 && v[1] == river && v[0].high == 100_000.0 && v[2].on.is_none()));
        assert!(listed("by-a-stone gate 14 1.7,stone,30").is_ok_and(|v| v[0].stone && v[0].turned == [0.0, 30.0]));
        let more = listed("kawoosh gate:2.5,14 23 1.7,0,-6 dialled=13500\nspace 1,2 0 800000,0,5 world=12 jumper=31\ncabin 1,2 0 80,0,5 jumper=inside\nride gate 12 2,0,0 trip=2.5");
        let of = |k: usize| more.as_ref().ok().and_then(|m| m.get(k)).map(|v| (v.on.is_none(), v.by_gate, v.with.clone()));
        assert_eq!(of(0), Some((true, [2.5, 14.0], With { dialled: Some(13_500.0), ..With::default() })));
        assert_eq!(of(1), Some((false, [0.0; 2], With { world: Some(Which::gate(12)), jumper: Some(31.0), ..With::default() })));
        assert_eq!((of(2).and_then(|v| v.2.jumper), of(3).and_then(|v| v.2.trip)), (Some(0.0), Some(2.5)));
        assert!(listed("sun 0,0 12 0,0,-88.8 near=6").is_ok_and(|v| v[0].with.near == Some(6.0)) && listed("sun 0,0 12 0,0,-88.8 near=1").is_err());
        assert!(listed("hall 1,2 12 1.7,40,0 cave=45").is_ok_and(|v| v[0].with == With { cave: Some(45.0), ..With::default() }));
        let near = listed("wood 1,2 12 1.7,0,0 on=foot\nmoon 1,2 12 9e7,0,-5 worlds=beside");
        assert!(near.is_ok_and(|v| v[0].with == With { foot: true, ..With::default() } && v[1].with == With { beside: true, ..With::default() }));
        for wrong in ["on=hands", "jumper=-3", "dialed=3", "dialled=-5", "trip", "trip=inf", "worlds=2", "world=there", "cave=in"] {
            assert!(listed(&format!("a gate 14 1.7,0,0 {wrong}")).is_err_and(|e| e.contains(&format!("{wrong}: not one of on=foot"))), "{wrong}");
        }
        assert!(listed("a gate:2 14 1.7,0,0").is_err() && listed("a gate 14 1.7,0,0 jumper=inside trip=2").is_err());
        assert!(listed("shelf 1.16,41.2 14 100000,0").is_err() && listed("shelf 1.16 14 1,0,90").is_err());
    }

    #[test]
    fn the_new_lights_views_are_read_whole() {
        let views = listed(include_str!("../../tools/today/light.views"));
        assert!(views.is_ok_and(|v| v.len() >= 16 && v.iter().any(|v| v.with.beside) && v.iter().any(|v| v.with.trip.is_some())));
    }
}
