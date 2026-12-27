//! The relief and its craters: two worlds' points against the same sums made in numbers twice as long, kept here; what our own ridges add to them.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use base::bytemuck::{self, Pod, Zeroable};
use base::num::{V2, V3, V4, as_far};
use world::given::{Lattices, World_};
use world::land::one::State;

mod common;

fn read<T: Pod>(folder: &Path, name: &str) -> Vec<T> {
    std::fs::read(folder.join(name)).unwrap().chunks_exact(size_of::<T>()).map(bytemuck::pod_read_unaligned).collect()
}

fn worlds() -> Vec<PathBuf> {
    std::fs::read_dir(Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given/today/rules")).unwrap().flatten().map(|e| e.path()).collect()
}

/// m: today's sums are made in numbers twice as long, and its lattices' places told from the planet's middle.
const HILLS: (f64, f64) = (5e-4, 0.02);
const CRATERS: (f64, f64) = (1e-4, 0.02);
/// Land that lies level, as high over its streams' beds as its mean.
const LEVEL: V4<f32> = V4 { x: 0.0, y: 0.0, z: 0.0, w: 0.75 };

#[test]
fn the_relief_is_as_its_long_sums_have_it() {
    let worlds = worlds();
    assert!(!worlds.is_empty());
    for folder in worlds {
        let world: World_ = as_far(&read::<u8>(&folder, "world.u8"));
        let (cell, within): (Vec<[i32; 3]>, Vec<[f32; 3]>) = (read(&folder, "cell.i32"), read(&folder, "within.f32"));
        let mut lattices = Lattices::zeroed();
        for k in 0..cell.len() {
            (lattices.cell[k].x, lattices.cell[k].y, lattices.cell[k].z) = (cell[k][0], cell[k][1], cell[k][2]);
            (lattices.within[k].x, lattices.within[k].y, lattices.within[k].z) = (within[k][0], within[k][1], within[k][2]);
        }
        let (points, answers): (Vec<[f32; 13]>, Vec<[f64; 2]>) = (read(&folder, "points.f32"), read(&folder, "answers.f64"));
        let mut s = State::new(&world, &lattices);
        let (mut sum, mut most) = ([0.0; 2], [(0.0, 0); 2]);
        for (k, (p, a)) in points.iter().zip(&answers).enumerate() {
            let q = V3::new(p[0], p[1], p[2]);
            let h = s.reliefHere(q, V2::new(p[6], p[7]), p[8], V3::new(p[9], p[10], p[11]), p[12], 3.0 * p[12], V3::new(p[3], p[4], p[5]), LEVEL);
            let c = s.cratersHere(q, V3::new(p[3], p[4], p[5]), p[8], p[12], 7);
            for (i, v) in [h, c].into_iter().enumerate() {
                let d = (f64::from(v) - a[i]).abs();
                sum[i] += d;
                if d > most[i].0 {
                    most[i] = (d, k);
                }
            }
        }
        let mean = sum.map(|v| v / points.len() as f64);
        let deep = answers.iter().map(|a| a[1].abs()).fold(0.0, f64::max);
        println!(
            "{}: hills {:.1e} m on average, {:.1e} at most; craters (to {deep:.0} m) {:.1e}, {:.1e}",
            folder.file_name().unwrap().display(),
            mean[0],
            most[0].0,
            mean[1],
            most[1].0
        );
        assert!(mean[0] < HILLS.0 && most[0].0 < HILLS.1, "hills, point {}", most[0].1);
        assert!(mean[1] < CRATERS.0 && most[1].0 < CRATERS.1, "craters, point {}", most[1].1);
    }
}

/// A living world's block as a world's own is, its relief laid on its squares' ridges (rust-plan/18, A5), which today's had none of; without its gullies and
/// its side valleys.
fn ranged() -> (World_, Lattices) {
    let (mut world, lattices) = common::given("living");
    world.ranges_ = world::numbers::RANGES as f32;
    (world, lattices)
}
/// The same with all it has.
fn carved() -> (World_, Lattices) {
    let (mut world, lattices) = ranged();
    world.gullies_ = 1.0;
    world.spurs_ = world::numbers::SPURS as f32;
    (world, lattices)
}

/// How far the slopes the far light is lit by (`reliefSlopes`, written out by hand) are from the heights' own, a metre each way, as a pixel of 150 m
/// loses them, where its country is mountains: the share off at the half and at nine tenths of its points, and on the whole.
fn slopes_off(world: &World_, lattices: &Lattices) -> (f32, f32, f32) {
    let mut s = State::new(world, lattices);
    let (mut off, mut all): (Vec<f32>, [f32; 2]) = (Vec::new(), [0.0; 2]);
    for p in common::points(world, 3000).iter().filter(|p| p.land.x > 0.2) {
        let mut h = |dx: f32, dz: f32| {
            // (Its map's height there too, up its squares' slope: its layers of rock go by it.)
            let (q, over) = (V3::new(p.q.x + dx, p.q.y, p.q.z + dz), if world.ranges_ > 0.0 { p.over + p.lies.x * dx + p.lies.z * dz } else { p.over });
            s.reliefHere(q, p.land, over, p.climate, 0.0, 0.0, p.up, p.lies) - s.reliefHere(q, p.land, over, p.climate, 150.0, 150.0, p.up, p.lies)
        };
        let (gx, gz) = ((h(1.0, 0.0) - h(-1.0, 0.0)) / 2.0, (h(0.0, 1.0) - h(0.0, -1.0)) / 2.0);
        let g = s.slopesHere(p.q, p.land, p.over, p.climate, 0.0, 150.0, p.up, p.lies);
        let (apart, steep) = ((gx - g.x).abs() + (gz - g.z).abs(), g.x.abs() + g.z.abs());
        off.push(apart / (steep + 1e-3));
        all = [all[0] + apart, all[1] + steep];
    }
    off.sort_by(f32::total_cmp);
    (off[off.len() / 2], off[off.len() * 9 / 10], all[0] / all[1])
}

/// What the land's colour asks as one (`reliefRise`: how much higher a pixel sees the land than its mesh holds it), each size of it read once for both, is what
/// its two heights give, read apart: near, where both are warped alike, and from far up, where they are not.
#[test]
fn its_rise_is_its_two_heights_apart() {
    let (world, lattices) = carved();
    let (mut s, mut most, mut highest) = (State::new(&world, &lattices), 0f32, 0f32);
    for (pa, pb) in [(2.0, 40.0), (70.0, 150.0), (200.0, 600.0), (400.0, 2500.0), (900.0, 700.0), (2000.0, 5000.0)] {
        for p in &common::points(&world, 1500) {
            let mut high = |px: f32| s.reliefHere(p.q, p.land, p.over, p.climate, px, 3.0 * px, p.up, p.lies);
            let apart = high(pa) - high(pb);
            most = most.max((s.riseHere(p.q, p.land, p.over, p.climate, pa, pb, p.up, p.lies) - apart).abs());
            highest = highest.max(apart.abs());
        }
    }
    println!("{most} m off at most, of rises up to {highest} m");
    assert!(most < 0.002 && highest > 50.0, "{most} m off, rises up to {highest} m");
}

/// A way north told by one number (`north.wgsl`: the packed picture's, which has its land's fine height in the other's place) is the same way, all round.
#[test]
fn a_way_told_by_one_number_is_the_same_way() {
    let (world, lattices) = ranged();
    let mut s = State::new(&world, &lattices);
    let mut most = 0f32;
    for k in 0..3600 {
        let a = k as f32 * std::f32::consts::TAU / 3600.0;
        let back = s.northHere(V2 { x: a.cos(), y: a.sin() });
        most = most.max((back.x - a.cos()).abs()).max((back.y - a.sin()).abs());
    }
    assert!(most < 1e-5, "{most} off");
}

/// The slopes of what roughens a world's own ridges, written out by hand for the far light, are as true as today's relief's: those leave out the hold's own
/// slope (held_), some 8 % off at the half of the points, 30 % at nine tenths.
#[test]
fn the_slopes_of_our_relief_are_as_true_as_today_s() {
    let (world, lattices) = ranged();
    let mut none = world;
    none.ranges_ = 0.0;
    let ((half, most, _), (was_half, was_most, _)) = (slopes_off(&world, &lattices), slopes_off(&none, &lattices));
    println!("off at the half {half:.3}, at nine tenths {most:.3}; today's {was_half:.3}, {was_most:.3}");
    assert!(half < 1.1 * was_half + 0.01 && most < 1.1 * was_most + 0.01);
}

/// Its gullies' slopes, written out by hand too, are further off than the rest: their way down is taken as straight over a gully's width. Seen against
/// the land drawn by its heights alone (desk --reference=heights) at 0.5 to 100 km up, mountains are as near as without their gullies.
#[test]
fn the_gullies_slopes_are_near_their_heights() {
    let (mut world, lattices) = ranged();
    world.gullies_ = 1.0;
    let ((half, most, whole), (.., was)) = (slopes_off(&world, &lattices), slopes_off(&ranged().0, &lattices));
    println!("with its gullies, off at the half {half:.3}, at nine tenths {most:.3}, on the whole {whole:.3}; without {was:.3}");
    // (0.32 and 0.52 before its ridges were its streams': its crests, whose slopes are exact, were most of the land's then.)
    assert!(half < 0.38 && whole < 0.7, "{half} {whole}");
}

/// Its side valleys' slopes, written out by hand too, are as near as its gullies' and off for the same reason: their way down is taken as straight over a
/// valley's width. They are cut into it, a spur's top where its side was: the land lies under it by a share of how deep they are, on the whole.
#[test]
fn the_spurs_slopes_are_near_their_heights_and_are_cut_into_the_land() {
    let (none, lattices) = ranged();
    let mut world = none;
    world.spurs_ = world::numbers::SPURS as f32;
    let ((half, most, whole), (.., was)) = (slopes_off(&world, &lattices), slopes_off(&none, &lattices));
    println!("with its spurs, off at the half {half:.3}, at nine tenths {most:.3}, on the whole {whole:.3}; without {was:.3}");
    assert!(half < 0.32 && whole < 0.52, "{half} {whole}");
    // (On the sides of mountains: how high on the whole, how far apart 1.7 km across, half from one spur to the next.)
    let measure = |w: &World_| {
        let mut s = State::new(w, &lattices);
        let (mut apart, mut high, mut n) = (0.0, 0.0, 0.0);
        for p in common::points(w, 3000).iter().filter(|p| p.land.x > 0.4) {
            let h = |s: &mut State, dx: f32, dz: f32| {
                f64::from(s.reliefHere(V3::new(p.q.x + dx, p.q.y, p.q.z + dz), V2::new(0.8, 0.0), 3000.0, p.climate, 60.0, 180.0, p.up, V4 { w: 0.75, ..p.lies }))
            };
            let a = h(&mut s, 0.0, 0.0);
            (apart, high, n) = (apart + 0.5 * ((a - h(&mut s, 1700.0, 0.0)).abs() + (a - h(&mut s, 0.0, 1700.0)).abs()), high + a, n + 1.0);
        }
        (apart / n, high / n)
    };
    let ((with, high), (without, low)) = (measure(&world), measure(&none));
    println!("1.7 km apart: {with:.0} m with its spurs, {without:.0} without; on the whole {high:.0} m, {low:.0}");
    assert!(with > 1.5 * without && (100.0..400.0).contains(&(low - high)), "{with:.0} {without:.0} {high:.0} {low:.0}");
}

/// A mesh draws no teeth on its mountains, its cliffs apart: how far the land is, at the middle of a mesh's cell, from what its four corners make of it, over a
/// seventh of the cell's width in a few of ten thousand cells, whatever their size; its cliffs, in some tens more, once their faces are finer than its cells. (With spurs 2.2 km apart, their gullies whole on the crests, it was in fifty to a hundred,
/// and a ridge seen from the ground stood as a saw, 2026-12-23.)
#[test]
fn a_mesh_draws_no_teeth_on_the_mountains() {
    let (world, lattices) = carved();
    let mut none = world;
    none.spurs_ = 0.0;
    let all = common::points(&world, 20_000);
    let teeth = |w: &World_, cell: f32| {
        let mut s = State::new(w, &lattices);
        let (mut over, mut seen, mut whole) = (0, 0, 0);
        for (n, p) in all.iter().enumerate() {
            let land = V2::new(0.45 + 0.55 * (n as f32 * 0.618_034).fract(), 0.6 * (n as f32 * 0.414_214).fract());
            // (As steep as such land lies, whatever its own point drew.)
            let lies = V4 { w: p.lies.w, ..p.lies * V4::all((land.x / p.land.x.max(0.2)).min(2.0)) };
            // (Two ways along the ground there.)
            let u = p.up;
            let l = (u.x * u.x + u.z * u.z).sqrt().max(1e-6);
            let (a, b) = ((u.z / l, 0.0, -u.x / l), (-u.x * u.y / l, l, -u.z * u.y / l));
            let mut cliff = false;
            let mut h = |i: f32, j: f32| {
                let (i, j) = (i * cell, j * cell);
                let q = V3::new(p.q.x + i * a.0 + j * b.0, p.q.y + i * a.1 + j * b.1, p.q.z + i * a.2 + j * b.2);
                let h = s.reliefHere(q, land, 3000.0, p.climate, cell, 3.0 * cell, u, lies);
                cliff |= s.cliff_ + s.scree_ > 0.0;
                h
            };
            let corners = 0.25 * (h(0.0, 0.0) + h(1.0, 0.0) + h(0.0, 1.0) + h(1.0, 1.0));
            let off = (h(0.5, 0.5) - corners).abs();
            whole += i32::from(off > 0.15 * cell);
            if !cliff {
                (over, seen) = (over + i32::from(off > 0.15 * cell), seen + 1);
            }
        }
        (1e4 * f64::from(over) / f64::from(seen), seen, 1e4 * f64::from(whole) / all.len() as f64)
    };
    let told = [4.0, 16.0, 64.0].map(|cell| (cell, teeth(&world, cell), teeth(&none, cell)));
    println!("cells of so many m, (teeth in ten thousand, cells, teeth with its cliffs) with its spurs, then without: {told:.1?}");
    assert!(told.iter().all(|(_, with, _)| with.0 < 30.0 && with.1 > 5000 && with.2 < 70.0), "{told:.1?}");
}

/// Its gullies run down its slopes: along the way down, the land they cut rises and falls far less than across it; and they leave it as high on the whole.
#[test]
fn gullies_run_down_the_slopes() {
    let (mut world, lattices) = ranged();
    world.gullies_ = 1.0;
    let mut none = world;
    none.gullies_ = 0.0;
    let [mut with, mut without, mut wide] = [&world, &none, &none].map(|w| State::new(w, &lattices));
    let (mut down, mut across, mut sum, mut n) = (0f64, 0f64, 0f64, 0f64);
    for p in common::points(&world, 4000).iter().filter(|p| p.land.x > 0.2) {
        let (land, way) = (V2::new(p.land.x, 0.0), p.lies);
        let mut cut = |dx: f32, dz: f32| {
            let q = V3::new(p.q.x + dx, p.q.y, p.q.z + dz);
            with.reliefHere(q, land, 3000.0, p.climate, 60.0, 180.0, p.up, way) - without.reliefHere(q, land, 3000.0, p.climate, 60.0, 180.0, p.up, way)
        };
        let here = cut(0.0, 0.0);
        let mut broad = |dx: f32, dz: f32| wide.reliefHere(V3::new(p.q.x + dx, p.q.y, p.q.z + dz), land, 3000.0, p.climate, 900.0, 900.0, p.up, way);
        // (Its squares' slope with its broad hills'.)
        let (gx, gz) = (broad(50.0, 0.0) - broad(-50.0, 0.0) + 100.0 * way.x, broad(0.0, 50.0) - broad(0.0, -50.0) + 100.0 * way.z);
        let l = (gx * gx + gz * gz).sqrt();
        if l < 30.0 {
            continue;
        }
        let (gx, gz) = (100.0 * gx / l, 100.0 * gz / l);
        down += f64::from((cut(gx, gz) - here).abs());
        across += f64::from((cut(-gz, gx) - here).abs());
        (sum, n) = (sum + f64::from(here), n + 1.0);
    }
    println!("over 100 m, down its slope {:.1} m, across it {:.1}; on the whole {:.1} m higher, {n} points", down / n, across / n, sum / n);
    assert!(n > 200.0 && across > 1.5 * down && (sum / n).abs() < 6.0);
}

/// Its hard layers stand as cliffs on steep slopes alone, a few of them; the land is as high on the whole with them, and none where it lies back.
#[test]
fn hard_layers_stand_as_cliffs_on_steep_slopes() {
    let (mut world, lattices) = ranged();
    world.gullies_ = 1.0;
    let mut s = State::new(&world, &lattices);
    let (mut sum, mut steepest, mut cliffs, mut n) = (0f64, 0f32, 0, 0);
    for k in 0..40_000 {
        let (h, along) = (-600.0 + 0.06 * k as f32, V2::new((k as f32 * 0.000_37).fract(), (k as f32 * 0.001_3).fract()));
        let flat = s.ledgesOf(h, 0.05, along, 0.0);
        assert_eq!((flat.x, flat.y, s.cliff_, s.scree_), (0.0, 0.0, 0.0, 0.0));
        let add = s.ledgesOf(h, 0.6, along, 0.0);
        assert!(add.x.abs() < 12.0 && add.y > -0.9, "{h}: {add:?}");
        (sum, steepest, cliffs, n) = (sum + f64::from(add.x), steepest.max(add.y), cliffs + i32::from(s.cliff_ > 0.3), n + 1);
        let far = s.ledgesOf(h, 0.6, along, 80.0);
        assert_eq!((far.x, far.y), (0.0, 0.0));
    }
    println!(
        "{:.2} m higher on the whole, {:.1} times as steep at the most, cliffs over {:.3} of a steep slope",
        sum / f64::from(n),
        1.0 + steepest,
        f64::from(cliffs) / f64::from(n)
    );
    assert!((sum / f64::from(n)).abs() < 0.3 && steepest > 0.8 && (400..12_000).contains(&cliffs));
}

/// None of its cliffs is a plumb step (ticket 189): along lines over steep mountains, whatever rises by more than a metre more than the ground beside it is halved
/// down to five centimetres, over which it has risen by less than half a metre. (By the slope as it is, a crest of 860 m turned it at once, and a cliff stood there whole.)
#[test]
fn no_cliff_goes_up_in_one_step() {
    const STEP: f32 = 4.0;
    let (world, lattices) = carved();
    let mut s = State::new(&world, &lattices);
    let (mut most, mut plumb, mut cliffs, mut looked) = (0f32, 0, 0, 0);
    for p in common::points(&world, 12_000).iter().filter(|p| p.land.x > 0.4) {
        let mut h = |x: f32| {
            let q = V3::new(p.q.x + x, p.q.y, p.q.z);
            let h = s.reliefHere(q, p.land, 3000.0, p.climate, 0.0, 0.0, p.up, p.lies);
            cliffs += i32::from(s.cliff_ > 0.3);
            looked += 1;
            h
        };
        let high: Vec<f32> = (0..32).map(|k| h(k as f32 * STEP)).collect();
        for k in 1..high.len() - 2 {
            let [before, this, after] = [k - 1, k, k + 1].map(|i| high[i + 1] - high[i]);
            if (this - 0.5 * (before + after)).abs() < 1.0 {
                continue;
            }
            let (mut a, mut b, mut low, mut top) = (k as f32 * STEP, (k + 1) as f32 * STEP, high[k], high[k + 1]);
            while b - a > 0.05 {
                let half = 0.5 * (a + b);
                let mid = h(half);
                if (mid - low).abs() > (top - mid).abs() { (b, top) = (half, mid) } else { (a, low) = (half, mid) }
            }
            (most, plumb) = (most.max((top - low).abs()), plumb + i32::from((top - low).abs() > 0.5));
        }
    }
    println!("{plumb} plumb steps, {most:.2} m at the most within 5 cm; cliffs over {:.4} of what was looked at", f64::from(cliffs) / f64::from(looked));
    assert!(plumb == 0, "{plumb} steps, up to {most:.2} m");
}

/// A world's own relief only roughens: on a stream's bed its mountains add nothing to it, on a ridge the most; and of land lying the same it draws no ridge of
/// its own, 6 km apart no higher or lower than some hundred m, where today's stands apart by its crests.
#[test]
fn our_relief_only_roughens() {
    let (mut world, lattices) = carved();
    let none = common::given("living").0;
    let measure = |w: &World_, over_bed: f32| {
        let mut s = State::new(w, &lattices);
        let (mut apart, mut added, mut n) = (0.0, 0.0, 0.0);
        for p in common::points(w, 2000) {
            let lies = V4 { w: over_bed, ..p.lies };
            let mut h = |dx: f32, much: f32| f64::from(s.reliefHere(V3::new(p.q.x + dx, p.q.y, p.q.z), V2::new(much, 0.0), 3000.0, p.climate, 0.0, 0.0, p.up, lies));
            let a = h(0.0, 1.0);
            (apart, added, n) = (apart + (a - h(6000.0, 1.0)).abs(), added + a, n + 1.0);
        }
        (apart / n, added / n)
    };
    world.gullies_ = 0.0;
    let ((flat, nothing), (rough, much), (was, _)) = (measure(&world, 0.0), measure(&world, 1.0), measure(&none, 0.75));
    println!("6 km apart: {flat:.0} m on a bed, {rough:.0} on a ridge, today's {was:.0}; it adds {nothing:.0} m on a bed, {much:.0} on a ridge");
    assert!(flat < 20.0 && nothing.abs() < 30.0 && rough < 0.6 * was && much < 400.0, "{flat} {nothing} {rough} {much} {was}");
}

/// The land has no steps: a few millimetres to a side, it stands within a hand of where it stood, cliffs too, at 60,000 places. Where a gully forked it had thin
/// tears of up to 1.7 m (2026-12-23), four in 100,000 places met so.
#[test]
fn the_land_has_no_steps() {
    let (world, lattices) = carved();
    for p in common::points(&world, 60_000) {
        let high = |x: f32, y: f32| {
            let q = V3::new(p.q.x + x, p.q.y + y, p.q.z);
            world::land::one::State::new(&world, &lattices).reliefHere(q, p.land, p.over, p.climate, 2.0, 6.0, p.up, p.lies)
        };
        let (here, by) = (high(0.0, 0.0), 0.007);
        for (x, y) in [(by, 0.0), (-by, 0.0), (0.0, by), (0.0, -by)] {
            assert!((high(x, y) - here).abs() < 0.2, "a step of {} m at {:?}", high(x, y) - here, p.q);
        }
    }
}
