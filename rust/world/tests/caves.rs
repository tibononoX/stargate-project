//! Where a world's caves are (`world/src/caves.rs`), held to the land as it is read there again: rock over each, no water in it, none by the gate, none in
//! another's square, and every player's the same.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use base::jobs::Pool;
use base::stream::Stream;
use base::sums::length;
use forms::caves::tube::Mouth;
use world::caves::bare::Bare;
use world::caves::few::{nearest, starts};
use world::caves::walled::Rubble;
use world::caves::{Cell, FROM_GATE, OVER, Site, cave_of, cells_round, lava_ran, limestone};
use world::map::crew::Crew;
use world::map::ways::V3;
use world::patch::trees::{TILE, tile_at};
use world::moment::Chart;
use world::worlds::{Ground, Own, Placed, Which};

/// So many squares on the flanks of a world's big shields, out of its sea, a few round each.
fn on_lava(p: &Placed, many: usize) -> Vec<Cell> {
    let (mut all, mut some) = (Vec::new(), Vec::new());
    for v in &p.mapped.plan.volcanoes {
        let side = Chart { turn: Chart::default().frame(p.globe.from_map(v.at)), at_gate: false };
        for k in 0..12 {
            let far = v.wide * p.globe.radius * (0.15 + 0.07 * f64::from(k));
            let d = side.way([far * f64::from(k).cos(), far * f64::from(k).sin()], p.globe.radius);
            if p.high(d) > p.globe.land[0] + 5.0 && lava_ran(&p.mapped, p.globe.to_map(d)) {
                cells_round(p, d, 1500.0, &mut some);
                all.append(&mut some);
            }
        }
    }
    all.sort_unstable();
    all.dedup();
    let step = (all.len() / many).max(1);
    all.into_iter().step_by(step).take(many).collect()
}
/// So many squares of a limestone world's land, out of its sea.
fn on_limestone(p: &Placed, many: usize) -> Vec<Cell> {
    assert!(limestone(&p.mapped));
    let mut random = Stream::new(7, 9);
    let mut all = Vec::new();
    while all.len() < many {
        let v: V3 = core::array::from_fn(|_| random.between(-1.0, 1.0));
        let long = length(v);
        let q = v.map(|c| c / long);
        if (0.1..1.0).contains(&long) && p.high(p.globe.from_map(q)) > p.globe.land[0] + 5.0 && !lava_ran(&p.mapped, q) {
            all.push(Cell::of(q, p.globe.radius));
        }
    }
    all
}
/// What is wrong with a cave where it is, read a metre at a time.
fn wrong(p: &Placed, site: &Site, ground: &mut Ground, own: &mut Own) -> Option<String> {
    let (radius, cave) = (p.globe.radius, &*site.cave);
    for k in 0..cave.line().long() as usize {
        for t in [-0.9, -0.4, 0.0, 0.4, 0.9] {
            let (s, at) = (k as f64, cave.line().place([k as f64, t * cave.half_at(k as f64)]));
            let Some(sheets) = cave.at(at).filter(|_| !cave.hole().is_some_and(|h| h.by(at))) else { continue };
            let w: V3 = site.chart.way(at, radius);
            assert!(ground.hold_own(p, w, own));
            let (land, deep) = ground.wet(p, w);
            if s > site.open() && land - site.high - sheets.roof < 0.5 * OVER {
                return Some(format!("{:.1} m of rock over it, {s} m in", land - site.high - sheets.roof));
            }
            if deep > 0.0 {
                return Some(format!("water over it, {s} m in"));
            }
            if Cell::of(p.globe.to_map(w), radius) != site.cell {
                return Some("in another's square".into());
            }
            if length(Chart::default().flat(w, radius)) < FROM_GATE {
                return Some("by the gate".into());
            }
        }
    }
    // (One walks in: the floor at its mouth where the land is.)
    let (land, floor) = (ground.bed(p, site.chart.turn[1]), site.high + cave.at([0.0, 0.0]).unwrap().floor);
    ((land - floor).abs() > 0.5).then(|| format!("a step of {:.1} m at its mouth", land - floor))
}

#[test]
fn a_world_s_caves_fit_its_land() {
    let pool = Pool::for_this_computer();
    let (mut all, mut fallen) = (0, 0);
    for (seed, on) in [(3000, on_lava as fn(&Placed, usize) -> Vec<Cell>), (13, on_lava), (1, on_limestone)] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let squares = on(&p, 60);
        let found = Crew(Some(&pool)).few(squares.len(), |k| {
            let (mut ground, mut own) = (Ground::new(p.mapped.map.size), Own::default());
            let site = cave_of(&p, squares[k], &mut ground, &mut own)?;
            assert!(cave_of(&p, squares[k], &mut Ground::new(p.mapped.map.size), &mut Own::default()).as_ref() == Some(&site), "{seed}: another's cave is another");
            assert_eq!(wrong(&p, &site, &mut ground, &mut own), None, "{seed}: {:?}", site.cell);
            Some(!matches!(site.cave.mouth(), Mouth::Hillside { .. }))
        });
        let here = found.iter().flatten().count();
        println!("{seed}: {} squares, {here} caves", squares.len());
        all += here;
        fallen += found.iter().flatten().filter(|f| **f).count();
    }
    assert!(all >= 16, "{all} caves, {fallen} by a fallen roof");
}

/// Who lists a world's places is told a few caves, its gate's first, far from one another, wherever its rock holds any: lava's sides, or rainy limestone.
#[test]
fn a_few_are_found_all_over_a_world() {
    let pool = Pool::for_this_computer();
    for (seed, least) in [(3000, 1), (1, 4)] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let gate = p.globe.from_map(p.gate.place.up);
        let from = starts(&p, Some(gate), 8);
        assert!(from.len() <= 8 && length(core::array::from_fn::<f64, 3, _>(|k| from[0][k] - gate[k])) < 1e-9);
        let (mut ground, mut own) = (Ground::new(p.mapped.map.size), Own::default());
        assert!(nearest(&p, from[0], &|| false, (&mut ground, &mut own)).is_none(), "looked for, though no more wanted");
        let found: Vec<_> = from.iter().filter_map(|d| nearest(&p, *d, &|| true, (&mut ground, &mut own)).unwrap().map(|s| (*d, s))).collect();
        println!("{seed}: {} places looked round, {} caves", from.len(), found.len());
        assert!(found.len() >= least, "{seed}: {} caves of {} places", found.len(), from.len());
        for (d, s) in found {
            assert!(length(s.chart.flat(d, p.globe.radius)) < 7_000.0 && p.globe.land[0] < s.land());
        }
    }
}

/// Its walls stand in the land but at its mouth; the sky's light comes in there and is all but gone far in; the sun's way in lies by its mouth.
#[test]
fn light_comes_in_by_its_mouth_alone() {
    let pool = Pool::for_this_computer();
    for (seed, on) in [(3000, on_lava as fn(&Placed, usize) -> Vec<Cell>), (1, on_limestone)] {
        lit_by_its_mouth(&frame::world(Which::gate(seed), &pool).0, on);
    }
}
fn lit_by_its_mouth(p: &Placed, on: fn(&Placed, usize) -> Vec<Cell>) {
    let (mut ground, mut own) = (Ground::new(p.mapped.map.size), Own::default());
    let sites: Vec<Site> = on(p, 60).into_iter().filter_map(|c| cave_of(p, c, &mut ground, &mut own)).take(6).collect();
    assert!(sites.len() == 6);
    for site in &sites {
        let begun = std::time::Instant::now();
        let w = site.walled(p, &mut ground, &mut own, &mut Rubble::default()).unwrap();
        let took = begun.elapsed().as_millis();
        let along: Vec<f64> = w.mesh.corners.iter().map(|c| site.cave.line().beside([c.at[0], c.at[2]].map(f64::from))[0]).collect();
        let mean = |from: f64, to: f64| {
            let some = (0..along.len()).filter(|n| w.over[*n] > 0.0 && (from..to).contains(&along[*n]));
            let (sum, count) = some.fold((0.0, 0.0), |(s, c), n| (s + f64::from(w.sky[n]), c + 1.0));
            sum / f64::max(count, 1.0)
        };
        let open = site.open();
        let [by, past, far] = [mean(-3.0, 0.5 * open), mean(open, open + 8.0), mean(open + 40.0, 400.0)];
        println!("{:?}, {:.1} high, {:.1} wide: {} corners, {took} ms; its sky {by:.3} by its mouth, {past:.4} past it, {far:.5} far in; {:?}", site.cave.mouth(), site.cave.high(), 2.0 * site.cave.half(), w.sky.len(), w.openings);
        let holed = |s: f64| site.cave.hole().is_some_and(|h| (s - h.on[0]).abs() < 2.0 * h.wide);
        assert!(by > 0.05 && past < 0.2 * by && (far < 0.01 || site.cave.hole().is_some()), "{:?}", site.cell);
        assert!(w.over.iter().zip(&along).all(|(o, s)| *o > 0.0 || *s < open + 2.5 || holed(*s)), "it stands out of the land far in");
        // (Its outline, as the grass is told it, is the lid's.)
        for f in &w.lid.1 {
            let [x, z] = [0, 2].map(|i| f.iter().map(|k| w.lid.0[*k as usize][i]).sum::<f32>() / 3.0);
            let gap = &w.gaps[usize::from(site.cave.hole().is_some_and(|h| h.by([x, z].map(f64::from))))];
            let on = ((z - gap.from) / gap.step).clamp(0.0, 30.999);
            let [a, b] = [0, 1].map(|s| gap.sides[on as usize][s] * (1.0 - on.fract()) + gap.sides[on as usize + 1][s] * on.fract());
            assert!(x > a - 0.6 && x < b + 0.6, "{:?}: {x}, {z} out of {a} to {b}", site.cell);
        }
        // (Its walls and the lid close on each other: seen from over it, as much of the one as of the other. Its earth and its brow lie out of both.)
        let flat = |of: &[[f32; 3]], f: &[u32; 3]| {
            let [a, b, c] = f.map(|k| of[k as usize].map(f64::from));
            ((b[2] - a[2]) * (c[0] - a[0]) - (b[0] - a[0]) * (c[2] - a[2])) / 2.0
        };
        let corners: Vec<[f32; 3]> = w.mesh.corners.iter().map(|c| c.at).collect();
        let walls: f64 = w.mesh.faces.iter().filter(|f| f.iter().all(|k| w.over[*k as usize] > -0.01)).map(|f| flat(&corners, f)).sum();
        let lid: f64 = w.lid.1.iter().map(|f| flat(&w.lid.0, f).abs()).sum();
        assert!(lid > 1.0 && (walls.abs() - lid).abs() < 0.01 + 1e-4 * lid, "{:?}: {lid} m² of land over what is open, its walls {walls}", site.cell);
        let [x, y, z] = w.openings[0].at;
        assert!(z < open + 2.0 && x.abs() < 2.0 * site.cave.half() + 3.0 && y > -1.0, "{:?}", w.openings);
    }
}

/// Nothing stands over what is open of one, and all stands as it did a little way off.
#[test]
fn its_mouth_is_kept_bare() {
    let pool = Pool::for_this_computer();
    let p = frame::world(Which::gate(3000), &pool).0;
    let (mut ground, mut own, mut bare) = (Ground::new(p.mapped.map.size), Own::default(), Bare::default());
    let mut looked = 0;
    for cell in on_lava(&p, 24) {
        let Some(site) = p.cave(cell, &mut ground, &mut own) else { continue };
        let q = p.globe.to_map(site.chart.turn[1]);
        let t = tile_at(p.lattice, q).0;
        bare.look(&p, t, f64::from(TILE), &mut ground);
        // (In its middle where the land lies between its floor and its roof; behind its mouth; and past its end, or beside it.)
        let mut at = |x: f64, z: f64, room: f64| bare.keeps(&p, || site.chart.way([x, z], p.globe.radius), room, &mut ground);
        let first = (0..40).map(|k| f64::from(k) * 0.5).any(|z| !at(site.cave.line().place([z, 0.0])[0], z, 0.1));
        assert!(first, "{cell:?}: something may stand in its mouth");
        assert!(at(0.0, -20.0 - 2.0 * site.cave.half(), 0.5) && at(40.0 + 2.0 * site.cave.half(), 0.0, 0.5), "{cell:?}: bare where it is not open");
        looked += 1;
    }
    assert!(looked > 2, "{looked} looked at");
}
