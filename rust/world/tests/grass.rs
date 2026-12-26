//! A world's own kinds of grass (world::numbers::grass; docs/plant-maker-plan/02-grasses.md, "Tested"): plausible by place, life only where it
//! can be, by the seed, how many, the block read back; world 3000 against today's nine rows, a yardstick only. The many worlds' maps are smaller
//! than the game's (`SIZE` cells a face's side), made once for every test that reads them.
#![allow(clippy::unwrap_used)]

use std::sync::OnceLock;
use std::time::{Duration, Instant};

use forms::grass::genes::{Family, Grass, Habit, Head, MOST, RANGES, Section, TALLEST, TINTED};
use forms::place::TreeWorld;
use rules::environment::{Environment, seeded_planet};
use rules::system::{StarSystem, star_system};
use world::map::{FACE, GlobeMap, gate_orbit, globe_plan};
use world::numbers::covers::{COVERS, Cover, covers_of};
use world::numbers::grass::{GRASSY, Group, TWINS, WorldGrass, grass_of, head_light, head_most, unlike, where_grows, wooded};
use world::numbers::{Whose, of};

/// So many worlds, of maps so big.
const MANY: u32 = 600;
const SIZE: usize = 24;

struct Made {
    seed: u32,
    env: Environment,
    system: StarSystem,
    map: GlobeMap,
}
impl Made {
    fn new(seed: u32, size: usize) -> Made {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, size, &gate_orbit(&env, seed), None).0;
        Made { seed, env, system, map }
    }
    fn grass(&self) -> Option<WorldGrass> {
        self.grass_by(self.seed, self.system.planet.gravity)
    }
    fn grass_by(&self, seed: u32, gravity: f64) -> Option<WorldGrass> {
        grass_of(&self.map, &covers_of(&self.map), seed, &self.world(gravity))
    }
    /// Its world as its trees and grass see it, at so many g.
    fn world(&self, gravity: f64) -> TreeWorld {
        TreeWorld { gravity, ..TreeWorld::of(&self.env, &self.system, &self.system.planet) }
    }
    fn whose(&self) -> Whose<'_> {
        Whose { seed: self.seed, env: &self.env, system: &self.system, body: &self.system.planet, saved: &world::numbers::UNSAVED }
    }
}

/// A world of the many: its seed, whether life can be there, its star's warmth (K), the grassy covers its map's cells have, its grass; its grass
/// under half as much gravity more.
struct Grown {
    seed: u32,
    lives: bool,
    star: f64,
    has: Vec<usize>,
    grass: Option<WorldGrass>,
    heavier: Option<WorldGrass>,
}
fn many() -> &'static [Grown] {
    static MADE: OnceLock<Vec<Grown>> = OnceLock::new();
    MADE.get_or_init(|| {
        let threads = std::thread::available_parallelism().map_or(4, |n| n.get() / 2).max(1) as u32;
        let grown = |seed: u32| {
            let m = Made::new(seed, SIZE);
            let covers = covers_of(&m.map);
            let lives = m.map.kit.no_water <= 0.5 && m.map.kit.no_plants <= 0.5;
            let mut has: Vec<usize> = covers.iter().flatten().filter_map(|q| COVERS.iter().position(|c| *c == Cover::Map(*q))).filter(|k| GRASSY[*k] > 0.0).collect();
            has.sort_unstable();
            has.dedup();
            let g = m.system.planet.gravity;
            Grown { seed, lives, star: m.world(g).star, has, grass: m.grass(), heavier: m.grass_by(seed, 1.5 * g) }
        };
        std::thread::scope(|s| {
            let parts: Vec<_> = (0..threads).map(|t| s.spawn(move || (1..=MANY).filter(|seed| seed % threads == t).map(grown).collect::<Vec<_>>())).collect();
            let mut all: Vec<Grown> = parts.into_iter().flat_map(|p| p.join().unwrap()).collect();
            all.sort_by_key(|g| g.seed);
            all
        })
    })
}
fn with_grass() -> impl Iterator<Item = (u32, &'static WorldGrass)> {
    many().iter().filter_map(|w| w.grass.as_ref().map(|g| (w.seed, g)))
}
fn cover_is(cover: usize, of: &[Cover]) -> bool {
    of.contains(&COVERS[cover])
}
const WET_OR_COLD: [Cover; 6] = [Cover::Map(world::map::covers::QuickBiome::TussockMoor), Cover::Map(world::map::covers::QuickBiome::Tundra), Cover::Map(world::map::covers::QuickBiome::HeathAndMoor), Cover::Bog, Cover::Marsh, Cover::GreenRibbon];
const DRY: [Cover; 3] = [Cover::Map(world::map::covers::QuickBiome::Steppe), Cover::Map(world::map::covers::QuickBiome::Mediterranean), Cover::OldLava];

#[test]
fn a_world_s_kinds_are_plausible_by_place() {
    let (mut worlds, mut niches, mut wrong) = (0, 0, Vec::new());
    for (seed, g) in with_grass() {
        worlds += 1;
        for n in &g.niches {
            niches += 1;
            let (k, p) = (&g.kinds[n.kind], &n.place);
            let dry_or_cold = cover_is(n.cover, &DRY) || cover_is(n.cover, &WET_OR_COLD[..4]) || p.summer < g.lines.cold || p.wets < 1.0;
            let salt = COVERS[n.cover] == Cover::SaltMarsh;
            let rules = [
                (!k.c4 || p.mean > 8.9, "the warm path where the mean year is under 8.9 °C"),
                (k.family == Family::Grass || cover_is(n.cover, &WET_OR_COLD), "a sedge or a rush on a cover neither wet nor cold"),
                (!(k.section == Section::Rolled || k.rolls > 0.5) || dry_or_cold, "rolled leaves where it is neither dry nor cold"),
                (k.clumps < 0.66 || dry_or_cold, "bunches in rings where it is neither dry nor cold"),
                (!(k.habit == Habit::Bunch && k.tall > 0.3) || p.rain > 0.6, "tall bunches where the rain is under 0.6 m a year"),
                (!salt || (k.habit == Habit::Sod && k.clumps <= 0.1 && k.lean <= 0.6), "a salt marsh not of one level"),
                (k.shade == n.shade, "the shade's kind in the open, or the open's in the shade"),
                (!k.shade || (k.thick <= 0.5 && k.heads == 0.0 && k.head == Head::None), "the shade's thick or headed"),
                (head_light(k.head_tone) < head_most(k.head_tone) + 0.01, "heads near as white as snow"),
            ];
            for (_, why) in rules.iter().filter(|(holds, _)| !holds) {
                wrong.push(format!("world {seed}, {why}: {:?} {n:?}\n  {k:?}", COVERS[n.cover]));
            }
        }
    }
    println!("{worlds} worlds with grass of {MANY}, {niches} niches");
    assert!(wrong.is_empty(), "{} wrong:\n{}", wrong.len(), wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
    assert!(worlds > MANY / 4);
}

#[test]
fn grass_grows_only_where_life_can() {
    let (mut bare, mut grassy) = (0, 0);
    for w in many() {
        let Some(g) = &w.grass else {
            bare += 1;
            assert!(!w.lives || w.has.is_empty(), "world {}: grassy covers and no grass", w.seed);
            continue;
        };
        grassy += 1;
        assert!(w.lives, "world {}: grass on a world without life", w.seed);
        for (cover, slots) in g.slots.iter().enumerate() {
            assert!(slots.iter().all(Option::is_none) || GRASSY[cover] > 0.0, "world {}: grass on {:?}", w.seed, COVERS[cover]);
        }
        for (cover, shade) in g.shade.iter().enumerate() {
            assert!(shade.is_none() || (wooded(cover) && GRASSY[cover] > 0.0), "world {}: a shade kind on {:?}", w.seed, COVERS[cover]);
        }
    }
    println!("{grassy} worlds grow grass, {bare} none");
    assert!(bare > 0 && grassy > 0);
}

#[test]
fn every_kind_is_within_its_ranges_as_tall_as_real_grass() {
    for (seed, g) in with_grass() {
        for (n, k) in g.kinds.iter().enumerate() {
            assert!(k.within(), "world {seed}: {k:?}");
            assert!(k.tall <= TALLEST && k.tall >= RANGES.tall[k.habit as usize][0], "world {seed}: {k:?}");
            // (Its tint its green over its home cover's grass: on that cover, its blades its own green.)
            let home = (0..32).filter(|c| g.covers[*c].is_some()).max_by(|a, b| held(g, n, *a).total_cmp(&held(g, n, *b))).expect("a cover");
            let on = g.covers[home].expect("its grass").green;
            assert!((0..3).all(|i| (k.tint[i] * on[i] - k.green[i]).abs() < 1e-9 || k.tint[i] == TINTED), "world {seed}: kind {n} {:?} on {on:?}", k.tint);
        }
    }
}
/// Grass is green under a star like the Sun, darker and redder under a red dwarf, as trees' leaves are (`forms::pigment`): its share of green.
#[test]
fn grass_takes_its_colour_from_its_star() {
    let green = |c: [f64; 3]| c[1] / (c[0] + c[1] + c[2]).max(1e-6);
    let mean = |of: &dyn Fn(f64) -> bool| {
        let all: Vec<f64> = many().iter().filter(|w| of(w.star)).filter_map(|w| w.grass.as_ref()).flat_map(|g| g.kinds.iter().map(|k| green(k.green))).collect();
        (all.iter().sum::<f64>() / all.len().max(1) as f64, all.len())
    };
    let (sun, red) = (mean(&|t| (5300.0..6300.0).contains(&t)), mean(&|t| t < 3900.0));
    println!("green's share: {:.3} under Sun-like stars ({} kinds), {:.3} under red dwarfs ({})", sun.0, sun.1, red.0, red.1);
    assert!(sun.1 > 20 && red.1 > 20);
    assert!(sun.0 > 0.38 && sun.0 > red.0 + 0.08);
}
/// Each cover's grass is its kinds' by the shares their niches hold on it: between their colours; none where none grows.
#[test]
fn a_cover_s_grass_is_its_kinds() {
    for (seed, g) in with_grass() {
        for c in 0..32 {
            let on: Vec<_> = g.niches.iter().filter(|n| n.cover == c && n.share > 0.0).collect();
            assert_eq!(g.covers[c].is_some(), !on.is_empty(), "world {seed}, cover {c}");
            let Some(grass) = g.covers[c] else { continue };
            for i in 0..3 {
                let (lo, hi) = on.iter().map(|n| g.kinds[n.kind].green[i]).fold((f64::INFINITY, f64::NEG_INFINITY), |(lo, hi), v| (lo.min(v), hi.max(v)));
                assert!((lo - 1e-9..=hi + 1e-9).contains(&grass.green[i]), "world {seed}, cover {c}: {grass:?}");
            }
        }
    }
}
/// The share of the world's grassy land a kind's niches hold on a cover.
fn held(g: &WorldGrass, kind: usize, cover: usize) -> f64 {
    g.niches.iter().filter(|n| n.kind == kind && n.cover == cover).map(|n| n.share).sum()
}

#[test]
fn a_world_has_a_slot_for_each_grassy_cover_and_sixteen_kinds_at_most() {
    let mut spread = [0usize; MOST + 1];
    for w in many() {
        let Some(g) = &w.grass else { continue };
        assert!(!g.kinds.is_empty() && g.kinds.len() <= MOST, "world {}: {} kinds", w.seed, g.kinds.len());
        spread[g.kinds.len()] += 1;
        let met = g.niches.iter().map(|n| n.cover).chain(w.has.iter().copied());
        for cover in met {
            assert!(g.slots[cover][0].is_some(), "world {}: no slot on {:?}", w.seed, COVERS[cover]);
        }
        for n in g.niches.iter().filter(|n| n.shade) {
            assert_eq!(g.shade[n.cover], Some(n.kind), "world {}", w.seed);
        }
        for slots in &g.slots {
            let open: Vec<_> = slots.iter().flatten().collect();
            assert!(open.iter().all(|s| s.kind < g.kinds.len() && s.from < s.to && s.share > 0.0), "world {}: {open:?}", w.seed);
            assert!(open.is_empty() || (open[0].from == -100.0 && open[open.len() - 1].to == 100.0), "world {}: {open:?}", w.seed);
            assert!(open.windows(2).all(|p| p[0].to == p[1].from), "world {}: {open:?}", w.seed);
        }
    }
    let (worlds, kinds) = spread.iter().enumerate().fold((0, 0), |(w, k), (n, many)| (w + many, k + n * many));
    println!("kinds a world, from none: {spread:?}, {:.1} on the whole", kinds as f64 / worlds as f64);
}

#[test]
fn no_two_kinds_of_a_world_are_twins() {
    let mut least = f64::INFINITY;
    for (seed, g) in with_grass() {
        for (i, a) in g.kinds.iter().enumerate() {
            for b in &g.kinds[i + 1..] {
                let apart = unlike(a, b);
                least = least.min(apart);
                assert!(apart > TWINS, "world {seed}: twins ({apart:.3}):\n{a:?}\n{b:?}");
            }
        }
    }
    println!("the likest two kinds of a world: {least:.3} apart");
}

#[test]
fn shorter_or_stiffer_under_more_gravity() {
    let (mut met, mut shorter) = (0, 0);
    for w in many() {
        let (Some(g), Some(h)) = (&w.grass, &w.heavier) else { continue };
        for a in &g.kinds {
            let Some(b) = h.kinds.iter().find(|b| b.seed == a.seed) else { continue };
            met += 1;
            assert!(b.tall <= a.tall && b.lean <= a.lean, "world {}: under 1.5 times its gravity\n{a:?}\n{b:?}", w.seed);
            shorter += usize::from(b.tall < a.tall);
        }
    }
    println!("{met} kinds met under more gravity, {shorter} of them shorter");
    assert!(shorter * 2 > met);
}

#[test]
fn the_same_seed_grows_the_same_kinds() {
    let (a, b) = (Made::new(3000, FACE), Made::new(3000, FACE));
    let (a, b) = (a.grass().unwrap(), b.grass().unwrap());
    let bits = |g: &WorldGrass| -> Vec<u8> {
        let (many, kinds, slots, shade) = g.rows();
        [vec![many], kinds.concat(), slots.concat(), shade.concat()].concat().iter().flat_map(|v| v.to_le_bytes()).collect()
    };
    assert_eq!(a.kinds, b.kinds);
    assert_eq!(a.niches, b.niches);
    assert_eq!(bits(&a), bits(&b));
}

#[test]
fn two_seeds_of_the_same_places_grow_kinds_apart() {
    let m = Made::new(3000, FACE);
    let a = m.grass_by(3000, m.system.planet.gravity).unwrap();
    let (mut met, mut least) = (0, f64::INFINITY);
    for other in [3001, 4242, 77] {
        let b = m.grass_by(other, m.system.planet.gravity).unwrap();
        for n in a.niches.iter().filter(|n| n.share > 0.01) {
            let side = |o: &&world::numbers::grass::Niche| o.cover == n.cover && o.c4 == n.c4 && o.cold == n.cold && o.shade == n.shade;
            let Some(o) = b.niches.iter().find(side) else { continue };
            met += 1;
            let apart = unlike(&a.kinds[n.kind], &b.kinds[o.kind]);
            least = least.min(apart);
            assert!(apart > TWINS, "{:?}, seeds 3000 and {other}: {apart:.3}\n{:?}\n{:?}", COVERS[n.cover], a.kinds[n.kind], b.kinds[o.kind]);
        }
    }
    println!("{met} niches met, their kinds at least {least:.3} apart");
    assert!(met > 10);
}

#[test]
fn the_block_holds_the_grass_as_made() {
    let m = Made::new(3000, FACE);
    let block = of(&m.whose(), &m.map);
    let g = world::numbers::grass(&m.whose(), &m.map).unwrap();
    assert_eq!(block.grassMany_, g.kinds.len() as f32);
    for (k, kind) in g.kinds.iter().enumerate() {
        let rows = kind.rows([[1.0, 0.0]; 3]);
        for (r, row) in rows.iter().enumerate() {
            let v = block.grassKinds_[8 * k + r];
            assert_eq!([v.x, v.y, v.z, v.w].map(f32::to_bits), row.map(f32::to_bits), "kind {k}, row {r}");
        }
        assert_eq!(block.grassKinds_[8 * k].x, kind.tall as f32);
    }
    assert!(block.grassKinds_[8 * g.kinds.len()..].iter().all(|v| [v.x, v.y, v.z, v.w] == [0.0; 4]));
    for (cover, slots) in g.slots.iter().enumerate() {
        for (s, slot) in slots.iter().enumerate() {
            let v = block.grassSlots_[4 * cover + s];
            let told = slot.map_or([0.0; 4], |s| [(s.kind + 1) as f32, s.share as f32, s.from as f32, s.to as f32]);
            assert_eq!([v.x, v.y, v.z, v.w], told, "{:?}, slot {s}", COVERS[cover]);
        }
        let v = block.grassShade_[cover / 4];
        assert_eq!([v.x, v.y, v.z, v.w][cover % 4], g.shade[cover].map_or(0.0, |k| (k + 1) as f32), "{:?}", COVERS[cover]);
    }
}

#[test]
fn the_grassy_covers_are_the_land_s() {
    // (`grassOf_`: select(select(...(0.0, 0.35, i == 31), 1.0, i == 29)...): each a share and its cover's number.)
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/rules/made/turf.wgsl")).unwrap();
    let body = &text[text.find("fn grassOf_").unwrap()..];
    let body = &body[..body.find('}').unwrap()];
    let mut land = [0.0; 32];
    for part in body.split("i == ").skip(1) {
        let cover: usize = part[..part.find(')').unwrap()].parse().unwrap();
        let before = &body[..body.find(&format!("i == {cover})")).unwrap()];
        let share = before.rsplit(", ").nth(1).unwrap().trim_start_matches('(').parse::<f64>().unwrap();
        land[cover] = share;
    }
    assert_eq!(land, GRASSY);
}

/// Today's nine grasses (forms::grass `GRASSES`, copied: a yardstick only): tall, thick, clumps, wide, lean, heads, dead.
const TODAY: [(&str, [f64; 7]); 9] = [
    ("meadow", [0.32, 1.0, 0.0, 1.0, 1.0, 0.08, 0.0]),
    ("alpine", [0.09, 1.5, 0.0, 0.6, 0.7, 0.05, 0.0]),
    ("floor", [0.22, 0.3, 0.5, 0.9, 1.8, 0.0, 0.0]),
    ("woodland", [0.4, 0.85, 0.0, 1.4, 1.2, 0.12, 0.06]),
    ("steppe", [0.3, 0.55, 0.8, 1.1, 1.2, 0.15, 0.15]),
    ("savanna", [0.42, 0.9, 0.2, 2.0, 1.1, 0.12, 0.1]),
    ("tundra", [0.12, 0.6, 0.4, 0.7, 0.7, 0.04, 0.2]),
    ("wet", [0.42, 1.1, 0.2, 1.4, 0.9, 0.03, 0.04]),
    ("salt", [0.36, 1.3, 0.1, 1.1, 0.45, 0.05, 0.06]),
];
/// Within × or ÷ 1.5 of today's; a share (in bunches, heads, dead) also within a quarter of its range.
/// How a kind differs from today's of its place: within half as much again either way, but its height and its lean (which goes with it), which may be
/// taller as real grass grows (the owner, 2026-12-22: "make grass as tall as it could get in real life"), today's was to the thigh.
fn near_today(k: &Grass, today: [f64; 7]) -> Vec<String> {
    let ours = [k.tall, k.thick, k.clumps, k.wide, k.lean, k.heads, k.dead];
    let slack = [0.0, 0.0, 0.25 * RANGES.clumps[1], 0.0, 0.0, 0.25 * RANGES.heads[1], 0.25 * RANGES.dead[1]];
    let taller = [true, false, false, false, true, false, false];
    let names = ["tall", "thick", "clumps", "wide", "lean", "heads", "dead"];
    let most = |i: usize| if taller[i] { f64::INFINITY } else { today[i] * 1.5 + slack[i] };
    (0..7).filter(|i| !(today[*i] / 1.5 - slack[*i]..=most(*i)).contains(&ours[*i])).map(|i| format!("{} {:.3} (today {})", names[i], ours[i], today[i])).collect()
}

#[test]
fn world_3000_s_grass_is_believable_place_by_place() {
    use world::map::covers::QuickBiome as Q;
    let g = Made::new(3000, FACE).grass().unwrap();
    // (Each place's main niche: its cover, the shade or not, the cold side or not.)
    let places = [
        ("meadow", Cover::Map(Q::Meadows), false, Some(false)),
        ("alpine", Cover::Map(Q::Meadows), false, Some(true)),
        ("floor", Cover::Map(Q::Woods), true, None),
        ("woodland", Cover::Map(Q::Woods), false, Some(false)),
        ("steppe", Cover::Map(Q::Steppe), false, Some(false)),
        ("savanna", Cover::Map(Q::Savanna), false, Some(false)),
        ("tundra", Cover::Map(Q::Tundra), false, None),
        ("wet", Cover::Marsh, false, None),
        ("salt", Cover::SaltMarsh, false, None),
    ];
    let mut wrong = Vec::new();
    for (name, cover, shade, cold) in places {
        let main = g.niches.iter().filter(|n| COVERS[n.cover] == cover && n.shade == shade && cold.is_none_or(|c| n.cold == c)).max_by(|a, b| a.share.total_cmp(&b.share));
        let Some(n) = main else {
            println!("{name}: none on world 3000");
            continue;
        };
        let k = &g.kinds[n.kind];
        let today = TODAY.iter().find(|t| t.0 == name).unwrap().1;
        println!("{name}: {:?} {:?} {:?}, {:.2} m: {:?}", k.family, k.habit, k.section, k.tall, near_today(k, today));
        wrong.extend(near_today(k, today).into_iter().map(|w| format!("{name}: {w}")));
        let group = world::numbers::grass::group_of(n.cover).unwrap();
        assert!(group != Group::Salt || k.habit == Habit::Sod, "{name}");
    }
    assert!(wrong.is_empty(), "{wrong:#?}");
}

#[test]
fn a_world_s_kinds_are_made_in_under_10_ms() {
    let m = Made::new(3000, FACE);
    let covers = covers_of(&m.map);
    let took = (0..5)
        .map(|_| {
            let from = Instant::now();
            assert!(grass_of(&m.map, &covers, 3000, &m.world(m.system.planet.gravity)).is_some());
            from.elapsed()
        })
        .min()
        .unwrap();
    println!("world 3000's kinds in {took:?}, its map's covers given");
    assert!(cfg!(debug_assertions) || took < Duration::from_millis(10), "{took:?}");
}

/// What some worlds grow, to read: `cargo test --release -p world --test grass -- --ignored --nocapture`.
#[test]
#[ignore]
fn some_worlds_kinds() {
    for seed in [3000, 12, 66, 114] {
        let m = Made::new(seed, FACE);
        let Some(g) = m.grass() else { continue };
        println!("world {seed} (g {:.2}): {} kinds, {:?}", m.system.planet.gravity, g.kinds.len(), g.lines);
        for n in &g.niches {
            let k = &g.kinds[n.kind];
            let side = if n.shade { "shade" } else if n.cold { "cold" } else if n.c4 { "C4" } else { "warm" };
            println!(
                "  {:>5.3} {:?} {side} (mean {:.1}, summer {:.1}, rain {:.2}): kind {} {:?} {:?} {:?} {} {:.3} m, thick {:.2}, clumps {:.2}, wide {:.2}, lean {:.2}, heads {:.3} {:?}",
                n.share,
                COVERS[n.cover],
                n.place.mean,
                n.place.summer,
                n.place.rain,
                n.kind,
                k.family,
                k.habit,
                k.section,
                if k.c4 { "C4" } else { "C3" },
                k.tall,
                k.thick,
                k.clumps,
                k.wide,
                k.lean,
                k.heads,
                k.head
            );
        }
    }
}

/// Where a kind grows, as the Nature Viewer goes there: each of world 3000's kinds with a slot on one of the map's covers has places, each on a
/// cell whose cover has it in a slot (or under its trees), spread apart.
#[test]
fn a_kind_grows_where_it_is_said_to() {
    let m = Made::new(3000, FACE);
    let covers = covers_of(&m.map);
    let g = m.grass().expect("world 3000 grows grass");
    for k in 0..g.kinds.len() {
        let on_map = (0..32).any(|c| matches!(COVERS[c], Cover::Map(_)) && (g.slots[c].iter().flatten().any(|s| s.kind == k) || g.shade[c] == Some(k)));
        let places = where_grows(&m.map, &covers, &g, m.seed, k, 8);
        assert!(!on_map || !places.is_empty(), "kind {k}: on the map's covers, yet no place");
        for (n, [lat, lon]) in places.iter().enumerate() {
            let c = world::map::ways::cell_of(world::other_world::way_on_planet(m.seed, *lat, *lon), m.map.size);
            let cover = COVERS.iter().position(|v| covers[c].is_some_and(|q| *v == Cover::Map(q))).expect("a map cover");
            assert!(g.slots[cover].iter().flatten().any(|s| s.kind == k) || g.shade[cover] == Some(k), "kind {k}, place {n}: its cell's cover has it not");
            for [la, lo] in &places[..n] {
                assert!((la - lat).abs() + (lo - lon).abs() > 1.0, "kind {k}: two places together");
            }
        }
    }
}
