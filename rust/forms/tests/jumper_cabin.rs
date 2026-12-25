//! The puddle jumper's inside against today's (`tools/today/answers/jumperCabin.ts`): at each of its four levels of detail the two rooms' meshes and
//! both leaves of the bulkhead's door, as `makeJumper` has `cabin` make them, every float the same to the bit but the aft cabin's rear wall's; the pure rules by themselves (its
//! lamps' places, the dimmers, the seats, the bulkhead's faces and sides, the room's lines, a room's light at test places, the cut sheet's holes),
//! every number the same to the bit. The hull's section and the windshield's outline are read back from today's answers. Where they are not at
//! hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::jumper::P2;
use forms::jumper::bulkhead::{DOORS, LEAF, LEAN, OUT, PASSAGE, THICK, aft_face, fore_face, sides_of};
use forms::jumper::cabin::{Rooms, bulkhead_at, cabin, floor, lamps, spots};
use forms::jumper::cockpit::{HUNG, LONG, seats};
use forms::jumper::controls::DIMMERS;
use forms::jumper::dash::{DASH, dimmers_at};
use forms::jumper::mesh::{Mesh, Tube};
use forms::jumper::room::{Bay, RECESS, Side, VAULT, WALL, WARM, groove, out_at, tray, tubes_of};
use forms::jumper::seat::{GROWN, HIP, SEAT, SHOULDER};
use forms::jumper::shape::{Round, SHAPE};
use forms::jumper::sheet::{holes, within};
use serde_json::Value;
use today::{lines, list};

/// What was held, and what is not today's: how many numbers, which, the worst.
#[derive(Default)]
struct Tally {
    numbers: usize,
    wrong: Vec<String>,
    worst: f64,
}
impl Tally {
    fn held(&mut self, what: &str, ours: &[f64]) {
        let theirs = list::<f64>(&format!("jumperCabin/pure.{what}.f64")).unwrap();
        assert_eq!(ours.len(), theirs.len(), "{what}: as many numbers");
        self.numbers += ours.len();
        for (k, (a, b)) in ours.iter().zip(&theirs).enumerate() {
            if a.to_bits() != b.to_bits() {
                self.worst = self.worst.max((a - b).abs());
                self.wrong.push(format!("{what}[{k}]: {a:e}, today's {b:e}"));
            }
        }
    }
    fn mesh(&mut self, what: &str, ours: &[f32], theirs: &[f32]) {
        if ours.len() != theirs.len() {
            self.wrong.push(format!("{what}: {} floats, today's {}", ours.len(), theirs.len()));
        }
        self.numbers += ours.len();
        let mut first = true;
        for (k, (a, b)) in ours.iter().zip(theirs).enumerate() {
            if a.to_bits() != b.to_bits() {
                self.worst = self.worst.max(f64::from((a - b).abs()));
                if first {
                    self.wrong.push(format!("{what}, corner {} float {}: {a:e}, today's {b:e}", k / 16, k % 16));
                    first = false;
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
            self.wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n")
        );
    }
}
fn pairs(flat: &[f64]) -> Vec<P2> {
    flat.chunks(2).map(|c| [c[0], c[1]]).collect()
}

/// The aft cabin's rear wall stops short of the pods' bays since 2026-12-22, so that these are open at the hull's rear; since 2026-12-25 the wells the
/// pods' arms slide out of are longer, and what is cut back for them, out of sight behind the benches: all else is today's to the bit.
fn but_by_the_bays(what: &str, ours: &[f32], theirs: &[f32]) {
    let bits = |t: &[f32]| t.iter().map(|v| v.to_bits()).collect::<Vec<u32>>();
    let today: std::collections::HashSet<Vec<u32>> = theirs.chunks_exact(48).map(bits).collect();
    let new: Vec<&[f32]> = ours.chunks_exact(48).filter(|t| !today.contains(&bits(t))).collect();
    println!("{what}: {} triangles, {} of them not today's", ours.len() / 48, new.len());
    assert!(new.len() < 300 && new.len() * 2 < ours.len() / 48, "{what}: {} triangles not today's", new.len());
    let (floor, low) = (forms::jumper::cabin::floor() as f32, forms::jumper::pods::WELL.high as f32 + 0.2);
    for t in new {
        let all = |of: &dyn Fn(&[f32]) -> bool| t.chunks_exact(16).all(of);
        let there = all(&|c| c[2] < -2.0 && c[0].abs() < 1.75) || all(&|c| (c[1] - floor).abs() < 1e-5) || all(&|c| c[0].abs() > 0.4 && c[1] < low);
        assert!(there, "{what}: something but its rear wall, its floor and what is by the wells is not today's, at {:?}", &t[..3]);
    }
}

#[test]
fn its_meshes_are_today_s() {
    let Some(cases) = lines("jumperCabinCases.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let glass = pairs(&list::<f64>("jumperCabin/glass.f64").unwrap());
    let mut t = Tally::default();
    for case in &cases {
        let level = case["level"].as_u64().unwrap() as usize;
        let half: Vec<Round> = list::<f64>(&format!("jumperCabin/half.{level}.f64")).unwrap().chunks(5).map(|c| Round { p: [c[0], c[1]], n: [c[2], c[3]], s: c[4] }).collect();
        let rooms = Rooms { fore: Mesh::new(level), aft: Mesh::new(level) };
        let leaves = [Mesh::new(level), Mesh::new(level)];
        cabin(&rooms, &SHAPE, &half, &glass, Some(&leaves));
        for (name, ours) in [("fore", rooms.fore.data()), ("aft", rooms.aft.data()), ("leaf.0", leaves[0].data()), ("leaf.1", leaves[1].data())] {
            let theirs = list::<f32>(&format!("jumperCabin/{name}.{level}.f32")).unwrap_or_default();
            assert_eq!(theirs.len() as u64, case["sizes"][name].as_u64().unwrap(), "{name}: read whole");
            if name == "aft" || (name == "fore" && level < 3) {
                but_by_the_bays(&format!("level {level}, {name}"), &ours, &theirs);
                continue;
            }
            t.mesh(&format!("level {level}, {name}"), &ours, &theirs);
        }
    }
    t.done("its rooms and its door's leaves, its leaves at 4 levels");
}

fn tubes() -> Vec<Tube> {
    let sides = [Side::new(1.0, 0.2, |z| (z - 1.0).max(0.0) * 0.15), Side::new(-1.0, 0.2, |_| 0.0)];
    let bays = [
        Bay { post: 0.5, shell: 0.345, to: -0.3, strut: Some([1.12, 1.33]), ..Bay::default() },
        Bay { post: 1.3, shell: 0.345, to: 0.5, ..Bay::default() },
        Bay { post: 2.1, shell: 0.33, to: 1.3, wall: Some(3.2), ..Bay::default() },
    ];
    let mut all: Vec<Tube> = sides.iter().flat_map(|s| bays.iter().flat_map(|b| tubes_of(s, b)).collect::<Vec<_>>()).collect();
    all.extend([
        Tube { a: [0.3, 1.1, 2.3], b: [0.95, 1.1, 2.3], power: 0.075, soft: 0.05, up: true, pale: true, roof: false },
        Tube { a: [-0.8, 1.5, 0.2], b: [-0.8, 1.5, 1.1], power: 0.011, soft: 0.02, ..Tube::default() },
        Tube { a: [0.9, 1.9, 0.1], b: [0.9, 1.9, 0.9], power: 0.2, soft: 0.03, up: true, pale: false, roof: true },
    ]);
    all
}
fn sizes(v: &Value) -> Vec<usize> {
    v.as_array().unwrap().iter().map(|n| n.as_u64().unwrap() as usize).collect()
}

#[test]
fn its_rules_are_today_s() {
    let Some(pure) = lines("jumperCabinPure.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut t = Tally::default();
    let (tr, d) = (tray(), &DASH);
    let consts = [
        vec![floor(), bulkhead_at(), LONG, HUNG.x, HUNG.d, HUNG.high, LEAN, THICK, OUT, PASSAGE.half, PASSAGE.high, LEAF.seam, LEAF.thick, LEAF.slide, LEAF.deep],
        DOORS.to_vec(),
        vec![RECESS.low, RECESS.high, RECESS.deep, tr.high, tr.half, tr.over, d.board, d.top, d.cream, d.crest, d.aft, d.front, d.keys],
        DIMMERS.at.concat(),
        vec![DIMMERS.r, DIMMERS.high, DIMMERS.up, DIMMERS.sweep, SEAT.high, SEAT.top, SEAT.half, GROWN],
        WARM.to_vec(),
    ];
    t.held("consts", &consts.concat());
    t.held("lines", &[&WALL[..], &VAULT, &groove(), &HIP, &SHOULDER].concat().concat());
    t.held("spots", &[&spots()[..], &lamps()].concat().concat());
    t.held("seats", &seats().iter().flat_map(|s| [s.x, s.d]).collect::<Vec<_>>());
    let dimmers: Vec<f64> = [[floor(), bulkhead_at()], [0.3, 1.7]].iter().flat_map(|&[f, from]| dimmers_at(f, from)).flat_map(|d| [d.at, d.out, d.across].concat()).collect();
    t.held("dimmers", &dimmers);
    let sides: Vec<f64> =
        [[floor(), bulkhead_at()], [0.2, -0.5]].iter().map(|&[f, at]| sides_of(f, at)).flat_map(|s| [&s.fore.n[..], &[s.fore.d], &s.aft.n, &[s.aft.d]].concat()).collect();
    t.held("sides", &sides);
    let highs = list::<f64>("jumperCabin/pure.highs.f64").unwrap();
    let wall = bulkhead_at();
    t.held("faces", &highs.iter().flat_map(|&h| [fore_face(wall, h), aft_face(wall, h), fore_face(-0.7, h), aft_face(-0.7, h)]).collect::<Vec<_>>());
    let ups = list::<f64>("jumperCabin/pure.ups.f64").unwrap();
    let g = groove();
    t.held("outAt", &[&WALL[..], &VAULT, &g].iter().flat_map(|line| ups.iter().map(|&h| out_at(line, h))).collect::<Vec<_>>());
    let tubes = tubes();
    let flag = |b: bool| f64::from(u8::from(b));
    t.held("tubes", &tubes.iter().flat_map(|t| [&t.a[..], &t.b, &[t.power, t.soft, flag(t.up), flag(t.pale), flag(t.roof)]].concat()).collect::<Vec<_>>());
    let room = Mesh::new(0).inside(Vec::new(), tubes);
    let places = list::<f64>("jumperCabin/pure.places.f64").unwrap();
    t.held("near", &places.chunks(6).flat_map(|c| room.near([c[0], c[1], c[2]], [c[3], c[4], c[5]])).collect::<Vec<_>>());
    sheets(&mut t, &pure[0]);
    t.done("its rules");
}
/// The cut sheet's holes in test fields, shapes' parts in those fields.
fn sheets(t: &mut Tally, pure: &Value) {
    let fields: [(Vec<P2>, P2); 3] = [
        (vec![[-0.648, 1.43], [-0.446, 1.43], [-0.405, 1.3755], [-0.535, 1.226], [-0.648, 1.225]], [-0.441, 1.379]),
        (vec![[0.022, 0.788], [0.2, 0.788], [0.2, 0.906], [0.022, 0.906]], [0.14, 0.85]),
        (vec![[0.0, 0.0], [0.31, 0.02], [0.36, 0.17], [0.12, 0.26], [-0.04, 0.12]], [0.1, 0.1]),
    ];
    let shapes: [Vec<P2>; 4] = [
        vec![[0.05, 0.05], [0.2, 0.04], [0.4, 0.2], [0.1, 0.3]],
        vec![[-0.2, -0.1], [0.5, -0.1], [0.5, 0.4], [-0.2, 0.4]],
        vec![[0.6, 0.6], [0.7, 0.6], [0.7, 0.7]],
        vec![[0.1, 0.1], [0.14, 0.1], [0.14, 0.13], [0.1, 0.14]],
    ];
    let cut: Vec<Vec<Vec<P2>>> = fields.iter().map(|(field, at)| holes(field, *at)).collect();
    let of: Vec<usize> = cut.iter().flat_map(|h| [vec![h.len()], h.iter().map(Vec::len).collect()].concat()).collect();
    assert_eq!(of, sizes(&pure["holesOf"]), "the sheet's holes: as many, of as many corners");
    t.held("holes", &cut.concat().concat().concat());
    let parts: Vec<Vec<P2>> = fields.iter().flat_map(|(field, _)| shapes.iter().map(|s| within(s, field))).collect();
    assert_eq!(parts.iter().map(Vec::len).collect::<Vec<_>>(), sizes(&pure["withinOf"]), "shapes' parts: of as many corners");
    t.held("within", &parts.concat().concat());
}
