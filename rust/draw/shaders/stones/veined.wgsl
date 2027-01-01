//! uses: bound, made/blocks, ground/painting

// The inside of a leaf (docs/rust-plan/22-how-plants-look/13), painted once for all leaves of its build: its rib runs along the square's middle, its two edges are the
// square's two sides, so any piece of it, from wherever along it, is a leaf's. Two of a leaf's widths long. Where a place is from its rib to its edge, 0 to 1:
fn outward2_(v: f32) -> f32 { return 2.0 * abs(v - 0.5); }
// The side vein nearest: how far off it is, of the gap between two; which gap one is in, which side of the rib. `many` a square a side, leaning to the leaf's tip by
// `slant` and bent to it by `arch` (gaps), each a little out of its row.
struct Vein_ {
  off: f32,
  gap: i32,
  left: i32,
  many: i32,
}
fn veins_(uv: vec2f, many: i32, slant: f32, arch: f32, salt: i32) -> Vein_ {
  let out: f32 = outward2_(uv.y);
  let left: i32 = select(0, 1, uv.y < 0.5);
  let w: f32 = f32(many) * uv.x - slant * out - arch * out * out + 0.5 * f32(left) + 0.16 * swell_(uv, 5, salt);
  var v: Vein_ = Vein_(9.0, 0, left, many);
  for (var k: i32 = -1; k < 2; k++) {
    let i: i32 = i32(floor(w)) + k;
    let d: f32 = w - f32(i) - 0.5 - 0.34 * (dice_(vec2i(i, left), many, salt + 1).x - 0.5);
    if (abs(d) < v.off) {
      v.off = abs(d);
      v.gap = i + select(0, 1, d > 0.0);
    }
  }
  return v;
}
// The thin ones across from one to the next, as a ladder's rungs: how much of one is there.
fn rungs_(v: Vein_, uv: vec2f, many: f32, wide: f32, salt: i32) -> f32 {
  let r: f32 = many * outward2_(uv.y) + dice_(vec2i(v.gap, v.left), v.many, salt).x + 0.28 * swell_(uv, 16, salt + 1) + 0.9 * (v.off - 0.25);
  let j: f32 = floor(r);
  let b: vec4f = dice_(vec2i(((v.gap % v.many) + v.many) % v.many + 17 * i32(j), v.left + 2 * i32(j)), 4096, salt + 2);
  return lined_(abs(r - j - 0.5 - 0.5 * (b.x - 0.5)), wide) * select(0.0, 0.55 + 0.45 * b.z, b.y < 0.86);
}
// 1 on a line that far off, `wide` to its side, soft from a third of it on.
fn lined_(off: f32, wide: f32) -> f32 { return 1.0 - smoothstep(0.35 * wide, wide, off); }
// Cells as wide as they are long on the leaf, whose square is laid twice as long as it is wide.
fn even_(uv: vec2f) -> vec2f { return vec2f(2.0 * uv.x, uv.y); }
// A cell's own round back, 1 over its middle.
fn back_(p: Plate_, wide: f32) -> f32 { return 1.0 - smoothstep(0.0, wide, length(p.in_)); }
