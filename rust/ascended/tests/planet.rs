//! The Planet Viewer (docs/ascended-editor-plan/05-the-planet-viewer.md): its steps painted from the world's own map, its places found back where they
//! are drawn.
use ascended::planet::drawn::{Look, drawn_at, under};
use ascended::planet::{HIGH, Step, WIDE, painted, way_at};

fn mapped(seed: u32, pool: &base::jobs::Pool) -> world::worlds::Mapped {
    let facts = std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(seed)).expect("its facts"));
    world::worlds::Mapped::new(facts, world::map::crew::Crew(Some(pool)))
}

/// Every step is painted, each a picture of its own (no two the same, none of one colour); its sea, where its map has its sea, as much of it as
/// its numbers say; each in a few seconds at most.
#[test]
fn every_step_of_a_planet_is_painted() {
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let mut seen: Vec<Vec<u8>> = Vec::new();
    for step in Step::ALL {
        let from = std::time::Instant::now();
        let p = painted(step, &m);
        let took = from.elapsed().as_secs_f64();
        println!("{} painted in {took:.2} s", step.name());
        assert_eq!(p.len(), WIDE * HIGH * 4);
        assert!(took < 8.0, "{} took {took:.1} s", step.name());
        let first = &p[..3];
        assert!(p.chunks_exact(4).any(|px| &px[..3] != first), "{} is of one colour", step.name());
        assert!(!seen.contains(&p), "{} is another step's picture", step.name());
        seen.push(p);
    }
    // (Its sea's share by area: each row of pixels as much as its latitude's circle.)
    let sea = &seen[Step::ALL.iter().position(|s| *s == Step::Water).expect("its water")];
    let (mut wet, mut all) = (0.0, 0.0);
    for (k, px) in sea.chunks_exact(4).enumerate() {
        let lat = (90.0 - 180.0 * ((k / WIDE) as f64 + 0.5) / HIGH as f64).to_radians();
        all += lat.cos();
        if px[..3] == [20, 50, 100] {
            wet += lat.cos();
        }
    }
    let share = m.plan.ground.land.sea;
    assert!((wet / all - share).abs() < 0.1, "its sea {:.2} of it, its numbers {share:.2}", wet / all);
}

/// A place is found back under the point where it is drawn, flat or on the globe, near or whole; and its way is the pixel's of its picture.
#[test]
fn a_place_is_found_back_where_it_is_drawn() {
    let r = egui::Rect::from_min_size(egui::pos2(10.0, 20.0), egui::vec2(800.0, 500.0));
    for seed in [3000, 66] {
        for look in [
            Look { globe: false, middle: [0.0, 0.0], near: 1.0 },
            Look { globe: false, middle: [0.0, 120.0], near: 1.0 },
            Look { globe: true, middle: [-30.0, 45.0], near: 1.0 },
            Look { globe: true, middle: [60.0, -100.0], near: 3.0 },
        ] {
            let mut found = 0;
            // (Pixels of its picture, and a place by the middle looked at.)
            let mut ways: Vec<_> = [(300, 200), (512, 256), (700, 100), (900, 400), (100, 300)].map(|p| way_at(seed, [p.0, p.1])).to_vec();
            ways.push(world::other_world::way_on_planet(seed, look.middle[0] + 3.0, look.middle[1] - 4.0));
            for d in ways {
                let Some(at) = drawn_at(seed, look, r, d) else { continue };
                if !r.contains(at) {
                    continue;
                }
                let back = under(seed, look, r, at).expect("the planet is drawn there");
                let off = (0..3).map(|k| (back[k] - d[k]).powi(2)).sum::<f64>().sqrt();
                assert!(off < 0.01, "{look:?}: {d:?} found {off:.4} off");
                found += 1;
            }
            assert!(found >= 1, "{look:?}: some of them seen");
        }
    }
}

/// What is told under the pointer is the cell's own: the step's line first after its place and its cell, its figure the map's.
#[test]
fn what_is_under_the_pointer_is_its_cell_s() {
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let covers = world::numbers::covers::covers_of(&m.map);
    let d = way_at(3000, [300, 200]);
    let c = world::map::ways::cell_of(d, m.map.size);
    let warmth = ascended::planet::told(Step::Warmth, &m, &covers, d);
    assert_eq!(warmth[2], ("Warmth".to_string(), format!("{:.1} °C", m.map.cells[c * 4 + 1])));
    let rain = ascended::planet::told(Step::Rain, &m, &covers, d);
    assert_eq!(rain[2], ("Rain".to_string(), format!("{:.2} m a year", m.map.cells[c * 4 + 2])));
    assert_eq!(warmth.len(), rain.len(), "every step's line told, the step's own first");
}
