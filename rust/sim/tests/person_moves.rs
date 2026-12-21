//! Whoever walks in Play in 3D against today's (`tools/today/answers/personDrawn.ts`, `personMoved.ts`): how he goes as the code holds it, his
//! recordings as their files are read, what the card is told as he is drawn, and his body over minutes of made-up moves (the man three, the woman
//! one): each moment's skin, pose and cues, him given to `walked` as today's rules had him. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::person::FIGURES;
use forms::person::model::{Model, read_model};
use forms::person::pack::unpacked;
use sim::foot::{Ground, Mover};
use sim::person::body::{Walker, Who, driven, walked, walker_at};
use sim::person::holds::{Figure, MAN, Manner, WOMAN};
use sim::person::motion::{Motion, motion_of};
use sim::person::recorded::JOGS;
use sim::person::style::{KEYS, STYLE, TRAITS};
use sim::person::told::{By, Room, Seen, Step, person};
use today::Value;

fn file(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters").join(name)).unwrap()
}
fn models() -> Vec<Model> {
    FIGURES.iter().map(|f| read_model(&file(f.1)).unwrap()).collect()
}
fn motions() -> Vec<Motion> {
    FIGURES.iter().map(|f| motion_of(&unpacked(&file(f.2)).unwrap()).unwrap()).collect()
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| if v.as_str() == Some("-0") { -0.0 } else { panic!("not a number: {v}") })
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}
fn three(v: &Value) -> [f64; 3] {
    if v.is_array() { nums(v).try_into().unwrap() } else { [num(&v["x"]), num(&v["y"]), num(&v["z"])] }
}

#[test]
fn how_he_goes_is_todays() {
    let Some(all) = today::lines("personMotion.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let held = &all[0];
    for (name, ours) in ["walk", "jog", "sprint"].iter().zip(STYLE) {
        for (key, v) in KEYS.iter().zip(ours.list()) {
            assert_eq!(num(&held["style"][name][key]).to_bits(), v.to_bits(), "{name}.{key}");
        }
    }
    let t = &held["traits"];
    let ours = [TRAITS.energy, TRAITS.stride, TRAITS.lean, TRAITS.width, TRAITS.arms, TRAITS.weight, TRAITS.senses];
    for (key, v) in ["energy", "stride", "lean", "width", "arms", "weight", "senses"].iter().zip(ours) {
        assert_eq!(num(&t[key]).to_bits(), v.to_bits(), "traits.{key}");
    }
    for (name, m) in [("man", MAN), ("woman", WOMAN)] {
        let h = &held["manners"][name];
        for (key, v) in [("hips", m.hips), ("clear", m.clear), ("apart", m.apart), ("ease", m.ease), ("bent", m.bent)] {
            assert_eq!(num(&h[key]).to_bits(), v.to_bits(), "{name}.{key}");
        }
        assert_eq!(h["motion"].as_str() == Some("man"), m.motion == Figure::Man);
    }
    println!("how he goes: 69 numbers of his style, 7 of what he is like, 10 of the two manners, all today's");
}

#[test]
fn the_recordings_are_todays() {
    let Some(all) = today::lines("personMotion.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    for ((figure, _, _), (m, line)) in FIGURES.iter().zip(motions().iter().zip(&all[1..])) {
        let list = |k: &str| format!("personMotion/{figure}.{k}");
        assert_eq!(num(&line["rate"]), m.rate);
        assert_eq!(line["count"].as_u64(), Some(m.count as u64));
        assert_eq!(nums(&line["speeds"]), m.speeds);
        let bits = |v: &[f32]| v.iter().map(|x| x.to_bits()).collect::<Vec<_>>();
        let mut held = 0;
        for (k, ours) in [("numbers.f32", &m.numbers), ("traits.f32", &m.traits), ("means.f32", &m.means), ("weigh.f32", &m.weigh), ("loop.f32", &m.round)] {
            let theirs = today::list::<f32>(&list(k)).unwrap();
            assert_eq!(theirs.len(), ours.len(), "{figure} {k}");
            let off = bits(&theirs).iter().zip(bits(ours)).filter(|(a, b)| **a != *b).count();
            let far = bits(&theirs).iter().zip(bits(ours)).map(|(a, b)| a.abs_diff(b)).max().unwrap_or(0);
            println!("{figure} {k}: {} numbers, {off} not to the bit, the farthest {far} steps", ours.len());
            assert!(far <= 1, "{figure} {k}");
            held += ours.len();
        }
        for (k, ours) in [("last.i32", &m.last), ("from.i32", &m.from)] {
            assert_eq!(&today::list::<i32>(&list(k)).unwrap(), ours, "{figure} {k}");
        }
        for (k, ours) in [("period.u8", &m.period), ("runs.u8", &m.runs), ("launches.u8", &m.launches)] {
            assert_eq!(&today::list::<u8>(&list(k)).unwrap(), ours, "{figure} {k}");
        }
        println!("{figure}: {} moments, {held} 32-bit numbers and {} whole ones held", m.count, m.count * 5);
    }
}

#[test]
fn he_is_drawn_as_today() {
    let Some(all) = today::lines("personDrawn.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let models = models();
    let mut room = Room::default();
    let (mut told, mut draws) = (0, 0);
    for line in all.iter().filter(|l| l.get("use").is_some()) {
        let model = &models[line["figure"].as_u64().unwrap() as usize];
        let by = if line["use"].as_str() == Some("person") { By::Person } else { By::Depth };
        let skin: Vec<f32> = line["skin"].as_array().unwrap().iter().map(|b| f32::from_bits(b.as_u64().unwrap() as u32)).collect();
        let v = Seen { see: nums(&line["see"]).try_into().unwrap(), aside: num(&line["aside"]), from: num(&line["from"]), eye: three(&line["eye"]), origin: if line["origin"].is_null() { None } else { Some(three(&line["origin"])) }, there: line["there"].as_f64(), skin: &skin };
        let mut ours = Vec::new();
        person(&mut room, by, model, &v, &mut |Step::Draw(d, table)| ours.push((d, table.clone())));
        let steps = line["steps"].as_array().unwrap();
        assert_eq!(steps.len(), ours.len());
        for (step, (d, table)) in steps.iter().zip(&ours) {
            assert_eq!(step["program"].as_str(), Some(if d.by == By::Person { "person" } else { "depth" }));
            assert_eq!(step["mode"].as_str(), Some("TRIANGLES"));
            assert_eq!(step["count"].as_u64(), Some(d.count as u64));
            assert_eq!(step["offset"].as_u64(), Some(d.offset() as u64));
            assert_eq!(step["type"].as_str(), Some(if d.wide { "UNSIGNED_INT" } else { "UNSIGNED_SHORT" }));
            let theirs = step["told"].as_array().unwrap();
            assert_eq!(theirs.len(), table.len(), "as many uniforms told");
            for (t, (name, values)) in theirs.iter().zip(table) {
                assert_eq!(t["name"].as_str(), Some(*name), "in today's order");
                let bits: Vec<u64> = values.iter().map(|x| u64::from(x.to_bits())).collect();
                let held: Vec<u64> = t["values"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap()).collect();
                assert_eq!(held, bits, "{name}");
                told += bits.len();
            }
            draws += 1;
        }
    }
    println!("drawn: {draws} draws, {told} 32-bit numbers told, all to the bit, in today's order");
    assert!(draws >= 60);
}

const FAR: f64 = 1000.0;
/// What was held of a walk, and how far off the worst was.
#[derive(Default)]
struct Held {
    skins: usize,
    skin_off: usize,
    skin_far: u32,
    skin_steps: usize,
    skin_apart: f64,
    poses: usize,
    pose_off: usize,
    pose_far: f64,
    states: usize,
    state_far: f64,
    cues: usize,
    cue_far: f64,
    legs_far: f64,
    first: Option<usize>,
}
fn rel(a: f64, b: f64) -> f64 {
    if a.to_bits() == b.to_bits() { 0.0 } else { (a - b).abs() / a.abs().max(b.abs()).max(1e-3) }
}
fn mover(n: &[f64]) -> Mover {
    let mut m = Mover::standing([n[0], n[1], n[2]], n[6]);
    (m.vx, m.vy, m.vz, m.landed, m.wind, m.go) = (n[3], n[4], n[5], n[7], n[8], [n[9], n[10]]);
    (m.grounded, m.crouched) = (n[11] as u8 & 1 > 0, n[11] as u8 & 2 > 0);
    m
}
fn cues_held(w: &Walker, line: Option<&Value>, held: &mut Held, beat: usize) {
    let theirs = line.map_or(&[][..], |l| l["did"].as_array().unwrap());
    assert_eq!(theirs.len(), w.did.len(), "moment {beat}: as many cues ({:?})", w.did);
    for (t, d) in theirs.iter().zip(&w.did) {
        assert_eq!(t["kind"].as_str(), Some(d.kind.name()), "moment {beat}");
        assert_eq!(t["side"].as_u64(), Some(d.side as u64), "moment {beat}");
        assert_eq!(t["part"].as_str(), d.part.map(|p| if p == sim::person::body::Part::Heel { "heel" } else { "ball" }), "moment {beat}");
        let mut pairs: Vec<(f64, f64)> = three(&t["at"]).into_iter().zip(d.at).collect();
        pairs.push((num(&t["force"]), d.force));
        assert_eq!(t["seconds"].is_null(), d.seconds.is_none());
        if let Some(s) = d.seconds {
            pairs.push((num(&t["seconds"]), s));
        }
        for (a, b) in pairs {
            held.cue_far = held.cue_far.max(rel(a, b));
            held.cues += 1;
        }
    }
}
fn walk(figure: usize, manner: Manner, model: &Model, motion: &Motion, lines: &[Value]) -> Held {
    let name = FIGURES[figure].0;
    let list = |k: &str| format!("personMoves/{name}.{k}");
    let (movers, skins, poses, states) = (today::list::<f64>(&list("movers.f64")).unwrap(), today::list::<f32>(&list("skins.f32")).unwrap(), today::list::<f64>(&list("poses.f64")).unwrap(), today::list::<f64>(&list("states.f64")).unwrap());
    let earth = |x: f64, z: f64| 0.1 * (x - 3.0).abs() + 0.04 * (z - FAR) + if z - FAR > 8.0 { 0.3 * (z - FAR - 8.0) } else { 0.0 };
    let ground = Ground { earth: &earth, solids: &[], blocks: &[] };
    let who = Who { model, motion: Some(motion), jogs: JOGS };
    let mut w = walker_at(&Mover::standing([0.0, earth(0.0, FAR), FAR], 0.0), &ground, model, manner, 1);
    let joints = w.skin.len();
    let mut cues = lines.iter().filter(|l| l["figure"].as_str() == Some(name) && l.get("did").is_some()).peekable();
    let mut held = Held::default();
    for (beat, n) in movers.chunks_exact(15).enumerate() {
        let m = mover(n);
        w = walked(&w, &m, &ground, 1.0 / 60.0, &who);
        let mut wrong = false;
        for (a, b) in skins[beat * joints..(beat + 1) * joints].iter().zip(&w.skin) {
            let far = a.to_bits().abs_diff(b.to_bits());
            held.skin_off += usize::from(far > 0);
            held.skin_far = held.skin_far.max(far);
            // (A number near nought, made of two 32-bit ones that cancel: many of its own steps apart when one of its makers is a step off. Held
            // within 1e-8 of today's.)
            if far > 1 {
                held.skin_steps += 1;
                held.skin_apart = held.skin_apart.max((f64::from(*a) - f64::from(*b)).abs());
                wrong |= (f64::from(*a) - f64::from(*b)).abs() > 1e-8;
            }
        }
        held.skins += joints;
        let ours = w.pose.turns.iter().flatten().chain(w.pose.at.iter().flatten());
        for (a, b) in poses[beat * 196..(beat + 1) * 196].iter().zip(ours) {
            held.pose_off += usize::from(a.to_bits() != b.to_bits());
            held.pose_far = held.pose_far.max(rel(*a, *b));
            wrong |= rel(*a, *b) > 1e-9;
        }
        held.poses += 196;
        let ours = [w.recorded.map_or(-1.0, |r| r.at), w.phase, w.beat, w.pace, w.tired, w.breath, f64::from(u8::from(w.at_rest))];
        for (a, b) in states[beat * 7..(beat + 1) * 7].iter().zip(ours) {
            held.state_far = held.state_far.max(rel(*a, b));
            wrong |= rel(*a, b) > 1e-9;
        }
        held.states += 7;
        if wrong {
            let worst = poses[beat * 196..(beat + 1) * 196].iter().zip(w.pose.turns.iter().flatten().chain(w.pose.at.iter().flatten())).map(|(a, b)| rel(*a, *b)).enumerate().fold((0, 0.0), |m, (i, r)| if r > m.1 { (i, r) } else { m });
            println!("moment {beat}: the pose's number {} off by {:e}; states today's {:?}, ours {ours:?}; mover {n:?}", worst.0, worst.1, &states[beat * 7..(beat + 1) * 7]);
            let off: Vec<(usize, f64, f64)> = poses[beat * 196..(beat + 1) * 196].iter().zip(w.pose.turns.iter().flatten().chain(w.pose.at.iter().flatten())).enumerate().filter(|(_, (a, b))| rel(**a, **b) > 1e-9).map(|(i, (a, b))| (i, *a, *b)).collect();
            println!("{off:?}");
            held.first = Some(beat);
            return held;
        }
        let legs = driven(&m, &w, model).legs;
        let theirs = if n[14] < 0.0 { None } else { Some(([n[12], n[13]], n[14] > 0.0)) };
        assert_eq!(theirs.map(|l| l.1), legs.map(|l| l.1), "moment {beat}: his legs' push");
        if let (Some(a), Some(b)) = (theirs, legs) {
            held.legs_far = held.legs_far.max(rel(a.0[0], b.0[0])).max(rel(a.0[1], b.0[1]));
        }
        let line = cues.next_if(|l| l["beat"].as_u64() == Some(beat as u64));
        cues_held(&w, line, &mut held, beat);
        if wrong && held.first.is_none() {
            held.first = Some(beat);
        }
    }
    held
}

/// Today's `clearOfWalls`: standing by a rock or a wall, his hand is kept out of it (on his side, 5 cm off), not through it.
#[test]
fn his_hands_are_kept_clear_of_what_he_stands_by() {
    use forms::person::skeleton::{Sided, sided};
    use sim::foot::Solid;
    let (models, motions) = (models(), motions());
    let who = Who { model: &models[0], motion: Some(&motions[0]), jogs: JOGS };
    let earth = |_: f64, _: f64| 0.0;
    let stood = Mover::standing([0.0; 3], 0.0);
    let hands = |blocks: &[Solid]| {
        let ground = Ground { earth: &earth, solids: &[], blocks };
        let mut w = walker_at(&stood, &ground, &models[0], MAN, 1);
        for _ in 0..120 {
            w = walked(&w, &stood, &ground, 1.0 / 60.0, &who);
        }
        [0, 1].map(|side| w.pose.at[sided(Sided::Hand, side)])
    };
    let free = hands(&[]);
    // (A wall as high as his shoulders, its near side 3 cm inside where his outer hand hangs.)
    let side = if free[0][0].abs() > free[1][0].abs() { 0 } else { 1 };
    let (h, s) = (free[side], free[side][0].signum());
    let edge = h[0] - 0.03 * s;
    let wall = if s > 0.0 { Solid::boxed([edge, edge + 1.0], [-1.0, 1.0], 1.5) } else { Solid::boxed([edge - 1.0, edge], [-1.0, 1.0], 1.5) };
    let by = hands(std::slice::from_ref(&wall));
    // (Out of it as far as his own thigh lets it: it pushes the hand back out as today's does, `clear_of_him`.)
    let (moved, within) = ((h[0] - by[side][0]) * s, (by[side][0] - edge) * s);
    assert!(moved > 0.02 && within < 0.005, "his hand out of the wall: {:?} by {edge}, free {h:?}", by[side]);
    assert!((by[1 - side][0] - free[1 - side][0]).abs() < 0.02, "his other hand much as it was");
}

#[test]
fn he_moves_as_today() {
    let Some(lines) = today::lines("personMoves.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (models, motions) = (models(), motions());
    for (figure, manner) in [MAN, WOMAN].into_iter().enumerate() {
        let h = walk(figure, manner, &models[figure], &motions[figure], &lines);
        println!(
            "{}: skins {} 32-bit numbers, {} not to the bit, {} of them more than a step off (the farthest {} steps, {:e} apart); poses {} 64-bit numbers, {} not to the bit, the farthest {:e} of itself; states {} (farthest {:e}); cues' numbers {} (farthest {:e}); his legs' carry farthest {:e}; first moment past what is allowed: {:?}",
            FIGURES[figure].0, h.skins, h.skin_off, h.skin_steps, h.skin_far, h.skin_apart, h.poses, h.pose_off, h.pose_far, h.states, h.state_far, h.cues, h.cue_far, h.legs_far, h.first
        );
        assert!(h.first.is_none() && h.cue_far <= 1e-9 && h.legs_far <= 1e-9, "{}", FIGURES[figure].0);
    }
}
