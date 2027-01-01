//! The symbols on the DHD's keys (today's `dhd/symbols.ts`, but the picture itself, which the page draws with its font): what is drawn on a key, the
//! picture's cells, a symbol drawn in outline made solid, where the ink is.
use super::layout::{DhdKey, OWN_ORIGIN};

/// A letter of the `sg1Glyph` font, turned so far (degrees clockwise), or a shape of its own: a gate's own point of origin, drawn from its address and its world's seed
/// (today's has its SVG path there, shared `origin.ts` `originPath`; here the address it is drawn from).
#[derive(Clone, Debug, PartialEq)]
pub enum KeySymbol {
    Letter { letter: char, turn: f64 },
    Origin { address: String, world: u32 },
}

/// What is drawn on a key.
pub fn symbol_of(key: &DhdKey) -> KeySymbol {
    match &key.glyph.origin {
        Some((address, world)) if key.glyph.id == OWN_ORIGIN => KeySymbol::Origin { address: address.clone(), world: *world },
        _ => KeySymbol::Letter { letter: key.glyph.letter, turn: key.turn },
    }
}

/// The picture: cells across and down, a cell's width in px.
pub const ATLAS_ACROSS: usize = 8;
pub const ATLAS_DOWN: usize = 5;
pub const ATLAS_CELL: usize = 128;
/// How much of its cell the widest symbol takes.
pub const FILL: f64 = 0.94;

/// A symbol drawn in outline (as the font's are) made solid, in place: `ink` its cover, 0 to 255, `size` px square. Seen from outside, its line, what
/// the line holds (filled), the line round a hole, the hole (left empty). A shape with no hollow in it stays as it is.
pub fn solid(ink: &mut [u8], size: usize) {
    let all = size * size;
    // How many times one crosses from line to no line and back, from the outside in: a region at a time.
    let mut depth = vec![-1i32; all];
    let mut edge = vec![0usize];
    depth[0] = 0;
    let mut level = 0i32;
    while !edge.is_empty() {
        let mut next = Vec::new();
        let mut todo = std::mem::take(&mut edge);
        while let Some(i) = todo.pop() {
            let x = i % size;
            let beside = [if x > 0 { i.checked_sub(1) } else { None }, if x < size - 1 { Some(i + 1) } else { None }, i.checked_sub(size), Some(i + size)];
            for j in beside.into_iter().flatten() {
                if j >= all || depth[j] != -1 {
                    continue;
                }
                if (ink[j] >= 128) == (level % 2 == 1) {
                    depth[j] = level;
                    todo.push(j);
                } else {
                    next.push(j);
                }
            }
        }
        for j in next {
            if depth[j] == -1 {
                depth[j] = level + 1;
                edge.push(j);
            }
        }
        level += 1;
    }
    let held = |j: Option<usize>| j.is_some_and(|j| j < all && depth[j] % 4 == 2);
    for i in 0..all {
        // (The line's soft inner edge with it.)
        if depth[i] % 4 == 2 || (depth[i] % 2 == 1 && [i.checked_sub(1), Some(i + 1), i.checked_sub(size), Some(i + size)].into_iter().any(held)) {
            ink[i] = 255;
        }
    }
}

/// Where the ink is in a picture `size` px square (four numbers a pixel, its cover the last): its middle, its width and height.
pub fn ink_box(data: &[u8], size: usize) -> [f64; 4] {
    let (mut x0, mut x1, mut y0, mut y1) = (size, 0, size, 0);
    for i in 0..size * size {
        if data[4 * i + 3] < 64 {
            continue;
        }
        let (x, y) = (i % size, i / size);
        x0 = x0.min(x);
        x1 = x1.max(x + 1);
        y0 = y0.min(y);
        y1 = y1.max(y + 1);
    }
    if x1 > x0 { [(x0 + x1) as f64 / 2.0, (y0 + y1) as f64 / 2.0, (x1 - x0) as f64, (y1 - y0) as f64] } else { [size as f64 / 2.0, size as f64 / 2.0, 0.0, 0.0] }
}
