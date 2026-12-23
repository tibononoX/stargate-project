//! A sheet of the grass's cards for the eye (the owner, 2026-12-22: "Show me multiple cards render on different types of grass, like 16 on one
//! picture"): four worlds under four stars, a row each, their four commonest kinds; or (`GRASS_SHEET=varied`) the sixteen kinds most unlike each
//! other of 160 worlds. Each kind's four sorts of card, the first of each ring, coloured as the game colours them in its home cover's summer, over that
//! cover's soil (each picture at its kind's own scale); at its left how tall it stands, its leaves (green) and its heads (straw), by a man's 1.8 m
//! (white) on a scale of 4 m; under it its green, its straw and its heads.
//! `rust/out/grass-sheet-<wide>x<high>.rgba`, raw (four bytes a pixel, rows from the top); `GRASS_SHEET=<seed>,<seed>,..` for other worlds.
#![allow(clippy::unwrap_used)]
use forms::grass::genes::Grass;
use forms::grass::{EACH, HIGH, KINDS, PER_KIND, WIDE, card_pictures};
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::{gate_orbit, globe_plan};
use world::numbers::covers::covers_of;
use world::numbers::Whose;
use world::numbers::grass::{WorldGrass, grass_for, unlike};
use world::sky::seasons::{Now, Tones};
use world::worlds::{Facts, Mapped, Which};

/// A red dwarf's, an orange star's, a yellow one's like the Sun, a white one's.
const WORLDS: [u32; 4] = [24, 12, 19, 27];
/// The worlds the varied sheet takes its kinds from, of maps so big.
const VARIED: u32 = 160;
const SIZE: usize = 24;
const SCALE: usize = 2;
const GAP: usize = 6;
const BAND: usize = 12;
/// The height scale at a tile's left: its width, px; how many m its height stands for; a man's height, m; a seed stem's head over its kind's height.
const BAR: usize = 10;
const BAR_M: f64 = 4.0;
const MAN: f64 = 1.8;
const HEADS_UP: f64 = 1.35 * 1.4;

/// A kind's colours on its home cover in its summer: its green as its blades are given it, its straw, its heads; that cover's soil.
struct Shown {
    green: [f64; 3],
    straw: [f64; 3],
    heads: [f64; 3],
    soil: [f64; 3],
}
/// A world's grass and its summer's tones, its seed and its star's warmth (K).
struct Grown {
    seed: u32,
    star: f64,
    grass: WorldGrass,
    summer: Box<Now>,
}

/// The cover a kind grows on most (by the share of the grassy land its niches hold there), as its tint is taken on.
fn home(g: &WorldGrass, kind: usize) -> usize {
    let held = |c: usize| g.niches.iter().filter(|n| n.kind == kind && n.cover == c).map(|n| n.share).sum::<f64>();
    (0..32).filter(|c| g.covers[*c].is_some()).max_by(|a, b| held(*a).total_cmp(&held(*b))).unwrap_or(0)
}
/// As the game colours it: its home cover's plants' tone (`u_tones`, its north's summer, made from its grass) times its tint.
fn shown(g: &WorldGrass, kind: usize, summer: &Now) -> Shown {
    let k = &g.kinds[kind];
    let c = home(g, kind);
    let tone = |t: usize| summer[c * 3 + t].map(f64::from);
    let plants = tone(0);
    Shown { green: [0, 1, 2].map(|n| plants[n] * k.tint[n]), straw: k.straw, heads: k.head_tone, soil: tone(2) }
}
fn summer_of(tones: &Tones) -> Box<Now> {
    let mut summer: Box<Now> = vec![[0f32; 3]; std::mem::size_of::<Now>() / 12].into_boxed_slice().try_into().unwrap();
    tones.now(0.0, &mut summer);
    summer
}
fn share(g: &WorldGrass, k: usize) -> f64 {
    g.niches.iter().filter(|x| x.kind == k).map(|x| x.share).sum()
}

/// Each world's grass as the game makes it, and its four commonest kinds.
fn commonest(seeds: &[u32]) -> (Vec<Grown>, Vec<(usize, usize)>) {
    let pool = base::jobs::Pool::for_this_computer();
    let (mut worlds, mut picked) = (Vec::new(), Vec::new());
    for seed in seeds {
        let facts = std::sync::Arc::new(Facts::new(Which::gate(*seed)).unwrap());
        let Some(g) = Mapped::new(facts.clone(), world::map::crew::Crew(Some(&pool))).grass() else {
            println!("world {seed}: no grass");
            continue;
        };
        let summer = summer_of(&Tones::new(&facts.env, facts.seed, Some(&g)));
        let mut most: Vec<usize> = (0..g.kinds.len()).collect();
        most.sort_by(|a, b| share(&g, *b).total_cmp(&share(&g, *a)));
        picked.extend(most.into_iter().take(4).map(|k| (worlds.len(), k)));
        worlds.push(Grown { seed: *seed, star: facts.env.star.temperature, grass: g, summer });
    }
    (worlds, picked)
}
/// The sixteen kinds most unlike each other of `VARIED` worlds (small maps: the kinds the same as the game's but for a few), the tallest first, then
/// each the farthest from those taken (`unlike`, which reads their sizes, forms and colours).
fn varied() -> (Vec<Grown>, Vec<(usize, usize)>) {
    let mut worlds = Vec::new();
    for seed in 1..=VARIED {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let map = globe_plan(&env, seed, &system.planet, system.star.age, SIZE, &gate_orbit(&env, seed), None).0;
        let Some(g) = grass_for(&map, &covers_of(&map), &Whose { seed, env: &env, system: &system, body: &system.planet, saved: &world::numbers::UNSAVED }) else { continue };
        let summer = summer_of(&Tones::new(&env, seed, Some(&g)));
        worlds.push(Grown { seed, star: env.star.temperature, grass: g, summer });
    }
    let all: Vec<(usize, usize)> = worlds.iter().enumerate().flat_map(|(w, g)| (0..g.grass.kinds.len()).map(move |k| (w, k))).collect();
    let kind = |p: &(usize, usize)| -> &Grass { &worlds[p.0].grass.kinds[p.1] };
    let mut picked = vec![*all.iter().max_by(|a, b| kind(a).tall.total_cmp(&kind(b).tall)).unwrap()];
    while picked.len() < 16 {
        let far = |p: &(usize, usize)| picked.iter().fold(f64::INFINITY, |least, q| least.min(unlike(kind(p), kind(q))));
        picked.push(*all.iter().max_by(|a, b| far(a).total_cmp(&far(b))).unwrap());
    }
    (worlds, picked)
}

#[test]
#[ignore = "writes a picture for the eye"]
fn writes_a_sheet_of_grass_cards() {
    let asked = std::env::var("GRASS_SHEET").ok();
    let (worlds, picked) = match asked.as_deref() {
        Some("varied") => varied(),
        Some(s) => commonest(&s.split(',').map(|v| v.trim().parse().unwrap()).collect::<Vec<u32>>()),
        None => commonest(&WORLDS),
    };
    let rows = picked.len().div_ceil(4);
    let (tile_w, tile_h) = (BAR + 2 * WIDE, 2 * HIGH + BAND);
    let (wide, high) = (4 * tile_w + 5 * GAP, rows * tile_h + (rows + 1) * GAP);
    let mut sheet = vec![[18u8, 22, 28]; wide * high];
    let px = |c: [f64; 3]| -> [u8; 3] { std::array::from_fn(|i| (255.0 * c[i].clamp(0.0, 1.0).powf(1.0 / 2.2)) as u8) };
    for (n, (w, kind)) in picked.iter().copied().enumerate() {
        let (grown, (col, row)) = (&worlds[w], (n % 4, n / 4));
        let (g, k, s) = (&grown.grass, &grown.grass.kinds[kind], shown(&grown.grass, kind, &grown.summer));
        println!(
            "{:2}. world {} ({:.0} K): kind {} · {:?} {:?}{} {:?} · {:.2} m, heads to {:.1} m · {:?}{} · {:.1} % · green {:.2?} straw {:.2?}",
            n + 1,
            grown.seed,
            grown.star,
            kind + 1,
            k.family,
            k.habit,
            if k.c4 { " C4" } else { "" },
            k.head,
            k.tall,
            k.tall * HEADS_UP,
            g.homes[kind].0,
            if g.homes[kind].1 { ", cold" } else { "" },
            100.0 * share(g, kind),
            s.green,
            s.straw
        );
        let (x0, y0) = (GAP + col * (tile_w + GAP), GAP + row * (tile_h + GAP));
        // (How tall: its leaves, its heads over them, a man's height.)
        let up = |m: f64| ((m / BAR_M).min(1.0) * (2 * HIGH) as f64) as usize;
        for y in 0..2 * HIGH {
            let from_foot = 2 * HIGH - 1 - y;
            let c = if from_foot == up(MAN) {
                [255, 255, 255]
            } else if from_foot < up(k.tall) {
                px(s.green)
            } else if from_foot < up(k.tall * HEADS_UP) && k.heads > 0.0 {
                px(k.straw)
            } else {
                [40, 44, 52]
            };
            for x in 1..BAR - 2 {
                sheet[(y0 + y) * wide + x0 + x] = c;
            }
        }
        let p = card_pictures(&g.kinds, kind * PER_KIND, (kind + 1) * PER_KIND);
        for ring in 0..KINDS.len() {
            let picture = &p[ring * EACH * WIDE * HIGH * 4..];
            let (ox, oy) = (x0 + BAR + (ring % 2) * WIDE, y0 + (ring / 2) * HIGH);
            for y in 0..HIGH {
                for x in 0..WIDE {
                    // (Its rows from the bottom, as the card reads them.)
                    let t = &picture[((HIGH - 1 - y) * WIDE + x) * 4..][..4];
                    let cover = f64::from(t[3]) / 255.0;
                    // (As the card's pixels have it: its heads' share, its straw's, the rest its green; `card_pixels.wgsl`.)
                    let card: [f64; 3] = std::array::from_fn(|c| {
                        let of = |v: u8| f64::from(v) / f64::from(t[3].max(1));
                        let (h, st) = (of(t[1]), of(t[2]).min(1.0 - of(t[1])));
                        let on = if t[3] > 0 { (s.green[c] * (1.0 - h - st) + s.straw[c] * st + s.heads[c] * h) * 2.0 * of(t[0]) } else { 0.0 };
                        s.soil[c] * (1.0 - cover) + on.min(1.0) * cover
                    });
                    sheet[(oy + y) * wide + ox + x] = px(card);
                }
            }
        }
        for (b, c) in [s.green, s.straw, s.heads].iter().enumerate() {
            for y in 0..BAND - 2 {
                for x in 0..(tile_w - BAR) / 3 - 2 {
                    sheet[(y0 + 2 * HIGH + 2 + y) * wide + x0 + BAR + b * ((tile_w - BAR) / 3) + x] = px(*c);
                }
            }
        }
    }
    let mut out = Vec::with_capacity(wide * high * 4 * SCALE * SCALE);
    for y in 0..high * SCALE {
        for x in 0..wide * SCALE {
            out.extend_from_slice(&sheet[(y / SCALE) * wide + x / SCALE]);
            out.push(255);
        }
    }
    let to = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../out");
    std::fs::create_dir_all(&to).unwrap();
    let file = to.join(format!("grass-sheet-{}x{}.rgba", wide * SCALE, high * SCALE));
    std::fs::write(&file, &out).unwrap();
    println!("written: {}", file.display());
}
