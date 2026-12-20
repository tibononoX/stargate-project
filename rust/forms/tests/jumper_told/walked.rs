//! What one walks on in the jumper, against today's (`ships/solid.ts`). (A thing's numbers are read by their names' order, as the answers are.)
use super::tally::{Tally, flat, num};
use forms::jumper::hull::make_jumper;
use forms::jumper::shape::SHAPE;
use forms::jumper::solid::{CELL, Floor, GAP, SLIM, SOLID_LEVEL, Solid, WALKED, band_of, clear_for, plate_of, seat_boxes, solid_now, solid_of, swept_by};
use serde_json::Value;
use today::{lines, list};

fn boxes(all: &[Solid]) -> Vec<f64> {
    all.iter().flat_map(|b| [b.low, b.top, b.x0, b.x1, b.z0, b.z1]).collect()
}
fn floors(all: &[Floor]) -> Vec<f64> {
    all.iter().flat_map(|b| [b.top0, b.top1, b.x0, b.x1, b.z0, b.z1]).collect()
}
fn v3(v: &Value) -> [f64; 3] {
    let all = flat(v);
    [all[0], all[1], all[2]]
}
pub fn walked() {
    let Some(solid) = lines("jumperSolid.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (t, mut held) = (&solid[0], Tally::default());
    let (stands, down) = (num(&t["stands"]), num(&t["down"]));
    let s = solid_of(&make_jumper(&SHAPE, SOLID_LEVEL), stands, down);
    held.held("its numbers", &[CELL, GAP, SLIM[2], SLIM[1], SLIM[0], SLIM[3], WALKED, band_of(stands)[0]], &flat(&t["consts"]));
    held.held("its seats", &boxes(&seat_boxes()), &flat(&t["seats"]));
    held.held("its columns' plan", &[s.cells.nx as f64, s.cells.nz as f64, s.cells.x0, s.cells.z0], &flat(&t["cells"]));
    held.same("its columns", &s.cells.at, &list::<u32>("jumper/solid.at.u32").unwrap());
    held.floats("its columns' runs", &s.cells.runs, &list::<f32>("jumper/solid.runs.f32").unwrap());
    held.held("what never moves", &boxes(&s.fixed), &flat(&t["fixed"]));
    held.held("its tops", &floors(&s.tops), &flat(&t["tops"]));
    for (ours, theirs) in s.leaves.iter().zip(t["leaves"].as_array().unwrap()) {
        held.held("a leaf of its door", &[&[ours.side][..], &boxes(&ours.boxes)].concat(), &flat(&serde_json::json!([theirs["side"], theirs["boxes"]])));
    }
    held.held("its ramp shut", &boxes(&s.shut), &flat(&t["shut"]));
    held.held("its floors", &floors(&s.floors), &flat(&t["floors"]));
    held.held("its ramp down", &floors(&[s.deck]), &flat(&t["deck"]));
    held.held("what its ramp sweeps", &boxes(&[swept_by(&s)]), &flat(&t["swept"]));
    for (k, (place, runs)) in t["places"].as_array().unwrap().iter().zip(t["runs"].as_array().unwrap()).enumerate() {
        let at = flat(place);
        let ours: Vec<f64> = s.cells.runs_at(at[0], at[1]).iter().map(|v| f64::from(*v)).collect();
        held.held(&format!("the runs at place {k}"), &ours, &flat(runs));
    }
    for p in t["plates"].as_array().unwrap() {
        let (b, f) = plate_of(&s, num(&p["turn"]));
        held.held(&format!("its plate turned {}", p["turn"]), &[boxes(&b), floors(&f)].concat(), &flat(&serde_json::json!([p["boxes"], p["floors"]])));
    }
    for n in t["now"].as_array().unwrap() {
        let now = solid_now(&s, num(&n["turn"]), num(&n["door"]));
        let what = format!("as it is, its ramp turned {}, its door open {}", n["turn"], n["door"]);
        assert!(now.floors.ends_with(&s.tops) && now.boxes.starts_with(&s.fixed) && now.boxes.ends_with(&now.moving), "{what}: its own again");
        let ours = [floors(&now.floors[..now.floors.len() - s.tops.len()]), boxes(&now.moving), boxes(&now.ramp), boxes(&now.door)].concat();
        held.held(&what, &ours, &flat(&serde_json::json!([n["floors"], n["moving"], n["ramp"], n["leaves"]])));
    }
    let moving = [solid_now(&s, 0.0, 0.0).moving, solid_now(&s, down, 1.0).moving, solid_now(&s, 0.6, 0.4).moving];
    let clear: Vec<f64> = t["clear"]
        .as_array()
        .unwrap()
        .iter()
        .map(|c| clear_for(&s, &moving[c["which"].as_u64().unwrap() as usize], v3(&c["from"]), v3(&c["way"]), num(&c["far"]), num(&c["keep"])))
        .collect();
    held.held("how far a camera goes back", &clear, &t["clear"].as_array().unwrap().iter().map(|c| num(&c["clear"])).collect::<Vec<_>>());
    held.done("what one walks on in the jumper");
}
