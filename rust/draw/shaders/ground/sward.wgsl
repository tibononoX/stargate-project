//! uses: bound, made/blocks, ground/painting

// Grass lying down (rust-plan/20, part 9, "The grass again"): flat blades over one another, layer by layer, each in the shade of those over it, and what is seen
// between them, soil and dead needles. Its tone says two things (ground/sward_tones `sward_` reads them): which of three a place is, by the band it is in, and how
// light, by where in its band. Soil's is 0.27 to 0.34; the grass's 0.16 wide from its sheet's own `g`; straw's 0.72 to 0.80; the sheet's mean near 0.42, or
// they are read one for another: a thinner sward has its grass's band higher.

// How a layer's blades lie: one cell in so many has some, out of one root, so many each side of the middle one (0: one alone), so far apart half way up; so long at
// most (in cells); half so wide; so bent; so combed one way, by which swell; how far beside them their shade falls. Widths are of the square's side.
struct Lying_ {
  share: f32,
  many: f32,
  gap: f32,
  long_: f32,
  wide: f32,
  bend: f32,
  comb: f32,
  field: i32,
  shade: f32,
}
// The blade on top there: how much of the point it covers, 0 to 1; how high it lies; its own number and another; its tuft's; where along it, from its root to
// its point; how far across it, -1 to 1; how much this layer shades what lies under it there.
struct Blade_ {
  cov: f32,
  h: f32,
  id: f32,
  other: f32,
  tuft: f32,
  along: f32,
  out_: f32,
  foot: f32,
}
// (Long, flat and drawn out to a point, a few side by side out of one root and spreading: short ones of one width, blunt, rounded by their shade, each lying
// its own way, were seen as beans.)
fn blades_(uv: vec2f, n: i32, salt: i32, o: Lying_) -> Blade_ {
  let cells: f32 = f32(n);
  let p: vec2f = uv * cells;
  let at: vec2i = vec2i(floor(p));
  // (An edge as soft as a point of the picture is wide: cut sharp, a blade had steps.)
  let soft: f32 = 1.1 * cells / 512.0;
  var best: Blade_ = Blade_(0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0);
  var foot: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let a: vec4f = dice_(cell, n, salt);
    if (a.w > o.share) {
      continue;
    }
    let b: vec4f = dice_(cell, n, salt + 5);
    let l: f32 = o.long_ * (0.62 + 0.38 * b.w);
    let r: vec2f = p - vec2f(cell) - a.xy;
    if (dot(r, r) > 0.36 * l * l) {
      continue;
    }
    // (Combed: those of a hand's width lie one way more or less, root first or tip first.)
    var way: f32 = TAU_ * b.x;
    if (o.comb > 0.0) {
      let mid: vec2f = (vec2f(cell) + 0.5) / cells;
      way = mix(way, 7.0 * swell_(mid, 3, o.field) + 2.2 * (b.x - 0.5) + select(0.0, 3.14159, b.y > 0.5), o.comb);
    }
    let s: f32 = (cos(way) * r.x + sin(way) * r.y) / l + 0.5;
    if (s <= 0.0 || s >= 1.0) {
      continue;
    }
    // (Which of its blades is near there: they part from their root on, so the place across is read by how far apart they are there.)
    let q: f32 = cos(way) * r.y - sin(way) * r.x - o.bend * l * (b.y - 0.5) * (4.0 * (s - 0.5) * (s - 0.5) - 0.4);
    let gap: f32 = o.gap * cells * (0.3 + 1.4 * s);
    let i: f32 = clamp(floor(q / gap + 0.5), -o.many, o.many);
    let own: vec2f = fract(b.zw * vec2f(37.1, 91.7) + i * vec2f(0.618034, 0.754878));
    let third: f32 = fract(own.x * 17.3 + own.y * 5.1);
    let reach: f32 = (o.many + 0.5) * gap;
    foot = max(foot, (1.0 - smoothstep(reach - 0.3 * gap, reach + o.shade * cells, abs(q))) * smoothstep(0.0, 0.1, s) * smoothstep(0.0, 0.35, 1.0 - s));
    let several: bool = o.many > 0.5;
    if (several && third < 0.1) {
      continue;
    }
    let z: f32 = (s - 0.12 * own.y) / (0.88 - select(0.12, 0.4, several) * own.x);
    if (z <= 0.0 || z >= 1.0) {
      continue;
    }
    let e: f32 = q - gap * (i + select(0.0, 0.3, several) * (own.y - 0.5) + 0.34 * (third - 0.5) * z * z);
    let w: f32 = o.wide * cells * (0.55 + 0.45 * third) * min(1.0, 0.45 + 2.2 * z) * (1.0 - pow(z, 1.9));
    let cov: f32 = clamp(0.5 - (abs(e) - w) / soft, 0.0, 1.0) * min(1.0, 2.0 * w / soft);
    let h: f32 = a.z + 0.15 * own.x;
    if (cov > 0.0 && h * (0.2 + 0.8 * cov) > best.h * (0.2 + 0.8 * best.cov)) {
      best = Blade_(cov, h, own.x, own.y, a.z, z, clamp(e / max(w, 0.5 * soft), -1.0, 1.0), 0.0);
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
// A blade's tone: its own green, one half of it lighter along its fold, its root darker than its point; one in eighteen straw, one in sixteen brown, a few with
// a dry tip. `up`: 0 for the lowest layer, 1 for the top one.
fn bladed_(b: Blade_, up: f32, g: f32) -> f32 {
  let own: f32 = 0.2 * b.tuft + 0.8 * b.id;
  let x: f32 = select(0.1, -0.1, b.out_ < 0.0) + 0.55 * (b.along - 0.55) + 0.4 * (up - 0.5);
  if (b.other < 0.06) { return asSoil_(0.7 + x); }
  if (b.other > 0.945) { return asStraw_(0.35 + 0.5 * own + x); }
  let tip: f32 = select(0.0, smoothstep(0.7, 0.95, b.along), fract(b.id * 13.7) > 0.75);
  return mix(asGrass_(0.08 + 0.8 * own + x, g), asStraw_(0.3 + x), tip);
}
// A layer laid on what is there, its tone and its height: flat, a hair's step over the last one, or its edges are lit as a tube's.
fn laidDown_(under: vec2f, b: Blade_, tone: f32, high: f32, dark: f32, g: f32) -> vec2f {
  return vec2f(mix(shadeIn_(under.x, 1.0 - dark * b.foot, g), tone, b.cov), mix(under.y, high + 0.015 * b.h, b.cov));
}
// What lies under the grass, its tone and its height: soil in crumbs, dead needles every way over it, seven of one root, light and dark, one in twenty pale.
fn thatch_(uv: vec2f, salt: i32, low: f32, g: f32) -> vec2f {
  let crumb: f32 = swells_(uv, 30, salt, 5);
  var at: vec2f = vec2f(asSoil_(0.35 + 0.3 * low + 1.1 * crumb), 0.12 + 0.12 * low + 0.05 * crumb);
  for (var k: i32 = 0; k < 5; k++) {
    let b: Blade_ = blades_(uv, 13 + (k * 3) % 5, salt + 20 + 10 * k, Lying_(1.0, 3.0, 0.0088, 1.8, 0.0023, 0.25, 0.0, 1, 0.001));
    at = laidDown_(at, b, select(asSoil_(1.15 * b.id - 0.05 + 0.25 * (b.along - 0.5)), 0.72, b.id > 0.95), 0.16 + 0.12 * low + 0.012 * f32(k), 0.3, g);
  }
  return at;
}
// Its second face, broad: its heights alone, or a blade would be read as soil in a dark patch; its patches are the scale's.
fn swardBroad_(uv: vec2f, salt: i32) -> vec2f {
  let low: f32 = swells_(uv, 4, salt, 3);
  let mid: f32 = swells_(bent_(uv, 0.02, 7, salt + 4), 13, salt + 6, 4);
  return vec2f(0.5 + 0.02 * mid, clamp(0.5 + 0.36 * low + 0.2 * mid, 0.0, 1.0));
}
