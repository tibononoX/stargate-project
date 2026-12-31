//! No river climbs (docs/rust-plan/24, RW1): walked on the land as it is drawn near, both ways from rivers of the map's finest squares. By many more, and with where the worst are:
//! `world/examples/rivers`.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;
#[path = "../examples/rivers/cones.rs"]
#[allow(dead_code)]
mod cones;
#[path = "../examples/rivers/steep.rs"]
#[allow(dead_code)]
mod steep;
#[path = "../examples/rivers/walk.rs"]
#[allow(dead_code)]
mod walk;

use base::jobs::Pool;
use walk::{Lies, MAY, On, Step, Walker, apart, beside, moved, picked, stretches};
use world::map::ways::{V3, cross, dot, face_way, unit, way_face};
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::map::valleys::width_of;
use world::tiles::{CELLS, Cutter, Lists, NARROWEST, SIDE, TILE, TileKey, TileNumbers, finest, level_size};
use world::worlds::Which;

fn told_at(w: V3) -> [f64; 2] {
    lat_lon_on_planet(3000, w).map(f64::to_degrees)
}
/// So many of its map's squares have their rivers walked: by fewer, one great river is most of its bends, and whether a bad stretch is met is luck.
const PLACES: usize = 40;
/// One stretch in so many may climb by over half a metre or say its end is farther again: 2 of 110 here, and over 250 places within 45 degrees of its equator some 2 in 100 (2026-12-29), at a
/// brook's very source, over a lake that a river's water fills, and some not looked at yet (docs/rust-plan/25-erosion/03-the-steps.md).
const ONE_IN: usize = 20;
fn bad(s: &walk::Stretch) -> bool {
    s.back > MAY || s.told.farther >= FARTHER
}

/// The walks, once for both tests that ask for them.
fn walked() -> &'static [walk::Stretch] {
    static WALKED: std::sync::OnceLock<Vec<walk::Stretch>> = std::sync::OnceLock::new();
    WALKED.get_or_init(|| walked_over(PLACES))
}
const THREADS: usize = 6;
fn from_one(p: &world::worlds::Placed, way: V3) -> Vec<walk::Stretch> {
    let (mut w, mut begins) = (Walker::of(p), Vec::new());
    beside(p, [way].into_iter(), &mut Lies::default(), &mut begins);
    let mut walked: Vec<Vec<On>> = Vec::new();
    for b in &begins {
        let Some((first, u)) = w.met(b) else { continue };
        // (A river once, however many of its places one may begin at: five on one great river were a third of all that was walked.)
        let near = |o: &On| apart(o.at, first.at, w.radius) < 3.0 * o.half + 30.0;
        if walked.iter().flatten().any(near) {
            continue;
        }
        let [ahead, behind] = [u, u.map(|v| -v)].map(|u| w.walk(first, u).0);
        walked.push(behind.into_iter().rev().map(|o| On { along: -o.along, ..o }).chain([first]).chain(ahead).collect());
    }
    walked.iter().flat_map(|line| stretches(line)).collect()
}
fn walked_over(places: usize) -> Vec<walk::Stretch> {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    // (By its height before it came down to its great rivers: the same rivers, whatever that rule does.)
    let high = |c: usize| map.cells[4 * c] + p.mapped.plan.lowered[c];
    let runs: Vec<usize> = (0..6 * size * size).filter(|c| (100.0..2500.0).contains(&high(*c)) && map.water[4 * c + 2] > 0.7).collect();
    let ways: Vec<V3> = picked(runs, places).into_iter().map(|c| face_way(c / size / size, at(c % size), at(c / size % size))).collect();
    std::thread::scope(|s| {
        // (On a few threads: one a place took the whole processor from whatever else ran.)
        let each: Vec<_> = ways
            .chunks(ways.len().div_ceil(THREADS))
            .map(|some| {
                let p = &p;
                s.spawn(move || some.iter().flat_map(|way| from_one(p, *way)).collect::<Vec<_>>())
            })
            .collect();
        each.into_iter().flat_map(|t| t.join().unwrap()).collect()
    })
}
/// What it says of itself is what one walks along (RW3): nearer its sea or its lake all the way down, by its own fall as far down as it goes, in its bends' inside.
#[test]
fn a_river_tells_how_it_runs() {
    let all = walked();
    let sum = |of: fn(&walk::Stretch) -> f64| all.iter().map(of).sum::<f64>();
    let (long, fall, nearer, told) = (sum(|s| s.long), sum(|s| s.fall), sum(|s| s.told.nearer), sum(|s| s.told.fall));
    println!("over {long:.0} m walked {nearer:.0} m nearer its end; it falls {fall:.0} m, {told:.0} by its own word");
    for s in all {
        let at = [told_at(s.between[0]), told_at(s.between[1])];
        if s.told.farther >= FARTHER {
            println!("farther from its end by {:.0} m again on its way down, near {at:.4?}", s.told.farther);
        }
        assert!((0.03..12.0).contains(&s.told.speed), "it runs {} m a second, falling {:.1} m over {:.0}, near {at:.4?}", s.told.speed, s.fall, s.long);
    }
    // (Its line on its map is shorter than the bends one walks.)
    assert!((0.7..1.02).contains(&(nearer / long)) && (0.85..1.15).contains(&(told / fall)));
    let bends: Vec<_> = all.iter().flat_map(|s| s.told.bends.iter()).filter(|[_, walked, half]| 2.0 * half * walked.abs() > 1.0 / 6.0).collect();
    let right = bends.iter().filter(|[told, walked, _]| told * walked > 0.0).count();
    println!("{} steps in bends of six widths and less, the inside right at {right}", bends.len());
    assert!(bends.len() > 200 && right as f64 > 0.9 * bends.len() as f64);
}
/// How far from its end a river may say it is again, further down, m: a loop of its bends turns back up its line on its map.
const FARTHER: f64 = 100.0;
/// (Before it, 16 of 20 came back up by more, the worst by 104 m.)
#[test]
fn no_river_climbs() {
    let all = walked();
    let of = |what: fn(&walk::Stretch) -> f64| all.iter().filter(|s| !bad(s)).map(what).sum::<f64>();
    let wrong = all.iter().filter(|s| bad(s)).count();
    for s in all.iter().filter(|s| bad(s)) {
        println!("  {:.1} m up, {:.0} m farther, half as wide {:.0} m, from {:.5?} to {:.5?}", s.back, s.told.farther, s.half, told_at(s.between[0]), told_at(s.between[1]));
    }
    let (long, fall, climb, most) = (of(|s| s.long), of(|s| s.fall), of(|s| s.climb), all.iter().map(|s| s.back).fold(0.0, f64::max));
    if let Some(s) = all.iter().max_by(|a, b| a.back.total_cmp(&b.back)) {
        println!("the worst, from {:.5?} to {:.5?}", told_at(s.between[0]), told_at(s.between[1]));
    }
    println!("{wrong} of {} stretches climb or turn away; the others, {:.0} km: they fall {fall:.0} m and climb {climb:.1}, the worst {most:.1}", all.len(), long / 1000.0);
    assert!(all.len() >= 5 && long > 100_000.0, "{} stretches, {long} m", all.len());
    assert!(wrong * ONE_IN <= all.len(), "{wrong} of {} stretches climb or turn away, the worst by {most} m at once", all.len());
    assert!(climb < 0.001 * fall, "the others climb {climb} m for {fall} down");
}

/// Where rivers climbed, by 1.6 to 33 m, till 2026-12-27, each with a place a little further along: by one it ran into, steep and beside it on its way; with low land beside; by a small lake that stood
/// over it; between two that ran side by side, one 90 m over the other. (World 4's second is where that river runs since its land came down to its great rivers. The two side by side were world 3000's, by 37.905, -34.973, till the rain's lines were mended: they are not there any more.)
const CLIMBED: [(u32, [[f64; 2]; 2]); 5] = [
    (4, [[21.53764, 23.82365], [21.53742, 23.82365]]),
    (4, [[-5.68871, 24.33152], [-5.68808, 24.33285]]),
    (14, [[-17.50662, -57.44771], [-17.51837, -57.43678]]),
    (66, [[-41.42440, 80.22273], [-41.42465, 80.22306]]),
    // (A great one, 210 m over a hill that was a lake's land, till 2026-12-29: ticket 211.)
    (3000, [[-55.44337, -69.49940], [-55.44672, -69.49760]]),
];
#[test]
fn no_river_climbs_where_one_did() {
    let pool = Pool::for_this_computer();
    for places in CLIMBED.chunk_by(|a, b| a.0 == b.0) {
        let p = frame::world(Which::gate(places[0].0), &pool).0;
        for (seed, [a, b]) in places {
            let [a, b] = [a, b].map(|q| way_on_planet(*seed, q[0], q[1]));
            let (mut w, u) = (Walker::of(&p), unit(core::array::from_fn(|i| b[i] - a[i])));
            // (The nearest within some 700 m to each side: its bends move with its world's own small land.)
            let Step::On(first) = w.across(a, u, 280.0) else { panic!("no river on world {seed} at {:.5?}", told_at(a)) };
            let [ahead, behind] = [u, u.map(|v| -v)].map(|u| w.walk(first, u).0);
            let line: Vec<On> = behind.into_iter().rev().map(|o| On { along: -o.along, ..o }).chain([first]).chain(ahead).collect();
            let all = stretches(&line);
            let (long, most) = (all.iter().map(|s| s.long).sum::<f64>(), all.iter().map(|s| s.back).fold(0.0, f64::max));
            println!("world {seed}: {:.1} km walked, {most:.2} m up at the most", long / 1000.0);
            assert!(long > 1000.0 && most <= MAY, "world {seed}: {long:.0} m walked, {most:.1} m up at once");
        }
    }
}

/// By how many of a world's great craters its rivers are walked; the most one may climb there, m, and by how much one stretch in twenty may (`ONE_IN`): by 227 of them on six worlds 26 of 996
/// climbed by over half a metre, two by over 5, the worst 27; 79 of 884 and 965 m before (2026-12-29).
const CRATERS: usize = 12;
const CLIMBS: f64 = 30.0;
const SOME: f64 = 5.0;
/// None climbs by a great crater (rust-plan/24, RW7): their beds were told by a land without them, level over a bowl 900 m deep. Those its map's rivers run through are only as deep as they leave
/// them (`world::tiles::bowls`); those by no river, as deep as they were made.
#[test]
fn no_river_climbs_by_a_great_crater() {
    let pool = Pool::for_this_computer();
    for seed in [3000, 114] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let (m, bowls) = (&p.mapped, &p.mapped.planes.bowls);
        let by_river = |at: V3| m.plan.valleys.runs(world::map::ways::cell_of(at, m.map.size));
        let all: Vec<_> = m.plan.craters.iter().zip(&bowls.craters).filter(|(v, _)| by_river(v.at)).collect();
        let left: Vec<f64> = m.plan.craters.iter().zip(&bowls.craters).map(|(made, now)| now.deep / made.deep.max(1e-9)).collect();
        let many = |f: fn(f64) -> bool| left.iter().filter(|v| f(**v)).count();
        println!("world {seed}: {} great craters, {} as deep as made, {} over half, {} under a tenth", left.len(), many(|v| v >= 1.0), many(|v| v > 0.5), many(|v| v < 0.1));
        assert!(many(|v| v >= 1.0) > 0 && left.iter().all(|v| (0.0..=1.0).contains(v)), "world {seed}: {left:.2?}");
        // (Where each cuts its rim and its floor: its middle, and round it at six tenths of its half width.)
        let ways: Vec<V3> = all.iter().step_by((all.len() / CRATERS).max(1)).flat_map(|(v, _)| {
            let e = unit(cross([0.0, 1.0, 0.0], v.at));
            let n = cross(v.at, e);
            let round = move |k: i32| {
                let (y, x) = (f64::from(k) * std::f64::consts::TAU / 6.0).sin_cos();
                unit(std::array::from_fn(|i| v.at[i] + 0.6 * v.crater * (x * e[i] + y * n[i])))
            };
            std::iter::once(v.at).chain((0..6).map(round))
        }).collect();
        let walked: Vec<walk::Stretch> = std::thread::scope(|s| {
            let each: Vec<_> = ways.chunks(ways.len().div_ceil(THREADS)).map(|some| s.spawn(|| some.iter().flat_map(|way| from_one(&p, *way)).collect::<Vec<_>>())).collect();
            each.into_iter().flat_map(|t| t.join().unwrap()).collect()
        });
        let (climb, worst) = (walked.iter().filter(|s| s.back > SOME).count(), walked.iter().map(|s| s.back).fold(0.0, f64::max));
        for s in walked.iter().filter(|s| s.back > MAY) {
            let [from, to] = s.between.map(|w| lat_lon_on_planet(seed, w).map(f64::to_degrees));
            println!("  {:.1} m from {from:.5?} to {to:.5?}, half as wide {:.0} m, {:.0} m high", s.back, s.half, s.high);
        }
        println!("world {seed}: {} stretches by them, {climb} climb by over {SOME} m, by {worst:.1} m at the most", walked.len());
        assert!(walked.len() > 20 && climb * ONE_IN <= walked.len().max(ONE_IN) && worst < CLIMBS, "world {seed}: {climb} of {}, by {worst:.1} m", walked.len());
    }
}

/// No river runs through a volcano: its bed was told by the land without them, and by 40 of world 7's five cells in six beside a river stood over 1,500 m over it, walls kilometres high
/// (ticket 214, 2026-12-29).
#[test]
fn no_river_runs_through_a_volcano() {
    let pool = Pool::for_this_computer();
    for seed in [7, 114] {
        let l = cones::looked(&frame::world(Which::gate(seed), &pool).0, THREADS, 40);
        let [_, high, wall, _] = l.deep;
        println!("world {seed}: {} cells by a river on {} volcanoes; land over it by over 700 m {high}, 1500 m {wall}", l.by, l.some);
        assert!(l.by > 1000 && high * 50 < l.by && wall * 1000 < l.by, "world {seed}: {high} and {wall} of {}, the worst {:?}", l.by, l.worst.first());
        assert!(l.under * 100 < l.by, "world {seed}: {} of {} on walls, the worst {:?}", l.under, l.by, l.lowest.first());
    }
}

/// One river that runs into another is no wider in the cell they meet in than where it comes from, over a whole map; and by the great river of world 3000 its square tells that one, not five.
/// (Each was told as wide as the one it ran into: five of 43 m and less lay on that one, each 1,750 m wide, more than a place keeps of, and its water stood in teeth 15 m high. Ticket 233.)
#[test]
fn a_side_stream_is_no_wider_than_itself() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let (map, water) = (&m.map, &m.plan.water);
    let cut = Cutter::of(&m.plan, map, &m.planes, map.radius_km * 1000.0 * std::f64::consts::FRAC_PI_2 / map.size as f64, true);
    let (mut all, mut joined) = (Vec::new(), 0);
    for c in 0..6 * map.size * map.size {
        all.clear();
        cut.chords(c, &mut all);
        let widest = m.plan.valleys.into_cell(c).iter().map(|u| width_of(f64::from(water.flow[*u as usize])) / 2.0);
        // (All that come in but the river itself, the greatest of them.)
        let mut widest: Vec<f64> = widest.collect();
        widest.sort_by(|a, b| b.total_cmp(a));
        let most = widest.get(1).map_or(0.0, |w| w.max(NARROWEST));
        for k in all.iter().filter(|k| k.into != 0) {
            joined += 1;
            assert!(k.wide <= most + 1e-6, "cell {c}: {} runs into {} {:.1} m wide, the widest that comes in beside it {most:.1}", k.stem, k.into, k.wide);
        }
    }
    println!("{joined} pieces of rivers that run into another");
    assert!(joined > 1000);

    let way = world::map::ways::aside(way_on_planet(3000, -52.8022, -19.7614), map.radius_km);
    let ((face, s, t), level) = (way_face(way), finest(map.radius_km));
    let g = f64::from(level_size(level) / TILE);
    let key = TileKey { face: face as u32, level, i: (s * g) as u32, j: (t * g) as u32 };
    let square = m.square(key);
    // (Its rivers' widths, as its cells tell them: a second one, some 570 m wide, does run in there, and the brooks beside them.)
    let mut widths = std::collections::BTreeMap::<i32, f32>::new();
    for v in (CELLS..4 * CELLS).map(|c| &square.water[4 * c..][..4]).filter(|v| v[3] as i32 & 2047 != 0) {
        let w = widths.entry(v[3] as i32 & 2047).or_default();
        *w = w.max((v[1] / 128.0).floor() / 10.0);
    }
    let wide: Vec<f32> = widths.values().copied().filter(|w| *w > 200.0).collect();
    println!("the rivers of its square, half as wide as each is, m: {widths:?}");
    assert!((1..=2).contains(&wide.len()) && wide.iter().filter(|w| **w > 500.0).count() == 1, "{wide:?}");
}

/// A great river's water lies whole and level over its bed on a frozen plain too: a thaw lake that may not lie there, for the river, kept its level all the same, and wherever that was over the
/// river's its water was put away: teeth and square holes some 15 m deep (ticket 233).
#[test]
fn a_great_river_s_water_is_whole() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let radius = f64::from(p.numbers.R_);
    let c = way_on_planet(3000, -52.8022, -19.7614);
    let u = unit(cross([0.0, 1.0, 0.0], c));
    let (mut ground, mut own) = (world::worlds::Ground::new(96), world::worlds::Own::default());
    let (mut wet, mut dry) = (0, Vec::new());
    let [mut low, mut high] = [f64::INFINITY, f64::NEG_INFINITY];
    for by in (-30..=30).flat_map(|j| (-30..=30).map(move |i| [i, j].map(|v| 20.0 * f64::from(v)))) {
        let d = p.globe.from_map(moved(c, u, by, radius));
        assert!(ground.hold_own(&p, d, &mut own));
        let h = ground.here(&p, d);
        // (Well inside it: its banks and its islands are its own.)
        if h.river.is_none_or(|r| r.half < 700.0 || r.off.abs() > r.half - 200.0) {
            continue;
        }
        if h.water <= 0.0 {
            dry.push((by, h.water));
            continue;
        }
        wet += 1;
        (low, high) = (low.min(h.bed + h.water), high.max(h.bed + h.water));
    }
    println!("{wet} points under water, {} dry; its top from {low:.2} to {high:.2} m", dry.len());
    assert!(wet > 1000 && dry.is_empty(), "{} of {} dry, as {:?}", dry.len(), wet + dry.len(), &dry[..dry.len().min(4)]);
    assert!(high - low < 0.5, "{low} to {high}");
}

/// Cells side by side that have a river on either hand have it between them: past a corner sharper than a right angle they told it on other sides, hundreds of metres off, and it was drawn there, run
/// into another out of nothing. (Over six tenths of a cell from any piece of it: 48 squares by its rivers, those by such a one first. Those that wander are left out, their bends told apart.)
#[test]
fn a_river_told_on_either_hand_lies_between() {
    let p = frame::world(Which::gate(4), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let (map, size) = (&m.map, m.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let runs: Vec<usize> = (0..6 * size * size).filter(|c| (100.0..2500.0).contains(&map.cells[4 * c]) && map.water[4 * c + 2] > 0.7).collect();
    let ways = runs.iter().step_by(runs.len() / 47).map(|c| face_way(c / size / size, at(c % size), at(c / size % size)));
    let ways = std::iter::once(world::map::ways::aside(way_on_planet(4, 21.5355, 23.8245), map.radius_km)).chain(ways);
    let level = finest(map.radius_km);
    let keys: std::collections::BTreeSet<[u32; 3]> = ways
        .map(|d| {
            let ((face, s, t), g) = (way_face(d), f64::from(level_size(level) / TILE));
            [face as u32, (s * g) as u32, (t * g) as u32]
        })
        .collect();
    let keys: Vec<TileKey> = keys.into_iter().map(|[face, i, j]| TileKey { face, level, i, j }).collect();
    let told: Vec<(usize, Vec<Told>)> = std::thread::scope(|s| {
        let each: Vec<_> = keys.chunks(keys.len().div_ceil(8)).map(|some| s.spawn(move || some.iter().map(|k| either_hand(m, *k)).collect::<Vec<_>>())).collect();
        each.into_iter().flat_map(|t| t.join().unwrap()).collect()
    });
    let (asked, wrong) = (told.iter().map(|t| t.0).sum::<usize>(), told.into_iter().flat_map(|t| t.1).collect::<Vec<_>>());
    println!("{asked} pairs of cells with a river on either hand; {} with none between them: {:?}", wrong.len(), &wrong[..wrong.len().min(6)]);
    assert!(asked > 1000 && wrong.len() * 200 < asked, "{} of {asked}", wrong.len());
}
/// A river's number, how far off it two cells side by side say it is, m.
type Told = (i32, f32, f32);
/// A square's cells side by side that have a river on either hand, and those of them it does not run between.
fn either_hand(m: &world::worlds::Mapped, key: TileKey) -> (usize, Vec<Told>) {
    let (mut lists, mut t) = (Lists::default(), TileNumbers::default());
    m.tile(key, &mut lists, &mut t);
    let (radius, g) = (m.map.radius_km * 1000.0, f64::from(level_size(key.level)));
    let cell = radius * std::f64::consts::FRAC_PI_2 / g;
    let cut = Cutter::of(&m.plan, &m.map, &m.planes, cell, true);
    let on = |tile: u32, k: usize| (f64::from(tile * TILE) + k as f64 - 0.5) / g;
    let way = |c: usize| cut.warp(face_way(key.face as usize, on(key.i, c % SIDE), on(key.j, c / SIDE)));
    // (Those with more than a sixth of a river there: its number, how far off it is.)
    let whole = |v: usize| t.water[v + 1] % 128.0 >= 20.0;
    let told = |c: usize| (1..4).map(move |k| 4 * (k * CELLS + c)).filter(|v| whole(*v)).map(|v| (t.water[v + 3] as i32 & 2047, t.water[v])).filter(|r| r.0 != 0);
    let (pieces, mut asked, mut wrong) = (pieces_of(&lists), 0, Vec::new());
    for c in (0..CELLS).filter(|c| (1..SIDE - 2).contains(&(c % SIDE)) && (1..SIDE - 2).contains(&(c / SIDE))) {
        for (n, (stem, off)) in [c + 1, c + SIDE].into_iter().flat_map(|n| told(c).map(move |r| (n, r))) {
            let Some((_, its)) = told(n).find(|r| r.0 == stem && r.1 * off < 0.0) else { continue };
            let Some(all) = pieces.get(&stem).filter(|all| all.iter().all(|k| !k.2)) else { continue };
            let (a, b, k) = (way(c), way(n), f64::from(off / (off - its)));
            let here = unit(std::array::from_fn(|i| a[i] + k * (b[i] - a[i])));
            asked += 1;
            if all.iter().all(|k| off_piece(here, k) * radius > 0.6 * cell) {
                wrong.push((stem, off, its));
            }
        }
    }
    (asked, wrong)
}
/// A piece of a river: its ends, whether it wanders between them.
type Piece = (V3, V3, bool);
/// The pieces of rivers a square's lists hold (`tiles/lists.rs` `piece`: five texels each), by their river's number.
fn pieces_of(lists: &Lists) -> std::collections::BTreeMap<i32, Vec<Piece>> {
    let mut all: std::collections::BTreeMap<i32, Vec<Piece>> = std::collections::BTreeMap::new();
    let way = |k: usize| -> V3 { [lists.texels[k].x.into(), lists.texels[k].y.into(), lists.texels[k].z.into()] };
    let on = |k: usize| (way(k).iter().map(|v| v * v).sum::<f64>() - 1.0).abs() < 1e-5;
    for k in (0..lists.texels.len().saturating_sub(4)).filter(|k| on(*k) && on(k + 1)) {
        let told = lists.texels[k + 3].x;
        if told < 128.0 || told.fract() != 0.0 {
            continue;
        }
        let (of, piece) = (all.entry(told as i32 >> 7 & 2047).or_default(), (way(k), way(k + 1), told as i32 >> 6 & 1 == 1));
        if !of.contains(&piece) {
            of.push(piece);
        }
    }
    all
}
/// How far a way lies off a piece, as a share of the planet's radius.
fn off_piece(d: V3, (a, b, _): &Piece) -> f64 {
    let (ab, ad): (V3, V3) = (std::array::from_fn(|k| b[k] - a[k]), std::array::from_fn(|k| d[k] - a[k]));
    let t = (dot(ad, ab) / dot(ab, ab).max(1e-30)).clamp(0.0, 1.0);
    std::array::from_fn::<f64, 3, _>(|k| ad[k] - t * ab[k]).iter().map(|v| v * v).sum::<f64>().sqrt()
}

/// An old bend (`world/rules/oldBends.wgsl`) lies level, with its river beside it, open to it and on low ground: no ring of water, no steeper step in the land by it than the same land has without it. At five that a count from above found.
#[test]
fn an_old_bend_lies_level_with_its_river() {
    const HALF: i32 = 80;
    const STEP: f64 = 6.0;
    let side = 2 * HALF + 1;
    let mut wrong = Vec::new();
    for (seed, [lat, lon]) in [(3000, [-6.83, -124.9383]), (1, [-2.8607, -51.3898]), (1, [-50.7338, -52.4777]), (14, [-55.6278, 92.7667]), (7, [-10.0676, 81.3221])] {
        let p = frame::world(Which::gate(seed), &Pool::for_this_computer()).0;
        let mut w = Walker::of(&p);
        let c = way_on_planet(seed, lat, lon);
        let u = unit(cross([0.0, 1.0, 0.0], c));
        // (Each point's top, and whether it is dry, the river's or a pool's.)
        let all: Vec<(f64, u8)> = (0..side * side)
            .map(|k| {
                let way = moved(c, u, [f64::from(k % side - HALF) * STEP, f64::from(k / side - HALF) * STEP], w.radius);
                let top = w.top(way);
                let wet = w.ground.bottoms(&p, &[p.globe.from_map(way)], 0.0)[0].deep > 0.0;
                let river = w.runs(way).is_some_and(|r| r.off.abs() < 1.6 * r.half + 12.0);
                (top, if !wet { 0 } else if river { 1 } else { 2 })
            })
            .collect();
        let at = |i: i32, j: i32| ((0..side).contains(&i) && (0..side).contains(&j)).then(|| (j * side + i) as usize);
        let of = |kind: u8| (0..all.len()).filter(|k| all[*k].1 == kind).collect::<Vec<_>>();
        let (river, pool) = (of(1), of(2));
        assert!(pool.len() > 25 && !river.is_empty(), "world {seed} at {lat}, {lon}: {} points of a pool, {} of its river", pool.len(), river.len());
        let level = pool.iter().map(|k| all[*k].0);
        let (low, high) = (level.clone().fold(f64::INFINITY, f64::min), level.fold(f64::NEG_INFINITY, f64::max));
        let place = |k: usize| (k as i32 % side, k as i32 / side);
        let far = |a: usize, b: usize| (place(a).0 - place(b).0).pow(2) + (place(a).1 - place(b).1).pow(2);
        let near = river.iter().copied().min_by_key(|r| far(*r, pool[pool.len() / 2])).unwrap();
        // The dry land one comes to from the edge of it all, over no pool: all of it but in a ring.
        let mut met = vec![false; all.len()];
        let mut next: Vec<usize> = (0..all.len()).filter(|k| [0, side - 1].contains(&place(*k).0) || [0, side - 1].contains(&place(*k).1)).collect();
        while let Some(k) = next.pop() {
            if all[k].1 == 2 || std::mem::replace(&mut met[k], true) {
                continue;
            }
            let (i, j) = place(k);
            next.extend([(1, 0), (-1, 0), (0, 1), (0, -1)].iter().filter_map(|(x, y)| at(i + x, j + y)));
        }
        let shut = (0..all.len()).filter(|k| all[*k].1 != 2 && !met[*k]).count();
        let mut none = frame::world(Which::gate(seed), &Pool::for_this_computer()).0;
        none.numbers.meres_ = 0.0;
        let mut n = Walker::of(&none);
        let bare: Vec<f64> = (0..side * side).map(|k| n.top(moved(c, u, [f64::from(k % side - HALF) * STEP, f64::from(k / side - HALF) * STEP], n.radius))).collect();
        let [mut step, mut own] = [0.0f64; 2];
        for k in &pool {
            let (i, j) = place(*k);
            for n in 0..12 {
                for (x, y) in [(1, 0), (-1, 0), (0, 1), (0, -1)] {
                    if let (Some(a), Some(b)) = (at(i + n * x, j + n * y), at(i + (n + 1) * x, j + (n + 1) * y)) {
                        step = step.max((all[a].0 - all[b].0).abs());
                        own = own.max((bare[a] - bare[b]).abs());
                    }
                }
            }
        }
        let off = low - all[near].0;
        println!("world {seed} at {lat}, {lon}: {} points, level to {:.2} m, {off:.2} m over its river, {shut} shut in, the steepest step by it {step:.1} m in {STEP} m, {own:.1} without it", pool.len(), high - low);
        if high - low > 0.3 || off.abs() > 1.0 || shut > 9 || step > f64::max(2.0, own + 0.3) {
            wrong.push((seed, lat, lon));
        }
    }
    assert!(wrong.is_empty(), "{wrong:?}");
}

/// Of the streams of its mountains hardly one stands on a wall, the land by it well under its water: one on the side of a deeper river's valley holds its hillside (RW5; the owner, 2026-12-27:
/// "Why does this one looks higher up than the rest of the terrain?"). (Before, 3.4 in a hundred were, by over 5 m; since then 1.3 and 1.4 over 600 places, before the land came
/// down to its great rivers and after: the 0.6 once told of 64 places was a lucky sample, so it is 200 now and two in a hundred.)
#[test]
fn no_stream_stands_on_a_wall() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let lower = steep::counted(&p, 3000, 8, 200).lower;
    let under = lower.iter().filter(|l| l.0[0] < -5.0).count();
    println!("{under} of {} stand over 5 m over the land 30 m off", lower.len());
    assert!(lower.len() > 4000 && 50 * under < lower.len(), "{under} of {}", lower.len());
}

/// No valley ends in a wall where the map's squares let go of its river: the land stood there in square steps up to 224 m high along their cells, and in a scarp of 200 m along a slanting line, as
/// its bends were read only where one was met without them, and a stream was told by the cells round its own alone (ticket 203). Two places on two worlds, points 12 m apart over 2.4 km.
#[test]
fn no_valley_ends_in_a_wall() {
    const HALF: i32 = 100;
    for (seed, at) in [(28, [5.250_848, -165.301_93]), (3000, [-25.147_643, -162.215_603])] {
        let p = frame::world(Which::gate(seed), &Pool::for_this_computer()).0;
        let mut walker = Walker::of(&p);
        let c = way_on_planet(seed, at[0], at[1]);
        let u = unit([-c[2], 0.0, c[0]]);
        let high: Vec<f64> = (-HALF..=HALF)
            .flat_map(|j| (-HALF..=HALF).map(move |i| [i, j].map(|v| 12.0 * f64::from(v))))
            .map(|by| walker.top(walk::moved(c, u, by, walker.radius)))
            .collect();
        let side = 2 * HALF as usize + 1;
        let steps = (0..side * (side - 1)).filter(|k| k % side + 1 < side).flat_map(|k| [(high[k + 1] - high[k]).abs(), (high[k + side] - high[k]).abs()]);
        let most = steps.fold(0.0, f64::max);
        println!("world {seed}: its steepest 12 m rise by {most:.1} m");
        assert!(most < 18.0, "world {seed}: a wall of {most:.1} m");
    }
}

/// Round lakes with no way out no stream is left over its ground: old shorelines, floods' channels and the lake's own hollow cut none from under it (RW2). (Before, 8 in 10 were, half
/// of them by over 20 m.)
#[test]
fn no_stream_is_left_over_its_ground() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let (w, planes) = (&p.mapped.plan.water, &p.mapped.planes);
    let cut = Cutter::of(&p.mapped.plan, &p.mapped.map, planes, 407.0, true);
    let ends: Vec<V3> =
        (0..w.down.len()).filter(|c| w.lake_of(*c).is_some_and(|l| l.closed && w.stands(l.cells[0] as usize))).filter_map(|c| cut.leaving(c)).map(|l| l.at).collect();
    let mut told = Lies::default();
    let mut each: Vec<Lies> = std::thread::scope(|s| {
        let all: Vec<_> = (0..8)
            .map(|n| {
                let (p, ways) = (&p, ends.iter().skip(n * ends.len() / 24).step_by(ends.len() / 3).copied().collect::<Vec<V3>>());
                s.spawn(move || {
                    let mut lies = Lies::default();
                    beside(p, ways.into_iter(), &mut lies, &mut Vec::new());
                    lies
                })
            })
            .collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    each.iter_mut().for_each(|l| (0..4).for_each(|k| told[k].append(&mut l[k])));
    let over = &told[1];
    if let Some(l) = told.iter().flatten().find(|l| !l.0.is_finite()) {
        panic!("no land at all, at {:.5?}", told_at(l.1));
    }
    let under = over.iter().filter(|l| l.0 < -3.0).count();
    println!("{} places where a stream runs, {under} of them over 3 m under its water", over.len());
    assert!(over.len() > 200 && under * 20 < over.len(), "{under} of {}", over.len());
}

/// Every river that ends in a lake runs on under its water, falling all the way, ever nearer its end (RW3), to the lake's middle at its level; in one gone dry, to its lowest ground (RW2). (Before, it ended
/// half a map's cell short, some 50 km, on dry land wherever the lake had shrunk.)
#[test]
fn every_river_reaches_its_lake() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let (map, plan, planes) = (&p.mapped.map, &p.mapped.plan, &p.mapped.planes);
    let cut = Cutter::of(plan, map, planes, 407.0, true);
    let (w, v) = (&plan.water, &plan.valleys);
    let (mut reach, mut dry) = (0, 0);
    for c in (0..w.down.len()).filter(|c| v.runs(*c)) {
        let Some(d) = w.next(c).filter(|d| cut.leaving(*d).is_none()) else { continue };
        let mut all = Vec::new();
        cut.chords(c, &mut all);
        let [.., before, a, b, e, last] = &all[..] else { panic!("no river of its own, at {c}") };
        let same = |a: V3, b: V3| a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-12);
        assert!(last.last && same(last.b, cut.grid.ways[d]), "it ends elsewhere, at {c}");
        let level = w.lake_of(d).filter(|_| w.stands(d)).map_or(f64::from(v.bed[d]), |l| l.level);
        assert!((last.bed_b - level).abs() < 0.01, "it ends at {} m, its lake at {level}, at {c}", last.bed_b);
        for [from, to] in [[before, a], [a, b], [b, e], [e, last]] {
            let further = to.far + (0..3).map(|i| (to.b[i] - to.a[i]).powi(2)).sum::<f64>().sqrt() * cut.radius_m;
            assert!((from.far - further).abs() < 0.01, "it is {} m from its end, then {further}, at {c}", from.far);
            assert!(same(from.b, to.a) && from.bed_b == to.bed_a && to.bed_b <= to.bed_a, "it stops on its way, or climbs, at {c}");
        }
        assert!(w.lake_of(d).is_none_or(|l| !l.closed) || last.far == 0.0, "{} m still to go in its lake, at {c}", last.far);
        (reach, dry) = (reach + 1, dry + usize::from(!w.stands(d)));
    }
    println!("{reach} rivers run into lakes, {dry} of them into dry ones");
    assert!(reach > 100, "{reach}");
}

/// No river's bank stands up out of the sea: raised beside its line wherever that ran, the banks of a river crossed a bay as a causeway of sand (ticket 286). World 9's, a point each 40 m
/// over 1,000 by 560 m of that bay's open water: 53 of the 390 stood dry.
#[test]
fn no_bank_crosses_a_bay() {
    let p = frame::world(Which::gate(9), &Pool::for_this_computer()).0;
    let c = way_on_planet(9, 6.929_180, 111.023_035);
    let u = unit([-c[2], 0.0, c[0]]);
    let mut walker = Walker::of(&p);
    let over = (19..=33)
        .flat_map(|j| (20..=45).map(move |i| [i, j].map(|v| 40.0 * f64::from(v))))
        .map(|by| walker.top(walk::moved(c, u, by, walker.radius)) - p.globe.land[0]);
    let dry = over.filter(|h| *h > 0.0).count();
    assert_eq!(dry, 0, "so many points of a bay's water stand dry");
}
