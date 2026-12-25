//! The puddle jumper's side against today's (`tools/today/answers/jumperPods.ts`): at each of its four levels of detail its corners, a face standing
//! on it and one cut in it, every float the same to the bit; the pure rules by themselves (the side as a surface, how a part's place is put to a
//! point, the well), every number the same to the bit. Its pods and its weapon bays are not today's any more (docs/systems/the-jumper.md, "Why
//! so"): what must hold of them is in `jumper_ways.rs`. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::jumper::mesh::Mesh;
use forms::jumper::pods::{self, Place};
use forms::jumper::shape::{Round, SHAPE};
use forms::jumper::side::{STAND, cut_in, round_at, round_to, side_surface, slant, standing, tilted};
use forms::jumper::{P2, engine, weapons};
use serde_json::Value;
use today::{lines, list};

/// A number as today's answers write it (text has no word for -0).
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v.as_str().unwrap().parse().unwrap())
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}
fn pair(v: &Value) -> P2 {
    [num(&v[0]), num(&v[1])]
}
fn rounds(v: &Value) -> Vec<Round> {
    v.as_array().unwrap().iter().map(|c| Round { p: pair(&c["p"]), n: pair(&c["n"]), s: num(&c["s"]) }).collect()
}
/// What was held, and what is not today's: how many numbers, which, the worst.
#[derive(Default)]
struct Tally {
    numbers: usize,
    wrong: Vec<String>,
    worst: f64,
}
impl Tally {
    fn held(&mut self, what: &str, ours: &[f64], theirs: &[f64]) {
        assert_eq!(ours.len(), theirs.len(), "{what}: as many numbers");
        self.numbers += ours.len();
        for (k, (a, b)) in ours.iter().zip(theirs).enumerate() {
            if a.to_bits() != b.to_bits() {
                self.worst = self.worst.max((a - b).abs());
                self.wrong.push(format!("{what}[{k}]: {a:e}, today's {b:e}"));
            }
        }
    }
    fn mesh(&mut self, what: &str, ours: &[f32], theirs: &[f32]) {
        assert_eq!(ours.len(), theirs.len(), "{what}: as many floats");
        self.numbers += ours.len();
        for (k, (a, b)) in ours.iter().zip(theirs).enumerate() {
            if a.to_bits() != b.to_bits() {
                self.worst = self.worst.max(f64::from((a - b).abs()));
                if self.wrong.len() < 40 {
                    self.wrong.push(format!("{what}, corner {} float {}: {a:e}, today's {b:e}", k / 16, k % 16));
                }
            }
        }
    }
    fn done(self, what: &str) {
        println!("{what}: {} numbers held; not today's to the bit: {}, the worst {:e} off", self.numbers, self.wrong.len(), self.worst);
        assert!(
            self.wrong.is_empty(),
            "{what}: {} not today's, the worst {:e} off:\n{}",
            self.wrong.len(),
            self.worst,
            self.wrong.iter().take(20).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}

const POLY: [P2; 6] = [[2.2, 2.3], [3.4, 2.25], [3.9, 2.9], [3.1, 3.4], [2.5, 3.1], [2.05, 2.8]];
const HOLE: [P2; 4] = [[2.7, 2.6], [3.1, 2.6], [3.1, 2.9], [2.7, 2.9]];
const FLOOR: [[f64; 3]; 3] = [[2.2, 2.3, -0.06], [3.9, 2.9, -0.02], [2.05, 2.8, -0.001]];

#[test]
fn its_side_s_meshes_are_today_s() {
    let Some(cases) = lines("jumperPodsCases.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut t = Tally::default();
    let mut meshes = 0;
    for case in &cases {
        let level = case["level"].as_u64().unwrap() as usize;
        let flank = rounds(&case["flank"]);
        // (Its side's corners from the section's, the rule by itself.)
        let ours = forms::jumper::side::flank_of(&SHAPE, &rounds(&case["half"]));
        let flat = |f: &[Round]| f.iter().flat_map(|c| [c.p[0], c.p[1], c.n[0], c.n[1], c.s]).collect::<Vec<_>>();
        t.held(&format!("level {level}, its side's corners"), &flat(&ours), &flat(&flank));
        let mut hold = |name: String, ours: Vec<f32>| {
            let theirs = list::<f32>(&format!("jumperPods/{name}.{level}.f32")).unwrap();
            assert_eq!(theirs.len() as u64, case["sizes"][&name].as_u64().unwrap(), "{name}: read whole");
            t.mesh(&format!("level {level}, {name}"), &ours, &theirs);
            meshes += 1;
        };
        let on = side_surface(&SHAPE, &flank, 1.0);
        let stood = Mesh::new(level);
        standing(&stood, &on, &tilted(&on, |_, _| STAND), &POLY, [0.3, 0.4, 0.5], &[HOLE.to_vec()]);
        hold("standing".into(), stood.data());
        let cut = Mesh::new(level);
        cut_in(&cut, &on, &tilted(&on, slant(FLOOR[0], FLOOR[1], FLOOR[2])), &POLY, [0.3, 0.4, 0.5], 0.3, &[HOLE.to_vec()], true);
        cut_in(&cut, &on, &tilted(&on, |_, _| -0.04), &HOLE, [0.5, 0.4, 0.3], 0.12, &[], false);
        hold("cutIn".into(), cut.data());
    }
    println!("{meshes} meshes at {} levels", cases.len());
    t.done("its side's meshes");
}

fn place(p: &Place) -> Vec<f64> {
    [p.x, p.y, p.z, p.at].concat()
}
fn place_of(v: &Value) -> Vec<f64> {
    ["x", "y", "z", "at"].iter().flat_map(|k| nums(&v[*k])).collect()
}
fn place_at(v: &Value) -> Place {
    let [x, y, z, at] = ["x", "y", "z", "at"].map(|k| std::array::from_fn(|i| num(&v[k][i])));
    Place { x, y, z, at }
}

#[test]
fn its_side_s_rules_are_today_s() {
    let (Some(pure), Some(cases)) = (lines("jumperPodsPure.jsonl"), lines("jumperPodsCases.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (pure, flank) = (&pure[0], rounds(&cases[0]["flank"]));
    let mut t = Tally::default();
    let (consts, w) = (&pure["consts"], &pods::WELL);
    t.held("FOLDED", &[engine::FOLDED], &[num(&consts["folded"])]);
    // (Its ends along the ship are ours since 2026-12-25: the arm's broad root.)
    t.held("WELL", &[w.back, w.low, w.high], &["back", "low", "high"].map(|k| num(&consts["well"][k])));
    // (Today's engine's place part of the way out, from the one on the other side.)
    let engine = pods::across(&place_at(&pure["moved"]["across"]));
    t.held("across", &place(&pods::across(&engine)), &place_of(&pure["moved"]["across"]));
    t.held(
        "put, facing",
        &[pods::put(&engine, [0.3, -0.7, 1.1]), pods::facing(&engine, [0.3, -0.7, 1.1])].concat(),
        &[nums(&pure["moved"]["put"]), nums(&pure["moved"]["facing"])].concat(),
    );
    for e in pure["edges"].as_array().unwrap() {
        t.held("seamAt, plateAft", &[weapons::seam_at(num(&e["r"])), weapons::plate_aft(num(&e["r"]))], &[num(&e["seam"]), num(&e["plate"])]);
    }
    let surf = side_surface(&SHAPE, &flank, 1.0);
    let star = side_surface(&SHAPE, &flank, -1.0);
    for r in pure["round"].as_array().unwrap() {
        let q = round_at(&flank, num(&r["r"]));
        t.held("roundAt", &[q.x, q.y, q.n[0], q.n[1], q.n[2]], &[vec![num(&r["at"]["x"]), num(&r["at"]["y"])], nums(&r["at"]["n"])].concat());
    }
    for r in pure["roundTo"].as_array().unwrap() {
        t.held("roundTo", &[round_to(&flank, num(&r["y"]))], &[num(&r["r"])]);
    }
    let high = slant(FLOOR[0], FLOOR[1], FLOOR[2]);
    for s in pure["slant"].as_array().unwrap() {
        t.held("slant", &[high(num(&s["u"]), num(&s["r"]))], &[num(&s["high"])]);
    }
    t.held("the side's bends", &surf.bends, &nums(&pure["bends"]));
    let tilt = tilted(&surf, high);
    for s in pure["side"].as_array().unwrap() {
        let (u, r, h) = (num(&s["u"]), num(&s["r"]), num(&s["h"]));
        let ours = [surf.at(u, r, h), surf.out(u, r), star.at(u, r, h), star.out(u, r), tilt.at(u, r, h), tilt.out(u, r)].concat();
        let theirs: Vec<f64> = ["at", "out", "atStar", "outStar", "tiltAt", "tiltOut"].iter().flat_map(|k| nums(&s[*k])).collect();
        t.held(&format!("the side at {u}, {r}, {h}"), &ours, &theirs);
    }
    t.done("its side's rules");
}
