//! uses: bound, tiles

// Clear ice's cracks as they were found for a pixel's tile (pass/sort.wgsl `iceFound_`), after every tile's volcanoes: how many, or FOUND_OWN_ where its pixels are to look for their
// own; the middle cell of each of three sizes; then two in each number: a crack's size, which of its forks, its cell from that middle one.
const FOUND_: u32 = 32u;
const FOUND_OWN_: u32 = 255u;
fn foundFrom_(at: vec2f) -> u32 { return arrayLength(&burning) / (FOUND_ + 1u) + FOUND_ * ((u32(at.y) / 8u) * across() + u32(at.x) / 8u); }
fn foundMiddle_(from_: u32, which: u32) -> vec2i { return bitcast<vec2i>(vec2u(burning[from_ + 1u + 2u * which], burning[from_ + 2u + 2u * which])); }
fn foundOne_(from_: u32, n: u32) -> u32 { return (burning[from_ + 7u + n / 2u] >> (16u * (n & 1u))) & 0xffffu; }
