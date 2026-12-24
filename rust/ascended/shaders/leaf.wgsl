//! uses: bound, textures/painting

// Fallen leaves (rust-plan/20, part 12): the shape of one, for the sheets they are laid from and for the litter they make when they lie thick.
struct Leaf_ {
  // How far inside its outline a place is, of its square's half (under 0: outside it).
  in_: f32,
  // How much of its rib or of a vein is there; how far from its rib to its edge one is, 0 to 1; which side of it.
  vein: f32,
  out_: f32,
  side: f32,
  // Where along it, 0 at its stem to 1 at its tip.
  along: f32,
}
// A blade from `from_` along `way`, so long and so wide, widest where `p` and `q` put it (rounder ends as they are less than 1): how far inside it, how far out
// from its middle line, where along it. `lobes`: so many a side, so deep.
fn blade_(at: vec2f, from_: vec2f, way: f32, long_: f32, wide: f32, p: f32, q: f32, lobes: vec2f) -> vec3f {
  let r: vec2f = at - from_;
  let s: f32 = dot(r, vec2f(sin(way), cos(way))) / long_;
  let x: f32 = dot(r, vec2f(cos(way), -sin(way)));
  let t: f32 = clamp(s, 0.0, 1.0);
  let m: f32 = p / (p + q);
  let shape: f32 = pow(max(t, 1e-4) / m, p) * pow(max(1.0 - t, 1e-4) / (1.0 - m), q);
  // (A lobe on one side stands by a gap on the other.)
  let lobe: f32 = 1.0 - lobes.y * (0.5 + 0.5 * cos(TAU_ * (lobes.x * t + select(0.0, 0.35, x < 0.0))));
  let w: f32 = wide * shape * lobe;
  let past: f32 = long_ * max(-s, s - 1.0);
  return vec3f(select(0.85 * (w - abs(x)), -length(vec2f(past, max(0.0, abs(x) - w))), past > 0.0), x / max(w, 1e-3), t);
}
// One of six kinds: oval, long and lobed, pointed, five-fingered, round, narrow; `at` a place of its square, -1 to 1 each way, its stem down; `b` its own numbers.
fn leaf_(at_in: vec2f, kind: i32, b: vec4f) -> Leaf_ {
  // (No two bend alike.)
  let bend: f32 = 0.5 * (b.x - 0.5);
  let at: vec2f = vec2f(at_in.x + bend * (at_in.y * at_in.y - 0.4) + 0.03 * sin(9.0 * at_in.y + TAU_ * b.y), at_in.y);
  let slim: f32 = 0.85 + 0.3 * b.z;
  var o: vec3f;
  switch (kind) {
    case 1: { o = blade_(at, vec2f(0.0, -0.72), 0.0, 1.55, 0.5 * slim, 0.85, 0.5, vec2f(3.6, 0.42)); }
    case 2: { o = blade_(at, vec2f(0.0, -0.66), 0.0, 1.5, 0.5 * slim, 0.4, 0.95, vec2f(13.0, 0.08)); }
    case 3: {
      o = blade_(at, vec2f(0.0, -0.4), 0.0, 1.25, 0.24 * slim, 0.7, 0.8, vec2f(2.4, 0.25));
      for (var k: i32 = 0; k < 4; k++) {
        let way: f32 = select(-1.0, 1.0, (k & 1) == 1) * select(0.95, 1.85, k > 1);
        let one: vec3f = blade_(at, vec2f(0.0, -0.4), way + 0.2 * (b.w - 0.5), select(1.08, 0.72, k > 1), select(0.22, 0.17, k > 1) * slim, 0.6, 0.8, vec2f(2.3, 0.25));
        if (one.x > o.x) { o = one; }
      }
    }
    case 4: { o = blade_(at, vec2f(0.0, -0.6), 0.0, 1.3, 0.56 * slim, 0.45, 0.5, vec2f(9.0, 0.05)); }
    case 5: { o = blade_(at, vec2f(0.0, -0.8), 0.0, 1.7, 0.17 * slim, 0.55, 0.8, vec2f(1.0, 0.0)); }
    default: { o = blade_(at, vec2f(0.0, -0.7), 0.0, 1.5, 0.42 * slim, 0.6, 0.65, vec2f(1.0, 0.0)); }
  }
  // (Its stem, below it.)
  let low: f32 = -0.6 - at.y;
  let stem: f32 = 0.03 - abs(at.x - 0.12 * bend * low) - max(0.0, max(at.y + 0.45, -0.95 - at.y));
  let across: f32 = abs(o.y);
  let veins: f32 = abs(fract(7.0 * (o.z - 0.28 * across) + select(0.0, 0.4, o.y < 0.0)) - 0.5);
  let rib: f32 = 1.0 - smoothstep(0.02, 0.05, abs(o.y) * 0.4);
  return Leaf_(max(o.x, stem), max(rib, 0.45 * (1.0 - smoothstep(0.04, 0.14, veins)) * smoothstep(0.03, 0.15, across)), min(across, 1.0), sign(o.y), o.z);
}
// How high a leaf's blade stands there, 0 to 1, by what its own numbers make of it: folded along its rib, its edges curled up, its tip up or down.
fn curled_(l: Leaf_, b: vec4f) -> f32 {
  let fold: f32 = mix(-0.25, 0.65, b.y);
  let curl: f32 = 0.6 * b.z * b.z;
  return clamp(0.4 + fold * (l.out_ - 0.4) + curl * (l.out_ * l.out_ * l.out_ - 0.2) + (b.w - 0.45) * 0.7 * (l.along - 0.5) + 0.16 * (b.x - 0.5) * l.side * l.out_ + 0.1 * l.vein, 0.05, 1.0);
}
// Leaves lying thick, over one another: the one on top there. How high it lies, 0 to 1 (0: none), its number, its vein, its curl; how near under another's edge.
struct Pile_ {
  h: f32,
  id: f32,
  vein: f32,
  curl: f32,
  under: f32,
}
// `n` cells a side, one to a cell of each of `layers` layers, a later one over an earlier; `share`: how many cells have one; `old`: how ragged they are.
fn piled_(uv: vec2f, n: i32, salt: i32, layers: i32, share: f32, old: f32) -> Pile_ {
  var best: Pile_ = Pile_(0.0, 0.0, 0.0, 0.0, 0.0);
  let rag: vec2f = (0.01 + 0.02 * old) * vec2f(swell_(uv, 60, salt + 7), swell_(uv, 60, salt + 8));
  for (var j: i32 = 0; j < layers; j++) {
    let p: vec2f = (uv + rag / f32(n) * 6.0) * f32(n) + vec2f(0.37, 0.71) * f32(j);
    let at: vec2i = vec2i(floor(p));
    for (var k: i32 = 0; k < 9; k++) {
      let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
      let a: vec4f = dice_(cell, n, salt + 20 * j);
      if (a.w > share) {
        continue;
      }
      let half_: f32 = 0.5 + 0.22 * a.z;
      let r: vec2f = p - vec2f(cell) - 0.2 - 0.6 * a.xy;
      if (dot(r, r) > 1.15 * half_ * half_) {
        continue;
      }
      let b: vec4f = dice_(cell, n, salt + 20 * j + 5);
      let way: f32 = TAU_ * b.w;
      let q: vec2f = vec2f(cos(way) * r.x + sin(way) * r.y, cos(way) * r.y - sin(way) * r.x) / half_;
      let l: Leaf_ = leaf_(q, shed_(i32(floor(2.99 * b.x))), vec4f(a.z, b.y, b.z, a.x));
      if (l.in_ <= 0.0) {
        // (Its shade on what lies lower.)
        best.under = max(best.under, smoothstep(-0.16, 0.0, l.in_));
        continue;
      }
      let up: f32 = curled_(l, vec4f(a.z, b.y, min(1.0, b.z + 0.3 * old), a.x));
      best = Pile_((f32(j) + 0.35 + 0.65 * up) / f32(layers), fract(a.w * 37.3 + b.x), l.vein, up, 0.0);
    }
  }
  return best;
}
// Which of the six a world's woods shed: three of them, by its seed.
fn shed_(k: i32) -> i32 {
  let first: i32 = i32(5.99 * dice_(vec2i(3, 7), 4096, 601).x);
  return (first + k * (1 + i32(1.99 * dice_(vec2i(5, 7), 4096, 602).x))) % 6;
}
