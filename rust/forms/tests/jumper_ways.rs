//! The puddle jumper's pods and weapon bays, ours since 2026-12-22, after the show's: what must hold of them. Nothing goes through anything on the way
//! but what is held together; the arm goes level, one length out of another; the pinions roll on their racks; the engine's half lies in the other's
//! sleeve and comes out to one nozzle; the pods' bays are open at the hull's rear; what it costs to draw.
#![allow(clippy::unwrap_used)]
use forms::jumper::V3;
use forms::jumper::hull::{Jumper, in_one, make_jumper};
use forms::jumper::mesh::{add, cross, dot, mat, mul, sub};
use forms::jumper::pods::{PARTS, POD_PARTS, Place, PodPart, Ways, arm, mouth, put};
use forms::jumper::shape::{SHAPE, ends, section};
use forms::jumper::side::flank_of;
use forms::jumper::weapons::{WeaponKind, rack, weapon_moved};
use std::collections::{HashMap, HashSet};

type Tri = [V3; 3];
fn triangles(data: &[f32], to: impl Fn(V3) -> V3) -> Vec<Tri> {
    data.chunks_exact(48).map(|t| std::array::from_fn(|i| to(std::array::from_fn(|k| f64::from(t[i * 16 + k]))))).collect()
}
/// Triangles by the cells they are in, so many metres across.
const CELL: f64 = 0.12;
struct Cells<'a> {
    all: &'a [Tri],
    at: HashMap<[i64; 3], Vec<usize>>,
}
fn cell(v: f64) -> i64 {
    (v / CELL).floor() as i64
}
impl<'a> Cells<'a> {
    fn new(all: &'a [Tri]) -> Cells<'a> {
        let mut at: HashMap<[i64; 3], Vec<usize>> = HashMap::new();
        for (i, t) in all.iter().enumerate() {
            let [x, y, z] = [0, 1, 2].map(|k| {
                let of = t.map(|p| p[k]);
                cell(of.iter().copied().fold(f64::MAX, f64::min))..=cell(of.iter().copied().fold(f64::MIN, f64::max))
            });
            for a in x {
                for b in y.clone() {
                    for c in z.clone() {
                        at.entry([a, b, c]).or_default().push(i);
                    }
                }
            }
        }
        Cells { all, at }
    }
    /// Where the edges of these go through its triangles, well within both.
    fn cut_by(&self, edges: &[Tri]) -> Vec<V3> {
        let mut out = Vec::new();
        for t in edges {
            for i in 0..3 {
                let (p, way) = (t[i], sub(t[(i + 1) % 3], t[i]));
                let steps = (dot(way, way).sqrt() / (CELL * 0.4)).ceil().max(1.0);
                let near: HashSet<usize> = (0..=steps as usize).filter_map(|s| self.at.get(&add(p, mul(way, s as f64 / steps)).map(cell))).flatten().copied().collect();
                out.extend(near.into_iter().filter_map(|k| through(p, way, &self.all[k])).filter(|k| (0.002..0.998).contains(k)).map(|k| add(p, mul(way, k))));
            }
        }
        out
    }
}
/// How far along a way from a place it goes through a triangle, clear of its edges.
fn through(p: V3, way: V3, t: &Tri) -> Option<f64> {
    let (a, b) = (sub(t[1], t[0]), sub(t[2], t[0]));
    let h = cross(way, b);
    let d = dot(a, h);
    if d.abs() < 1e-12 {
        return None;
    }
    let s = sub(p, t[0]);
    let q = cross(s, a);
    let (u, v) = (dot(s, h) / d, dot(way, q) / d);
    (u > 0.002 && v > 0.002 && u + v < 0.998).then(|| dot(b, q) / d)
}
fn meeting(a: &[Tri], b: &[Tri]) -> Vec<V3> {
    [Cells::new(b).cut_by(a), Cells::new(a).cut_by(b)].concat()
}
/// What of the ship stands still, by its port side.
fn still(j: &Jumper) -> Vec<Tri> {
    [&j.outside, &j.aft, &j.fore].iter().flat_map(|d| triangles(d, |p| p)).filter(|t| t.iter().any(|p| p[0] > 0.5 && p[1] < 1.6)).collect()
}
fn pod_at(j: &Jumper, places: &[Place; PARTS]) -> Vec<Vec<Tri>> {
    (0..PARTS).map(|k| triangles(&j.pods[k].data, |p| put(&places[k], p))).collect()
}

#[test]
fn a_pod_goes_out_through_nothing() {
    use PodPart::{AftBar, Arm, Engine, ForeBar, Panel, Pinions};
    // (What is held together: the bars on their pins, the pinions in their lugs and in their racks.)
    let held = [(Panel, AftBar), (Panel, ForeBar), (Engine, AftBar), (Engine, ForeBar), (Panel, Pinions), (Arm, Pinions)];
    let (j, ways) = (make_jumper(&SHAPE, 0), Ways::new());
    let hull = still(&j);
    // (The arm's lengths but the plate, whose axle and pinions are the panel's: each clear of the others too.)
    for out in [0.0, 0.08, 0.16, 0.24, 0.32, 0.4, 0.5, 0.6, 0.7, 0.8, 0.9, 1.0] {
        let parts = pod_at(&j, &ways.places(out));
        for a in 0..PARTS {
            let met = meeting(&parts[a], &hull);
            assert!(met.is_empty(), "{out} of the way out, its {:?} is through the hull at {:.3?}", POD_PARTS[a], met[0]);
            for b in a + 1..PARTS {
                if !held.contains(&(POD_PARTS[a], POD_PARTS[b])) {
                    let met = meeting(&parts[a], &parts[b]);
                    assert!(met.is_empty(), "{out} of the way out, its {:?} is through its {:?} at {:.3?}", POD_PARTS[a], POD_PARTS[b], met[0]);
                }
            }
        }
    }
}
#[test]
fn a_weapon_bay_s_panel_goes_out_through_nothing() {
    let (j, ways) = (make_jumper(&SHAPE, 0), Ways::new());
    let hull = still(&j);
    let pods: Vec<Vec<Tri>> = [0.0, 0.2, 0.5, 1.0].iter().map(|out| pod_at(&j, &ways.places(*out)).concat()).collect();
    // (From where it has slipped aft, clear of its seam.)
    for out in [0.08, 0.14, 0.2, 0.4, 0.6, 0.8, 1.0] {
        for w in j.weapons.iter().filter(|w| w.side > 0.0) {
            let by = weapon_moved(w.part, w.side, out);
            let part = triangles(&w.data, |p| add(p, by));
            for (what, other) in std::iter::once(("the hull", &hull)).chain(pods.iter().map(|p| ("a pod", p))) {
                let met = meeting(&part, other);
                assert!(met.is_empty(), "{out} of the way out, its {:?} part is through {what} at {:.3?}", w.part, met[0]);
            }
        }
    }
    assert_eq!(rack::ROWS.len(), 3, "three drones a side (the owner, 2026-12-22)");
    assert!(weapon_moved(WeaponKind::Middle, -1.0, 1.0)[0] < 0.0, "the starboard one to starboard");
}
#[test]
fn its_arm_goes_level_one_length_out_of_another() {
    assert!(arm::fits_in_well(), "shut, all of it in the well; out, its root's inner end still there");
    let ways = Ways::new();
    let mut last = [0.0; 4];
    for k in 0..=100 {
        let places = ways.places(f64::from(k) / 100.0);
        let now = [PodPart::Casing, PodPart::Flare, PodPart::Knuckle, PodPart::Arm].map(|part| {
            let p = places[part as usize];
            assert!((p.x[0] - 1.0).abs() < 1e-12 && p.at[1].abs() < 1e-12 && p.at[2].abs() < 1e-12, "{part:?} level: {p:?}");
            p.at[0]
        });
        assert!(now[0] <= now[1] + 1e-12 && now[1] <= now[2] + 1e-12 && now[2] <= now[3] + 1e-12 && (0..4).all(|i| now[i] >= last[i] - 1e-12), "{now:?} after {last:?}");
        last = now;
    }
    assert!((last[3] - forms::jumper::pods::places::REACH).abs() < 1e-9);
}
#[test]
fn its_pinions_roll_on_their_racks() {
    // Where a tooth meets the rack, the pinion and the panel go the same way: what slips is a sliver of what is climbed.
    let ways = Ways::new();
    let axle = ways.axle();
    let (mut climbed, mut slipped) = (0.0, 0.0);
    for k in 200..1000 {
        let [a, b] = [k, k + 1].map(|k| ways.places(f64::from(k) / 1000.0));
        let (panel, pinion) = (PodPart::Panel as usize, PodPart::Pinions as usize);
        let hub = put(&a[pinion], [axle[0], axle[1], 0.0]);
        // (The panel's own place under the hub, and how it has gone by the hub meanwhile.)
        let gone = |at: V3, part: usize| sub(put(&b[part], unput(&a[part], at)), at);
        let by = sub(gone(hub, panel), gone(hub, pinion));
        let l = dot(by, by).sqrt();
        if l < 1e-6 {
            continue;
        }
        // (The racks are out from the hub, square to that.)
        let square = mul([by[1], -by[0], 0.0], 1.0 / l);
        let out = if square[0] > 0.0 { square } else { mul(square, -1.0) };
        let teeth = add(hub, mul(out, arm::PITCH));
        let slip = sub(gone(teeth, panel), gone(teeth, pinion));
        climbed += l;
        slipped += dot(slip, slip).sqrt();
    }
    assert!(climbed > 0.25 && slipped < climbed * 0.02, "climbed {climbed}, slipped {slipped}");
}
fn unput(m: &Place, p: V3) -> V3 {
    let d = sub(p, m.at);
    [dot(m.x, d), dot(m.y, d), dot(m.z, d)]
}
#[test]
fn its_engine_s_two_halves_make_one_nozzle() {
    let (j, ways) = (make_jumper(&SHAPE, 0), Ways::new());
    let aft = |parts: &[Vec<Tri>], part: PodPart| parts[part as usize].iter().flatten().map(|p| p[2]).fold(f64::MAX, f64::min);
    let [shut, out] = [0.0, 1.0].map(|o| pod_at(&j, &ways.places(o)));
    assert!(aft(&shut, PodPart::Half) > aft(&shut, PodPart::Engine) + 0.03, "shut, within the other's plate");
    assert!((aft(&out, PodPart::Half) - aft(&out, PodPart::Engine)).abs() < 1e-5, "out, their faces level");
}
#[test]
fn its_pods_bays_are_open_at_the_hull_s_rear() {
    let j = make_jumper(&SHAPE, 0);
    let all = triangles(&in_one(&j, 0.0, 1.0, 0.0, 0.0), |p| p);
    for side in [1.0, -1.0] {
        let first = all.iter().filter_map(|t| through([side * 1.48, 0.8, -9.0], [0.0, 0.0, 1.0], t)).filter(|k| *k > 0.0).fold(f64::MAX, f64::min) - 9.0;
        assert!(first > -1.0 && first < 1.0, "from behind one sees in as far as {first}");
    }
}
/// Shut, nothing is seen into a pod's bay by its mouth in the hull's rear, but through the seams round what closes it (the owner, 2026-12-25: "needs to
/// fully enclose on the back"); out, one sees in.
#[test]
fn its_pods_shut_close_their_bays_at_the_rear() {
    let j = make_jumper(&SHAPE, 0);
    let mouth = mouth(&flank_of(&SHAPE, &section(&SHAPE, 0.04, &[], &[])));
    let across = |y: f64| mouth.windows(2).find(|w| w[0][1] < y && y <= w[1][1]).map(|w| w[0][0] + (w[1][0] - w[0][0]) * (y - w[0][1]) / (w[1][1] - w[0][1]));
    let seen = |out: f64| {
        let near: Vec<Tri> = triangles(&in_one(&j, 0.0, out, 0.0, 0.0), |p| p).into_iter().filter(|t| t.iter().any(|p| p[0] > 1.2 && p[2] < 1.0)).collect();
        let (mut open, mut all) = (0, 0);
        for a in 0..40 {
            for b in 0..60 {
                let y = mouth[0][1] + (mouth[mouth.len() - 1][1] - mouth[0][1]) * (f64::from(b) + 0.5) / 60.0;
                let Some(x0) = across(y) else { continue };
                let x = x0 + (1.64 - x0) * (f64::from(a) + 0.5) / 40.0;
                let first = near.iter().filter_map(|t| through([x, y, -9.0], [0.0, 0.0, 1.0], t)).filter(|k| *k > 0.0).fold(f64::MAX, f64::min) - 9.0;
                all += 1;
                open += i32::from(first > ends(&SHAPE).rear_at(y) + 0.1);
            }
        }
        f64::from(open) / f64::from(all)
    };
    let [shut, out] = [seen(0.0), seen(1.0)];
    println!("of its mouth, seen into: shut {shut:.3}, out {out:.3}");
    assert!(shut < 0.12 && out > 0.75, "shut {shut}, out {out}");
}
#[test]
fn what_it_costs_to_draw() {
    let all: Vec<usize> = (0..4).map(|level| in_one(&make_jumper(&SHAPE, level), 0.0, 0.0, 0.0, 0.0).len() / 48).collect();
    println!("its triangles, by level of detail: {all:?}");
    assert!(all[0] <= 100_000 && all[1] <= 70_000 && all[2] <= 40_000 && all[3] <= 14_000, "{all:?}");
}

/// Who sits in it is lit by the lamps near by as his seat is, on the mean: the seats' own numbers against those his program is told (`fallsAboard_`).
#[test]
fn who_sits_in_it_is_told_the_lamps_near_by_as_his_seat_is() {
    let j = make_jumper(&SHAPE, 0);
    let shader = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/../draw/shaders/made/flora.wgsl")).expect("its shader");
    let mut wrong = Vec::new();
    for (name, room) in [("NEAR_FORE_", &j.fore), ("NEAR_AFT_", &j.aft)] {
        let (mut lit, mut all) = ([0.0f64; 2], 0.0);
        for t in room.chunks_exact(48).filter(|t| f64::from(t[13]) == mat::SEAT) {
            let p = |k: usize| -> [f64; 3] { std::array::from_fn(|c| f64::from(t[16 * k + c])) };
            let (a, b, c) = (p(0), p(1), p(2));
            let across = cross(sub(b, a), sub(c, a));
            let area = 0.5 * dot(across, across).sqrt();
            for k in 0..2 {
                lit[k] += area / 3.0 * (0..3).map(|q| f64::from(t[16 * q + 9 + k])).sum::<f64>();
            }
            all += area;
        }
        let mean = lit.map(|v| v / all);
        let told = shader.lines().find_map(|l| l.strip_prefix(&format!("const {name}: vec2f = vec2f("))).expect("told there");
        let told: Vec<f64> = told.trim_end_matches(");").split(", ").map(|v| v.parse().expect("a number")).collect();
        println!("{name}: {mean:?} over {all:.1} m2, told {told:?}");
        if all < 1.0 || (0..2).any(|k| (mean[k] - told[k]).abs() >= 0.01) {
            wrong.push(name);
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}: not what the seats are lit by, told above");
}
