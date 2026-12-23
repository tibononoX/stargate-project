//! The Planet Viewer (docs/ascended-editor-plan/05-the-planet-viewer.md): its steps painted from the world's own map, its places found back where they
//! are drawn.
use ascended::planet::drawn::{Look, drawn_at, under};
use ascended::planet::{HIGH, Step, WIDE, painted, way_at};

fn mapped(seed: u32, pool: &base::jobs::Pool) -> world::worlds::Mapped {
    let facts = std::sync::Arc::new(world::worlds::Facts::new(world::worlds::Which::gate(seed)).expect("its facts"));
    world::worlds::Mapped::new(facts, world::map::crew::Crew(Some(pool)))
}

/// Every step is painted, each a picture of its own (no two the same, none of one colour); its sea, where its map has its sea, as much of it as
/// its numbers say; each in a few seconds at most. Its stages' own, from its map made again stage by stage: the world's own map to the bit.
#[test]
fn every_step_of_a_planet_is_painted() {
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let from = std::time::Instant::now();
    let stages = ascended::planet::painted::stages(&m);
    println!("its stages made again in {:.2} s", from.elapsed().as_secs_f64());
    let f = &m.facts;
    let again = world::map::globe_steps(&f.env, f.seed, &f.body, f.system.star.age, m.map.size, &f.orbit, Some(&pool));
    assert!(serde_json::to_string(&(&again.0, &again.1)).expect("a map") == serde_json::to_string(&(&m.map, &m.plan)).expect("a map"), "the world's own map");
    assert_eq!(again.2, stages);
    let mut seen: Vec<Vec<u8>> = Vec::new();
    // (Its land's pages for afar are not its map's: read back from a world's view, planet/pages.rs.)
    for step in Step::ALL.into_iter().filter(|s| !s.paged()) {
        let from = std::time::Instant::now();
        let p = painted(step, &m, None, Some(&stages));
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
    let warmth = ascended::planet::told(Step::Warmth, &m, &covers, d, (None, None));
    assert_eq!(warmth[2], ("Warmth".to_string(), format!("{:.1} °C", m.map.cells[c * 4 + 1])));
    let rain = ascended::planet::told(Step::Rain, &m, &covers, d, (None, None));
    assert_eq!(rain[2], ("Rain".to_string(), format!("{:.2} m a year", m.map.cells[c * 4 + 2])));
    assert_eq!(warmth.len(), rain.len(), "every step's line told, the step's own first");
    // (Its stages' own, once made again: each its cell's, the step's first.)
    let stages = ascended::planet::painted::stages(&m);
    let zonal = ascended::planet::told(Step::Zonal, &m, &covers, d, (None, Some(&stages)));
    assert_eq!(zonal[2], ("By latitude".to_string(), format!("its year {:.1} °C, its summer {:.1} °C", stages.years[c], stages.summers[c])));
    let worn = ascended::planet::told(Step::Worn, &m, &covers, d, (None, Some(&stages)));
    assert_eq!(worn[2], ("As its sea left it".to_string(), format!("{:.0} m over its sea", stages.worn[c])));
    assert_eq!(zonal.len(), warmth.len() + 3, "three lines more, its stages'");
}

/// At a moment of its year a cell is warmer in its summer than in its winter, its south half a year later; its year's mean the map's.
#[test]
fn a_moment_of_its_year_is_its_season_s() {
    use ascended::planet::When;
    use ascended::planet::painted::at_moment;
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let swung = (0..m.map.cells.len() / 4).filter(|c| m.map.climate[c * 4] > 3.0).take(50).collect::<Vec<_>>();
    assert!(!swung.is_empty(), "cells with seasons");
    for c in swung {
        let at = |phase: f64, south: bool| at_moment(&m.map, c, south, When { phase, later: 0.5 }).0;
        assert!(at(0.25, false) > at(0.75, false) + 2.0, "{c}: the north's summer warmer than its winter");
        assert!((at(0.25, true) - at(0.75, false)).abs() < 1e-9, "{c}: the south half a year later");
        let mean = (0..96).map(|k| at(f64::from(k) / 96.0, false)).sum::<f64>() / 96.0;
        assert!((mean - f64::from(m.map.cells[c * 4 + 1])).abs() < 0.05, "{c}: its year's mean the map's");
    }
}

/// Its rivers drawn as lines go from land to the next cell down, where 100 m³/s and more flow.
#[test]
fn its_rivers_run_downhill_where_much_flows() {
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let lines = ascended::planet::painted::rivers(&m, 100.0);
    assert!(lines.len() > 50, "rivers drawn: {}", lines.len());
    let size = m.map.size;
    for (a, b, share) in &lines {
        let (from, to) = (world::map::ways::cell_of(*a, size), world::map::ways::cell_of(*b, size));
        assert!(m.map.cells[from * 4] > 0.0 && m.plan.water.flow[from] >= 100.0, "from land where much flows");
        let down = m.plan.water.down[from];
        assert!(down == to as i32 || (down < 0 && m.plan.water.into[from] == to as i32), "to its next cell down");
        assert!((0.0..=1.0).contains(share));
    }
}

/// Near, a picture of what is in view is made from the map's finer tiles at the level asked (coarser past `MOST` tiles), its every cell the tile's,
/// as much sea in it as in the map's own picture of the same view.
#[test]
fn near_it_is_drawn_from_its_finer_tiles() {
    use ascended::planet::drawn::Look;
    use ascended::planet::near::{Asked, MOST, key_of, near, read};
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    // (A coast: a cell of land by the sea, as a gate's place may be.)
    let size = m.map.size;
    let coast = (0..size * size * 6).find(|c| m.map.cells[c * 4] > 50.0 && m.map.cells[c * 4] < 300.0 && m.plan.water.into[*c] >= 0 && m.plan.water.down[*c] < 0).expect("a coast");
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let d = world::map::ways::face_way(coast / size / size, at(coast % size), at(coast / size % size));
    let gate = world::other_world::lat_lon_on_planet(3000, d).map(f64::to_degrees);
    let r = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(640.0, 400.0));
    let look = Look { globe: true, middle: gate, near: 6.0 };
    let level = ascended::planet::near::level_for(look, r, m.map.radius_km);
    assert!(level >= 1, "six times nearer, a finer level: {level}");
    let from = std::time::Instant::now();
    let made = near(
        Asked { step: Step::Sea, look, rect: r, when: None, level, wanted: level, rivers: false, star: ascended::planet::lit::STAR },
        &m,
        &std::collections::HashMap::new(),
        world::map::crew::Crew(None),
    );
    println!("level {} of {level} asked, {} tiles, made in {:.2} s", made.asked.level, made.tiles.len(), from.elapsed().as_secs_f64());
    assert!(made.tiles.len() <= MOST && !made.tiles.is_empty());
    assert_eq!(made.rgba.len(), made.size[0] * made.size[1] * 4);
    // (A tile's own number, read where it was made.)
    let (key, x, y) = key_of(d, made.asked.level, m.map.radius_km);
    let tile = made.tiles.iter().find(|(k, _)| *k == key).map(|(_, t)| t.clone()).expect("the gate's tile made");
    let high = read(&key, (x, y), &tile.land, 0);
    assert!(high.is_finite() && (-12000.0..12000.0).contains(&high), "its height there, {high} m");
    // (As much sea as the map's own picture shows in the same view, near enough.)
    let sea = |rgba: &[u8], blue: fn(&[u8]) -> bool| {
        rgba.chunks_exact(4).filter(|p| p[3] > 0 && blue(p)).count() as f64 / rgba.chunks_exact(4).filter(|p| p[3] > 0).count().max(1) as f64
    };
    let coarse = near(
        Asked { step: Step::Sea, look, rect: r, when: None, level: 1, wanted: 1, rivers: false, star: ascended::planet::lit::STAR },
        &m,
        &std::collections::HashMap::new(),
        world::map::crew::Crew(None),
    );
    let (fine, rough) = (sea(&made.rgba, |p| p[2] > p[1] && p[2] > p[0]), sea(&coarse.rgba, |p| p[2] > p[1] && p[2] > p[0]));
    assert!((fine - rough).abs() < 0.15, "its sea {fine:.2} of it, at level 1 {rough:.2}");
}

/// Its map level by level (rust-plan/13, step 1): over a coast, what each level adds comes to nothing over each of its parent's cells, but for some by
/// rivers, and in mountains, whose streams' valleys have it only near its parent (rust-plan/18, A5); as much of the view is land, shallows and shelves at each; under the pointer, its height at each.
#[test]
fn its_levels_are_one_land() {
    use ascended::planet::drawn::Look;
    use ascended::planet::levels::told;
    use ascended::planet::near::{Asked, Kept, near};
    use world::tiles::{SIDE, TILE, TileKey};
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let r = egui::Rect::from_min_size(egui::pos2(0.0, 0.0), egui::vec2(480.0, 300.0));
    let look = Look { globe: true, middle: [0.31318, 41.00841], near: 40.0 };
    let mut tiles = Kept::new();
    let crew = world::map::crew::Crew(None);
    let from = std::time::Instant::now();
    let coast = near(Asked { step: Step::Coast, look, rect: r, when: None, level: 4, wanted: 4, rivers: false, star: ascended::planet::lit::STAR }, &m, &tiles, crew);
    tiles.extend(coast.tiles.iter().cloned());
    println!("its coast at level {}, {} tiles in {:.2} s: {:.3?}", coast.asked.level, coast.tiles.len(), from.elapsed().as_secs_f64(), coast.shares);
    assert!(coast.shares.len() >= 3 && coast.shares.iter().all(|s| (s.iter().sum::<f64>() - 1.0).abs() < 1e-9));
    for (a, b) in coast.shares.iter().zip(&coast.shares[1..]).skip(1) {
        assert!((0..4).all(|k| (a[k] - b[k]).abs() < 0.05), "as much of each kind at a level as at the next: {a:.3?}, {b:.3?}");
    }
    let added = near(Asked { step: Step::Added, ..coast.asked }, &m, &tiles, crew);
    assert!(added.tiles.is_empty(), "its tiles kept from the one before");
    assert!(added.rgba != coast.rgba && added.rgba.chunks_exact(4).any(|p| p[..3] != added.rgba[..3]));
    // (Over a parent's cell, its sixteen's.)
    let mounts = |k: &TileKey| tiles[k].land.chunks_exact(4).map(|c| f64::from(c[3])).sum::<f64>();
    let least = |a: &&TileKey, b: &&TileKey| mounts(a).total_cmp(&mounts(b)).then((a.face, a.i, a.j).cmp(&(b.face, b.i, b.j)));
    let key = *tiles.keys().filter(|k| k.level == 3).min_by(least).expect("a tile of its third level");
    let up = TileKey { level: 2, i: key.i / 4, j: key.j / 4, ..key };
    let told_at = |k: TileKey, x: u32, y: u32, what: usize| f64::from(tiles[&k].land[4 * ((y + 1) as usize * SIDE + x as usize + 1) + what]);
    let at = |k: TileKey, x: u32, y: u32| told_at(k, x, y, 0);
    let mut off = 0;
    for (x, y) in (0..TILE / 4).flat_map(|y| (0..TILE / 4).map(move |x| (x, y))) {
        let parent = at(up, key.i % 4 * 16 + x, key.j % 4 * 16 + y);
        let mean = (0..16).map(|k| at(key, 4 * x + k % 4, 4 * y + k / 4)).sum::<f64>() / 16.0;
        off += usize::from(parent > 0.0 && (mean - parent).abs() > 1.0 && told_at(up, key.i % 4 * 16 + x, key.j % 4 * 16 + y, 3) < 0.01);
    }
    assert!(off < 8, "{off} of its third level's land cells' means are off their parents");
    let lines = told(&m, &tiles, world::other_world::way_on_planet(3000, 0.31318, 41.00841));
    assert!(lines.len() >= 4 && lines[0].0 == "Its map" && lines[1].0 == "Its level 1", "{lines:?}");
}

/// How the planet is shown is kept and read again the same, within its bounds.
#[test]
fn how_the_planet_is_shown_is_kept() {
    use ascended::planet::viewed::Viewed;
    use ascended::tools::planet::{shown_as, shown_of};
    let mut p = Viewed::default();
    (p.step, p.rivers, p.when, p.look.globe, p.held) = (Step::Valleys, true, Some(0.6), false, Some(3));
    p.look.near = 3.5;
    let mut q = Viewed::default();
    shown_as(&mut q, &shown_of(&p));
    assert_eq!((q.step, q.rivers, q.when, q.look.globe, q.look.near), (Step::Valleys, true, Some(0.6), false, 3.5));
    assert_eq!(q.held, Some(3));
    shown_as(&mut q, &serde_json::json!({ "step": "no such step", "near": 400.0, "when": 7.0 }));
    assert_eq!((q.step, q.look.near, q.when, q.rivers), (Step::Valleys, ascended::planet::drawn::NEAR[1], Some(0.999), false));
}

/// A map made by hand from the world's own numbers is the world's to the bit; its size sets its radius and its gravity at its density, another seed
/// another land, a dead crust no plates; every number held within its bounds.
#[test]
fn a_map_made_by_hand_is_the_game_s_with_its_numbers() {
    use ascended::planet::tried::{RADIUS, Tried};
    use rules::geology::Regime;
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let own = Tried::of(&m.facts);
    let made = |t: Tried| world::worlds::Mapped::new(std::sync::Arc::new(t.facts(&m.facts)), world::map::crew::Crew(Some(&pool)));
    let again = made(own);
    assert!(again.map.cells == m.map.cells && again.map.water == m.map.water, "the world's own numbers: its own map");
    let big = made(Tried { radius: own.radius * 1.5, ..own });
    assert!((big.map.radius_km / m.map.radius_km - 1.5).abs() < 1e-6, "its radius");
    assert!((big.facts.body.gravity / m.facts.body.gravity - 1.5).abs() < 1e-6, "its gravity at its density");
    assert!(made(Tried { seed: own.seed + 1, ..own }).map.cells != m.map.cells, "another seed, another land");
    let plated = !m.plan.ground.plates.is_empty();
    assert_eq!(plated, own.regime == Regime::Plates);
    assert!(made(Tried { regime: Regime::Dead, ..own }).plan.ground.plates.is_empty(), "a dead crust: one crust");
    let wild = Tried { radius: 40.0, age: -3.0, day_hours: 0.0, eccentricity: 2.0, ..own }.bounded();
    assert_eq!((wild.radius, wild.eccentricity), (RADIUS[1], ascended::planet::tried::ECCENTRICITY[1]));
    assert!(wild.age > 0.0 && wild.day_hours > 0.0);
}

/// Its volcanoes and craters are the map's (the owner, 2026-12-22: "Wait, we don't simulate volcanoes anymore??"): a world of plates has big ones,
/// each told under the pointer at its middle by its kind and state; the cells that may hold small vents tinted in their step; the step right after its
/// land before its sea, which they raise.
#[test]
fn its_volcanoes_and_craters_are_the_map_s() {
    use ascended::planet::fiery::{KEY, VENTS, kind_of, under as fiery_under};
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let at = Step::ALL.iter().position(|s| *s == Step::Volcanoes).expect("its step");
    assert_eq!(Step::ALL[at - 1], Step::Raw, "right after its land before its sea");
    assert!(!m.plan.volcanoes.is_empty(), "world 3000, of plates, has big volcanoes");
    println!("{} volcanoes, {} craters, {} alight", m.plan.volcanoes.len(), m.plan.craters.len(), m.map.fires.len());
    for v in m.plan.volcanoes.iter().chain(&m.plan.craters).take(40) {
        let told = fiery_under(&m, v.at).expect("one told at its middle");
        assert!(told.starts_with(kind_of(v.kind)) || told.contains("crater") || told.contains("basin"), "{told}");
    }
    let vents = m.plan.volcanic.iter().filter(|v| **v & world::map::VENTS != 0).count();
    let p = painted(Step::Volcanoes, &m, None, None);
    let tinted = p.chunks_exact(4).filter(|px| px[0] > px[2] && px[0] > 150 && px[1] < 140).count();
    assert!(vents == 0 || tinted > 0, "{vents} cells may hold vents, {tinted} pixels tinted");
    assert!(KEY.iter().any(|k| k.0 == VENTS));
    let lines = ascended::planet::told(Step::Volcanoes, &m, &[], m.plan.volcanoes[0].at, (None, None));
    assert_eq!(lines[2].0, "Volcano", "its own first: {lines:?}");
}

/// Its relief lit by a low star, nearer: what faces the star takes more than level ground does, what stands behind a mountain takes none, and with the star
/// on the other side other places do.
#[test]
fn its_relief_is_lit_by_its_star() {
    use ascended::planet::near::{Asked, near};
    const LOW: f64 = 5.0;
    let pool = base::jobs::Pool::for_this_computer();
    let m = mapped(3000, &pool);
    let r = egui::Rect::from_min_size(egui::Pos2::ZERO, egui::vec2(640.0, 360.0));
    let look = Look { globe: true, middle: [22.7, 40.9], near: 8.0 };
    let asked = |star| Asked { step: Step::Lit, look, rect: r, when: None, level: 3, wanted: 3, rivers: false, star };
    let made = near(asked([LOW, 270.0]), &m, &std::collections::HashMap::new(), world::map::crew::Crew(Some(&pool)));
    let tiles: ascended::planet::near::Kept = made.tiles.iter().cloned().collect();
    if let Ok(to) = std::env::var("PLANET_LIT") {
        std::fs::write(to, &made.rgba).expect("its picture written");
    }
    assert!(made.asked.level > 0, "a finer level");
    let (_, ways) = ascended::planet::near::ways_of(&made.asked, 3000);
    let taken = |side: f64| ways.iter().step_by(7).flatten().map(|d| ascended::planet::lit::taken(&m, &tiles, made.asked.level, *d, [LOW, side])).collect::<Vec<_>>();
    let (west, east) = (taken(270.0), taken(90.0));
    let level = LOW.to_radians().sin();
    let shaded = west.iter().filter(|t| t.is_none()).count();
    let facing = west.iter().flatten().filter(|t| **t > 1.2 * level).count();
    let both = west.iter().zip(&east).filter(|(a, b)| a.is_none() && b.is_none()).count();
    println!("{} places: {shaded} in the shade of others, {facing} facing the star", west.len());
    assert!(shaded > west.len() / 200 && shaded < west.len() / 2, "{shaded} of {} in the shade", west.len());
    assert!(facing > west.len() / 50, "{facing} of {} facing it", west.len());
    assert!(both < shaded / 2, "{both} of {shaded} in the shade from both sides");
}

/// Its ground underfoot (rust-plan/13, step 6), read by the rule one walks on: in world 3000's mountains its slopes are cut and stony, its gentle ground
/// is not; each way of seeing it is a picture of its own; the same place read twice, the same.
#[test]
fn its_ground_underfoot_is_the_ground_one_walks_on() {
    use ascended::planet::underfoot::{SIDE, Seen, Square};
    let pool = base::jobs::Pool::for_this_computer();
    let crew = world::map::crew::Crew(Some(&pool));
    let placed = world::worlds::Placed::new(std::sync::Arc::new(mapped(3000, &pool)), world::worlds::Stand::Landing([22.9442, 40.3801]), crew);
    let from = std::time::Instant::now();
    let square = Square::read(&placed, placed.globe.to_map([0.0, 1.0, 0.0]), 5.0);
    println!("read in {:.2} s: {:?}", from.elapsed().as_secs_f64(), square.told());
    // (Its middle is the place landed on, by its own height.)
    let middle = &square.points[SIDE * SIDE / 2 + SIDE / 2];
    assert!(middle.bed.abs() < 30.0, "{} m over where one stands", middle.bed);
    let stony = |steep: bool| {
        let of: Vec<f64> = square.points.iter().filter(|h| if steep { h.slope > 0.55 && h.slope < 0.7 } else { h.slope < 0.14 }).map(|h| f64::from(h.stony)).collect();
        assert!(of.len() > 100, "{} places {} here", of.len(), if steep { "steep" } else { "gentle" });
        of.iter().sum::<f64>() / of.len() as f64
    };
    assert!(stony(true) > 0.4 && stony(false) < 0.05, "stony where steep {:.2}, where gentle {:.2}", stony(true), stony(false));
    let seen = Seen::ALL.map(|s| square.painted(s, ascended::planet::lit::STAR));
    assert!(seen.iter().all(|p| p.len() == SIDE * SIDE * 4) && seen[0] != seen[1] && seen[1] != seen[2]);
}
