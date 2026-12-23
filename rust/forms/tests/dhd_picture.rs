//! The picture of the DHD's key symbols against today's, which a browser draws (a canvas, the glyph font): `dhdSymbols/<name>.bin` and `.json`, written by
//! `tools/today/symbols.mjs` from a headless Edge. What must be the same: its size, which symbol is in which cell (the letters, their turns, a point of
//! origin's path to the letter), each letter's box as the page is told it. What is only near: where a letter's ink is found in its trial (whole px, read
//! off two different fillers' edges; said for each that differs), so how big it is drawn, and the edges themselves. Said: the share of pixels over 8 of 255 apart and the mean,
//! a picture and its worst cell; the three pictures (today's, ours, how far apart) go to `out/` as PNGs. Where today's answers are not at hand, the
//! layout alone is held.
#![allow(clippy::unwrap_used)]
use forms::dhd::layout::{dhd_glyphs, dhd_keys};
use forms::dhd::picture::{Picture, fitted, letter_turned, letter_written, origin_lines, smaller, symbol_picture, told_box};
use forms::dhd::symbols::{ATLAS_ACROSS, ATLAS_CELL, ATLAS_DOWN, KeySymbol, symbol_of};
use today::{folder, list, value};

/// Of a picture's pixels, the share over 8 of 255 from today's, at most; of a cell's; the mean difference, of 255, at most. Measured (Edge 159,
/// both gates): 2.5 % of a picture and a mean of 1.07; of a cell 0.5 % at best, 2.2 % the middle one, 6.4 % the worst; a point of origin's cell (a
/// path, not text) 1.0 % and a mean of 0.22. The edges alone differ: 11 letters of 39 are drawn up to 1.8 % bigger or smaller or half a px aside,
/// their ink found a px or two wider or narrower in the trial than Windows's text has it. Far from every edge (all the pixels within three px
/// white, or all black, today) none is over 8 apart.
const OVER: f64 = 0.035;
const OVER_CELL: f64 = 0.08;
const MEAN: f64 = 1.5;

fn symbols_of(address: &str, poo: u32) -> Vec<KeySymbol> {
    dhd_keys(&dhd_glyphs(poo, Some(address))).iter().map(symbol_of).collect()
}

fn crc(bytes: &[u8]) -> u32 {
    !bytes.iter().fold(!0u32, |c, b| (0..8).fold(c ^ u32::from(*b), |c, _| if c & 1 != 0 { 0xedb8_8320 ^ (c >> 1) } else { c >> 1 }))
}
/// A grey picture as a PNG (not packed: a row's bytes as they are).
fn png(file: &str, wide: usize, high: usize, grey: &[u8]) {
    let mut rows = Vec::new();
    grey.chunks_exact(wide).for_each(|row| {
        rows.push(0);
        rows.extend_from_slice(row);
    });
    let mut packed = vec![0x78, 0x01];
    let pieces: Vec<&[u8]> = rows.chunks(65535).collect();
    for (i, piece) in pieces.iter().enumerate() {
        packed.push(u8::from(i + 1 == pieces.len()));
        packed.extend_from_slice(&(piece.len() as u16).to_le_bytes());
        packed.extend_from_slice(&(!(piece.len() as u16)).to_le_bytes());
        packed.extend_from_slice(piece);
    }
    let (a, b) = rows.iter().fold((1u32, 0u32), |(a, b), v| ((a + u32::from(*v)) % 65521, (b + (a + u32::from(*v)) % 65521) % 65521));
    packed.extend_from_slice(&((b << 16) | a).to_be_bytes());
    let mut out = b"\x89PNG\r\n\x1a\n".to_vec();
    let mut chunk = |name: &[u8; 4], data: &[u8]| {
        out.extend_from_slice(&(data.len() as u32).to_be_bytes());
        let named = [name.as_slice(), data].concat();
        out.extend_from_slice(&named);
        out.extend_from_slice(&crc(&named).to_be_bytes());
    };
    let head = [(wide as u32).to_be_bytes().as_slice(), (high as u32).to_be_bytes().as_slice(), &[8, 0, 0, 0, 0]].concat();
    chunk(b"IHDR", &head);
    chunk(b"IDAT", &packed);
    chunk(b"IEND", &[]);
    let to = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../out");
    std::fs::create_dir_all(&to).unwrap();
    std::fs::write(to.join(file), out).unwrap();
}

/// How far ours is from today's: the share of pixels over 8 apart, the mean difference, the most; and the same of the worst cell, with which it is.
struct Apart {
    over: f64,
    mean: f64,
    most: u8,
    cell: (usize, f64),
    /// How many pixels far from every edge are over 8 apart.
    deep: usize,
}
fn apart(ours: &Picture, theirs: &[u8]) -> Apart {
    let (wide, high) = (ours.wide, ours.high);
    let d = |i: usize| ours.bytes[i].abs_diff(theirs[i]);
    let all = wide * high;
    let over = (0..all).filter(|i| d(*i) > 8).count() as f64 / all as f64;
    let mean = (0..all).map(|i| f64::from(d(i))).sum::<f64>() / all as f64;
    let cells = (0..ATLAS_ACROSS * ATLAS_DOWN).map(|c| {
        let (x, y) = ((c % ATLAS_ACROSS) * ATLAS_CELL, (c / ATLAS_ACROSS) * ATLAS_CELL);
        let n = (0..ATLAS_CELL * ATLAS_CELL).filter(|p| d((y + p / ATLAS_CELL) * wide + x + p % ATLAS_CELL) > 8).count();
        (c, n as f64 / (ATLAS_CELL * ATLAS_CELL) as f64)
    });
    let cell = cells.fold((0, 0.0), |m, c| if c.1 > m.1 { c } else { m });
    // (Far from every edge: the pixels within three px all white, or all black, today.)
    let flat = |i: usize| {
        let (x, y) = ((i % wide) as i64, (i / wide) as i64);
        let near = (-3..=3i64).flat_map(|j| (-3..=3i64).map(move |k| (x + k, y + j))).filter(|(x, y)| *x >= 0 && *y >= 0 && *x < wide as i64 && *y < high as i64);
        let (mut low, mut top) = (255u8, 0u8);
        near.for_each(|(x, y)| {
            let v = theirs[y as usize * wide + x as usize];
            (low, top) = (low.min(v), top.max(v));
        });
        low == top && (low == 0 || low == 255)
    };
    let deep = (0..all).filter(|i| d(*i) > 8 && flat(*i)).count();
    Apart { over, mean, most: (0..all).map(d).max().unwrap_or(0), cell, deep }
}

/// Today's path of a point of origin, as the page has it, from our lines.
fn path_of(lines: &[Vec<[f64; 2]>]) -> String {
    lines.iter().map(|l| format!("M{}Z", l.iter().map(|p| format!("{:.1} {:.1}", p[0], p[1])).collect::<Vec<_>>().join("L"))).collect()
}

/// Ours against today's of one gate. None: today's is not at hand.
fn held(name: &str) -> Option<()> {
    let told = value(&format!("dhdSymbols/{name}.json"))?;
    let theirs = list::<u8>(&format!("dhdSymbols/{name}.bin"))?;
    let (address, poo) = (told["gate"]["address"].as_str().unwrap(), told["gate"]["poo"].as_u64().unwrap() as u32);
    let symbols = symbols_of(address, poo);
    let seen = told["seen"].as_array().unwrap();
    assert_eq!(symbols.len(), seen.len(), "{name}: as many keys");
    let (mut boxes, mut found, mut letters) = (0, 0, 0);
    for (i, (ours, today)) in symbols.iter().zip(seen).enumerate() {
        match ours {
            KeySymbol::Letter { letter, turn } => {
                assert_eq!((letter.to_string().as_str(), *turn), (today["letter"].as_str().unwrap(), today["turn"].as_f64().unwrap()), "{name}: key {i}");
                letters += 1;
                let nums = |of: &str| today[of].as_array().unwrap().iter().map(|v| v.as_f64().unwrap()).collect::<Vec<f64>>();
                let ours_told = told_box(&letter_written(*letter));
                assert_eq!(ours_told.to_vec(), nums("told"), "{name}: the box the page is told of {letter}");
                boxes += 1;
                let (ink, by) = fitted(&letter_turned(*letter, *turn));
                if ink.to_vec() == nums("box") {
                    found += 1;
                } else {
                    println!(
                        "  {letter} turned {turn}: its ink at {ink:?} here, {:?} today; drawn {by:.4} times as big here, {:.4} today",
                        nums("box"),
                        today["by"].as_f64().unwrap()
                    );
                }
                assert!((by / today["by"].as_f64().unwrap() - 1.0).abs() < 0.025, "{name}: {letter} is drawn {by} times as big, not {}", today["by"]);
            }
            KeySymbol::Origin { address } => assert_eq!(path_of(&origin_lines(address)), today["path"].as_str().unwrap(), "{name}: key {i}, its point of origin's path"),
        }
    }
    let began = std::time::Instant::now();
    let ours = symbol_picture(&symbols);
    let took = 1000.0 * began.elapsed().as_secs_f64();
    assert_eq!((ours.wide as u64, ours.high as u64), (told["wide"].as_u64().unwrap(), told["high"].as_u64().unwrap()), "{name}: its size");
    assert_eq!(ours.bytes.len(), theirs.len());
    let a = apart(&ours, &theirs);
    println!(
        "{name} ({address}, point of origin {poo}): {letters} letters, {boxes} told boxes today's, {found} inks found where today's; made in {took:.0} ms; {:.3} % of its pixels over 8 of 255 apart, mean {:.3}, most {}; worst cell {} with {:.2} %; far from every edge, {} pixels over 8 apart",
        100.0 * a.over,
        a.mean,
        a.most,
        a.cell.0,
        100.0 * a.cell.1,
        a.deep
    );
    png(&format!("dhdSymbols-{name}-today.png"), ours.wide, ours.high, &theirs);
    png(&format!("dhdSymbols-{name}-rust.png"), ours.wide, ours.high, &ours.bytes);
    let differ: Vec<u8> = ours.bytes.iter().zip(&theirs).map(|(a, b)| a.abs_diff(*b)).collect();
    png(&format!("dhdSymbols-{name}-apart.png"), ours.wide, ours.high, &differ);
    assert!(a.over <= OVER && a.mean <= MEAN, "{name}: {:.3} % over 8 apart, mean {:.3}", 100.0 * a.over, a.mean);
    assert!(a.cell.1 <= OVER_CELL, "{name}: cell {} has {:.2} % over 8 apart", a.cell.0, 100.0 * a.cell.1);
    assert_eq!(a.deep, 0, "{name}: pixels over 8 apart far from every edge");
    Some(())
}

#[test]
fn the_symbols_picture_is_near_today_s() {
    if folder().is_none() || ["earth", "seed3000"].map(held).contains(&None) {
        println!("today's pictures are not at hand (tools/today/symbols.mjs): nothing held");
    }
}

/// Without today's: its size, a symbol in each key's cell and none in the last, each within its cell with room to spare; its smaller sizes.
#[test]
fn the_picture_s_layout() {
    let symbols = symbols_of("gfESQk", 41);
    assert_eq!(symbols.len(), 39);
    assert!(symbols.iter().any(|s| matches!(s, KeySymbol::Origin { .. })));
    let picture = symbol_picture(&symbols);
    assert_eq!((picture.wide, picture.high, picture.bytes.len()), (1024, 640, 1024 * 640));
    for cell in 0..ATLAS_ACROSS * ATLAS_DOWN {
        let (x, y) = ((cell % ATLAS_ACROSS) * ATLAS_CELL, (cell / ATLAS_ACROSS) * ATLAS_CELL);
        let at = |p: usize| picture.bytes[(y + p / ATLAS_CELL) * picture.wide + x + p % ATLAS_CELL];
        let inked: Vec<usize> = (0..ATLAS_CELL * ATLAS_CELL).filter(|p| at(*p) >= 64).collect();
        if cell >= symbols.len() {
            assert!((0..ATLAS_CELL * ATLAS_CELL).all(|p| at(p) == 0), "cell {cell} is empty");
            continue;
        }
        let (xs, ys) = (inked.iter().map(|p| p % ATLAS_CELL), inked.iter().map(|p| p / ATLAS_CELL));
        let (x0, x1, y0, y1) = (xs.clone().min().unwrap(), xs.max().unwrap() + 1, ys.clone().min().unwrap(), ys.max().unwrap() + 1);
        assert!(x0 >= 2 && y0 >= 2 && x1 <= ATLAS_CELL - 2 && y1 <= ATLAS_CELL - 2, "cell {cell}: its ink from {x0}, {y0} to {x1}, {y1}");
        // (A letter is as big as fits, 0.94 of its cell, but none over one and a half times its size; a point of origin has its square that big.)
        if matches!(symbols[cell], KeySymbol::Letter { .. }) {
            assert!((x1 - x0).max(y1 - y0) >= 100 && (x1 - x0).max(y1 - y0) <= 122, "cell {cell}: its ink {} by {}", x1 - x0, y1 - y0);
            assert!((x0 + x1).abs_diff(ATLAS_CELL) <= 3 && (y0 + y1).abs_diff(ATLAS_CELL) <= 3, "cell {cell}: its ink in the middle");
        }
    }
    let sizes = smaller(&picture);
    let all: Vec<(usize, usize)> = sizes.iter().map(|p| (p.wide, p.high)).collect();
    assert_eq!(all, [(512, 320), (256, 160), (128, 80), (64, 40), (32, 20), (16, 10), (8, 5), (4, 2), (2, 1), (1, 1)]);
    assert!(sizes.iter().all(|p| p.bytes.len() == p.wide * p.high));
    // (As bright on the whole at each size, to a byte's rounding.)
    let mean = |p: &Picture| p.bytes.iter().map(|v| f64::from(*v)).sum::<f64>() / p.bytes.len() as f64;
    assert!(sizes.iter().take(6).all(|p| (mean(p) - mean(&picture)).abs() < 0.6), "{:?}", sizes.iter().map(mean).collect::<Vec<_>>());
}
