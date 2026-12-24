//! uses: bound, made/blocks, textures/painting

// Grass lying down (rust-plan/20, part 9, "The grass again"): flat blades over one another, and what is seen between them, soil and dead needles. Its tone says
// which of three colours a place has (textures/scale `sward_`): low its soil's, in the middle its grass's, high its straw's.

// The blade on top there: how high it lies, 0 to 1 (0: none); its own number; where along it, from its root to its tip; how far across it, -1 to 1.
struct Blade_ {
  h: f32,
  id: f32,
  along: f32,
  out_: f32,
}
// `n` cells a side, one in so many with a blade, its middle anywhere in it; so long at most and half so wide (in cells), so bent, so combed one way.
fn blades_(uv: vec2f, n: i32, salt: i32, share: f32, long_: f32, wide: f32, bend: f32, comb: f32) -> Blade_ {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var best: Blade_ = Blade_(0.0, 0.0, 0.0, 0.0);
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.w > share) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 5);
    let l: f32 = long_ * (0.55 + 0.45 * b.w);
    let r: vec2f = p - vec2f(cell) - a.xy;
    if (dot(r, r) > 0.3 * l * l) {
      continue;
    }
    // (Combed: those of a hand's width lie one way more or less, root first or tip first.)
    let mid: vec2f = (vec2f(cell) + 0.5) / f32(n);
    let way: f32 = mix(TAU_ * b.x, 7.0 * swell_(mid, 3, salt - salt % 100 + 99) + 2.2 * (b.x - 0.5) + select(0.0, 3.14159, b.y > 0.5), comb);
    let s: f32 = (cos(way) * r.x + sin(way) * r.y) / l + 0.5;
    if (s <= 0.0 || s >= 1.0) {
      continue;
    }
    let q: f32 = cos(way) * r.y - sin(way) * r.x - bend * l * (b.y - 0.5) * (4.0 * (s - 0.5) * (s - 0.5) - 0.4);
    // (One width for half its length, then to a point.)
    let w: f32 = wide * (0.65 + 0.7 * b.z) * smoothstep(-0.03, 0.1, s) * pow(min(1.0, 2.1 * (1.0 - s)), 0.75);
    if (abs(q) >= w) {
      continue;
    }
    let h: f32 = (0.2 + 0.8 * a.z) * (0.7 + 0.3 * sin(3.14159 * s));
    if (h > best.h) {
      best = Blade_(h, fract(a.z * 91.7 + b.w), s, q / w);
    }
  }
  return best;
}
// Its tone: its own shade, one half of it darker than the other along its crease, its edges and what lies under others in the shade; one in twelve straw, one
// in four with a dry tip.
fn bladed_(b: Blade_, top: f32) -> f32 {
  let dry: bool = b.id > 0.92;
  let own: f32 = select(0.45 + 0.21 * b.id / 0.92, 0.8 + 0.1 * fract(b.id * 77.0), dry);
  let tip: f32 = select(0.0, smoothstep(0.7, 0.95, b.along), fract(b.id * 13.7) > 0.75);
  let t: f32 = mix(own, 0.82, tip) + select(0.025, -0.04, b.out_ < 0.0) - 0.05 * smoothstep(0.55, 1.0, abs(b.out_)) + 0.04 * (b.along - 0.5);
  return t * mix(0.66, 1.0, smoothstep(0.1, 0.8, top));
}
// What lies under the grass, its tone and its height: soil in crumbs, dead needles every way over it, some lighter than it; `low` the ground's own swells.
fn thatch_(uv: vec2f, salt: i32, low: f32) -> vec2f {
  let fine: f32 = swells_(uv, 44, salt, 4);
  let a: Strand_ = strands_(uv, 40, salt + 10, Strands_(1.0, 2.6, 0.055, 0.2, 0.0, 0.0));
  let b: Strand_ = strands_(uv, 45, salt + 20, Strands_(1.0, 2.6, 0.055, 0.2, 0.0, 0.0));
  var l: Strand_ = a;
  if (b.h > a.h) { l = b; }
  if (l.h <= 0.0) {
    return vec2f(0.2 + 0.05 * low + 0.09 * fine, 0.12 + 0.1 * low + 0.06 * fine);
  }
  return vec2f(0.18 + 0.14 * l.id + 0.05 * l.h - 0.03 * abs(l.out_), 0.16 + 0.1 * low + 0.1 * l.h);
}
