//! uses: bound, made/blocks, textures/painting

// Grass lying down (rust-plan/20, part 9, "The grass again"): flat blades over one another, layer by layer, each in the shade of those over it, and what is seen
// between them, soil and dead needles. Its tone says two things (textures/scale `sward_` reads them): which of three a place is, by the band it is in, and how
// light, by where in its band. Soil's is 0.27 to 0.34; the grass's 0.16 wide from its sheet's own `g`; straw's 0.72 to 0.80; the sheet's mean near 0.42, or
// they are read one for another: a thinner sward has its grass's band higher.

// How a layer's blades lie: one cell in so many has one, so long at most and half so wide (in cells), the thinnest so much of that, so bent, so combed one way,
// so pointed (2: one width for half its length; 9: a needle); how far beside it its shade falls (of the square's side).
struct Lying_ {
  share: f32,
  long_: f32,
  wide: f32,
  thin: f32,
  bend: f32,
  comb: f32,
  point_: f32,
  shade: f32,
}
// The blade on top there: how much of the point it covers, 0 to 1; how high it lies; its own number; where along it, from its root to its tip; how far across it,
// -1 to 1; how much this layer shades what lies under it there.
struct Blade_ {
  cov: f32,
  h: f32,
  id: f32,
  along: f32,
  out_: f32,
  foot: f32,
}
fn blades_(uv: vec2f, n: i32, salt: i32, o: Lying_) -> Blade_ {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  // (An edge as soft as a point of the picture is wide: cut sharp, a blade had steps.)
  let soft: f32 = 0.9 * f32(n) / 512.0;
  var best: Blade_ = Blade_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  var foot: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.w > o.share) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 5);
    let l: f32 = o.long_ * (0.5 + 0.5 * b.w);
    let r: vec2f = p - vec2f(cell) - a.xy;
    if (dot(r, r) > 0.34 * l * l) {
      continue;
    }
    // (Combed: those of a hand's width lie one way more or less, root first or tip first.)
    var way: f32 = TAU_ * b.x;
    if (o.comb > 0.0) {
      let mid: vec2f = (vec2f(cell) + 0.5) / f32(n);
      way = mix(way, 7.0 * swell_(mid, 3, 1399) + 2.4 * (b.x - 0.5) + select(0.0, 3.14159, b.y > 0.5), o.comb);
    }
    let s: f32 = (cos(way) * r.x + sin(way) * r.y) / l + 0.5;
    if (s <= -0.02 || s >= 1.02) {
      continue;
    }
    let q: f32 = cos(way) * r.y - sin(way) * r.x - o.bend * l * (b.y - 0.5) * (4.0 * (s - 0.5) * (s - 0.5) - 0.4);
    let w: f32 = o.wide * mix(o.thin, 1.0, b.z * b.z) * smoothstep(-0.03, 0.1, s) * pow(clamp(o.point_ * (1.0 - s), 0.0, 1.0), 0.75);
    let off: f32 = abs(q) - w;
    foot = max(foot, (1.0 - smoothstep(-soft, o.shade * f32(n), off)) * smoothstep(0.0, 0.08, s) * smoothstep(0.0, 0.12, 1.0 - s));
    let cov: f32 = clamp(0.5 - off / soft, 0.0, 1.0) * min(1.0, 2.0 * w / soft);
    let h: f32 = (0.3 + 0.7 * a.z) * (0.6 + 0.4 * sin(3.14159 * clamp(s, 0.0, 1.0)));
    if (cov > 0.0 && h * (0.2 + 0.8 * cov) > best.h * (0.2 + 0.8 * best.cov)) {
      best = Blade_(cov, h, fract(a.z * 91.7 + b.w), s, clamp(q / max(w, 0.5 * soft), -1.0, 1.0), 0.0);
    }
  }
  best.foot = foot;
  return best;
}
// A tone in each band, so light in it; and one of any band so much darker, never out of it.
fn asSoil_(x: f32) -> f32 { return 0.27 + 0.07 * clamp(x, 0.0, 1.0); }
fn asGrass_(x: f32, g: f32) -> f32 { return g + 0.16 * clamp(x, 0.0, 1.0); }
fn asStraw_(x: f32) -> f32 { return 0.72 + 0.08 * clamp(x, 0.0, 1.0); }
fn shadeIn_(t: f32, by: f32, g: f32) -> f32 {
  let low: f32 = select(select(0.72, g, t < 0.68), 0.27, t < 0.5 * (0.34 + g));
  return min(t, low + (t - low) * by);
}
// A blade's tone: its own green, one half of it darker along its crease, its edges and its root darker; one in eleven straw, one in twelve brown, a few with a
// dry tip. `up`: 0 for the lowest layer, 1 for the top one.
fn bladed_(b: Blade_, up: f32, g: f32) -> f32 {
  let own: f32 = fract(b.id * 5.3);
  let x: f32 = select(0.09, -0.12, b.out_ < 0.0) - 0.14 * smoothstep(0.6, 1.0, abs(b.out_)) + 0.18 * (b.along - 0.5) + 0.3 * (up - 0.5);
  if (b.id < 0.08) { return asSoil_(0.7 + x); }
  if (b.id > 0.91) { return asStraw_(0.35 + 0.5 * own + x); }
  let tip: f32 = select(0.0, smoothstep(0.74, 0.92, b.along), fract(b.id * 13.7) > 0.75);
  return mix(asGrass_(0.1 + 0.85 * own + x, g), asStraw_(0.3 + x), tip);
}
// A layer laid on what is there, its tone and its height: those of a place `low` its ground's swells.
fn laidDown_(under: vec2f, b: Blade_, tone: f32, high: f32, dark: f32, g: f32) -> vec2f {
  return vec2f(mix(shadeIn_(under.x, 1.0 - dark * b.foot, g), tone, b.cov), mix(under.y, high + 0.04 * (1.0 - b.out_ * b.out_), b.cov));
}
// What lies under the grass, its tone and its height: soil in crumbs, dead needles every way over it, one in twenty pale.
fn thatch_(uv: vec2f, salt: i32, low: f32) -> vec2f {
  let crumb: f32 = swells_(uv, 30, salt, 5);
  let lump: f32 = smoothstep(0.02, 0.2, swells_(uv, 16, salt + 7, 3));
  var at: vec2f = vec2f(asSoil_(0.35 + 0.3 * low + 0.9 * crumb + 0.3 * lump), 0.1 + 0.1 * low + 0.07 * crumb + 0.05 * lump);
  for (var k: i32 = 0; k < 5; k++) {
    let n: i32 = 17 + (k * 6 + 2) % 9;
    var b: Blade_ = blades_(uv, n, salt + 20 + 10 * k, Lying_(1.0, 1.9, 0.0021 * f32(n), 0.6, 0.16, 0.0, 9.0, 0.0035));
    b.cov *= 0.95;
    at = laidDown_(at, b, select(asSoil_(0.3 + 0.85 * b.id), 0.72, b.id > 0.95), 0.12 + 0.1 * low + 0.03 * f32(k), 0.5, 0.42);
  }
  return at;
}
// Its second face, broad: its heights alone, or a blade would be read as soil in a dark patch; its patches are the scale's.
fn swardBroad_(uv: vec2f, salt: i32) -> vec2f {
  let low: f32 = swells_(uv, 4, salt, 3);
  let mid: f32 = swells_(bent_(uv, 0.02, 7, salt + 4), 13, salt + 6, 4);
  return vec2f(0.5 + 0.02 * mid, clamp(0.5 + 0.36 * low + 0.2 * mid, 0.0, 1.0));
}
