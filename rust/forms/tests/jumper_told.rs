//! Today's puddle jumper as it is drawn, against today's (`tools/today/answers/jumperDrawn.ts`, from today's real code): its shape's rules; at each
//! of its four levels of detail every mesh its makers build that is still today's (`of_today`), as made and as the renderer hands it to the card (each corner once, its triangles);
//! what the card is told as Play in 3D draws it, call by call (`told`); what one walks on in it (`solid`). Every number the same to the bit, but
//! where said. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
#[path = "jumper_told/tally.rs"]
mod tally;

use forms::jumper::hull::measures::headlight;
use forms::jumper::hull::plates::{AFT_FLAG, AFT_RECESS, FORE_FACE, face_kept, face_out};
use forms::jumper::hull::rear::lintel;
use forms::jumper::hull::{Jumper, STEPS, leaf_at, make_jumper, on_glass, seen, windshield_at};
use forms::jumper::mesh::indexed;
use forms::jumper::ramp::{FOOT, LONG, THICK, door, doorway, hinge, ramp_at, ramp_down};
use forms::jumper::shape::{SHAPE, TRAY, ends, half_at, height_at, section, size};
use forms::jumper::trig::{cos, sin};
use forms::jumper::windshield::{frame, glass, glyph_outlines, smooth};
use serde_json::Value;
use tally::{Tally, flat, num};
use today::{lines, list};

fn pairs(of: &[[f64; 2]]) -> Vec<f64> {
    of.iter().flatten().copied().collect()
}

#[test]
fn its_shape_is_today_s() {
    let Some(shape) = lines("jumperShape.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (t, mut held) = (&shape[0], Tally::default());
    held.held("size", &size(), &flat(&t["size"]));
    let heights: Vec<f64> = flat(&t["heights"]).iter().map(|r| height_at(&SHAPE, *r)).collect();
    held.held("heightAt", &heights, &flat(&t["heightAt"]));
    let ys = flat(&t["ys"]);
    held.held("halfAt", &ys.iter().map(|y| half_at(*y, &SHAPE)).collect::<Vec<_>>(), &flat(&t["halfAt"]));
    let (e, their) = (ends(&SHAPE), &t["ends"]);
    held.held(
        "ends",
        &[&[e.front, e.rear][..], &e.face_out, &e.chin_out, &e.rear_out].concat(),
        &["front", "rear", "faceOut", "chinOut", "rearOut"].iter().flat_map(|k| flat(&their[*k])).collect::<Vec<_>>(),
    );
    held.held("faceAt", &ys.iter().map(|y| e.face_at(*y)).collect::<Vec<_>>(), &flat(&their["faceAt"]));
    held.held("noseAt", &ys.iter().map(|y| e.nose_at(*y)).collect::<Vec<_>>(), &flat(&their["noseAt"]));
    held.held("rearAt", &ys.iter().map(|y| e.rear_at(*y)).collect::<Vec<_>>(), &flat(&their["rearAt"]));
    let r = &t["ramp"];
    held.held("the ramp's hinge, length, thickness", &[&hinge()[..], &[LONG, THICK]].concat(), &[flat(&r["hinge"]), flat(&r["long"]), flat(&r["thick"])].concat());
    held.held("rampDown", &[0.0, 0.1, TRAY.deep, 0.4, 0.77, 3.0].map(ramp_down), &flat(&r["down"]));
    held.held("the door", &pairs(&door()), &flat(&r["door"]));
    held.held("the doorway", &[pairs(&doorway(FOOT)), pairs(&doorway(0.3))].concat(), &[flat(&r["doorway"]), flat(&r["doorwayAt"])].concat());
    held.held("rampAt", &[0.0, 0.3, 1.1, 2.0].iter().flat_map(|t| ramp_at([0.4, 1.3, -3.9], *t)).collect::<Vec<_>>(), &flat(&r["at"]));
    let h = &t["hull"];
    for (name, ours) in [
        ("AFT_FLAG", AFT_FLAG.to_vec()),
        ("AFT_RECESS", AFT_RECESS.to_vec()),
        ("FACE_KEPT", face_kept()),
        ("FACE_OUT", face_out()),
        ("FORE_FACE", FORE_FACE.to_vec()),
        ("LINTEL_PLATE", lintel().0),
        ("HEXAGON_PLATE", lintel().1),
    ] {
        held.held(name, &pairs(&ours), &flat(&h[name]));
    }
    let l = headlight();
    held.held(
        "the headlight",
        &[&[l.half, l.deep, l.shallow][..], &l.at, &l.way, &l.cone].concat(),
        &["half", "deep", "shallow", "at", "way", "cone"].iter().flat_map(|k| flat(&h["HEADLIGHT"][*k])).collect::<Vec<_>>(),
    );
    let (origin, up) = windshield_at();
    held.held("the windshield's place", &[origin, up].concat(), &[flat(&h["WINDSHIELD"]["origin"]), flat(&h["WINDSHIELD"]["up"])].concat());
    held.held("onGlass", &[on_glass(0.0, 2.7), on_glass(-0.8, 2.1), on_glass(0.5, 3.4)].concat(), &flat(&h["onGlass"]));
    held.held("leafAt", &[-0.5, 0.0, 0.3, 1.0, 1.5].iter().flat_map(|o| [leaf_at(1.0, *o), leaf_at(-1.0, *o)]).flatten().collect::<Vec<_>>(), &flat(&h["leafAt"]));
    let w = &t["windshield"];
    held.held("the glass", &pairs(&glass()), &flat(&w["GLASS"]));
    held.held("the frame", &pairs(&frame()), &flat(&w["FRAME"]));
    held.held("smooth", &pairs(&smooth(&[[0.0, 0.0], [1.0, 0.2], [1.5, 1.1], [0.7, 1.9], [0.1, 1.2]], 3)), &flat(&w["smooth"]));
    let glyphs = glyph_outlines();
    let theirs = w["glyphs"].as_array().unwrap();
    assert_eq!(glyphs.len(), theirs.len(), "as many glyphs");
    for (k, (g, t)) in glyphs.iter().zip(theirs).enumerate() {
        held.held(&format!("glyph {k}"), &pairs(&g.outline), &flat(&t["outline"]));
        held.held(&format!("glyph {k}'s hole"), &pairs(g.hole.as_deref().unwrap_or(&[])), &flat(&t["hole"]));
    }
    for (level, step) in STEPS.iter().enumerate() {
        let ours: Vec<f64> = section(&SHAPE, *step, &[], &[]).iter().flat_map(|c| [c.p[0], c.p[1], c.n[0], c.n[1], c.s]).collect();
        held.held(&format!("its section at level {level}"), &ours, &list::<f64>(&format!("jumper/section.{level}.f64")).unwrap());
    }
    let trig = list::<f64>("jumper/trig.f64").unwrap();
    held.held("the sines", &trig.chunks(3).map(|t| sin(t[0])).collect::<Vec<_>>(), &trig.chunks(3).map(|t| t[1]).collect::<Vec<_>>());
    held.held("the cosines", &trig.chunks(3).map(|t| cos(t[0])).collect::<Vec<_>>(), &trig.chunks(3).map(|t| t[2]).collect::<Vec<_>>());
    held.done("the jumper's shape");
}

fn parts(j: &Jumper) -> Vec<(String, &[f32])> {
    let mut all: Vec<(String, &[f32])> =
        vec![("outside".into(), &j.outside), ("fore".into(), &j.fore), ("aft".into(), &j.aft), ("ramp".into(), &j.ramp), ("glass".into(), &j.glass)];
    all.extend(j.pods.iter().enumerate().map(|(k, p)| (format!("pod.{k}"), &p.data[..])));
    all.extend(j.weapons.iter().enumerate().map(|(k, p)| (format!("weapon.{k}"), &p.data[..])));
    all.extend(j.leaves.iter().enumerate().map(|(k, p)| (format!("leaf.{k}"), &p.data[..])));
    all
}
/// What of it is still today's: not its pods, its weapon bays, nor its hull and its cabin's two meshes, open and cut back where the pods' bays are
/// (docs/systems/the-jumper.md, "Why so"; `jumper_ways.rs` holds what must be true of these).
fn of_today(name: &str) -> bool {
    !["outside", "aft", "fore"].contains(&name) && !["pod", "weapon", "glow"].iter().any(|k| name.starts_with(k))
}
fn model(level: usize, case: &Value, held: &mut Tally) -> Jumper {
    let j = make_jumper(&SHAPE, level);
    let mut meshes = 0;
    for (name, data) in parts(&j) {
        meshes += 1;
        if !of_today(&name) {
            continue;
        }
        let what = format!("level {level}, {name}");
        if (name.as_str(), level) == ("fore", 3) {
            // (Its skin's inside, by the hull's section, whose corners at the weapon bays' heads are a hair elsewhere.)
            held.close(&what, data, &list::<f32>(&format!("jumper/{name}.{level}.f32")).unwrap(), 1e-6);
            continue;
        }
        held.floats(&what, data, &list::<f32>(&format!("jumper/{name}.{level}.f32")).unwrap());
        let (corners, triangles) = indexed(data);
        held.floats(&format!("{what}, each corner once"), &corners, &list::<f32>(&format!("jumper/{name}.{level}.corners.f32")).unwrap());
        held.same(&format!("{what}, its triangles"), &triangles, &list::<u32>(&format!("jumper/{name}.{level}.triangles.u32")).unwrap());
        held.numbers += triangles.len();
    }
    assert!(meshes > 7, "level {level}: its meshes");
    held.held(&format!("level {level}, its window's plane"), &[&j.window.n[..], &[j.window.d]].concat(), &[flat(&case["window"]["n"]), vec![num(&case["window"]["d"])]].concat());
    // (What holds it, shut: as big as today's, within what a coarser mesh is off.)
    let ours = [&j.lo[..], &j.hi, &[j.radius], &j.centre].concat();
    let theirs = [flat(&case["box"]["lo"]), flat(&case["box"]["hi"]), vec![num(&case["radius"])], flat(&case["centre"])].concat();
    assert!(ours.iter().zip(&theirs).all(|(a, b)| (a - b).abs() < 0.05), "level {level}, what holds it: {ours:?}, today's {theirs:?}");
    held.same("its leaves' sides", &j.leaves.iter().map(|l| l.side).collect::<Vec<_>>(), &flat(&case["leaves"]));
    for (k, s) in case["sees"].as_array().unwrap().iter().enumerate() {
        let at = flat(&s["at"]);
        let ours = seen(&j, [at[0], at[1], at[2]], num(&s["turn"]), num(&s["door"]));
        held.same(&format!("level {level}, seen from place {k}"), &(ours.fore, ours.aft), &(s["seen"]["fore"].as_bool().unwrap(), s["seen"]["aft"].as_bool().unwrap()));
    }
    j
}

#[test]
fn its_model_is_today_s() {
    let Some(cases) = lines("jumperModel.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut held = Tally::default();
    for (level, case) in cases.iter().enumerate() {
        model(level, case, &mut held);
    }
    held.done("the jumper's model, 4 levels");
}

#[path = "jumper_told/drawn.rs"]
mod drawn;
#[path = "jumper_told/walked.rs"]
mod walked;
#[test]
fn its_drawing_is_today_s() {
    drawn::drawn();
}
#[test]
fn what_one_walks_on_is_today_s() {
    walked::walked();
}
