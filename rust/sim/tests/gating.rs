//! What a gate's state shows and how its parts move against today's (`gating.jsonl`, `tools/today/answers/gating.ts`): the motion's numbers; each
//! timing at shares of its time; values sent here and there as CSS transitions, turned back on their way; the top chevron of the states met, at
//! moments by seeded chance, either way of dialling; and whole dials run by today's own machine (a DHD's address key by key, Earth's way with its
//! queue and its iris, addresses that lead nowhere, a wormhole coming in, a dialling given up, one found mid-roll), a frame every 8 to 40 ms: the
//! state read as today's wrote it, what it shows and where its parts are. All to the bit: no sine or power is taken. Where today's answers are not
//! at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::collections::BTreeMap;

use rules::address::DialMode;
use rules::gate::GateState;
use rules::timings::TIMINGS;
use sim::dhd_use::idle;
use sim::gating::motion::{Ease, IRIS_CLOSED, IRIS_MS, LOCK_BOTTOM, LOCK_LIT_MS, LOCK_MS, LOCK_TOP, Tween};
use sim::gating::{Gating, Moves, animating, gate_now, lock_chevron};
use sim::vortex::{Kind, OPEN_AT, SHUTS, WHEN};
use today::Value;

/// The numbers of an answer, in the order it holds them (out.ts `plain`: "-0" for minus zero; yes and no as 1 and 0; nothing as none).
fn nums(v: &Value) -> Vec<f64> {
    match v {
        Value::Number(n) => vec![n.as_f64().unwrap()],
        Value::Bool(b) => vec![flag(*b)],
        Value::String(s) => vec![match s.as_str() {
            "-0" => -0.0,
            "opening" => 0.0,
            "closing" => 1.0,
            other => panic!("no number: {other}"),
        }],
        Value::Array(a) => a.iter().flat_map(nums).collect(),
        Value::Object(o) => o.values().flat_map(nums).collect(),
        Value::Null => vec![],
    }
}
fn flag(v: bool) -> f64 {
    f64::from(u8::from(v))
}
fn answers() -> Option<Vec<Value>> {
    let all = today::lines("gating.jsonl");
    if all.is_none() {
        println!("today's answers are not at hand: nothing held");
    }
    all
}
fn of<'a>(all: &'a [Value], f: &'a str) -> impl Iterator<Item = &'a Value> {
    all.iter().filter(move |l| l["f"] == f)
}

/// What was held to today's, to the bit: how many numbers of each rule, and the first that are not today's.
#[derive(Default)]
struct Held {
    count: BTreeMap<String, usize>,
    wrong: Vec<String>,
}
impl Held {
    fn hold(&mut self, rule: &str, theirs: &[f64], ours: &[f64], at: &dyn Fn() -> String) {
        *self.count.entry(rule.to_string()).or_default() += theirs.len();
        let same = theirs.len() == ours.len() && theirs.iter().zip(ours).all(|(a, b)| a.to_bits() == b.to_bits());
        if !same && self.wrong.len() < 8 {
            self.wrong.push(format!("{rule}, {}:\n   today {theirs:?}\n   ours  {ours:?}", at()));
        }
    }
    fn told(&self, what: &str) {
        let all: Vec<String> = self.count.iter().map(|(rule, n)| format!("{rule} ({n})")).collect();
        println!("{what}, to the bit: {}", all.join(", "));
        assert!(self.wrong.is_empty(), "{}", self.wrong.join("\n"));
    }
}

fn mode_of(v: &Value) -> DialMode {
    if v == "earth" { DialMode::Earth } else { DialMode::Dhd }
}
fn gate_of(v: &Value) -> Option<GateState> {
    (!v.is_null()).then(|| serde_json::from_value(v.clone()).unwrap())
}
fn ease_of(v: &Value) -> Ease {
    match v.as_str().unwrap() {
        "linear" => Ease::Linear,
        "ring" => Ease::Ring,
        _ => Ease::Iris,
    }
}
/// What is shown, in the order today's answers are read (by name, in the names' order).
fn flat(m: &Moves) -> Vec<f64> {
    let mut all = vec![flag(m.iris_closed), m.lit as f64, flag(m.lock_lit), flag(m.locking), m.ring.angle, m.ring.duration_ms];
    if let Some(w) = m.wormhole {
        all.extend([w.passage.at, flag(w.disc), flag(w.passage.kind == Kind::Closing), flag(w.ready)]);
        all.extend(w.vortex.iter().flat_map(|v| [v.at, flag(v.clear)]));
    }
    all
}

#[test]
fn the_numbers_of_the_motion() {
    let Some(all) = answers() else { return };
    let c = &all[0];
    assert_eq!(c["f"], "constants");
    assert_eq!(nums(&c["lock"]), [LOCK_MS, LOCK_LIT_MS, LOCK_TOP, LOCK_BOTTOM]);
    assert_eq!(nums(&c["iris"]), [IRIS_MS, IRIS_CLOSED]);
    assert_eq!(nums(&c["disc"]), [WHEN.white, SHUTS.white, SHUTS.gone]);
    assert_eq!(nums(&c["openAt"]), [OPEN_AT]);
    println!("the numbers of the motion: today's, all");
}

#[test]
fn values_move_as_today() {
    let Some(all) = answers() else { return };
    let mut held = Held::default();
    for line in of(&all, "ease") {
        let ease = ease_of(&line["ease"]);
        let ours: Vec<f64> = nums(&line["at"]).into_iter().map(|t| ease.at(t)).collect();
        held.hold("ease", &nums(&line["v"]), &ours, &|| line["ease"].to_string());
    }
    for line in of(&all, "tween") {
        let mut tween = Tween::new(line["first"].as_f64().unwrap());
        for (k, step) in line["steps"].as_array().unwrap().iter().enumerate() {
            let real = |name: &str| nums(&step[name])[0];
            if step["set"] == true {
                tween.set(real("to"), real("now"), real("ms"), ease_of(&step["ease"]));
            }
            let ours: Vec<f64> = nums(&step["at"]).into_iter().flat_map(|t| [tween.value(t), flag(tween.moving(t)), tween.target()]).collect();
            held.hold("tween", &nums(&step["v"]), &ours, &|| format!("the {}th, its step {k}: {step}", line["n"]));
        }
    }
    held.told("values on their way");
}

#[test]
fn the_top_chevron_as_today() {
    let Some(all) = answers() else { return };
    let mut held = Held::default();
    for line in of(&all, "lock") {
        let (gate, at) = (gate_of(&line["gate"]), line["at"].as_f64().unwrap());
        let lock = lock_chevron(gate.as_ref(), mode_of(&line["mode"]), at, &TIMINGS);
        held.hold("lock_chevron", &nums(&line["v"]), &[flag(lock.locking), flag(lock.lit), flag(animating(gate.as_ref(), at))], &|| line.to_string());
    }
    assert!(lock_chevron(None, DialMode::Earth, 0.0, &TIMINGS) == Default::default() && !animating(None, 0.0));
    held.told("the top chevron");
}

#[test]
fn whole_dials_are_shown_as_today() {
    let Some(all) = answers() else { return };
    let mut held = Held::default();
    let mut trips: BTreeMap<String, (Gating, usize)> = BTreeMap::new();
    let lit = forms::dhd::look::look_of(&[], None, "");
    for line in of(&all, "frame") {
        let name = line["trip"].as_str().unwrap();
        let (gating, frames) = trips.entry(name.to_string()).or_default();
        *frames += 1;
        let (gate, t, now) = (gate_of(&line["gate"]), line["t"].as_f64().unwrap(), line["now"].as_f64().unwrap());
        let moves = gating.step(gate.as_ref(), mode_of(&line["mode"]), &TIMINGS, t, now);
        let pose = gating.pose(now);
        let at = || format!("{name} at {t}, {}", line["gate"]);
        held.hold(&format!("{name}'s moves"), &nums(&line["moves"]), &flat(&moves), &at);
        held.hold(&format!("{name}'s motion"), &nums(&line["pose"]), &[pose.ring, pose.lock_top, pose.lock_bottom, pose.nine_top, pose.nine_bottom, pose.iris], &at);
        held.hold(
            "animating, idle",
            &nums(&line["animating"]).into_iter().chain(nums(&line["idle"])).collect::<Vec<_>>(),
            &[flag(animating(gate.as_ref(), t)), flag(idle(gate.as_ref()))],
            &at,
        );
        // (What the drawing is told is those, handed on.)
        let told = gate_now(&moves, &pose, &lit, None, t);
        assert_eq!((told.ring, told.lock_top, told.lock_bottom, told.lit, told.lock_lit, told.ms), (pose.ring, pose.lock_top, pose.lock_bottom, moves.lit, moves.lock_lit, t));
        assert_eq!((told.passage, told.vortex), (moves.wormhole.map(|w| w.passage), moves.wormhole.and_then(|w| w.vortex)));
    }
    println!("the trips' frames: {}", trips.iter().map(|(name, (_, frames))| format!("{name} {frames}")).collect::<Vec<_>>().join(", "));
    held.told("whole dials");
}
