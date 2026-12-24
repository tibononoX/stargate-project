//! Waters to stand by (the sound's plan, S4): a brook, a stream, a great river, a lake's shore, three beaches.
use sound::beds::{BARE, Of, Patch, Water};
use sound::covers::COVERS;
use sound::foley::Ground;

use crate::Scene;

fn cover(name: &str) -> Of {
    Of::Cover(COVERS.iter().position(|c| c.name == name).unwrap_or(0) as u8)
}
/// Running water through a cover, winding about a line so far north, that carries so much, half so wide.
fn running(of: &'static str, carries: f32, half: f32, north: f32) -> crate::Ground {
    let c = cover(of);
    let bends = half * 3.0;
    let line = move |e: f32| north + bends * (e / (9.0 * half)).sin();
    Box::new(move |e, n| {
        let off = (-200..=200).map(|k| k as f32 * 0.5 * half).map(|x| x.hypot(line(e + x) - n)).fold(f32::INFINITY, f32::min);
        Patch { water: Water::River(carries), away: (off - half).max(0.0), of: c, ..BARE }
    })
}
/// Still water or the sea from so far east on, over a shore that slopes so much, of that ground.
fn shore(water: Water, of: &'static str, east: f32, ground: Ground) -> crate::Ground {
    let c = cover(of);
    Box::new(move |e, n| {
        let edge = east + 0.12 * east * (n / 25.0).sin();
        let wet = e > edge;
        Patch { water: if wet { water } else { Water::Dry }, over: 0.05 * (edge - e), ground: Some(if wet { Ground::Water } else { ground }), of: c, ..BARE }
    })
}
pub fn scenes() -> Vec<Scene> {
    let scene = |name, land| Scene::new("water", name, land);
    vec![
        scene("a brook, five steps off", running("meadows", 0.13, 2.0, 6.0)),
        // (Toward it, then along it, and away: with the eyes shut.)
        Scene {
            lasts: 30.0,
            walks: |t| [(1.4 * (t - 8.0)).clamp(0.0, 21.0), 1.2 * t.min(8.0) - 1.2 * (t - 23.0).max(0.0)],
            ..scene("a walk to a brook and along it", running("meadows", 0.13, 2.0, 18.0))
        },
        scene("a stream", running("meadows", 0.42, 6.0, 14.0)),
        scene("a great river", running("meadows", 0.9, 60.0, 72.0)),
        Scene { breeze: 7.0, ..scene("a lake's shore in a breeze", shore(Water::Lake, "meadows", 5.0, Ground::Grass)) },
        Scene { lasts: 24.0, ..scene("a sand beach", shore(Water::Sea, "beach", 14.0, Ground::Sand)) },
        Scene { lasts: 24.0, ..scene("a shingle beach", shore(Water::Sea, "beach", 14.0, Ground::Gravel)) },
        Scene { lasts: 24.0, ..scene("a rocky shore", shore(Water::Sea, "bare rock", 14.0, Ground::Rock)) },
    ]
}
