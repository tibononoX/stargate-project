//! The person's model and his pose, against today's (`personModel.jsonl`, `personDrawn/<figure>.corners.u8` and `.triangles.u16`,
//! `personPosed.jsonl`, written by `tools/today/answers/personDrawn.ts` from today's `unpacked`, `modelOf`, `posed` and `skinOf`): each figure's
//! file (`web/src/assets/characters/`) read here, its skeleton, joints, parts and rounds, every byte of its corners and every one of its
//! triangles; 240 holds by a seeded chance, every bone's turn and place and the skin's 32-bit numbers. Where today's answers are not at hand,
//! nothing is held.
#![allow(clippy::unwrap_used)]
use forms::person::FIGURES;
use forms::person::math::{Quat, V3};
use forms::person::model::{BUFFER, Extra, Kind, Model, STRIDE, Triangles, read_model};
use forms::person::pose::{Arm, FootAt, Grip, Hold, Spot, posed};
use forms::person::skeleton::{BONES, bone_of};
use forms::person::skin::skin_of;
use today::{Value, lines, list};

fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v.as_str().unwrap().parse().unwrap())
}
fn v3(v: &Value) -> V3 {
    [num(&v[0]), num(&v[1]), num(&v[2])]
}
fn quat(v: &Value) -> Quat {
    [num(&v[0]), num(&v[1]), num(&v[2]), num(&v[3])]
}
fn models() -> Vec<Model> {
    let at = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters");
    FIGURES.iter().map(|(_, file, _)| read_model(&std::fs::read(at.join(file)).unwrap()).unwrap()).collect()
}
/// What was held: how many 64-bit numbers, how many of them a hair off (within 1e-9 of themselves), the worst of those.
#[derive(Default)]
struct Held {
    wide: usize,
    near: usize,
    worst: f64,
    wrong: Vec<String>,
}
impl Held {
    fn wide(&mut self, at: &str, ours: &[f64], theirs: &[f64]) {
        assert_eq!(ours.len(), theirs.len(), "{at}");
        for (a, b) in ours.iter().zip(theirs) {
            self.wide += 1;
            if a.to_bits() == b.to_bits() {
                continue;
            }
            let off = (a - b).abs() / b.abs().max(1e-300);
            if off <= 1e-9 {
                self.near += 1;
                self.worst = self.worst.max(off);
            } else if self.wrong.len() < 12 {
                self.wrong.push(format!("{at}: {a:?}, today's {b:?}"));
            }
        }
    }
}

#[test]
fn the_models_are_todays() {
    let Some(today) = lines("personModel.jsonl") else { return };
    let mut held = Held::default();
    for ((ours, t), (figure, ..)) in models().iter().zip(&today).zip(FIGURES) {
        assert_eq!((t["figure"].as_str().unwrap(), t["name"].as_str().unwrap()), (figure, ours.name.as_str()));
        held.wide(figure, &[ours.size, ours.tall], &[num(&t["size"]), num(&t["tall"])]);
        for b in 0..BONES {
            held.wide(&format!("{figure} offsets {b}"), &ours.offsets[b], &v3(&t["offsets"][b]));
            held.wide(&format!("{figure} made {b}"), &ours.made[b], &quat(&t["made"][b]));
        }
        let nodes = t["nodes"].as_array().unwrap();
        assert_eq!(nodes.len(), ours.nodes.len());
        for (n, tn) in ours.nodes.iter().zip(nodes) {
            let at = format!("{figure} {}", n.name);
            assert_eq!(n.name, tn["name"].as_str().unwrap());
            assert_eq!((n.parent.map_or(-1, |p| p as i64), n.by.map_or(-1, |p| p as i64)), (tn["parent"].as_i64().unwrap(), tn["by"].as_i64().unwrap()), "{at}");
            held.wide(&at, &n.at, &v3(&tn["at"]));
            let e = &tn["extra"];
            match n.extra {
                None => assert!(e.is_null(), "{at}"),
                Some(Extra::Half(b)) => assert_eq!(bone_of(e["half"].as_str().unwrap()), Some(b), "{at}"),
                Some(Extra::Twist { bone, share }) => assert_eq!((bone_of(e["twist"].as_str().unwrap()), num(&e["share"])), (Some(bone), share), "{at}"),
                Some(Extra::Spring(s)) => {
                    let e = &e["spring"];
                    held.wide(&at, &[s.stiff, s.slow, s.most, s.weight], &["stiff", "slow", "most", "weight"].map(|k| num(&e[k])));
                    held.wide(&at, &s.end, &v3(&e["end"]));
                }
            }
        }
        let parts: Vec<(String, u64, u64)> = t["parts"].as_array().unwrap().iter().map(|p| (p["name"].as_str().unwrap().to_string(), p["from"].as_u64().unwrap(), p["count"].as_u64().unwrap())).collect();
        assert_eq!(ours.parts.iter().map(|p| (p.name.clone(), p.from as u64, p.count as u64)).collect::<Vec<_>>(), parts);
        let rounds = t["rounds"].as_array().unwrap();
        assert_eq!(rounds.len(), ours.rounds.len());
        for (r, tr) in ours.rounds.iter().zip(rounds) {
            assert_eq!(r.node as u64, tr["node"].as_u64().unwrap());
            held.wide(&format!("{figure} round {}", r.node), &[r.at[0], r.at[1], r.at[2], r.r], &[num(&tr["at"][0]), num(&tr["at"][1]), num(&tr["at"][2]), num(&tr["r"])]);
        }
        let corners: Vec<u8> = list(&format!("personDrawn/{figure}.corners.u8")).unwrap();
        assert_eq!(ours.corners.len(), corners.len());
        let off = ours.corners.iter().zip(&corners).filter(|(a, b)| a != b).count();
        assert_eq!(off, 0, "{figure}: {off} bytes of its corners are not today's");
        let Triangles::Short(triangles) = &ours.triangles else { panic!("{figure}: wide triangles") };
        assert_eq!(triangles, &list::<u16>(&format!("personDrawn/{figure}.triangles.u16")).unwrap());
        assert_eq!(ours.runs(), vec![[0, triangles.len()]]);
        println!("{figure}: {} corners ({} bytes), {} triangles' corners, {} joints, {} parts, {} rounds", corners.len() / STRIDE, corners.len(), triangles.len(), ours.nodes.len(), parts.len(), rounds.len());
    }
    println!("{} 64-bit numbers of the models, {} a hair off (the worst {:e} of itself)", held.wide, held.near, held.worst);
    assert!(held.wrong.is_empty(), "{:#?}", held.wrong);
    assert_eq!(held.near, 0);
}

#[test]
fn the_buffers_are_todays() {
    let Some(today) = lines("personDrawn.jsonl") else { return };
    for t in today.iter().filter(|t| t["made"].is_string()) {
        let said: Vec<&Value> = t["buffers"].as_array().unwrap().iter().filter(|b| b["location"].is_u64()).collect();
        assert_eq!(said.len(), BUFFER.len());
        for (b, s) in BUFFER.iter().zip(said) {
            let kind = match (s["kind"].as_str().unwrap(), s["normalized"].as_bool().unwrap(), s["whole"].as_bool().unwrap()) {
                ("FLOAT", false, false) => Kind::Float,
                ("BYTE", true, false) => Kind::ByteShare,
                ("UNSIGNED_BYTE", true, false) => Kind::UnsignedShare,
                ("UNSIGNED_BYTE", false, true) => Kind::UnsignedWhole,
                other => panic!("{other:?}"),
            };
            assert_eq!((u64::from(b.location), u64::from(b.count), b.kind, b.offset as u64, STRIDE as u64), (s["location"].as_u64().unwrap(), s["count"].as_u64().unwrap(), kind, s["offset"].as_u64().unwrap(), s["stride"].as_u64().unwrap()));
        }
        let enabled: Vec<u64> = t["buffers"].as_array().unwrap().iter().filter_map(|b| b["enabled"].as_u64()).collect();
        assert_eq!(enabled, (0..7).collect::<Vec<u64>>());
    }
}

fn bend(v: &Value) -> [f64; 3] {
    v3(v)
}
fn hold_of(h: &Value) -> Hold {
    let arm = |a: &Value| Arm::of(["flex", "out", "turn", "elbow", "roll", "wrist", "fist", "up", "ahead"].map(|k| num(&a[k])));
    let grip = |g: &Value| (!g.is_null()).then(|| Grip { at: v3(&g["at"]), fingers: v3(&g["fingers"]), palm: v3(&g["palm"]), elbow: v3(&g["elbow"]), share: num(&g["share"]) });
    Hold {
        aside: num(&h["aside"]),
        up: num(&h["up"]),
        ahead: num(&h["ahead"]),
        hips: bend(&h["hips"]),
        spine: bend(&h["spine"]),
        chest: bend(&h["chest"]),
        upper: bend(&h["upper"]),
        neck: bend(&h["neck"]),
        head: bend(&h["head"]),
        arms: [arm(&h["arms"][0]), arm(&h["arms"][1])],
        grips: [grip(&h["grips"][0]), grip(&h["grips"][1])],
        breath: num(&h["breath"]),
    }
}
fn foot_of(f: &Value) -> FootAt {
    FootAt { x: num(&f["x"]), y: num(&f["y"]), z: num(&f["z"]), heading: num(&f["heading"]), slope: num(&f["slope"]), bend: num(&f["bend"]), grade: [num(&f["grade"][0]), num(&f["grade"][1])], knee: (!f["knee"].is_null()).then(|| v3(&f["knee"])) }
}

#[test]
fn the_poses_are_todays() {
    let Some(today) = lines("personPosed.jsonl") else { return };
    let models = models();
    let mut held = Held::default();
    let (mut skins, mut stepped, mut far) = (0, 0, Vec::new());
    for (n, t) in today.iter().enumerate() {
        let model = &models[t["figure"].as_u64().unwrap() as usize];
        let at = Spot { x: num(&t["at"]["x"]), y: num(&t["at"]["y"]), z: num(&t["at"]["z"]), facing: num(&t["at"]["facing"]) };
        let pose = posed(model, at, &hold_of(&t["hold"]), &[foot_of(&t["feet"][0]), foot_of(&t["feet"][1])], None, None);
        for b in 0..BONES {
            held.wide(&format!("pose {n} turn {b}"), &pose.turns[b], &quat(&t["turns"][b]));
            held.wide(&format!("pose {n} joint {b}"), &pose.at[b], &v3(&t["joints"][b]));
        }
        // (The skin from today's own pose: its sums alone.)
        let turns: Vec<Quat> = t["turns"].as_array().unwrap().iter().map(quat).collect();
        let swings: Vec<(usize, Quat)> = t["swings"].as_array().map_or(Vec::new(), |s| s.iter().map(|p| (p[0].as_u64().unwrap() as usize, quat(&p[1]))).collect());
        let skin = skin_of(model, &turns, v3(&t["joints"][0]), &swings);
        let theirs: Vec<u32> = t["skin"].as_array().unwrap().iter().map(|v| v.as_u64().unwrap() as u32).collect();
        assert_eq!(skin.len(), theirs.len());
        for (k, (a, b)) in skin.iter().zip(&theirs).enumerate() {
            skins += 1;
            let step = (i64::from(a.to_bits()) - i64::from(*b)).abs();
            if step == 1 {
                stepped += 1;
            } else if step > 1 && (f64::from(*a) - f64::from(f32::from_bits(*b))).abs() > 1e-12 {
                far.push(format!("pose {n} skin {k}: {a:?}, today's {:?}", f32::from_bits(*b)));
            }
        }
    }
    println!("{} poses: {} 64-bit numbers, {} a hair off (the worst {:e} of itself); {skins} of the skins' 32-bit numbers, {stepped} a step off", today.len(), held.wide, held.near, held.worst);
    assert!(held.wrong.is_empty(), "{:#?}", held.wrong);
    assert!(far.is_empty(), "{:#?}", &far[..far.len().min(12)]);
}
