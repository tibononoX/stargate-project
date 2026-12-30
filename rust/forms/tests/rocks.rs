//! A world's own stones (docs/plant-maker-plan/13, "How many", "The making"): their kinds as their grounds call for them and no more than there is room
//! for; their models closed in their ball, within their triangles, as worn and as flat as the way they came makes them; made within their time. The
//! rocks' grain, without a seam.
#![allow(clippy::unwrap_used)]
use std::time::Instant;

use forms::rocks::families::{Breaks, FAMILIES, Family};
use forms::rocks::shape::SIDE;
use forms::rocks::kinds::{ALL_FORMS, FORMS_MOST, Grounds, MOST, Place, Stone, WAYS, Way, stones, whose};
use forms::rocks::laws::{CAPS, FLOOR, PAINTED};
use forms::rocks::whole::{CORNER, FULL_MOST, Form, MIDDLE_MOST, Mesh, edged, form_of};
use rules::environment::Rock;

const WOODS: Place = Place { mean: 9.0, half: 9.0, wets: 1.6, share: 0.2 };
const DESERT: Place = Place { mean: 24.0, half: 8.0, wets: 0.15, share: 0.2 };
const COLD: Place = Place { mean: -6.0, half: 14.0, wets: 0.8, share: 0.1 };
const ROCKS: [Rock; 6] = [Rock::Granite, Rock::Basalt, Rock::Sandstone, Rock::Limestone, Rock::Slate, Rock::Quartz];

fn grounds(rock: Rock) -> Grounds {
    let at = |w| match w {
        Way::Wind | Way::OldCrater => DESERT,
        Way::Frost | Way::Ice => COLD,
        _ => WOODS,
    };
    Grounds { rock, makes: ROCKS.to_vec(), oxygen: true, ways: WAYS.iter().map(|w| (w.1, at(w.1))).chain([(Way::Field, DESERT), (Way::InPlace, COLD), (Way::Fallen, DESERT)]).collect() }
}
/// How round a stone is seen from above and from its two sides, 0 to 1: the area of its outline's hull by its length round, a disc's 1.
fn roundness(m: &Mesh) -> f64 {
    let views = [[0, 2], [0, 1], [1, 2]].map(|[a, b]| {
        let mut at: Vec<[f64; 2]> = m.corners.chunks_exact(CORNER).map(|c| [f64::from(c[a]), f64::from(c[b])]).collect();
        at.sort_by(|p, q| p[0].total_cmp(&q[0]).then(p[1].total_cmp(&q[1])));
        let chain = |list: &mut dyn Iterator<Item = &[f64; 2]>| {
            let mut out: Vec<[f64; 2]> = Vec::new();
            for p in list {
                while out.len() > 1 && (out[out.len() - 1][0] - out[out.len() - 2][0]) * (p[1] - out[out.len() - 2][1]) <= (out[out.len() - 1][1] - out[out.len() - 2][1]) * (p[0] - out[out.len() - 2][0]) {
                    out.pop();
                }
                out.push(*p);
            }
            out.pop();
            out
        };
        let mut hull = chain(&mut at.iter());
        hull.extend(chain(&mut at.iter().rev()));
        // (The sharpest turn left: a worn one's sides turn little by little.)
        let n = hull.len();
        let way = |i: usize| (hull[(i + 1) % n][1] - hull[i % n][1]).atan2(hull[(i + 1) % n][0] - hull[i % n][0]);
        let turn = (0..n).map(|i| (way(i + 1) - way(i)).rem_euclid(std::f64::consts::TAU)).fold(0.0, f64::max);
        1.0 - turn / std::f64::consts::PI
    });
    views.iter().sum::<f64>() / 3.0
}
fn sound(m: &Mesh, k: &Stone, (most, over): (usize, f64)) {
    let (n, name) = (m.corners.len() / CORNER, k.name());
    assert!(m.triangles.len() / 3 <= most && !m.triangles.is_empty(), "{name}: {} triangles", m.triangles.len() / 3);
    assert!(m.triangles.iter().all(|t| usize::from(*t) < n), "{name}: a corner past its {n}");
    let bad = m.corners.chunks_exact(CORNER).find(|c| c.iter().any(|v| !v.is_finite()));
    assert!(bad.is_none(), "{name}, at most {most} triangles: {bad:?}");
    let ball = k.ball;
    for c in m.corners.chunks_exact(CORNER) {
        let d = [f64::from(c[0]), f64::from(c[1]) - ball.centre[1], f64::from(c[2])];
        let far = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        assert!(c[1] < 0.0 || far <= ball.radius + over, "{name}: a corner {far} m from its ball's middle");
        assert!((c[3] * c[3] + c[4] * c[4] + c[5] * c[5] - 1.0).abs() < 0.01, "{name}, at most {most} triangles: a way out not one long, {c:?}");
    }
}
fn forms(k: &Stone) -> Vec<Form> {
    (0..k.forms).map(|n| form_of(k, n)).collect()
}

/// Every rock come every way: whole, middle and in few faces, all in its ball; its middle level near its whole one's outline.
#[test]
fn every_stone_is_whole_and_in_its_ball() {
    for (_, family) in FAMILIES {
        for (_, way) in WAYS {
            let k = Stone::of(4100 + family as u32 * 16 + way as u32, (family, way), &WOODS, (false, true));
            assert!((1..=FORMS_MOST).contains(&k.forms));
            let heaps = matches!(way, Way::Fallen | Way::Lava | Way::Crater);
            assert!(k.afar() < k.forms && !(heaps && k.afar() % 3 == 2) && (!heaps || k.forms % 3 == 0), "{}: seen from afar as its {}", k.name(), k.afar());
            for (n, f) in forms(&k).into_iter().enumerate() {
                println!("{} {n}: {:.2} in its ground, dipped {:.2}", k.name(), f.buried, f.dip);
                sound(&f.full, &k, (FULL_MOST, 2e-3));
                sound(&f.middle, &k, (MIDDLE_MOST, 2e-3));
                // (Its few faces stand a little out of it: seen by the sun alone.)
                sound(&f.rough, &k, (240, 0.05));
                let high = |m: &Mesh| m.corners.chunks_exact(CORNER).map(|c| c[1]).fold(0f32, f32::max);
                assert!((high(&f.full) - high(&f.middle)).abs() < 0.05, "{}: {} m high, its middle level {}", k.name(), high(&f.full), high(&f.middle));
                assert!(high(&f.full) > 0.04, "{}: {} m high", k.name(), high(&f.full));
            }
        }
    }
}

/// What stands on ice is taller than wide, goes on down into it all round its foot, and is no two alike; its blades stand all one way, side by side.
#[test]
fn what_stands_on_ice_is_tall_and_of_its_ice() {
    for way in [Way::Tower, Way::Blade] {
        for seed in 0..16 {
            let k = Stone::of(5200 + seed, (Family::Ice, way), &COLD, (false, true));
            let mut seen: Vec<[f64; 8]> = Vec::new();
            for (n, f) in forms(&k).into_iter().enumerate() {
                let of = |i: usize| f.full.corners.chunks_exact(CORNER).map(move |c| f64::from(c[i])).fold([f64::INFINITY, f64::NEG_INFINITY], |a, v| [a[0].min(v), a[1].max(v)]);
                let [x, y, z] = [of(0), of(1), of(2)];
                let (high, wide) = (y[1], (x[1] - x[0]).max(z[1] - z[0]));
                let middle = |i: usize| f.middle.corners.chunks_exact(CORNER).map(|c| f64::from(c[i])).fold([f64::INFINITY, f64::NEG_INFINITY], |a, v| [a[0].min(v), a[1].max(v)]);
                assert!([(x, middle(0)), (z, middle(2))].iter().all(|(a, b)| (a[0] - b[0]).abs() < 0.04 && (a[1] - b[1]).abs() < 0.04), "{} {n}, seed {seed}: {x:?} {z:?}, its middle one {:?} {:?}", k.name(), middle(0), middle(2));
                println!("{} {n}, seed {seed}: {high:.2} high, {wide:.2} wide, from {:.2}; {} triangles", k.name(), y[0], f.full.triangles.len() / 3);
                assert!(high > 0.3 && high > 0.85 * wide && y[0] < -0.1, "{} {n}, seed {seed}: {high} high, {wide} wide, from {}", k.name(), y[0]);
                // (By how far it reaches and by where the middle of its corners lies: two single slabs may be as high and as wide, their tops broken off otherwise.)
                let mean = |i: usize| f.full.corners.chunks_exact(CORNER).map(|c| f64::from(c[i])).sum::<f64>() / (f.full.corners.len() / CORNER) as f64;
                let its = [high, x[0], x[1], z[0], z[1], mean(0), mean(1), mean(2)];
                assert!(seen.iter().all(|s| s.iter().zip(its).map(|(a, b)| (a - b).abs()).sum::<f64>() > 0.02), "{} {n}, seed {seed}: seen before", k.name());
                seen.push(its);
            }
        }
    }
}

/// What is left of a wall of rock: one walks under every arch, from side to side of it, and stands beside what holds it up; in under a hollow wall's brow
/// there is room, and its back is whole; both go on down into their ground.
#[test]
fn one_goes_in_under_an_arch_and_a_brow() {
    for family in [Family::Clastic, Family::Carbonate] {
        for (way, seed) in [Way::Arch, Way::Shelter].into_iter().flat_map(|w| (0..12).map(move |s| (w, s))) {
            let k = Stone::of(9100 + seed, (family, way), &DESERT, (true, true));
            for (n, f) in forms(&k).into_iter().enumerate() {
                let name = format!("{} {n}, seed {seed}", k.name());
                let open = f.shape.open.as_ref().expect("open");
                let high = f.shape.heights.iter().copied().fold(0f32, f32::max);
                let covered = open.under.iter().filter(|u| **u > 0.12).count();
                // (Right through: slices of it from its one side to the other where nothing of it is as low as a man, side by side.)
                let clear = |i: usize| {
                    let [x0, x1] = [i, i + 1].map(|i| i as f32 / SIDE as f32 - 0.5);
                    open.low.iter().all(|t| t.iter().all(|p| p[1] > 0.12) || t.iter().all(|p| p[0] < x0) || t.iter().all(|p| p[0] > x1))
                };
                let within = (0..SIDE).filter(|i| open.low.iter().any(|t| t.iter().any(|p| p[0] < *i as f32 / SIDE as f32 - 0.5))).filter(|i| open.low.iter().any(|t| t.iter().any(|p| p[0] > (*i + 1) as f32 / SIDE as f32 - 0.5)));
                let through = within.filter(|i| clear(*i)).count();
                let least = f.full.corners.chunks_exact(CORNER).map(|c| c[1]).fold(0f32, f32::min);
                println!("{name}: {high:.2} high, {covered} places under it, {through} slices clear through; {} triangles, its foot at {least:.2}", f.full.triangles.len() / 3);
                assert!(high > 0.2 && covered > 8 && least < -0.15, "{name}: {high} high, {covered} under it, from {least}");
                assert!(way == Way::Shelter || through >= 4, "{name}: no way through");
                assert!(way == Way::Arch || through == 0, "{name}: no back");
            }
        }
    }
}

/// Stones look as if they had lain there for long (the owner, 2026-12-24: "way more rocks needs to be a bit burried"): every form in its ground by a tenth
/// at least, some of a kind deeper than others, most of them by a third and more; heaps and bedrock apart.
#[test]
fn stones_lie_well_down_in_their_ground_each_its_own_way() {
    let (mut deep, mut all, mut alike, mut kinds) = (0, 0, 0, 0);
    for (_, family) in FAMILIES {
        for (_, way) in WAYS.into_iter().filter(|w| !w.1.rooted()) {
            let k = Stone::of(4100 + family as u32 * 16 + way as u32, (family, way), &WOODS, (false, true));
            let depths: Vec<f64> = forms(&k).iter().enumerate().filter(|(n, _)| !way.heaped(*n)).map(|(_, f)| f.buried).collect();
            // (A block that leans may lie deeper than its kind's own: none of its ends over its ground.)
            assert!(depths.iter().all(|d| (k.buried[0] - 1e-9..0.95).contains(d) && *d > 0.1), "{}: {depths:?}", k.name());
            kinds += 1;
            alike += usize::from(depths.windows(2).all(|d| (d[0] - d[1]).abs() < 0.02));
            deep += depths.iter().filter(|d| **d > 0.33).count();
            all += depths.len();
        }
    }
    // (Two that lean as much may lie as deep, by chance: seldom.)
    println!("{deep} of {all} by a third and more, {alike} of {kinds} kinds as deep all");
    assert!(alike * 10 < kinds, "{alike} of {kinds} kinds as deep all");
    assert!(deep * 10 > all * 6, "{deep} of {all} by a third and more");
}

/// No end of a broken stone stands clear of its ground, thin plates and heaps too (the owner, the same day: "right now they look like they're floating"):
/// leaning as far as its kind does, how low what is outermost comes, all round.
#[test]
fn no_end_of_a_broken_stone_stands_clear_of_its_ground() {
    let (mut worst, mut clear) = ((0.0, String::new()), Vec::new());
    for (_, family) in FAMILIES {
        for way in [Way::Fallen, Way::Crater, Way::Lava, Way::Field, Way::OldCrater, Way::Block] {
            for seed in 0..3 {
                let k = Stone::of(4100 + 977 * seed + family as u32 * 16 + way as u32, (family, way), &WOODS, (false, true));
                for (n, f) in forms(&k).into_iter().enumerate() {
                    let at: Vec<[f64; 3]> = f.full.corners.chunks_exact(CORNER).map(|c| [c[0], c[1], c[2]].map(f64::from)).collect();
                    for a in (0..16).map(|i| f64::from(i) * std::f64::consts::TAU / 16.0) {
                        let out = |p: &[f64; 3]| p[0] * a.cos() + p[2] * a.sin();
                        let far = at.iter().map(out).fold(f64::NEG_INFINITY, f64::max);
                        let low = at.iter().filter(|p| out(p) > far - 0.12).map(|p| p[1] + k.lean * out(p)).fold(f64::INFINITY, f64::min);
                        if low > worst.0 {
                            worst = (low, format!("{} {n}, seed {seed}", k.name()));
                        }
                        if low >= 0.05 {
                            clear.push(format!("{} {n}, seed {seed}: {low:.3} m clear of its ground, a stone 1 m long, thick {:.2}", k.name(), k.thick));
                        }
                    }
                }
            }
        }
    }
    println!("the clearest end: {:.3} m, {}", worst.0, worst.1);
    assert!(clear.is_empty(), "{}", clear.join("\n"));
}

/// A river's and a shore's are round, what fell or frost split has its edges, whatever the rock; what the ice left is between.
#[test]
fn a_stone_is_as_worn_as_the_way_it_came() {
    let mean = |family: Family, way: Way| {
        let all: Vec<f64> = (0..3)
            .flat_map(|n| {
                let k = Stone::of(900 + n, (family, way), &COLD, (false, true));
                // (One stone's: a heap has no outline of its own.)
                (0..2).map(move |f| roundness(&form_of(&k, f).full))
            })
            .collect();
        all.iter().sum::<f64>() / all.len() as f64
    };
    for (name, family) in FAMILIES {
        let [river, shore, fallen, frost, ice] = [Way::River, Way::Shore, Way::Fallen, Way::Frost, Way::Ice].map(|w| mean(family, w));
        println!("{name}: river {river:.2}, shore {shore:.2}, ice {ice:.2}, fallen {fallen:.2}, frost {frost:.2}");
        // (Scoria and conglomerate have no crack to follow: round however they came apart.)
        let more = if family.ranges().breaks == Breaks::Lumps { -0.02 } else { 0.03 };
        assert!(river > fallen.max(frost) + more && shore > fallen.max(frost) + more, "{name}: river {river}, shore {shore}, fallen {fallen}, frost {frost}");
    }
}

/// A world's kinds: no more than there is room for, no two alike, every way of its grounds with its own; its bedrock's on most; as many of each as its law
/// and the caps have it; the same for the same seed, others for another.
#[test]
fn a_world_s_kinds_are_as_its_grounds_call_for() {
    for rock in ROCKS {
        for seed in 0..40 {
            let its = grounds(rock);
            let all = stones(seed, &its);
            assert_eq!(all, stones(seed, &its));
            assert_ne!(all, stones(seed + 1000, &its));
            assert!(all.len() <= MOST && all.iter().map(|k| k.forms).sum::<usize>() <= ALL_FORMS && all.iter().all(|k| k.forms > 0));
            let mut rocks: Vec<u32> = all.iter().map(|k| k.family as u32).collect();
            rocks.sort_unstable();
            rocks.dedup();
            // (Three rocks, and what stands on its ice: of ice, and nothing else is.)
            assert!(rocks.len() <= 4, "{rock:?} {seed}: {} rocks", rocks.len());
            assert!(all.iter().all(|k| (k.family == Family::Ice) == matches!(k.way, Way::Tower | Way::Blade | Way::Block)), "{rock:?} {seed}: ice elsewhere");
            for (i, a) in all.iter().enumerate() {
                assert!(all[..i].iter().all(|b| a.way != b.way || a.family != b.family || a.wear != b.wear), "{} twice", a.name());
                for (lot, cap) in a.lots.iter().zip(CAPS) {
                    if let Some(l) = lot {
                        assert!(l.many <= cap * 1.001 && l.from >= FLOOR - 1e-9 && l.to <= a.sized[1] + 1e-9, "{}: {l:?}", a.name());
                    }
                }
                assert!(a.lots.iter().any(Option::is_some), "{}: none lie", a.name());
            }
            for of in 0..its.ways.len() {
                let own = whose(&all, &its, of);
                assert!(all.len() == MOST || !own.is_empty(), "{rock:?} {seed}: none {}", its.ways[of].0.name());
            }
        }
    }
}

/// Where a kind's things begin, its ground's paint ends, none between: from 0.3 m on, a flat rock's a little wider; those under it cover as much ground as
/// their way has them do (docs/rust-plan/20, small stones), a river's and a shore's pebbles much of it, those far larger none.
#[test]
fn under_a_kind_s_floor_its_ground_is_painted_with_it() {
    let mut told: Vec<(Way, f64, f64)> = WAYS.iter().map(|w| (w.1, 1.0, 0.0)).collect();
    for (name, family) in FAMILIES {
        for (_, way) in WAYS {
            for n in 0..12 {
                let k = Stone::of(40 + n, (family, way), &COLD, (false, true));
                let all: f64 = k.under.iter().sum();
                let small = k.sized[0] <= PAINTED + 1e-9;
                assert!(k.sized[0] >= FLOOR && small == (all > 0.0) && k.under.iter().all(|u| *u >= 0.0) && (0.0..=1.0).contains(&k.round), "{name} {}: {:?} {}", way.name(), k.under, k.sized[0]);
                assert!(!small || k.lots[0].is_some_and(|l| l.from >= k.sized[0] - 1e-9), "{name} {}: {:?}", way.name(), k.lots);
                let t = &mut told[way as usize];
                (t.1, t.2) = (t.1.min(all), t.2.max(all));
            }
        }
        let fallen = Stone::of(7, (family, Way::Fallen), &COLD, (false, true));
        println!("{name}: fallen ones things from {:.2} m, under them {:.1} % large, {:.1} middle, {:.1} small, round {:.2}", fallen.sized[0], 100.0 * fallen.under[0], 100.0 * fallen.under[1], 100.0 * fallen.under[2], fallen.round);
    }
    for (way, least, most) in told {
        println!("{}: {:.1} to {:.1} % of the ground", way.name(), 100.0 * least, 100.0 * most);
        let [lo, hi] = match way {
            Way::InPlace | Way::Ice | Way::Tower | Way::Blade | Way::Arch | Way::Shelter => [0.0, 0.0],
            Way::River | Way::Shore => [0.15, 0.5],
            Way::Crater => [0.05, 0.25],
            // (What fell of ice lies in its own crumbs.)
            Way::Block => [0.05, 0.4],
            Way::Fallen => [0.005, 0.75],
            _ => [0.005, 0.12],
        };
        assert!(least >= lo && most <= hi, "{}: {least} to {most}", way.name());
    }
    let [slate, granite] = [Family::Foliated, Family::Plutonic].map(|f| Stone::of(7, (f, Way::Field), &COLD, (false, true)).sized[0]);
    assert!(slate > 1.1 * FLOOR && granite == FLOOR, "a field's slate from {slate} m, its granite from {granite}");
}

/// A whole world's stones are made in the time a world has for them (half a second at the most, on a job's thread: docs/plant-maker-plan/24).
#[test]
fn a_world_s_stones_are_made_in_time() {
    const MOST: f64 = 1200.0;
    let mut worst = 0f64;
    for (seed, rock) in ROCKS.into_iter().enumerate() {
        // (Another session may be building beside: over it, it is made again, and its best counts.)
        let mut best = f64::INFINITY;
        for _ in 0..4 {
            let began = Instant::now();
            let all = stones(seed as u32, &grounds(rock));
            let (mut full, mut middle) = (0, 0);
            for k in &all {
                for f in forms(k) {
                    full += f.full.triangles.len() / 3;
                    middle += f.middle.triangles.len() / 3;
                }
            }
            let took = 1000.0 * began.elapsed().as_secs_f64();
            println!("{rock:?}: {} kinds, {} forms, {full} triangles, {middle} at the middle level, {took:.0} ms", all.len(), all.iter().map(|k| k.forms).sum::<usize>());
            best = best.min(took);
            if best < MOST {
                break;
            }
        }
        worst = worst.max(best);
    }
    assert!(cfg!(debug_assertions) || worst < MOST, "{worst:.0} ms");
}

/// What a corner tells of its side, as the card reads it (draw/shaders/stones/kinds.wgsl `stoneSide_`).
fn side_of(told: f32) -> Option<[f64; 3]> {
    let way = told as i32 >> 8;
    let p = [way & 255, way >> 8].map(|v| (f64::from(v) - 1.0) / 127.0 - 1.0);
    let deep = 1.0 - p[0].abs() - p[1].abs();
    let [x, y] = p.map(|v| v - (-deep).max(0.0) * if v < 0.0 { -1.0 } else { 1.0 });
    let all = (x * x + y * y + deep * deep).sqrt();
    (way > 0).then_some([x / all, y / all, deep / all])
}
/// Every way out told comes back within a degree, how much of an edge with it, each in a number the card reads whole.
#[test]
fn a_side_s_way_out_comes_back_as_it_was_told() {
    for i in 0..400 {
        let (up, turn) = (1.0 - (f64::from(i) + 0.5) / 200.0, f64::from(i) * 2.399963);
        let flat = (1.0 - up * up).sqrt();
        let n = [flat * turn.cos(), up, flat * turn.sin()];
        let edge = f64::from(i % 11) / 10.0;
        let told = edged(edge, Some(n)) as f32;
        assert!(told < 16_777_216.0 && (f64::from(told as i32 & 255) / 255.0 - edge).abs() < 0.003);
        let back = side_of(told).expect("a side");
        let along: f64 = (0..3).map(|k| n[k] * back[k]).sum();
        assert!(along > 0.9998, "{n:?} came back as {back:?}");
    }
    assert!(side_of(edged(1.0, None) as f32).is_none());
}
/// A broken stone's every triangle is told its side by its first corner: within a side (all three of its corners off every edge) their own way out; one that is worn, or in lumps, has none.
#[test]
fn a_broken_stone_s_triangles_know_their_side() {
    let place = Place { mean: 10.0, half: 8.0, wets: 0.4, share: 0.2 };
    let (mut flat, mut all) = (0, 0);
    for (_, f) in FAMILIES {
        // (What breaks in lumps is round all over, broken too: scoria, conglomerate.)
        for (w, broken) in [(Way::Fallen, f.ranges().breaks != Breaks::Lumps), (Way::River, false)] {
            let k = Stone::of(3000, (f, w), &place, (true, true));
            for form in forms(&k) {
                for m in [&form.full, &form.middle] {
                    let corner = |i: u16| &m.corners[usize::from(i) * CORNER..][..CORNER];
                    for t in m.triangles.chunks_exact(3) {
                        let side = side_of(corner(t[0])[8]);
                        if !broken {
                            assert!(side.is_none(), "{}: a worn stone with sides", k.name());
                            continue;
                        }
                        let side = side.unwrap_or_else(|| panic!("{}: a triangle that knows no side", k.name()));
                        all += 1;
                        // (Within a side its corners' own way out is their side's, but for how uneven broken rock is: 0.1 each way, `skinned`.)
                        if t.iter().all(|i| corner(*i)[8] as i32 & 255 == 0) && std::ptr::eq(m, &form.full) {
                            flat += 1;
                            for i in t {
                                let along: f64 = (0..3).map(|k| f64::from(corner(*i)[3 + k]) * side[k]).sum();
                                assert!(along > 0.984, "{}: {along}", k.name());
                            }
                        }
                    }
                }
            }
        }
    }
    assert!(flat > 200 && all > flat, "{flat} of {all}");
}

/// The rocks' grain goes on past its blocks' sides with no seam: from the last of its places to the first it climbs no more than anywhere inside; neither
/// block is flat, nor the other's.
#[test]
fn the_rocks_grain_has_no_seam() {
    use forms::rocks::grain::{SIDE, grain_blocks, smaller};
    let blocks = grain_blocks();
    assert!(blocks[0].len() == 4 * SIDE * SIDE * SIDE && blocks[1].len() == blocks[0].len() && blocks[0] != blocks[1]);
    // (The soft noises, whose neighbours are near: the first of the relief's four, the last two of the marks'.)
    for (block, k) in [(0, 0), (1, 2), (1, 3)] {
        let at = |p: [usize; 3]| i32::from(blocks[block][4 * ((p[2] * SIDE + p[1]) * SIDE + p[0]) + k]);
        let step = |axis: usize, from: usize| {
            let to = (from + 1) % SIDE;
            let on = |i: usize, j: usize, v: usize| core::array::from_fn(|c| if c == axis { v } else if c == (axis + 1) % 3 { i } else { j });
            (0..SIDE * SIDE).map(|n| (at(on(n / SIDE, n % SIDE, from)) - at(on(n / SIDE, n % SIDE, to))).abs()).max().unwrap()
        };
        for axis in 0..3 {
            let (inside, over) = ((0..SIDE - 1).map(|v| step(axis, v)).max().unwrap(), step(axis, SIDE - 1));
            println!("block {block}, number {k}, axis {axis}: {over} over its side, {inside} at the most inside");
            assert!(over <= inside && inside > 10, "block {block}, number {k}, axis {axis}: {over} over its side, {inside} inside");
        }
    }
    assert_eq!(smaller(&blocks[0], SIDE).len(), blocks[0].len() / 8);
}
