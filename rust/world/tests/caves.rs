//! Where a world's caves are (`world/src/caves.rs`), held to the land as it is read there again: rock over each, no water in it, none by the gate, none in
//! another's square, and every player's the same.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use base::jobs::Pool;
use base::sums::length;
use forms::caves::tube::Mouth;
use world::caves::{Cell, FROM_GATE, OVER, Site, cave_of, cells_round, lava_ran};
use world::map::crew::Crew;
use world::map::ways::V3;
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
/// What is wrong with a cave where it is, read a metre at a time.
fn wrong(p: &Placed, site: &Site, ground: &mut Ground, own: &mut Own) -> Option<String> {
    let (radius, tube) = (p.globe.radius, &site.tube);
    for k in 0..tube.line.long() as usize {
        for t in [-0.9, -0.4, 0.0, 0.4, 0.9] {
            let (s, at) = (k as f64, tube.line.place([k as f64, t * tube.half]));
            let Some(sheets) = tube.at(at) else { continue };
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
    let (land, floor) = (ground.bed(p, site.chart.turn[1]), site.high + tube.at([0.0, 0.0]).unwrap().floor);
    ((land - floor).abs() > 0.5).then(|| format!("a step of {:.1} m at its mouth", land - floor))
}

#[test]
fn a_world_s_caves_fit_its_land() {
    let pool = Pool::for_this_computer();
    let (mut all, mut fallen) = (0, 0);
    for seed in [3000, 13] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let squares = on_lava(&p, 60);
        let found = Crew(Some(&pool)).few(squares.len(), |k| {
            let (mut ground, mut own) = (Ground::new(p.mapped.map.size), Own::default());
            let site = cave_of(&p, squares[k], &mut ground, &mut own)?;
            assert!(cave_of(&p, squares[k], &mut Ground::new(p.mapped.map.size), &mut Own::default()).as_ref() == Some(&site), "{seed}: another's cave is another");
            assert_eq!(wrong(&p, &site, &mut ground, &mut own), None, "{seed}: {:?}", site.cell);
            Some(site.tube.mouth != Mouth::Hillside)
        });
        let here = found.iter().flatten().count();
        println!("{seed}: {} squares on lava, {here} caves", squares.len());
        all += here;
        fallen += found.iter().flatten().filter(|f| **f).count();
    }
    assert!(all >= 10, "{all} caves, {fallen} by a fallen roof");
}
