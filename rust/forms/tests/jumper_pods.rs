//! The puddle jumper's side, its drive pods and its weapon bays against today's (`tools/today/answers/jumperPods.ts`): at each of its four levels of
//! detail every mesh (each pod's eleven parts and each weapon bay's two, both sides; the bays; a face standing on the side and one cut in it), every
//! float the same to the bit; the pure rules by themselves (where a pod's parts are on their way, the side as a surface, the bays' openings), every
//! number the same to the bit. The hull's section and its side's corners are read back from today's answers. Where they are not at hand, nothing is
//! held.
#![allow(clippy::unwrap_used)]
use forms::jumper::mesh::Mesh;
use forms::jumper::pods::{self, POD_PARTS, Place, Ways};
use forms::jumper::shape::{Round, SHAPE};
use forms::jumper::side::{STAND, cut_in, round_at, round_to, side_surface, slant, standing, tilted};
use forms::jumper::weapons::{self, WEAPON_PARTS};
use forms::jumper::{P2, engine};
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
    /// All to the bit, or (`within` over 0) none further off than that.
    fn done(self, what: &str, within: f64) {
        println!("{what}: {} numbers held; not today's to the bit: {}, the worst {:e} off", self.numbers, self.wrong.len(), self.worst);
        let fails = if within > 0.0 { self.worst > within } else { !self.wrong.is_empty() };
        assert!(!fails, "{what}: {} not today's, the worst {:e} off:\n{}", self.wrong.len(), self.worst, self.wrong.iter().take(20).cloned().collect::<Vec<_>>().join("\n"));
    }
}

const POLY: [P2; 6] = [[2.2, 2.3], [3.4, 2.25], [3.9, 2.9], [3.1, 3.4], [2.5, 3.1], [2.05, 2.8]];
const HOLE: [P2; 4] = [[2.7, 2.6], [3.1, 2.6], [3.1, 2.9], [2.7, 2.9]];
const FLOOR: [[f64; 3]; 3] = [[2.2, 2.3, -0.06], [3.9, 2.9, -0.02], [2.05, 2.8, -0.001]];

#[test]
fn its_meshes_are_today_s() {
    let Some(cases) = lines("jumperPodsCases.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut t = Tally::default();
    let mut meshes = 0;
    for case in &cases {
        let level = case["level"].as_u64().unwrap() as usize;
        let (flank, face) = (rounds(&case["flank"]), case["face"].as_array().unwrap().iter().map(pair).collect::<Vec<P2>>());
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
        for (k, pod) in pods::pods(&SHAPE, &flank, level).into_iter().enumerate() {
            assert_eq!((pod.part, pod.side), (POD_PARTS[k % 11], if k < 11 { 1.0 } else { -1.0 }));
            hold(format!("pod.{k}"), pod.data);
        }
        for (k, part) in weapons::weapons(&SHAPE, &flank, &face, level).into_iter().enumerate() {
            assert_eq!((part.part, part.side), (WEAPON_PARTS[k % 2], if k < 2 { 1.0 } else { -1.0 }));
            hold(format!("weapon.{k}"), part.data);
        }
        let bays = Mesh::new(level);
        for to in [bays.clone(), pods::mirrored(&bays)] {
            pods::bay(&to, &SHAPE, &flank);
            weapons::weapon_bay(&to, &SHAPE, &flank);
        }
        hold("bays".into(), bays.data());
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
    t.done("its meshes", 0.0);
}

fn place(p: &Place) -> Vec<f64> {
    [p.x, p.y, p.z, p.at].concat()
}
fn place_of(v: &Value) -> Vec<f64> {
    ["x", "y", "z", "at"].iter().flat_map(|k| nums(&v[*k])).collect()
}
fn constants(t: &mut Tally, c: &Value) {
    t.held("FOLDED, RAILS_SHORT", &[engine::FOLDED, engine::RAILS_SHORT], &[num(&c["folded"]), num(&c["railsShort"])]);
    t.held("HEAD", &engine::HEAD, &nums(&c["head"]));
    let r = &engine::RAMS;
    t.held("RAMS", &[r.at, r.r, r.from, r.to, r.band, r.clamp], &["at", "r", "from", "to", "band", "clamp"].map(|k| num(&c["rams"][k])));
    assert_eq!(engine::STAGES as u64, c["stages"].as_u64().unwrap());
    t.held("LIGHTS", &engine::lights().concat(), &c["lights"].as_array().unwrap().iter().flat_map(nums).collect::<Vec<_>>());
    let plates: Vec<f64> = (1..=3).flat_map(|k| engine::plate_of(k, pods::slide_long())).collect();
    t.held("plateOf", &plates, &c["plates"].as_array().unwrap().iter().flat_map(nums).collect::<Vec<_>>());
    let b = &pods::BAR;
    t.held("BAR", &[b.x, b.y, b.long, b.lean], &["x", "y", "long", "lean"].map(|k| num(&c["bar"][k])));
    t.held("BAY", &[pods::bay_steps(), vec![pods::BAY_BACK]].concat(), &[nums(&c["baySteps"]), vec![num(&c["bayBack"])]].concat());
    t.held("CARRIAGE", &[pods::carriage_way().to_vec(), vec![pods::carriage_long()]].concat(), &[nums(&c["carriage"]["way"]), vec![num(&c["carriage"]["long"])]].concat());
    t.held("HINGE, LEDGE, ROOT", &[pods::HINGE, pods::LEDGE, pods::ROOT].concat(), &[nums(&c["hinge"]), nums(&c["ledge"]), nums(&c["root"])].concat());
    t.held("SHARES", &pods::SHARES, &nums(&c["shares"]));
    t.held("SLIDE", &[pods::SLIDE_Z, pods::slide_long()], &[num(&c["slide"]["z"]), num(&c["slide"]["long"])]);
    let w = &pods::WELL;
    t.held("WELL", &[w.back, w.low, w.high, w.aft, w.fore], &["back", "low", "high", "aft", "fore"].map(|k| num(&c["well"][k])));
    t.held("WEAPONS.out", &[weapons::weapons_out()], &[num(&c["weaponsOut"])]);
    t.held("WEAPON_PANEL", &weapons::weapon_panel().concat(), &c["panel"].as_array().unwrap().iter().flat_map(nums).collect::<Vec<_>>());
    assert_eq!(POD_PARTS.map(|p| p.name()).to_vec(), c["parts"].as_array().unwrap().iter().map(|p| p.as_str().unwrap()).collect::<Vec<_>>());
}

#[test]
fn its_rules_are_today_s() {
    let (Some(pure), Some(cases)) = (lines("jumperPodsPure.jsonl"), lines("jumperPodsCases.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (pure, flank) = (&pure[0], rounds(&cases[0]["flank"]));
    let mut t = Tally::default();
    constants(&mut t, &pure["consts"]);
    // (Where today's sines and cosines are a last place from ours: where a pod's parts are on their way, and how far round the hull's section the
    // weapon bay's floor and head are.)
    let mut near = Tally::default();
    let (o, c) = (weapons::opening(), &pure["consts"]["opening"]);
    near.held("OPENING", &[o.low, o.high, o.back, o.aft, o.fore], &["low", "high", "back", "aft", "fore"].map(|k| num(&c[k])));
    let ways = Ways::new();
    for at in pure["places"].as_array().unwrap() {
        let out = num(&at["out"]);
        let (ours, once) = (ways.places(out), pods::pod_places(out));
        assert_eq!(ours, once);
        for (k, p) in at["places"].as_array().unwrap().iter().enumerate() {
            near.held(&format!("podPlaces({out}) {}", POD_PARTS[k].name()), &place(&ours[k]), &place_of(p));
        }
    }
    let engine = ways.places(0.7)[2];
    t.held("across", &place(&pods::across(&engine)), &place_of(&pure["moved"]["across"]));
    t.held(
        "put, facing",
        &[pods::put(&engine, [0.3, -0.7, 1.1]), pods::facing(&engine, [0.3, -0.7, 1.1])].concat(),
        &[nums(&pure["moved"]["put"]), nums(&pure["moved"]["facing"])].concat(),
    );
    for w in pure["weaponAt"].as_array().unwrap() {
        let part = if w["part"] == "outer" { weapons::WeaponKind::Outer } else { weapons::WeaponKind::Middle };
        t.held("weaponAt", &weapons::weapon_at(part, num(&w["side"]), num(&w["out"])), &nums(&w["at"]));
    }
    let opening = weapons::opening();
    for o in pure["open"].as_array().unwrap() {
        let (lo, hi) = (num(&o["lo"]), num(&o["hi"]));
        for (name, ours) in [("pod", pods::open_at(lo, hi)), ("weapon", opening.open_at(lo, hi))] {
            assert_eq!(ours.is_none(), o[name].is_null(), "{name} open at {lo}, {hi}");
            if let Some(open) = ours {
                t.held(&format!("{name} open at {lo}, {hi}"), &[open.aft, open.fore].concat(), &[nums(&o[name]["aft"]), nums(&o[name]["fore"])].concat());
            }
        }
        assert_eq!(weapons::weapon_open_at(lo, hi), opening.open_at(lo, hi));
    }
    for e in pure["edges"].as_array().unwrap() {
        t.held("seamAt, plateAft", &[weapons::seam_at(num(&e["r"])), weapons::plate_aft(num(&e["r"]))], &[num(&e["seam"]), num(&e["plate"])]);
    }
    let surf = side_surface(&SHAPE, &flank, 1.0);
    let star = side_surface(&SHAPE, &flank, -1.0);
    for d in pure["drones"].as_array().unwrap() {
        let (at, out) = weapons::drone_at(&surf, pair(&d["place"]));
        t.held("droneAt", &[at, out].concat(), &[nums(&d["at"]), nums(&d["out"])].concat());
    }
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
    near.done("where its pods' parts are on their way, its weapon bay's opening", 4e-15);
    t.done("its other rules", 0.0);
}
