//! The DHD used by hand against today's (`dhdUse.jsonl`, `tools/today/answers/dhdUse.ts`): its numbers, the address book's every case and its
//! hints'; its key over forty beats, 400 times over; the way seen at a point, a place on the view, the eye between two, at 600 eyes by seeded
//! chance; the eye over the dial and the address book's place for 120 DHDs and views; and which part of it is at a point of the view, 151 points
//! of each of 90 views of three DHDs. What is answered yes, no or by a part's name: as today's, all. Numbers: to the bit where no sine, cosine or
//! arc is taken, within 1e-12 elsewhere (of the number, or so much where it is small). Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::collections::BTreeMap;

use forms::dhd::layout::{DhdKey, dhd_glyphs, dhd_keys};
use forms::dhd::place::DhdPlace;
use rules::gate::GateEvent;
use sim::dhd_use::view::{DIAL_FAR, DIAL_ROUND, DIAL_TAKES, DIAL_TALL, DIAL_UNDER, DIAL_UP, Over};
use sim::dhd_use::{
    Book, Does, Eye, HOLD, How, Key, Near, STICKS_SHARE, STICKS_TAKES, Size, Spot, UNUSED, Use, Using, What, aside_of, between, book_after, book_aside, book_beside, dhd_hint,
    follows, in_the_way, opens_book, over_dial, part_at, pressed, seen_at, used, way_at,
};
use today::Value;

fn nums(v: &Value) -> Vec<f64> {
    match v {
        Value::Number(n) => vec![n.as_f64().unwrap()],
        Value::Bool(b) => vec![f64::from(u8::from(*b))],
        Value::String(s) if s == "-0" => vec![-0.0],
        Value::Array(a) => a.iter().flat_map(nums).collect(),
        Value::Object(o) => o.values().flat_map(nums).collect(),
        Value::Null => vec![],
        other => panic!("no number: {other}"),
    }
}
fn real(v: &Value) -> f64 {
    nums(v)[0]
}
fn answers() -> Option<Vec<Value>> {
    let all = today::lines("dhdUse.jsonl");
    if all.is_none() {
        println!("today's answers are not at hand: nothing held");
    }
    all
}
fn of<'a>(all: &'a [Value], f: &'a str) -> impl Iterator<Item = &'a Value> {
    all.iter().filter(move |l| l["f"] == f)
}

const NEAR: f64 = 1e-12;
/// What was held to today's: of each rule the worst (of the number, or as it is where it is under 1), how many numbers, how many not to the bit.
#[derive(Default)]
struct Held {
    worst: BTreeMap<String, (f64, usize, usize)>,
    wrong: Vec<String>,
}
impl Held {
    fn hold(&mut self, rule: &str, theirs: &[f64], ours: &[f64], at: &dyn Fn() -> String) {
        let one = |(a, b): (&f64, &f64)| if a.to_bits() == b.to_bits() { 0.0 } else { f64::max((a - b).abs() / a.abs().max(1.0), f64::MIN_POSITIVE) };
        let offs: Vec<f64> = theirs.iter().zip(ours).map(one).collect();
        let off = if theirs.len() == ours.len() { offs.iter().copied().fold(0.0, f64::max) } else { f64::INFINITY };
        let worst = self.worst.entry(rule.to_string()).or_default();
        *worst = (worst.0.max(off), worst.1 + theirs.len(), worst.2 + offs.iter().filter(|o| **o > 0.0).count());
        if !(off <= NEAR) && self.wrong.len() < 8 {
            self.wrong.push(format!("{rule}, {}: {off:e} off\n   today {theirs:?}\n   ours  {ours:?}", at()));
        }
    }
    fn told(&self, what: &str) {
        let (mut bit, mut near) = (Vec::new(), Vec::new());
        for (rule, (off, count, differ)) in &self.worst {
            if *off == 0.0 { bit.push(format!("{rule} ({count})")) } else { near.push(format!("{rule} {off:.1e} ({differ} of {count})")) }
        }
        println!(
            "{what}:\n   to the bit: {}\n   off at the most (how many are, of how many): {}",
            bit.join(", "),
            if near.is_empty() { "none".to_string() } else { near.join(", ") }
        );
        assert!(self.wrong.is_empty(), "{}", self.wrong.join("\n"));
    }
}

fn eye_of(v: &Value) -> Eye {
    let n = |name: &str| v[name].as_f64().unwrap();
    Eye { x: n("x"), y: n("y"), z: n("z"), pitch: n("pitch"), yaw: n("yaw"), level: n("level"), roll: v["roll"].as_f64().unwrap_or(0.0) }
}
fn eye_flat(e: &Eye) -> [f64; 7] {
    [e.x, e.y, e.z, e.pitch, e.yaw, e.level, e.roll]
}
fn size_of(v: &Value) -> Size {
    Size { w: real(&v["w"]), h: real(&v["h"]) }
}
fn place_of(v: &Value) -> DhdPlace {
    DhdPlace { x: real(&v["x"]), y: v["y"].as_f64().unwrap_or(0.0), z: real(&v["z"]), turn: v["turn"].as_f64().unwrap_or(0.0) }
}
fn part_of(v: &Value) -> Option<Spot> {
    match v {
        Value::Null => None,
        Value::String(_) => Some(Spot::Dome),
        k => Some(Spot::Key(k.as_u64().unwrap() as usize)),
    }
}
fn use_of(u: &Use) -> Value {
    let using = match u.using {
        Using::No => "no",
        Using::Held => "held",
        Using::Dial => "dial",
    };
    serde_json::json!({ "using": using, "since": u.since, "there": u.there, "taps": u.taps })
}
fn book_of(v: &Value) -> Book {
    match v.as_str().unwrap() {
        "shut" => Book::Shut,
        "key" => Book::Key,
        "dial" => Book::Dial,
        _ => Book::Dhd,
    }
}

#[test]
fn its_numbers_its_book_and_its_hints() {
    let Some(all) = answers() else { return };
    let c = &all[0];
    assert_eq!(c["f"], "constants");
    assert_eq!((nums(&c["hold"]), nums(&c["sticks"])), (vec![HOLD], vec![STICKS_SHARE, STICKS_TAKES]));
    assert_eq!(nums(&c["dial"]), [DIAL_UP, DIAL_FAR, DIAL_ROUND, DIAL_TALL, DIAL_UNDER, DIAL_TAKES]);
    assert_eq!(c["unused"], use_of(&UNUSED));
    let books = c["books"].as_array().unwrap();
    for b in books {
        let what = match b[1].as_str().unwrap() {
            "key" => Does::Key,
            "over" => Does::Over,
            "left" => Does::Left,
            "dhd" => Does::Dhd,
            _ => Does::Away,
        };
        assert_eq!(book_after(book_of(&b[0]), what), book_of(&b[2]), "{b}");
    }
    let hints = c["hints"].as_array().unwrap();
    for h in hints {
        let ours = dhd_hint(h["eyes"] == true, h["idle"] == true, part_of(&h["aimed"]));
        let what = match ours.what {
            What::UseDhd => "to use the DHD",
            What::AddressBook => "for the address book",
            What::RedButton => "to press the red button",
            What::Symbol => "to press the symbol",
            What::Mouse => "for the mouse",
        };
        assert_eq!((h["n"].as_u64(), h["how"].as_str().unwrap(), h["what"].as_str().unwrap()), (Some(1), if ours.how == How::Press { "Press" } else { "Hold" }, what), "{h}");
    }
    println!("its numbers: today's, all; the address book's {} cases and its hints' {}: as today's", books.len(), hints.len());
}

#[test]
fn its_key_as_today() {
    let Some(all) = answers() else { return };
    let (mut beats, mut ways) = (0, BTreeMap::<&str, usize>::new());
    for line in of(&all, "used") {
        let (mut u, eyes) = (UNUSED, line["eyes"] == true);
        for b in line["beats"].as_array().unwrap() {
            let near = match b["near"].as_str() {
                Some("reach") => Some(Near::Reach),
                Some(_) => Some(Near::Beside),
                None => None,
            };
            u = used(u, real(&b["now"]), Key { pressed: b["pressed"] == true, down: b["down"] == true }, near, eyes);
            assert_eq!(use_of(&u), b["u"], "the {}th: {b}", line["n"]);
            let opens = opens_book(u, part_of(&b["part"]), b["idle"] == true, b["reached"] == true);
            assert_eq!((opens, follows(u, b["menu"] == true)), (b["opens"] == true, b["follows"] == true), "{b}");
            beats += 1;
            *ways.entry(b["u"]["using"].as_str().unwrap()).or_default() += 1;
            *ways.entry("tapped").or_default() += usize::from(u.taps);
            *ways.entry("the book opened").or_default() += usize::from(opens);
        }
    }
    println!("its key over {beats} beats, as today's: {ways:?}");
}

#[test]
fn what_is_seen_as_today() {
    let Some(all) = answers() else { return };
    let mut held = Held::default();
    for line in of(&all, "seen") {
        let (a, b, focal, size) = (eye_of(&line["a"]), eye_of(&line["b"]), real(&line["focal"]), size_of(&line["size"]));
        let (x, y, k, place): (f64, f64, f64, [f64; 3]) = (real(&line["x"]), real(&line["y"]), real(&line["k"]), serde_json::from_value(line["at"].clone()).unwrap());
        let at = || format!("the {}th", line["n"]);
        let way = way_at(&a, focal, size, x, y);
        held.hold("way_at", &nums(&line["wayAt"]), &way, &at);
        held.hold("seen_at", &nums(&line["seenAt"]), &seen_at(&a, focal, size, place), &at);
        held.hold("aside_of", &nums(&line["asideOf"]), &aside_of(b.yaw, b.pitch, way), &at);
        held.hold("aside_of", &nums(&line["asideFar"]), &aside_of(a.yaw, a.pitch, place), &at);
        let ours = between(&a, &b, k);
        // (Today's tells them by name, in another order.)
        let theirs = eye_of(&line["between"]);
        held.hold("between", &eye_flat(&theirs), &eye_flat(&ours), &at);
        if !line["bare"].is_null() {
            held.hold("an eye with no roll", &nums(&line["bare"]), &[&way[..], &seen_at(&a, focal, size, place), &[between(&a, &a, k).roll]].concat(), &at);
        }
        let (spot, who) = (place_of(&line["place"]), &line["who"]);
        assert_eq!(in_the_way([a.x, a.z], &spot, [real(&who["x"]), real(&who["z"])]), line["inTheWay"] == true, "{}", at());
    }
    held.told("what is seen");
}

#[test]
fn over_the_dial_as_today() {
    let Some(all) = answers() else { return };
    let mut held = Held::default();
    let (mut phones, mut views) = (0, 0);
    for line in of(&all, "over") {
        let (place, size, at) = (place_of(&line["place"]), size_of(&line["size"]), || line.to_string());
        let Over { eye, focal, dial } = over_dial(&place, size);
        let theirs = &line["overDial"];
        held.hold("over_dial's eye", &eye_flat(&eye_of(&theirs["eye"])), &eye_flat(&eye), &at);
        held.hold("over_dial's focal and box", &[nums(&theirs["focal"]), nums(&theirs["box"])].concat(), &[focal, dial.x0, dial.x1, dial.y0, dial.y1], &at);
        // (Whole pixels: as today's, each; told by name, in the names' order.)
        let flat = |p: sim::dhd_use::Place| vec![p.height, p.left, p.top, p.width];
        assert_eq!(nums(&line["bookBeside"]), book_beside(&place, size).map_or(vec![], flat), "{}", at());
        assert_eq!(nums(&line["bookAside"]), flat(book_aside(&place, size)), "{}", at());
        phones += usize::from(line["bookBeside"].is_null());
        views += 1;
    }
    println!("the address book's place in {views} views, {phones} of them phones': today's, each");
    held.told("over the dial");
}

fn keys_of(line: &Value) -> Vec<DhdKey> {
    let planet = &line["planet"];
    let keys = dhd_keys(&dhd_glyphs(planet["poo"].as_u64().unwrap() as u32, planet["address"].as_str()));
    assert_eq!(keys.iter().map(|k| f64::from(k.glyph.id)).collect::<Vec<_>>(), nums(&line["ids"]));
    keys
}

#[test]
fn the_part_under_a_point_as_today() {
    let Some(all) = answers() else { return };
    let keys: Vec<Vec<DhdKey>> = of(&all, "keys").map(keys_of).collect();
    assert_eq!(keys.len(), 3);
    let (mut points, mut found, mut domes, mut middles) = (0, 0, 0, 0);
    let mut off = Vec::new();
    for line in of(&all, "parts") {
        let (eye, focal, size, place) = (eye_of(&line["eye"]), real(&line["focal"]), size_of(&line["size"]), place_of(&line["place"]));
        let keys = &keys[line["k"].as_u64().unwrap() as usize];
        let at = line["points"].as_array().unwrap();
        for (k, (p, theirs)) in at.iter().zip(line["v"].as_array().unwrap()).enumerate() {
            let ours = part_at(&eye, focal, size, &place, keys, real(&p[0]), real(&p[1]));
            if ours != part_of(theirs) {
                off.push(format!("the {}th view's point {p}: {theirs} today, {ours:?} here", line["n"]));
            }
            points += 1;
            found += usize::from(ours.is_some());
            domes += usize::from(ours == Some(Spot::Dome));
            middles += usize::from(k + 1 == at.len() && ours.is_some());
        }
    }
    println!("the part under {points} points: {found} on the DHD, {domes} of them its dome; {middles} views' middles on it; not today's: {}", off.len());
    assert!(off.is_empty(), "{}", off[..off.len().min(8)].join("\n"));
    // (What pressing asks of the gate's rules: today's own events.)
    let pressed_key = serde_json::to_value(pressed(Spot::Key(4), &keys[0], 7, false)).unwrap();
    assert_eq!(pressed_key, serde_json::json!({ "type": "pressGlyph", "planetId": 7, "glyph": keys[0][4].glyph.id }));
    assert_eq!(pressed(Spot::Dome, &keys[0], 7, false), Some(GateEvent::PressActivate { planet_id: 7, can_close_inbound: false }));
    assert_eq!(pressed(Spot::Key(99), &keys[0], 7, false), None);
    assert_eq!(pressed(Spot::Dome, &keys[0], 7, true), Some(GateEvent::PressActivate { planet_id: 7, can_close_inbound: true }));
}
