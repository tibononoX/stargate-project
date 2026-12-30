//! How open the places by a thing are to the light all round (`forms::nooks`), and the two ships' own (`forms::teltak::nooks`, `forms::jumper::nooks`).
#![allow(clippy::unwrap_used)]
use forms::jumper::hull::make_jumper;
use forms::jumper::hull::measures::{POCKET_DEEP, SUNK, face_surface};
use forms::jumper::mesh::mat;
use forms::jumper::shape::{SHAPE, ends};
use forms::jumper::{V3, nooks as jumper};
use forms::nooks::{Field, Tri, open_by, read, room_for, toward};
use forms::teltak::moves::stands_lower;
use forms::teltak::nooks::{FIELDS, stands};

const UP: V3 = [0.0, 1.0, 0.0];
/// A room's worth of places, 8 cm apart, about its middle, its foot at 0.
const ROOM: Field = Field { at: [-2.0, 0.0, -2.0], cell: 0.08, size: [50, 40, 50], over: 0, fades: 1.0, mirrored: false, grounded: false, laid: [0, 0] };

/// A flat piece by its four corners, seen from where they go round against the clock.
fn flat([a, b, c, d]: [V3; 4]) -> [Tri; 2] {
    [[a, b, c], [a, c, d]]
}
/// A level piece at that height, seen from above, or from below.
fn level([x0, x1]: [f64; 2], y: f64, [z0, z1]: [f64; 2], above: bool) -> [Tri; 2] {
    let c = [[x0, y, z0], [x0, y, z1], [x1, y, z1], [x1, y, z0]];
    flat(if above { c } else { [c[3], c[2], c[1], c[0]] })
}
/// An upright one across the ship at that place along it, seen from ahead of it, or from behind.
fn wall([x0, x1]: [f64; 2], [y0, y1]: [f64; 2], z: f64, ahead: bool) -> [Tri; 2] {
    let c = [[x0, y0, z], [x1, y0, z], [x1, y1, z], [x0, y1, z]];
    flat(if ahead { c } else { [c[3], c[2], c[1], c[0]] })
}
fn of(f: &Field, all: &[[Tri; 2]]) -> forms::nooks::Open {
    open_by(f, all.iter().flatten().copied())
}

#[test]
fn a_plain_face_is_open_whichever_way_it_is_turned() {
    let open = of(&ROOM, &[level([-2.0, 2.0], 0.5, [-2.0, 2.0], true)]);
    let flat_ = read(&ROOM, &open, [0.1, 0.5, 0.2], UP)[0];
    assert!(flat_ > 0.97, "a floor by itself shades itself: {flat_}");
    // (One that leans by as much one way as the other: the worst for six ways.)
    let n = [0.0, 0.5f64.sqrt(), 0.5f64.sqrt()];
    let c = [[-2.0, 0.2, 1.4], [2.0, 0.2, 1.4], [2.0, 2.6, -1.0], [-2.0, 2.6, -1.0]];
    let open = of(&ROOM, &[flat(c)]);
    let leans = read(&ROOM, &open, [0.0, 1.4, 0.2], n)[0];
    assert!(leans > 0.9, "a slope by itself shades itself: {leans}");
}
#[test]
fn a_corner_is_dark_and_the_middle_of_the_floor_is_not() {
    let open = of(&ROOM, &[level([-2.0, 2.0], 0.5, [-2.0, 2.0], true), wall([-2.0, 2.0], [0.5, 3.2], -1.5, true)]);
    let at = |far: f64| read(&ROOM, &open, [0.0, 0.5, -1.5 + far], UP)[0];
    let all = [0.05, 0.2, 0.5, 1.0, 2.5].map(at);
    println!("from its foot out: {all:.2?}");
    assert!(all.windows(2).all(|w| w[1] >= w[0] - 0.01), "darker further from the corner: {all:.2?}");
    // (What it truly comes to there, summed by 400,000 looks one by one.)
    let summed = [0.600, 0.739, 0.863, 0.945, 0.995];
    assert!(all.iter().zip(summed).all(|(a, b)| (a - b).abs() < 0.05), "{all:.3?}, not {summed:?}");
}
#[test]
fn nothing_comes_through_a_thin_wall() {
    // (A wall two centimetres thick, a shelf against its far side.)
    let both = [wall([-2.0, 2.0], [0.0, 3.2], 0.0, true), wall([-2.0, 2.0], [0.0, 3.2], -0.02, false)];
    let shelf = [level([-2.0, 2.0], 1.4, [-1.0, -0.02], true), level([-2.0, 2.0], 1.36, [-1.0, -0.02], false)];
    let (bare, by) = (of(&ROOM, &both), of(&ROOM, &[both[0], both[1], shelf[0], shelf[1]]));
    let ahead = |o| read(&ROOM, o, [0.0, 1.45, 0.0], [0.0, 0.0, 1.0])[0];
    assert!(ahead(&bare) > 0.95 && (ahead(&bare) - ahead(&by)).abs() < 0.02, "{} then {}", ahead(&bare), ahead(&by));
    let behind = |o| read(&ROOM, o, [0.0, 1.45, -0.02], [0.0, 0.0, -1.0])[0];
    assert!(behind(&by) < behind(&bare) - 0.2, "the shelf shades its own side: {} then {}", behind(&bare), behind(&by));
}
#[test]
fn the_ground_is_dark_under_what_stands_over_it() {
    let f = Field { grounded: true, fades: 2.0, ..ROOM };
    let slab = [level([-2.0, 2.0], 0.5, [-2.0, 0.0], false), level([-2.0, 2.0], 0.7, [-2.0, 0.0], true)];
    let open = of(&f, &slab);
    let ground = |z: f64, y: f64| read(&f, &open, [0.0, y, z], [0.0, -1.0, 0.0])[1];
    let (under, edge, beside) = (ground(-1.2, 0.5), ground(0.0, 0.5), ground(1.5, 0.5));
    println!("of the ground's light: under it {under:.2}, at its edge {edge:.2}, beside it {beside:.2}");
    // (The same, each look by 120 more from where it meets the ground.)
    let summed = [0.476, 0.696, 0.985];
    assert!([under, edge, beside].iter().zip(summed).all(|(a, b)| (a - b).abs() < 0.05), "{under:.3} {edge:.3} {beside:.3}, not {summed:?}");
}
#[test]
fn its_two_sides_are_one_told_once() {
    let half = Field { at: [0.0, 0.0, -2.0], size: [25, 40, 50], mirrored: true, ..ROOM };
    let all = [level([-2.0, 2.0], 0.5, [-2.0, 2.0], true), level([0.4, 1.4], 1.2, [-1.0, 1.0], false), level([-1.4, -0.4], 1.2, [-1.0, 1.0], false)];
    let (whole, told) = (of(&ROOM, &all), of(&half, &all));
    assert_eq!(told.ahead.len(), 25 * 40 * 50);
    for x in [-1.6, -0.9, -0.2, 0.3, 1.1] {
        let [a, b] = [read(&ROOM, &whole, [x, 0.5, 0.3], UP)[0], read(&half, &told, [x, 0.5, 0.3], UP)[0]];
        assert!((a - b).abs() < 0.02, "at {x}: {a} and {b}");
    }
    // (Told from half a metre out alone, as the jumper's sides are: the same there.)
    let out = Field { at: [half.cell * 6.0, 0.0, -2.0], size: [19, 40, 50], ..half };
    let sides = of(&out, &all);
    for x in [-1.6, -0.9, 0.7, 1.1] {
        let [a, b] = [read(&half, &told, [x, 0.5, 0.3], UP)[0], read(&out, &sides, [x, 0.5, 0.3], UP)[0]];
        assert!((a - b).abs() < 0.004, "told from {:.2} out, at {x}: {a} and {b}", out.at[0]);
    }
}

/// A ship, where its shaders are told its grids, those, and what stands in each.
type Ship = (&'static str, &'static str, [Field; 3], [Vec<Tri>; 3]);
fn ships() -> [Ship; 2] {
    [("the Tel'tak", "teltak_nooks.wgsl", FIELDS, stands()), ("the jumper", "jumper_nooks.wgsl", jumper::FIELDS, jumper::stands())]
}
/// How far what stands in a field goes, each way.
fn span(all: &[Tri]) -> [[f64; 2]; 3] {
    [0, 1, 2].map(|k| all.iter().flatten().fold([f64::INFINITY, f64::NEG_INFINITY], |[a, b], p| [a.min(p[k]), b.max(p[k])]))
}
#[test]
fn the_grids_hold_the_ship() {
    for (k, (ship, _, fields, all)) in ships().iter().enumerate() {
        for (j, (f, all)) in fields.iter().zip(all).enumerate() {
            for (i, [lo, hi]) in span(all).into_iter().enumerate() {
                let (from, to) = (f.at[i], f.at[i] + f.cell * f.size[i] as f64);
                // (A place or more round it, or a face at its edge would read what is beyond; the ground is its landed one's foot.)
                let foot = (i == 0 && f.mirrored) || (i == 1 && f.grounded);
                // (The jumper's sides out: told no further than its bays go.)
                let ahead = (k, j, i) == (1, 1, 2);
                let to = to + if i == 1 { f.cell * f.over as f64 } else { 0.0 };
                assert!(foot || from <= lo - f.cell, "{ship}, field {j}, {i}: from {from:.2}, the ship from {lo:.2}");
                assert!(ahead || to >= hi + f.cell, "{ship}, field {j}, {i}: to {to:.2}, the ship to {hi:.2}");
            }
        }
        // (None over another in the picture they share.)
        for (j, a) in fields.iter().enumerate() {
            for b in &fields[j + 1..] {
                let apart = |i: usize, na: usize, nb: usize| a.laid[i] + na <= b.laid[i] || b.laid[i] + nb <= a.laid[i];
                assert!(apart(0, 2 * a.size[0], 2 * b.size[0]) || apart(1, a.size[1], b.size[1]), "{ship}: {a:?} over {b:?}");
            }
        }
        // (No picture of three ways is larger than 2,048 each way, on any card.)
        let size = room_for(fields);
        println!("{ship}: {size:?}, {} MB", size.iter().product::<usize>() * 4 / 1_000_000);
        assert!(size.iter().all(|n| *n <= 2048) && size.iter().product::<usize>() * 4 < 60_000_000, "{ship}: {size:?}");
    }
    // (Landed, its lowest places are on the ground: its skids 12 cm in that, `sim::craft::teltak::SINKS`.)
    assert!((FIELDS[1].at[1] - stands_lower() - 0.124).abs() < 0.01, "{}", stands_lower());
}
#[test]
fn the_shaders_have_the_same_grids() {
    for (ship, file, fields, _) in ships() {
        let text = std::fs::read_to_string(format!("../draw/shaders/{file}")).unwrap();
        let told: Vec<Vec<f64>> = text
            .lines()
            .filter(|l| l.contains(": Nook_ = Nook_("))
            .map(|l| {
                let l = l.split("= Nook_(").nth(1).unwrap().replace("vec3f", "").replace("vec2f", "");
                l.split(|c: char| !(c.is_ascii_digit() || c == '.' || c == '-')).filter_map(|n| n.parse().ok()).collect()
            })
            .collect();
        let want: Vec<Vec<f64>> = fields.iter().map(|f| f.at.into_iter().chain([f.cell]).chain(f.size.map(|n| n as f64)).chain(f.laid.map(|n| n as f64)).collect()).collect();
        assert_eq!(told, want, "{file} has not the grids of {ship}");
    }
    let text = std::fs::read_to_string("../draw/shaders/jumper_nooks.wgsl").unwrap();
    assert!(text.contains(&format!("const PARTS_AT_: f32 = {:?};", jumper::PARTS_AT)));
    assert!(text.contains(&format!("const UPWARD_: vec3f = vec3f(0.0, {:?}, 0.0);", jumper::UPWARD)));
    assert!(text.contains(&format!("const OVER_SLOTS_: f32 = {:?};", jumper::OVER_SLOTS)));
}
/// Where little light gets in, and where it does: on its own hull and in its own rooms.
#[test]
fn the_ship_is_dark_in_its_corners_alone() {
    let all = stands();
    let rooms = open_by(&FIELDS[2], all[2].iter().copied());
    // (The middle of its hold's floor, then where that meets its wall.)
    let floor = |x: f64, z: f64| {
        let y = all[2].iter().filter_map(|t| under(t, x, z)).filter(|y| *y < 3.0).fold(f64::NEG_INFINITY, f64::max);
        read(&FIELDS[2], &rooms, [x, y, z], UP)[0]
    };
    let middle = floor(0.0, 0.0);
    println!("its rooms: the floor's middle {middle:.2}");
    assert!(middle > 0.8, "{middle}");
    let landed = open_by(&FIELDS[1], all[1].iter().copied());
    // (Of the ground under it, a metre in from its sides, most is dark; well out before it, none.)
    let n = FIELDS[1].size;
    let off = |x: f64, z: f64| read(&FIELDS[1], &landed, [x, FIELDS[1].at[1] + 0.5 * FIELDS[1].cell, z], [0.0, -1.0, 0.0])[1];
    let mut covered = Vec::new();
    for (x, z) in (1..14).flat_map(|x| (0..n[2] / 6).map(move |z| (0.5 * f64::from(x), FIELDS[1].at[2] + 6.0 * z as f64 * FIELDS[1].cell))) {
        // (Where the first thing over it is a belly within a metre of it, a metre and more in from any edge of that.)
        let low = |x: f64, z: f64| {
            let first = all[1].iter().filter_map(|t| crosses(t, x, z)).filter(|(y, _)| *y > FIELDS[1].at[1] + 0.12).min_by(|a, b| a.0.total_cmp(&b.0));
            first.is_some_and(|(y, down)| down && y < FIELDS[1].at[1] + 1.0)
        };
        if [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0]].iter().all(|d| low(x + d[0], z + d[1])) {
            covered.push(off(x, z));
        }
    }
    let mean = covered.iter().sum::<f64>() / covered.len() as f64;
    println!("landed, what is left of the ground's light under it: {mean:.2}, at {} places; before it {:.2}", covered.len(), off(6.5, 11.5));
    assert!(covered.len() > 5 && mean < 0.35 && off(6.5, 11.5) > 0.8, "{covered:.2?}");
}
/// How high a triangle is over a place, if it is there, and whether it is seen from below.
fn crosses(t: &Tri, x: f64, z: f64) -> Option<(f64, bool)> {
    under(t, x, z).map(|y| (y, false)).or_else(|| under(&[t[0], t[2], t[1]], x, z).map(|y| (y, true)))
}
/// The same for one seen from above alone.
fn under(t: &Tri, x: f64, z: f64) -> Option<f64> {
    let side = |a: V3, b: V3| (b[2] - a[2]) * (x - a[0]) - (b[0] - a[0]) * (z - a[2]);
    let s = [side(t[0], t[1]), side(t[1], t[2]), side(t[2], t[0])];
    let all = s[0] + s[1] + s[2];
    (all.abs() > 1e-9 && s.iter().all(|v| *v >= 0.0)).then(|| (t[2][1] * s[0] + t[0][1] * s[1] + t[1][1] * s[2]) / all)
}

#[test]
#[ignore = "a print, to size the grids by"]
fn spans() {
    for (k, all) in jumper::stands().iter().enumerate() {
        let t = std::time::Instant::now();
        let open = open_by(&jumper::FIELDS[k], all.iter().copied());
        println!("the jumper's {k}: {} triangles, {:.2?}, {:.2} s, {} places", all.len(), span(all), t.elapsed().as_secs_f64(), open.ahead.len());
    }
    for (k, all) in stands().iter().enumerate() {
        println!("{k}: {} triangles, {:.2?}", all.len(), span(all));
        let t = std::time::Instant::now();
        let f = FIELDS[k];
        let open = open_by(&f, all.iter().copied());
        println!("   {:.2} s, {} places", t.elapsed().as_secs_f64(), open.ahead.len());
        if k == 1 {
            // (How far landed and flying part, by height: what the landed one must reach up to.)
            let flying = open_by(&Field { grounded: false, ..f }, stands()[0].iter().copied());
            let row = f.size[0];
            let apart = |y: usize| {
                (0..open.ahead.len())
                    .filter(|i| i / row % f.size[1] == y)
                    .map(|i| (0..3).map(|c| open.ahead[i][c].abs_diff(flying.ahead[i][c]).max(open.back[i][c].abs_diff(flying.back[i][c]))).max().unwrap())
                    .max()
                    .unwrap()
            };
            println!("   {:?}", (0..f.size[1]).step_by(5).map(|y| (format!("{:.1}", f.at[1] + y as f64 * f.cell), apart(y))).collect::<Vec<_>>());
        }
    }
}

/// The jumper's own: its bays dark within, the pods out, its belly from the ground it stands on; its roof in the open, its rooms' middle light.
#[test]
fn the_jumper_is_dark_in_its_bays_and_under_it_alone() {
    let (all, j) = (jumper::stands(), make_jumper(&SHAPE, 1));
    let open: Vec<_> = jumper::FIELDS.iter().zip(&all).map(|(f, all)| open_by(f, all.iter().copied())).collect();
    // (How open its corners of a material that face so are on the whole, in one of its fields.)
    let mean = |k: usize, m: f64, which: &dyn Fn(V3, V3) -> bool, way: usize| {
        let at = j.outside.chunks_exact(16).filter(|c| mat::plain(f64::from(c[13])) == m).map(|c| ([0, 1, 2].map(|i| f64::from(c[i])), [3, 4, 5].map(|i| f64::from(c[i]))));
        let of: Vec<f64> = at.filter(|(p, n)| which(*p, *n)).map(|(p, n)| read(&jumper::FIELDS[k], &open[k], p, n)[way]).collect();
        println!("{} corners, {:.2}", of.len(), of.iter().sum::<f64>() / of.len() as f64);
        assert!(of.len() > 20, "{} corners", of.len());
        of.iter().sum::<f64>() / of.len() as f64
    };
    let bays = |p: V3, n: V3| n[0] > 0.9 && p[0] > 0.95 && p[2] < 2.0;
    assert!(mean(1, mat::BELLY, &bays, 0) < 0.55, "its bays' backs");
    assert!(mean(0, mat::HULL, &|p, n| n[1] > 0.7 && p[1] > 2.0 && p[0] > 0.0, 0) > 0.9, "its roof");
    assert!(mean(0, mat::BELLY, &|p, n| n[1] < -0.9 && p[1] < 0.0 && p[0] > 0.0, 1) < 0.4, "its belly, of the ground's light");
    // (Its nose, to what comes from above: dark under its brow; its slots leave no smudge on it.)
    let (face, out) = (face_surface(&SHAPE), ends(&SHAPE).face_out);
    let nose = |x: f64, v: f64, deep: f64| {
        let p = face.at(x, v, -SUNK - deep);
        toward(&jumper::FIELDS[0], &open[0], [0, 1, 2].map(|k| p[k] + out[k] * jumper::OVER_SLOTS), out, [out[0], out[1] + jumper::UPWARD, out[2]])
    };
    println!("its nose, from its foot up: {:?}", (1..23).map(|k| (nose(0.02, 0.2 * f64::from(k), 0.0) * 100.0).round()).collect::<Vec<_>>());
    assert!(nose(0.02, 4.3, 0.0) < 0.6, "under its brow: {:.2}", nose(0.02, 4.3, 0.0));
    let slots: Vec<f64> = (0..200).map(|k| nose(-0.9 + 0.095 * f64::from(k % 20), 0.8 + 0.09 * f64::from(k / 20), POCKET_DEEP)).collect();
    let [least, most] = slots.iter().fold([1.0, 0.0], |m: [f64; 2], v| [m[0].min(*v), m[1].max(*v)]);
    println!("over its slots: {least:.2} to {most:.2}");
    assert!(least > 0.8 && most - least < 0.15, "over its slots: {least:.2} to {most:.2}");
    let room = |z: f64| {
        let y = all[2].iter().filter_map(|t| under(t, 0.0, z)).filter(|y| *y < 1.0).fold(f64::NEG_INFINITY, f64::max);
        read(&jumper::FIELDS[2], &open[2], [0.0, y, z], UP)[0]
    };
    println!("its cabin's floor, its middle: {:.2}", room(-1.5));
    assert!(room(-1.5) > 0.8, "{}", room(-1.5));
}
