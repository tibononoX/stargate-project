//! What crosses the ground marks it (docs/rust-plan/26-tracks.md): the near ground's rings painted again in a small box where a print was left are, to the byte, those painted
//! whole with the print there; and it is pressed into them.
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use draw::tracked::Told;
use world::worlds::Which;

/// The rings that show a print.
const RINGS: usize = 5;
const SIDE: usize = 2048;

#[test]
fn a_box_painted_again_is_the_tile_painted_whole() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    // (A savanna: earth, dry grass; its finest ring painted, for so large a picture.)
    let from = From { place: [0.0, 0.0, 1.7, 0.0, 30.0], on: Some([5.09, 29.93]), hour: Some(12.0), now: Some(1_797_964_495_000.0), clear: true, ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([1920, 1080], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    let whole = |f: &mut Flown, scene: &mut draw::scene::Scene| {
        for painted in 0.. {
            f.frame(&card, &pool, scene, 1.0 / 60.0).expect("a frame");
            if !scene.ground_waits() {
                println!("whole after {painted} frames");
                break;
            }
            assert!(painted < 2000, "its rings are never whole");
        }
    };
    whole(&mut f, &mut scene);
    let eye = [f64::from(f.moment.frame.u_eyeAt.x), f64::from(f.moment.frame.u_eyeAt.z)];
    let read = |scene: &draw::scene::Scene| -> Vec<[Vec<u8>; 2]> {
        (0..RINGS as u32).map(|k| [0, 1].map(|which| scene.kept_ground(&card.device, &card.queue, k, which).expect("a ring"))).collect()
    };
    assert_eq!(scene.rings_kept().start, 0, "the finest ring is kept");
    let bare = read(&scene);
    // (A walk past the eye, and one print on a tile's corner in every ring: the chart's own middle's multiples of 64 m have one.)
    let boot = |x: f64, z: f64, what: u8| Told { at: [x, z], to: [0.6, 0.8], what, press: 1.0, left: 1.0, reach: 0.44, kept: (0.0, f32::INFINITY) };
    let corner = eye.map(|v| (v / 2.0).round() * 2.0);
    let prints: Vec<Told> = (0..6).map(|k| boot(eye[0] + 0.42 * f64::from(k) - 1.0, eye[1] + 0.56 * f64::from(k) - 1.5, (k % 2) as u8)).chain([boot(corner[0], corner[1], 0)]).collect();
    for m in &prints {
        scene.track_left(&card.queue, m);
    }
    whole(&mut f, &mut scene);
    let boxed = read(&scene);
    scene.ground_anew();
    whole(&mut f, &mut scene);
    let anew = read(&scene);
    // (All told at once, as one comes back to a place, is the same as each told as it was left.)
    scene.tracks_told(&card.queue, eye, false, prints.iter().rev().copied());
    scene.ground_anew();
    whole(&mut f, &mut scene);
    assert!(read(&scene) == anew, "told at once");
    for k in 0..RINGS {
        for which in [0, 1] {
            let apart = |a: &[u8], b: &[u8]| a.iter().zip(b).filter(|(a, b)| a != b).count();
            let (changed, off) = (apart(&bare[k][which], &boxed[k][which]), apart(&boxed[k][which], &anew[k][which]));
            println!("ring {k}, {}: {changed} bytes changed by the prints, {off} other than painted whole", ["colour", "shape"][which]);
            assert!(changed > 20, "ring {k}: no print in it");
            assert_eq!(off, 0, "ring {k}");
        }
    }
    // (Deeper by the print under the middle of its ball: a centimetre or so on this ground.)
    let down = |ring: &[u8], at: [f64; 2]| {
        let [x, z] = at.map(|v| (v / (8.0 / SIDE as f64)).floor().rem_euclid(SIDE as f64) as usize);
        let k = 4 * (z * SIDE + x);
        0.25 * f64::from(ring[k + 3]) / 255.0 * (1.0 - f64::from(ring[k + 2]) / 255.0)
    };
    let deeper: Vec<f64> = prints.iter().map(|m| [0, 1].map(|c| m.at[c] + 0.05 * m.to[c])).map(|at| down(&boxed[0][1], at) - down(&bare[0][1], at)).collect();
    println!("deeper by {deeper:.4?} m");
    assert!(deeper.iter().filter(|d| **d > 0.002).count() >= 4 && deeper.iter().all(|d| *d < 0.12), "{deeper:?}");
}
