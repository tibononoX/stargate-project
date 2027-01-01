//! The picture of the DHD's key symbols: its size, each symbol in its own cell and as big as it goes there, its smaller sizes as bright.
#![allow(clippy::unwrap_used)]
use forms::dhd::layout::{dhd_glyphs, dhd_keys};
use forms::dhd::picture::{Picture, smaller, symbol_picture};
use forms::dhd::symbols::{ATLAS_ACROSS, ATLAS_CELL, ATLAS_DOWN, KeySymbol, symbol_of};

fn symbols_of(address: &str, poo: u32) -> Vec<KeySymbol> {
    dhd_keys(&dhd_glyphs(poo, Some((address, 1)))).iter().map(symbol_of).collect()
}

/// Its size, a symbol in each key's cell and none in the last, each within its cell with room to spare; its smaller sizes.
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
