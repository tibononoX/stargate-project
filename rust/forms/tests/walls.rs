//! Caves' walls as their rock is built (docs/rust-plan/27-caves.md, C12): whole, the same for every player, and never in the way of whoever walks by their sheets.
#![allow(clippy::unwrap_used)]
use forms::caves::drips::{laid, rooted};
use forms::caves::field::{Field, Land};
use forms::caves::halls::Halls;
use forms::caves::nets::{Net, net};
use forms::caves::mesh::met_over;
use forms::caves::sheets::{Drip, Hollowed};
use forms::caves::tube::{Mouth, Tube};
use std::collections::HashMap;

/// So much land lies over them, m.
const DEEP: f64 = 60.0;

/// A cave of each seed, limestone's and lava's by turns; from a hillside, or where its roof fell in.
fn caves(many: u32) -> impl Iterator<Item = (u32, bool, Box<dyn Hollowed>)> {
    (0..many).map(|seed| {
        let mouth = if seed % 3 == 0 { Mouth::Fallen { deep: 7.0 + f64::from(seed % 5), leans: [0.0; 2] } } else { Mouth::Hillside { face: 11.0, aside: 0.0 } };
        let lava = seed % 2 == 1;
        (seed, lava, if lava { Box::new(Tube::new(seed, 9.81, mouth)) as Box<dyn Hollowed> } else { Box::new(Halls::new(seed, 9.81, mouth, 0.8)) })
    })
}
fn walls(seed: u32, lava: bool, of: &dyn Hollowed) -> Net {
    net(&Field::new(of, (seed, lava), Land::over(of, |at| vec![DEEP; at.len()])))
}

/// The places round one, so far off each way.
fn round([x, z]: [f64; 2], off: f64) -> impl Iterator<Item = [f64; 2]> {
    [-off, 0.0, off].into_iter().flat_map(move |a| [-off, 0.0, off].map(|b| [x + a, z + b]))
}

/// Every edge has a face on either side, or one saw out through it; as many triangles as a card draws at ease.
#[test]
fn its_walls_are_whole() {
    let mut most = 0;
    for (seed, lava, cave) in caves(10) {
        let w = walls(seed, lava, &*cave);
        let at = |k: u32| w.corners[k as usize].at.map(f32::to_bits);
        let mut edges: HashMap<_, i32> = HashMap::new();
        for f in &w.faces {
            for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])].map(|(a, b)| (at(a), at(b))) {
                *edges.entry(if a < b { (a, b) } else { (b, a) }).or_default() += if a < b { 1 } else { -1 };
            }
        }
        let open = edges.values().filter(|v| **v != 0).count();
        println!("{seed}: {} triangles, {} corners, {} places asked", w.faces.len(), w.corners.len(), w.asked);
        assert_eq!(open, 0, "{seed}: edges with nothing on their other side");
        most = most.max(w.faces.len());
    }
    assert!(most < 350_000, "{most} triangles");
}

/// Whoever walks is stopped by the sheets: the rock is never within them, or one walked through it; and it goes back from them here and there.
#[test]
fn none_of_its_rock_is_in_the_way() {
    for (seed, lava, cave) in caves(8) {
        let w = walls(seed, lava, &*cave);
        let (mut worst, mut back) = (0.0f64, 0);
        for c in &w.corners {
            let [x, y, z] = c.at.map(f64::from);
            // (Across its way out there is a wall that the land's own walls leave out.)
            if cave.line().beside([x, z])[0] < 1.0 {
                continue;
            }
            match cave.at([x, z]) {
                // (Between its floor and its roof, as far in as that is from the nearer; not by an upright wall, with none of its room on some side.)
                Some(h) => {
                    let within = |at: [f64; 2]| cave.at(at).map_or(0.0, |h| (y - h.floor).min(h.roof - y));
                    worst = worst.max(round([x, z], 0.2).map(within).fold(f64::MAX, f64::min));
                    back += usize::from(y > h.roof + 0.3);
                }
                None => back += 1,
            }
        }
        let share = back as f64 / w.corners.len() as f64;
        println!("{seed}: {worst:.3} m within its sheets at the most, {share:.2} of it gone back");
        assert!(worst < 0.2, "{seed}: a wall {worst:.2} m within its room");
        assert!((0.02..0.8).contains(&share), "{seed}: {share:.2}");
    }
}

/// What hangs hangs from the roof that was made: its root's end is in the rock all round, its tip where its cave has it.
#[test]
fn what_hangs_is_rooted_in_its_roof() {
    let (mut all, mut out) = (0, 0);
    for (seed, lava, cave) in caves(8).filter(|c| !c.1) {
        let w = walls(seed, lava, &*cave);
        for d in cave.drips() {
            let h = cave.at(d.at).unwrap();
            let Some((now, by)) = rooted(d, h, (&w.corners, &w.faces)) else { continue };
            assert!(((by.roof - now.hangs) - (h.roof - d.hangs)).abs() < 1e-9, "{seed}: its tip moved, {d:?}");
            let (mut corners, mut faces) = (Vec::new(), Vec::new());
            laid(&Drip { rises: 0.0, ..now }, by, 7, &mut corners, &mut faces);
            let end = corners.iter().map(|c| c.at[1]).fold(f32::MIN, f32::max);
            for c in corners.iter().filter(|c| c.at[1] > end - 1e-4) {
                let roof = met_over((&w.corners, &w.faces), [c.at[0], c.at[2]].map(f64::from), f64::midpoint(h.floor, h.roof));
                all += 1;
                out += usize::from(roof.is_none_or(|r| r > f64::from(end)));
            }
        }
    }
    println!("{out} of {all} of their roots' corners in the air");
    assert!(all > 300 && out * 50 < all, "{out} of {all}");
}

/// None of it goes back where little land lies over it: at its mouth its edge is its sheets', which the hole in the land is cut by.
#[test]
fn its_mouth_is_as_its_sheets() {
    for (seed, lava, cave) in caves(6) {
        // (The land half as high as its roof, and none beside it: all of its upper half stands out.)
        let over = |at: &[[f64; 2]]| at.iter().map(|at| cave.at(*at).map_or(-100.0, |h| (h.floor + h.roof) / 2.0)).collect();
        let w = net(&Field::new(&*cave, (seed, lava), Land::over(&*cave, over)));
        for c in &w.corners {
            let [x, y, z] = c.at.map(f64::from);
            // (By the highest its roof is within two hands' breadth: by its walls it falls steeply, and in steps where its face hangs over.)
            if let Some(roof) = round([x, z], 0.6).filter_map(|at| cave.at(at)).map(|h| h.roof).reduce(f64::max) {
                // (That land falls off a cliff at its walls, and is known each metre alone: so much is that.)
                assert!(y < roof + 0.5, "{seed}: {:.2} m over its roof", y - roof);
            }
        }
    }
}

/// The same to the bit made twice: every player's own is the same one.
#[test]
fn a_cave_s_walls_are_everybody_s() {
    for (seed, lava, cave) in caves(2) {
        let [a, b] = [walls(seed, lava, &*cave), walls(seed, lava, &*cave)];
        assert!(a.faces == b.faces && a.corners == b.corners, "{seed}");
    }
}
