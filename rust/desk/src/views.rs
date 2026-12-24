//! Many pictures from one start (`--views=<file>`; docs/WORKFLOW.md, 5, the owner's rule, 2026-12-23: never the game opened again to look at its next
//! view): each view of a list seen in its turn, all of it there first, as `--shot` waits for its one. Each begins as if it were alone: its clock at the
//! moment the start was told, its gate dialled anew or not, its jumper there or not, so that a list's pictures are the same each time it is gone through
//! (the new light's 16 views: tools/today/light.mjs).
use base::jobs::Pool;
use draw::scene::Scene;
use sim::beat::Asked;
use world::moment::At;
use world::other_world::way_on_planet;
use world::worlds::Which;

use crate::bench;
use crate::card::Card;
use crate::dialled::Dialled;
use crate::flown::Flown;
use crate::resume::{Jumper, jumper_at, named};
use crate::told::which;
use crate::walking::EYES;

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
    /// `dialled=9000`: the first address of its gate's book dialled so long ago, ms, a key each 1.5 s.
    pub dialled: Option<f64>,
    /// `jumper=inside`, `jumper=31`: one in its pilot's seat there, its engine on, looking from it (0) or from outside it, so far off, m.
    pub jumper: Option<f64>,
    /// `trip=2.5`: so many seconds after one stepped into the open gate.
    pub trip: Option<f64>,
}

/// The views a list holds, one a line: `name latitude,longitude hour metres,left,down`, or `name gate hour metres,left,down` (`gate:2.5,14`: so far to its side
/// and before it, m), then what else is there (`With`). A line begun by # says nothing.
pub fn listed(text: &str) -> Result<Vec<View>, String> {
    let lines = text.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with('#'));
    lines.map(|l| view(l).ok_or_else(|| format!("not a view (name latitude,longitude hour metres,left,down): {l}"))).collect()
}
fn view(line: &str) -> Option<View> {
    let words: Vec<_> = line.split_whitespace().collect();
    let [name, on, hour, from, with @ ..] = &words[..] else { return None };
    let numbers = |v: &str| v.split(',').map(str::parse).collect::<Result<Vec<f64>, _>>().ok();
    let stone = from.contains(",stone,");
    let [high, left, down] = numbers(&from.replace(",stone,", ",0,"))?.try_into().ok()?;
    let by_gate = match *on {
        "gate" => Some([0.0; 2]),
        _ => on.strip_prefix("gate:").map(|at| numbers(at)?.try_into().ok()).unwrap_or(None),
    };
    let on = if by_gate.is_some() { None } else { Some(numbers(on)?.try_into().ok()?) };
    Some(View { name: (*name).into(), on, by_gate: by_gate.unwrap_or_default(), hour: hour.parse().ok()?, high, turned: [left, down], stone, with: with_of(with)? })
}
fn with_of(words: &[&str]) -> Option<With> {
    let mut w = With::default();
    for word in words {
        let (name, value) = word.split_once('=')?;
        match name {
            "world" => w.world = Some(which(value)?),
            "dialled" => w.dialled = Some(value.parse().ok()?),
            "jumper" => w.jumper = Some(if value == "inside" { 0.0 } else { value.parse().ok().filter(|far| *far > 0.0)? }),
            "trip" => w.trip = Some(value.parse().ok()?),
            _ => return None,
        }
    }
    Some(w)
}

/// A beat of play, s.
const BEAT: f64 = 1.0 / 60.0;
/// Beats the jumper is flown for as it is put there, its camera behind it by then; beats one may take to walk into the gate.
const FLOWN: usize = 240;
const WALKS_IN: usize = 600;

/// As if nothing had been seen yet: out of the jumper, none there; no trip; its gate as a start told `dialled` has it; no frame before.
fn anew(f: &mut Flown, scene: &mut Scene, with: &With) {
    f.unboard();
    (f.ship, f.shipped, f.seated, f.chased) = (None, None, false, None);
    scene.ship_begun();
    if f.walks {
        f.walk();
    }
    if f.trip.covers() {
        scene.trip_covers(false);
        f.trip = Default::default();
    }
    f.dialled = with.dialled;
    let seed = f.over.place().mapped.facts.which.seed;
    if let Some(g) = &mut f.gated {
        g.dialled = Some(Dialled::new(seed, with.dialled));
    }
    let edges = std::mem::take(scene.smoothing()).edges;
    scene.smoothing().edges = edges;
}
/// Another world opened in place, all of it in.
fn opened(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, to: Which) -> Result<(), String> {
    if !f.open(to, None, pool) {
        return Err(format!("{}: no such world, or no room for it", named(to)));
    }
    while f.loading().is_some() {
        f.frame(card, pool, scene, BEAT)?;
    }
    crate::open::whole(scene, pool)
}
/// One in the jumper's pilot's seat where the eye was put, flying level the way it looked, looking so far down; or outside it, `far` off.
fn boarded(f: &mut Flown, far: f64) {
    let (at, chart) = (f.at, f.over.under.chart);
    let [x, z] = chart.flat(at.up, f.over.radius());
    f.walk();
    let foot = [x, at.y, z];
    jumper_at(f, Jumper { up: at.up, chart, at: foot, q: sim::ship::round_up(at.yaw), on: true, flies: true }, true);
    if far > 0.0 {
        f.seen_from(far);
    }
    for _ in 0..FLOWN {
        f.step(&Asked { walks: true, head: [0.0, at.pitch], ..Asked::default() });
    }
}
/// Into the open gate on foot, and so long after, s, the world there held back.
fn ridden(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, s: f64) -> Result<(), String> {
    f.put_by_gate([0.4, 3.0], 0.0);
    (f.at.y, f.landing) = (EYES, Some(EYES));
    f.settled(card, pool, scene)?;
    f.trip.holds = true;
    let ahead = Asked { walks: true, foot: [0.0, -1.0], ..Asked::default() };
    for _ in 0..WALKS_IN {
        f.step(&ahead);
        f.frame(card, pool, scene, BEAT)?;
        if f.trip.going() {
            for _ in 0..(s / BEAT).round() as usize {
                f.frame(card, pool, scene, BEAT)?;
            }
            return Ok(());
        }
    }
    Err("one never got into the gate: is it open? (dialled=20000)".into())
}

/// Each seen: its picture written to `to`-name.rgba, the frame after it to `to`-name.next.rgba (the eye and the clock still, what differs is what
/// flickers); or, `time` frames asked for, what each pass takes the card, to `to`-name.json.
pub fn seen(card: &Card, pool: &Pool, f: &mut Flown, scene: &mut Scene, views: &[View], (to, time): (&str, Option<usize>)) -> Result<(), String> {
    let (home, now) = (f.over.place().mapped.facts.which, f.now());
    for v in views {
        let from = web_time::Instant::now();
        anew(f, scene, &v.with);
        let world = v.with.world.unwrap_or(home);
        if f.over.place().mapped.facts.which != world {
            opened(card, pool, f, scene, world)?;
            anew(f, scene, &v.with);
        }
        let place = f.over.place().clone();
        let up = v.on.map_or([0.0, 1.0, 0.0], |[latitude, longitude]| place.globe.from_map(way_on_planet(place.mapped.facts.seed, latitude, longitude)));
        // (From the gate each time: a chart is laid by the one before it, and with it which way a turn is counted from.)
        f.put_by_gate(v.by_gate, 0.0);
        f.over.follow(&mut f.at);
        (f.at.y, f.at.yaw, f.at.pitch) = (v.high, v.turned[0].to_radians(), v.turned[1].to_radians());
        if v.by_gate == [0.0; 2] {
            f.at = At { up, y: v.high, yaw: v.turned[0].to_radians(), pitch: v.turned[1].to_radians(), roll: 0.0 };
        }
        f.over.follow(&mut f.at);
        // (On the day it is at the start's moment, whatever was seen before.)
        f.put_at(rules::environment::time_at(&place.gate.env.day, v.hour, 0.0, now));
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
        if let Some(far) = v.with.jumper {
            boarded(f, far);
            f.settled(card, pool, scene)?;
        }
        if let Some(s) = v.with.trip {
            ridden(card, pool, f, scene, s)?;
        }
        let write = |end: &str, what: &[u8]| {
            let name = format!("{to}-{}{end}", v.name);
            std::fs::write(&name, what).map_err(|e| format!("{name}: {e}"))
        };
        if let Some(n) = time {
            let t = bench::timed(card, scene, n)?;
            write(".json", t.written().as_bytes())?;
            println!("{}: {}", v.name, t.told());
        } else {
            write(".rgba", &bench::picture(card, scene)?)?;
            write(".next.rgba", &bench::next(card, scene)?)?;
        }
        println!("{to}-{}: {:.1} m over its ground, {:.1} s", v.name, f.high(), from.elapsed().as_secs_f64());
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
        assert!(["gate 14 1.7,0,0 jumper=-3", "gate 14 1.7,0,0 dialed=3", "gate 14 1.7,0,0 trip", "gate:2 14 1.7,0,0"].iter().all(|l| listed(&format!("a {l}")).is_err()));
        assert!(listed("shelf 1.16,41.2 14 100000,0").is_err() && listed("shelf 1.16 14 1,0,90").is_err());
    }
}
