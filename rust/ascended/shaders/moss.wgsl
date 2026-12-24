//! uses: bound, made/blocks, textures/painting

// Moss on a stone (docs/plant-maker-plan/23-rocks-painted-better.md, T3), laid shoot by shoot as the new grass is (textures/sward): feathery shoots over one
// another, each in the shade of those over it; creeping one way, or spreading down the sides of tufts. Widths are of the square's side, whose picture has 512 points.

// Tufts: soft lumps of some 5 and 2.5 cm, how high there, about 0.
fn tufts_(uv: vec2f) -> f32 { return swell_(uv, 11, 1501) + 0.55 * swell_(uv, 23, 1503); }

// The shoot on top there: how much of the point it covers; how high it lies; its own number; where along it, from its root to its tip; how far across it, -1 to
// 1; how much in the middle of one of its side leaves, 0 between two; how much this layer shades what lies under it.
struct Sprig_ {
  cov: f32,
  h: f32,
  id: f32,
  along: f32,
  out_: f32,
  leaf: f32,
  foot: f32,
}
// `n` cells a side with a shoot each, so long at most (in cells, under 2), half so wide, its side leaves so far apart, leaning to its tip; `tuft`: spreading down
// a tuft's sides, not creeping.
fn sprigs_(uv: vec2f, n: i32, salt: i32, tuft: bool, long_: f32, wide: f32, gap: f32) -> Sprig_ {
  let cells: f32 = f32(n);
  let p: vec2f = uv * cells;
  let at: vec2i = vec2i(floor(p));
  let soft: f32 = 1.1 * cells / 512.0;
  var best: Sprig_ = Sprig_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  var foot: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    let b: vec4f = dice_(cell, n, salt + 5);
    let l: f32 = long_ * (0.6 + 0.4 * b.w);
    let r: vec2f = p - vec2f(cell) - a.xy;
    if (dot(r, r) > 0.36 * l * l) {
      continue;
    }
    // (Those of a few centimetres creep one way more or less.)
    let mid: vec2f = (vec2f(cell) + 0.5) / cells;
    var way: f32 = 2.6 * (b.x - 0.5);
    if (tuft) {
      let here: f32 = tufts_(mid);
      way += atan2(here - tufts_(mid + vec2f(0.0, 0.006)), here - tufts_(mid + vec2f(0.006, 0.0)));
    } else {
      way += 7.0 * swell_(mid, 4, 1410);
    }
    let s: f32 = (cos(way) * r.x + sin(way) * r.y) / l + 0.5;
    if (s <= 0.0 || s >= 1.0) {
      continue;
    }
    let q: f32 = cos(way) * r.y - sin(way) * r.x - 0.5 * l * (b.y - 0.5) * (4.0 * (s - 0.5) * (s - 0.5) - 0.4);
    let w: f32 = wide * cells * (0.7 + 0.3 * b.z) * 1.35 * smoothstep(0.0, 0.3, s) * pow(1.0 - s, 0.6);
    let x: f32 = (s * l - 0.8 * abs(q)) / (gap * cells) + b.z * 7.0 + select(0.0, 0.5, q < 0.0);
    let leaf: f32 = 1.0 - 2.0 * abs(fract(x) - 0.5);
    let cov: f32 = clamp(0.5 - (abs(q) - w * (0.5 + 0.5 * leaf)) / soft, 0.0, 1.0) * min(1.0, 2.0 * w / soft);
    foot = max(foot, 1.0 - smoothstep(0.7 * w, w + 0.004 * cells, abs(q)));
    let h: f32 = a.z;
    if (cov > 0.0 && (0.1 + h) * (0.2 + 0.8 * cov) > (0.1 + best.h) * (0.2 + 0.8 * best.cov)) {
      best = Sprig_(cov, h, fract(a.z * 91.7 + b.w), s, clamp(q / max(w, 0.5 * soft), -1.0, 1.0), leaf, 0.0);
    }
  }
  best.foot = foot;
  return best;
}
