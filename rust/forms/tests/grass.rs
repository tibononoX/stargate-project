//! The far grass's pictures, each kind's painted from its genes and its own seed (the plant maker's slice 1, docs/plant-maker-plan/02-grasses.md,
//! "Tested"): the same by seed to the byte, apart by seed, by habit and by section; no head cut off at the top; 32 a kind painted quickly; and
//! today's nine, given as genes, seen far off as they were on screen. A sheet of a few kinds' pictures, for the eye: `--ignored`.
#![allow(clippy::unwrap_used)]
use forms::grass::genes::{Family, Grass, Habit, Head, Section};
use forms::grass::{EACH, GRASSES, HIGH, KINDS, PER_KIND, SLANTS, WIDE, card_pictures, card_sizes, seen_of, todays};

/// Today's nine as the game showed them far off (`grassy.wgsl` `SEEN0_` to `SEEN2_`, from `grassSeen.ts`, read on screen on 2026-12-16): how much
/// of their ground's colour and of straw, at each of `SLANTS`; `GRASSES`' order; and today's straw.
const TODAY_SEEN: [[[f64; 2]; 3]; 9] = [
    [[0.636, 0.384], [0.628, 0.391], [0.675, 0.355]],
    [[0.809, 0.184], [0.792, 0.207], [0.828, 0.187]],
    [[1.0, 0.0], [1.0, 0.0], [1.0, 0.0]],
    [[0.515, 0.504], [0.511, 0.506], [0.56, 0.467]],
    [[0.842, 0.15], [0.832, 0.161], [0.844, 0.154]],
    [[0.463, 0.549], [0.459, 0.554], [0.503, 0.525]],
    [[0.888, 0.1], [0.877, 0.113], [0.898, 0.096]],
    [[0.738, 0.266], [0.738, 0.265], [0.791, 0.217]],
    [[0.67, 0.342], [0.66, 0.355], [0.718, 0.308]],
];
/// How far today's nine as genes may be seen from today's, either share at any slant: the measure finds today's own pictures within 0.028 of it,
/// today's own painter with seeds other than its own as far as 0.06 (the savanna's straw), which each kind's seed now is.
const NEAR_TODAY: f64 = 0.04;
const STRAW: [f64; 3] = [0.6, 0.55, 0.38];
/// The most a kind's 32 pictures may take on one thread, ms (part 02: some 16).
const PAINTED_IN: f64 = 16.0;

/// A kind of each sort, from today's meadow: `which` of `SORTS`.
fn sort(which: usize, seed: u32) -> Grass {
    let m = GRASSES[0].genes(seed);
    let g = |habit, section, head, [tall, thick, clumps, wide]: [f64; 4]| Grass { habit, section, head, tall, thick, clumps, wide, taper: 0.3, heads: 0.12, ..m };
    match which {
        // (A fescue steppe's bunches of bristles, rolled when dry, awned.)
        0 => Grass { rolls: 0.7, awns: 0.7, dead: 0.12, ..g(Habit::Bunch, Section::Rolled, Head::TightPanicle, [0.3, 0.8, 0.85, 0.7]) },
        // (A hay meadow's sod, flat blades a little twisted.)
        1 => Grass { twist: 0.25, ..g(Habit::Sod, Section::Flat, Head::OpenPanicle, [0.36, 1.2, 0.0, 1.1]) },
        // (A grazed mat, its spikes on one side.)
        2 => g(Habit::Mat, Section::Keeled, Head::OneSided, [0.05, 1.4, 0.0, 0.8]),
        // (A rush's cushions in a wet upland, its brown cluster under the tip.)
        3 => Grass { family: Family::Rush, ..g(Habit::Cushion, Section::Round, Head::RushCluster, [0.07, 1.3, 0.8, 0.6]) },
        // (A sedge's bunches, its dark spikes.)
        4 => Grass { family: Family::Sedge, taper: 0.5, ..g(Habit::Bunch, Section::ThreeEdged, Head::SedgeSpike, [0.32, 1.0, 0.5, 1.0]) },
        // (Tallgrass, its turkey feet.)
        5 => Grass { c4: true, ..g(Habit::Sod, Section::Keeled, Head::Fingers, [0.45, 1.1, 0.2, 1.8]) },
        // (Feather grass's plumes.)
        6 => Grass { awns: 1.0, ..g(Habit::Bunch, Section::Rolled, Head::Plume, [0.35, 0.7, 0.6, 0.6]) },
        // (Cotton grass, a sedge of the bog.)
        7 => Grass { family: Family::Sedge, heads: 0.18, ..g(Habit::Sod, Section::ThreeEdged, Head::Cotton, [0.3, 1.0, 0.1, 0.8]) },
        // (Spikes, a bunch of keeled blades.)
        _ => g(Habit::Bunch, Section::Keeled, Head::Spike, [0.25, 0.9, 0.4, 1.0]),
    }
}
const SORTS: usize = 9;

/// Of so many pictures (`WIDE` × `HIGH`), the share of texels whose cover is over a quarter apart.
fn apart(a: &[u8], b: &[u8]) -> f64 {
    a.chunks_exact(4).zip(b.chunks_exact(4)).filter(|(a, b)| a[3].abs_diff(b[3]) > 64).count() as f64 / (a.len() / 4) as f64
}
/// How unevenly a kind's cover lies across its pictures of the near rings (one to four rows of tufts): the spread of its columns' cover over its
/// mean, each picture's.
fn uneven(pictures: &[u8]) -> f64 {
    let each = WIDE * HIGH * 4;
    let mut sum = 0.0;
    for p in pictures[..3 * EACH * each].chunks_exact(each) {
        let columns: Vec<f64> = (0..WIDE).map(|x| (0..HIGH).map(|y| f64::from(p[(y * WIDE + x) * 4 + 3])).sum()).collect();
        let mean = columns.iter().sum::<f64>() / WIDE as f64;
        sum += (columns.iter().map(|c| (c - mean).powi(2)).sum::<f64>() / WIDE as f64).sqrt() / mean.max(1e-9);
    }
    sum / (3 * EACH) as f64
}
/// How much of a kind's cover is high up its blades, in its pictures of one row (their feet at its foot: a texel's row, the way up): that of their
/// texels from 0.6 to 0.9 of the way up over that from 0.1 to 0.4 (blades lower down hide behind each other, and lean apart higher up: only a
/// kind's against another's tells).
fn even_up(pictures: &[u8]) -> f64 {
    let (mut high, mut low) = (0.0, 0.0);
    let top = |p: &[u8]| (0..WIDE * HIGH).filter(|i| p[i * 4 + 3] > 0).map(|i| i / WIDE).max().unwrap_or(1).max(1) as f64;
    for p in pictures[..EACH * WIDE * HIGH * 4].chunks_exact(WIDE * HIGH * 4) {
        let tallest = top(p);
        for (i, t) in p.chunks_exact(4).enumerate().filter(|(_, t)| t[3] > 0) {
            let up = (i / WIDE) as f64 / tallest;
            if (0.6..0.9).contains(&up) {
                high += f64::from(t[3]);
            } else if (0.1..0.4).contains(&up) {
                low += f64::from(t[3]);
            }
        }
    }
    high / low
}

#[test]
fn a_kind_s_pictures_are_the_same_by_its_seed() {
    let kinds: Vec<Grass> = (0..SORTS).map(|k| sort(k, 40 + k as u32)).collect();
    let all = card_pictures(&kinds, 0, kinds.len() * PER_KIND);
    assert_eq!(all, card_pictures(&kinds, 0, kinds.len() * PER_KIND), "painted twice");
    // (Painted a part at a time, as the jobs may: the same.)
    let each = WIDE * HIGH * 4;
    let part = card_pictures(&kinds, 3 * PER_KIND + 5, 5 * PER_KIND + 2);
    assert_eq!(part, all[(3 * PER_KIND + 5) * each..(5 * PER_KIND + 2) * each], "a part of them");
}

#[test]
fn two_seeds_of_the_same_genes_are_apart() {
    for k in 0..SORTS {
        let (a, b) = (sort(k, 1), sort(k, 2));
        let (pa, pb) = (card_pictures(&[a], 0, PER_KIND), card_pictures(&[b], 0, PER_KIND));
        let share = apart(&pa, &pb);
        println!("{k}: {:.0} % of their texels' cover over a quarter apart", 100.0 * share);
        assert!(share > 0.1, "sort {k}: two seeds' pictures alike ({share:.3})");
    }
}

#[test]
fn habits_and_sections_are_apart() {
    let pictures = |g: Grass| card_pictures(&[g], 0, PER_KIND);
    // (A bunch grass's tufts gathered, a sod's spread evenly: its cover's spread across its columns.)
    let bunch = Grass { habit: Habit::Bunch, clumps: 0.85, ..GRASSES[0].genes(5) };
    let sod = Grass { habit: Habit::Sod, clumps: 0.0, ..GRASSES[0].genes(5) };
    let (b, s) = (uneven(&pictures(bunch)), uneven(&pictures(sod)));
    println!("its columns' cover spread over its mean: bunches {b:.2}, a sod {s:.2}");
    assert!(b > 1.5 * s, "bunches {b:.2} against a sod's {s:.2}");
    // (A bristle as wide to its tip, a flat blade narrowing over its last half: their cover up them.)
    let flat = Grass { section: Section::Flat, taper: 0.5, ..GRASSES[0].genes(6) };
    let bristle = Grass { section: Section::Rolled, ..flat };
    let (f, r) = (even_up(&pictures(flat)), even_up(&pictures(bristle)));
    println!("their cover high up over low down: flat blades {f:.2}, bristles {r:.2}");
    assert!(r > 1.25 * f, "flat {f:.2}, bristles {r:.2}");
}

#[test]
fn no_head_is_cut_off_at_the_top() {
    // (Heads end under `TOP`, 0.96 of a picture: none in its last two rows of texels, whatever its heads; a leaf's tip may be there, never as
    // straw as a head (a dead leaf's 0.7).)
    for k in 0..SORTS {
        let g = Grass { heads: 0.2, awns: 1.0, ..sort(k, 7) };
        let p = card_pictures(&[g], 0, PER_KIND);
        for (n, picture) in p.chunks_exact(WIDE * HIGH * 4).enumerate() {
            let top = &picture[(HIGH - 2) * WIDE * 4..];
            let head = top.chunks_exact(4).find(|t| f64::from(t[2]) > 0.72 * f64::from(t[3]) + 1.0);
            assert!(head.is_none(), "sort {k} ({:?}), picture {n}: a head in its top rows: {head:?}", g.head);
        }
    }
}

#[test]
fn thirty_two_pictures_a_kind_are_painted_quickly() {
    let kinds: Vec<Grass> = todays().into_iter().chain((0..SORTS).map(|k| sort(k, 3))).collect();
    let mut took: Vec<f64> = kinds
        .iter()
        .map(|g| {
            (0..3)
                .map(|_| {
                    let began = std::time::Instant::now();
                    std::hint::black_box(card_pictures(std::slice::from_ref(g), 0, PER_KIND));
                    1000.0 * began.elapsed().as_secs_f64()
                })
                .fold(f64::MAX, f64::min)
        })
        .collect();
    println!("{} kinds' 32 pictures each, ms (the best of three): {:?}", kinds.len(), took.iter().map(|t| (10.0 * t).round() / 10.0).collect::<Vec<_>>());
    took.sort_by(f64::total_cmp);
    let (middle, most) = (took[took.len() / 2], took[took.len() - 1]);
    println!("the middle one {middle:.1} ms, the most {most:.1} ms; at the cap of 16 kinds some {:.2} s", 16.0 * middle / 1000.0);
    if !cfg!(debug_assertions) {
        assert!(middle <= PAINTED_IN, "a kind's pictures in {middle:.1} ms");
    }
}

#[test]
fn today_s_nine_as_genes_are_seen_as_today() {
    // (As a colour far off, on a meadow's green: today's its ground's share of it and straw; ours its ground's and its straw and heads, these its
    // own colour (the owner, 2026-12-22: far off as near), which today's painted as straw made brighter.)
    const GREEN: [f64; 3] = [0.3, 0.45, 0.16];
    let kinds = todays();
    let mut worst = (0.0, "");
    for (k, g) in kinds.iter().enumerate() {
        let seen = seen_of(g, &card_pictures(std::slice::from_ref(g), 0, PER_KIND));
        let far: [f64; 3] = std::array::from_fn(|c| g.straw[c] + (g.head_tone[c] - g.straw[c]) * g.heads / (g.heads + g.dead).max(1e-4));
        let mut line = format!("{:9}", GRASSES[k].name);
        for (s, (ours, theirs)) in seen.iter().zip(&TODAY_SEEN[k]).enumerate() {
            let ours: [f64; 3] = std::array::from_fn(|c| GREEN[c] * f64::from(ours[0]) + far[c] * f64::from(ours[1]));
            let theirs: [f64; 3] = std::array::from_fn(|c| GREEN[c] * theirs[0] + STRAW[c] * theirs[1]);
            let off = (0..3).map(|c| ours[c] - theirs[c]).fold(0f64, |most, o| if o.abs() > most.abs() { o } else { most });
            line += &format!("  at {}: {:.3?} ({:+.3})", SLANTS[s], ours, off);
            if off.abs() > worst.0 {
                worst = (off.abs(), GRASSES[k].name);
            }
        }
        println!("{line}");
    }
    println!("the farthest from today's: {:.3} ({})", worst.0, worst.1);
    assert!(worst.0 <= NEAR_TODAY, "{} seen {:.3} from today's", worst.1, worst.0);
}

/// A sheet of a few kinds' pictures for the eye, `rust/out/grass-kinds-<wide>x<high>.rgba` (raw, four bytes a pixel, rows from the top): a row a
/// kind, today's nine then one of each sort (`SORTS`), its first picture of each ring's kind side by side, as the card colours it (its brightness, a
/// green and straw by its share) over a brown ground by its cover.
#[test]
#[ignore = "writes a picture for the eye"]
fn writes_a_sheet_of_kinds() {
    let kinds: Vec<Grass> = todays().into_iter().chain((0..SORTS).map(|k| sort(k, 3))).collect();
    let (wide, high) = (KINDS.len() * WIDE, kinds.len() * HIGH);
    let mut sheet = vec![0u8; wide * high * 4];
    let (green, straw, ground) = ([0.3, 0.45, 0.16], [0.6, 0.55, 0.38], [0.3, 0.25, 0.19]);
    for (k, g) in kinds.iter().enumerate() {
        let p = card_pictures(std::slice::from_ref(g), 0, PER_KIND);
        for ring in 0..KINDS.len() {
            let picture = &p[ring * EACH * WIDE * HIGH * 4..];
            for y in 0..HIGH {
                for x in 0..WIDE {
                    let t = &picture[((HIGH - 1 - y) * WIDE + x) * 4..][..4];
                    let c = f64::from(t[3]) / 255.0;
                    let at = (((k * HIGH + y) * wide) + ring * WIDE + x) * 4;
                    for (n, to) in sheet[at..at + 3].iter_mut().enumerate() {
                        let card = if t[3] > 0 { (green[n] + (straw[n] - green[n]) * f64::from(t[2]) / f64::from(t[3])) * 2.0 * f64::from(t[0]) / f64::from(t[3]) } else { 0.0 };
                        *to = (255.0 * (ground[n] * (1.0 - c) + card.min(1.0) * c)).round() as u8;
                    }
                    sheet[at + 3] = 255;
                }
            }
        }
    }
    let to = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../out");
    std::fs::create_dir_all(&to).unwrap();
    let file = to.join(format!("grass-kinds-{wide}x{high}.rgba"));
    std::fs::write(&file, &sheet).unwrap();
    println!("written: {} ({} bytes)", file.display(), sheet.len());
}

/// A picture's smaller sizes show as much of it as the full one, however thin its blades (within a twentieth of the picture, to sixteen texels across).
#[test]
fn a_smaller_picture_shows_as_much() {
    let kinds: Vec<Grass> = (0..4).map(|k| sort(k, 7)).collect();
    let sizes = card_sizes(&kinds);
    let past = |of: &[u8]| of.chunks_exact(4).filter(|t| f64::from(t[3]) >= 0.45 * 255.0).count() as f64 / (of.len() / 4) as f64;
    let full: Vec<f64> = sizes[0].chunks_exact(WIDE * HIGH * 4).map(past).collect();
    for (k, size) in sizes.iter().enumerate().take(4).skip(1) {
        let off: Vec<f64> = size.chunks_exact((WIDE >> k) * (HIGH >> k) * 4).zip(&full).map(|(l, f)| (past(l) - f).abs()).collect();
        let most = off.iter().copied().fold(0.0, f64::max);
        println!("{} texels across: {most:.3} of a picture at the most", WIDE >> k);
        assert!(most < 0.05, "{} texels across: {most}", WIDE >> k);
    }
}
