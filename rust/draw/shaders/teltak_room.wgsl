//! uses: metal, noised, teltak

// The Tel'tak's inside (forms::teltak, docs/TELTAK_PLAN.md): what is cut on its gold walls, seen into; its floor; the light of its lamps, and its rooms as a polished face gives them
// back. All in metres of the ship's own frame.

// The writing on the gold inside: hieroglyphs in upright columns, a raised rule between two (forms::teltak::writing, the picture's second byte: how far in from the nearest edge of a
// sign or a rule a place is, half of it on that edge; sixteen columns 12 cm wide of fourteen signs), each column one of the picture's, begun at a sign of its own; how high it stands
// there, 0 to 1, its edges round.
fn script_(l: vec2f, px: f32) -> f32 {
  let own: vec2f = inlayHash_(vec2f(floor(l.x / 0.12), 3.0));
  let at: vec2f = vec2f((floor(16.0 * own.x) + fract(l.x / 0.12)) / 16.0, fract(l.y / 1.64625 + floor(14.0 * own.y) / 14.0));
  // (Its edge as wide as a pixel, but half a millimetre: a chisel's.)
  let soft: f32 = 0.05 + 45.0 * px;
  let high: f32 = smoothstep(0.55 - soft, 0.55 + soft, look_u_glyphs(at, log2(max(px * 1066.67, 1.0))).y);
  // (Too fine to tell apart from far: its mean.)
  return mix(0.42, high, smoothstep(0.05, 0.018, px));
}
// A border of tall pointed leaves side by side (the owner's still from behind, 2026-12-28): flat gold, a fine groove round each, a round-headed tongue standing in its foot, an upright groove between two
// heads; a groove along its top and its foot. `l.x` in leaves, `size`: how wide one is, how high the border.
fn borderLeaves_(l: vec2f, size: vec2f, px: f32) -> f32 {
  let w: f32 = size.x;
  let x: f32 = abs(fract(l.x) - 0.5) * w;
  let s: f32 = 0.0006 + 0.6 * px;
  let half_: f32 = 0.47 * w;
  let foot: f32 = 0.075 * size.y;
  let tip: f32 = 0.90 * size.y - foot;
  let y: f32 = l.y - foot;
  let u: f32 = x / half_;
  // (How far within a leaf, m: its side a parabola's.)
  let in_: f32 = (tip * (1.0 - u * u) - y) / length(vec2f(1.0, 2.0 * tip * u / half_));
  let fine: f32 = 0.030 * w;
  var cut_: f32 = smoothstep(fine + s, fine - s, abs(in_ - fine));
  // (Its tongue, a moat round it.)
  let wide: f32 = 0.25 * w;
  let high: f32 = 0.17 * size.y;
  let tongue: f32 = select(length(vec2f(x, 1.15 * (y - high))) - wide, x - wide, y < high);
  cut_ = max(cut_, smoothstep(0.045 * w + s, 0.045 * w - s, abs(tongue - 0.045 * w)) * step(0.0, y));
  // (Between two heads.)
  let gap: f32 = 0.5 * w - x;
  cut_ = max(cut_, smoothstep(fine + s, fine - s, abs(gap - 0.07 * w)) * smoothstep(0.0, -2.0 * s, in_) * step(0.0, y));
  let rail: f32 = min(abs(l.y - foot), abs(l.y - 0.945 * size.y));
  cut_ = max(cut_, smoothstep(0.012 * size.y + s, 0.012 * size.y - s, rail));
  // (The leaf stands a little under its tongue and the ground between two.)
  let body: f32 = 1.0 - 0.22 * smoothstep(2.0 * fine - s, 2.0 * fine + s, in_) * smoothstep(0.0, s, tongue - 0.09 * w) * step(0.0, y);
  return mix(0.80, body * (1.0 - cut_), smoothstep(0.30 * w, 0.10 * w, px));
}
// The paint of its cockpit's walls (the same still): smoke on the dark, blue greys and olive browns, soft and broad, three times as long along the ship as they are high, for one looks along them;
// broken up finer and finer, down to what a brush leaves (`p`: the same place, not so drawn out)
fn smoky_(a: vec3f, p: vec3f, px: f32) -> vec3f {
  let brush: f32 = mix(0.5, metalNoise_(p * 71.0 + 13.0).w, smoothstep(0.007, 0.003, px));
  let cloud: f32 = 0.42 * metalNoise_(a * 1.3 + 12.0).w + 0.27 * metalNoise_(a * 3.1 + 7.0).w + 0.15 * metalNoise_(a * 9.1 + 3.0).w + 0.10 * metalNoise_(p * 24.0 + 21.0).w + 0.06 * brush;
  let hue: f32 = smoothstep(0.36, 0.64, 0.7 * metalNoise_(a * 1.1 + 31.0).w + 0.3 * metalNoise_(a * 3.3 + 17.0).w);
  return mix(0.40, 2.0, smoothstep(0.36, 0.64, cloud)) * mix(vec3f(0.84, 0.98, 1.16), vec3f(1.20, 1.02, 0.74), hue);
}
// The pale lines let into them, long bows that cross, two on each wall, two on each half of the ceiling: how far up a wall, or out along the ceiling, so far along the ship from its middle, m.
const LINED_: array<vec3f, 4> = array<vec3f, 4>(vec3f(3.90, -0.452, -0.068), vec3f(3.74, 0.252, -0.050), vec3f(0.85, -0.571, -0.180), vec3f(0.36, 0.150, 0.060));
fn lined_(p: vec3f, n: vec3f, px: f32) -> f32 {
  let over: bool = n.y < -0.68;
  // (Over the border of leaves alone.)
  if (p.z < 5.72 || p.y < 3.31 - 0.09 * (p.z - 5.77) || abs(p.x) < 0.02) {
    return 0.0;
  }
  let z: f32 = p.z - 6.85;
  let to: f32 = select(p.y, abs(p.x), over);
  var all: f32 = 0.0;
  for (var k: i32 = 0; k < 2; k++) {
    let c: vec3f = LINED_[k + select(0, 2, over)];
    let lean: f32 = c.y + 2.0 * c.z * z;
    let d: f32 = abs(to - (c.x + (c.y + c.z * z) * z)) / sqrt(1.0 + lean * lean);
    all = max(all, smoothstep(0.0031 + 0.6 * px, 0.0031 - 0.6 * px, d) * min(1.0, 0.0062 / px));
  }
  return all;
}
// The face of the console under its windshield: works of a machine, one side the other's mirror, as the show's is laid out (the owner's recording of 2026-12-28; its parts drawn anew): two
// jointed spines down its middle between level plates, louvres under those; then a strip of small bevelled plates, a toothed post, a tall bay with a pointed head over two plates, a post and a
// strip again, a block that stands out over a wedge; under the bay a wide trough. All told in how high the face is: across from its middle, down from its top.
// A plate about a middle, so wide and so high each way, its edges cut slanting so far in; `cut_`: how much of its corners is off.
fn plate_(q: vec2f, half_: vec2f, slant: f32, cut_: f32, e: f32) -> f32 {
  let d: vec2f = half_ - abs(q);
  return clamp((min(min(d.x, d.y), (d.x + d.y - cut_) * 0.707) + e) / (slant + 2.0 * e), 0.0, 1.0);
}
// Ribs across a way along it, so far apart: round ones.
fn ribs_(at: f32, pitch: f32, e: f32) -> f32 {
  let t: f32 = 2.0 * abs(fract(at / pitch) - 0.5);
  return mix(0.55, sqrt(max(1.0 - t * t, 0.0)), smoothstep(0.40 * pitch, 0.12 * pitch, e));
}
// A post with teeth up its middle.
fn post_(x: f32, y: f32, wide: f32, e: f32) -> f32 {
  let rail: f32 = plate_(vec2f(x, 0.0), vec2f(wide, 1.0), 0.006, 0.0, e);
  let slot: f32 = plate_(vec2f(x, 0.0), vec2f(0.45 * wide, 1.0), 0.004, 0.0, e);
  return mix(0.62 * rail, 0.20 + 0.36 * ribs_(y, 0.026, e), slot);
}
// A strip of small plates between two posts: a slanted brace at its head, two plates under it.
fn strip_(x: f32, y: f32, e: f32) -> f32 {
  let brace: f32 = plate_(vec2f(x + 0.55 * (y - 0.10), 0.0), vec2f(0.020, 1.0), 0.010, 0.0, e) * step(y, 0.185);
  let one: f32 = plate_(vec2f(x, y - 0.315), vec2f(0.040, 0.105), 0.022, 0.030, e);
  let two: f32 = plate_(vec2f(x, y - 0.560), vec2f(0.040, 0.105), 0.022, 0.030, e);
  return 0.10 + 0.45 * brace + 0.85 * max(one, two);
}
// The bay: a raised frame with a pointed head, a plate as pointed in it, one more under that.
fn bay_(x: f32, y: f32, e: f32) -> f32 {
  let a: f32 = abs(x);
  let head: f32 = (y - 0.075 - 0.62 * a) * 0.85;
  let frame: f32 = clamp((min(0.148 - a, head) + e) / (0.012 + 2.0 * e), 0.0, 1.0);
  let hollow: f32 = clamp((min(0.116 - a, head - 0.052) + e) / (0.008 + 2.0 * e), 0.0, 1.0);
  let upper: f32 = clamp((min(min(0.102 - a, head - 0.070), 0.430 - y) + e) / (0.034 + 2.0 * e), 0.0, 1.0);
  let lower: f32 = clamp((min(min(0.102 - a, y - 0.450), 0.655 - y - 0.45 * max(a - 0.055, 0.0)) + e) / (0.036 + 2.0 * e), 0.0, 1.0);
  // (A groove down each plate, off its middle.)
  let line: f32 = 1.0 - 0.14 * smoothstep(0.003 + e, 0.003 - e, abs(a - 0.034)) * smoothstep(0.012, 0.004, e);
  let over: f32 = 0.34 - 0.16 * smoothstep(0.004 + e, 0.004 - e, abs(a - 0.060)) * step(head, 0.0);
  return max(mix(mix(over, 0.70, frame), 0.06, hollow), 0.94 * line * max(upper, lower));
}
fn machine_(l: vec2f, size: vec2f, px: f32) -> f32 {
  let one: f32 = 1.0 / size.y;
  let x: f32 = abs(l.x - 0.5 * size.x) * one;
  let y: f32 = (size.y - l.y) * one;
  let e: f32 = 0.0022 + 0.7 * px * one;
  var high: f32 = 0.10;
  if (x < 0.285) {
    if (y < 0.585) {
      // (Each spine: a rod, collars round it, wider ones between; a thin pipe down between the two.)
      let t: f32 = fract(y / 0.145);
      let wide: f32 = select(select(0.024, 0.040, (t > 0.30 && t < 0.42) || (t > 0.52 && t < 0.60)), 0.052, t > 0.72 && t < 0.94);
      let d: f32 = (x - 0.083) / wide;
      let rod: f32 = select(0.0, 0.42 + 0.50 * sqrt(max(1.0 - d * d, 0.0)), abs(d) < 1.0) * select(1.0, 0.90 + 0.10 * ribs_(y, 0.016, e), t > 0.72);
      let pipe: f32 = select(0.0, 0.30 + 0.25 * sqrt(max(1.0 - x * x / 0.000196, 0.0)), x < 0.014);
      let row: f32 = floor(y / 0.117);
      let bar: f32 = plate_(vec2f(x - 0.210, fract(y / 0.117) * 0.117 - 0.0585), vec2f(0.066, 0.050), 0.012, 0.0, e) * select(0.52, 0.74, fract(row * 0.5) > 0.25);
      high = max(max(rod, pipe), max(high, bar));
    } else {
      let louvre: f32 = plate_(vec2f(x - 0.200, y - 0.785), vec2f(0.078, 0.175), 0.008, 0.0, e) * (0.16 + 0.62 * fract((y - 0.610) / 0.035) * smoothstep(0.030, 0.008, e) + 0.30 * smoothstep(0.008, 0.030, e));
      let steps_: f32 = plate_(vec2f(x, y - 0.785), vec2f(0.060, 0.180), 0.006, 0.0, e) * (0.24 + 0.50 * plate_(vec2f(0.0, fract((y + 0.7 * x) / 0.100) * 0.100 - 0.050), vec2f(1.0, 0.034), 0.010, 0.0, e));
      let bridge: f32 = 0.86 * plate_(vec2f(x, y - 0.600), vec2f(0.105, 0.030), 0.014, 0.018, e);
      high = max(max(louvre, steps_), bridge);
    }
  } else if (y > 0.690 && x < 0.975) {
    // (Under the bay: a trough, its ends slanting, a bar over it; a plate by either end.)
    let trough: f32 = plate_(vec2f(x - 0.630, y - 0.845), vec2f(0.250, 0.092), 0.050, 0.110, e);
    let deep: f32 = plate_(vec2f(x - 0.630, y - 0.845), vec2f(0.160, 0.030), 0.012, 0.0, e);
    let bar: f32 = 0.60 * plate_(vec2f(x - 0.630, y - 0.722), vec2f(0.330, 0.014), 0.008, 0.0, e);
    let by: f32 = 0.48 * plate_(vec2f(abs(x - 0.630) - 0.305, y - 0.855), vec2f(0.028, 0.085), 0.014, 0.020, e);
    high = max(max(0.88 * trough - 0.62 * deep, bar), max(by, 0.08));
  } else if (x < 0.400) {
    high = strip_(x - 0.342, y, e);
  } else if (x < 0.468) {
    high = post_(x - 0.434, y, 0.028, e);
  } else if (x < 0.785) {
    high = bay_(x - 0.6265, y, e);
  } else if (x < 0.853) {
    high = post_(x - 0.819, y, 0.028, e);
  } else if (x < 0.970) {
    high = strip_(0.911 - x, y, e);
  } else {
    let block: f32 = plate_(vec2f(x - 1.120, y - 0.205), vec2f(0.135, 0.062), 0.020, 0.0, e);
    let wedge: f32 = 0.58 * plate_(vec2f(x - 1.120, y - 0.350), vec2f(0.130 - 0.62 * max(y - 0.300, 0.0), 0.085), 0.014, 0.0, e);
    let down: f32 = 0.44 * plate_(vec2f(abs(x - 1.120) - 0.078, y - 0.700), vec2f(0.048, 0.260), 0.016, 0.0, e) * (0.80 + 0.20 * ribs_(y, 0.052, e));
    high = max(max(block, wedge), max(down, 0.10));
  }
  return mix(0.42, high, smoothstep(0.030, 0.011, px));
}
// What is engraved in the hood over the green ball (the owner's stills of 2026-12-28; the lines our own): an arch across it, an oval in another under that, two long bows down from its top, a fan of
// short strokes by each foot. `l`: across from its middle, up from its foot, m; `size`: half how wide it is, how long it is up its middle.
fn hooded_(l: vec2f, size: vec2f, px: f32) -> f32 {
  let x: f32 = abs(l.x);
  let y: f32 = l.y;
  let arch: f32 = abs(y - 0.122 + 1.9 * x * x) / sqrt(1.0 + 14.4 * x * x) + step(0.128, x);
  let a: f32 = 0.228 - y;
  let long: f32 = abs(x - 0.010 - 4.6 * a * a) / sqrt(1.0 + 84.6 * a * a) + step(0.0, 0.122 - 1.9 * x * x - y) + step(0.0, -a);
  let b: f32 = 0.206 - y;
  let side: f32 = abs(x - 0.064 - 3.0 * b * b) / sqrt(1.0 + 36.0 * b * b) + step(y, 0.066) + step(0.0, -b);
  let oval: f32 = abs(length((vec2f(x, y) - vec2f(0.0, 0.052)) / vec2f(0.046, 0.043)) - 1.0) * 0.044;
  let over: f32 = abs(length((vec2f(x, y) - vec2f(0.0, 0.048)) / vec2f(0.063, 0.062)) - 1.0) * 0.062 + step(y, 0.020);
  let q: f32 = x + 0.25 * (y - 0.05);
  let fan: f32 = abs(fract(q / 0.0105) - 0.5) * 0.0105 + step(q, 0.0777) + step(0.1197, q) + step(y, 0.026) + step(0.070, y);
  let far: f32 = min(min(min(arch, long), min(side, oval)), min(over, fan));
  let w: f32 = 0.0008;
  let s: f32 = 0.0003 + 0.6 * px;
  let line: f32 = smoothstep(w + s, max(w - s, 0.0), far) * min(1.0, 2.0 * w / px);
  return 1.0 - 0.18 * line * smoothstep(0.004, 0.0015, px);
}
// Which is cut there: the walls' signs, a border of leaves (1), the console's works (2), the hood's lines (3).
fn high_(cut_: i32, l: vec2f, size: vec2f, px: f32) -> f32 {
  if (cut_ == 1) {
    return borderLeaves_(l, size, px);
  }
  if (cut_ == 2) {
    return machine_(l, size, px);
  }
  if (cut_ == 3) {
    return hooded_(l, size, px);
  }
  return script_(l, px);
}
// What stands out of a gold wall as one sees it: where on it the look ends (it goes in under what is before it), how high that is, how it slopes there, for each metre along its two
// ways; how much of the strongest lamp's light comes to it past what stands by it, how much of the light all round.
struct Relief_ {
  high: f32,
  slope: vec2f,
  lit: f32,
  open: f32,
}
const DEEP_: f32 = 0.0075;
// (The console's works stand out further.)
const WORKS_DEEP_: f32 = 0.017;
fn relief_(cut_: i32, l: vec2f, size: vec2f, px: f32, w: SkinWays_, n: vec3f, v: vec3f, lamp: vec3f) -> Relief_ {
  let near: f32 = smoothstep(0.0075, 0.0035, px);
  let deep: f32 = select(DEEP_, WORKS_DEEP_, cut_ == 2);
  var at: vec2f = l;
  if (near > 0.0) {
    let way: vec2f = -shifts_(w, v, n) * deep * near;
    var gap: f32 = 1.0 - high_(cut_, l, size, px);
    var gone: f32 = 0.0;
    for (var k: i32 = 1; k <= 9; k++) {
      let t: f32 = f32(k) / 9.0;
      let next: f32 = 1.0 - t - high_(cut_, l + way * t, size, px);
      if (next <= 0.0) {
        gone += (t - gone) * gap / max(gap - next, 1e-4);
        break;
      }
      gap = next;
      gone = t;
    }
    at = l + way * gone;
  }
  let high: f32 = high_(cut_, at, size, px);
  let e: f32 = max(select(0.0011, 0.0007, cut_ == 0 || cut_ == 3), 0.75 * px);
  let ex: vec2f = vec2f(e / max(length(w.along), 1e-5), 0.0);
  let ey: vec2f = vec2f(0.0, e / max(length(w.up), 1e-5));
  let slope: vec2f = vec2f(high_(cut_, at + ex, size, px) - high_(cut_, at - ex, size, px), high_(cut_, at + ey, size, px) - high_(cut_, at - ey, size, px)) * deep / (2.0 * e);
  var lit: f32 = 1.0;
  if (near > 0.0) {
    let up: vec2f = shifts_(w, lamp, n) * deep * (1.0 - high);
    for (var k: i32 = 1; k <= 5; k++) {
      let t: f32 = f32(k) / 5.0;
      lit = min(lit, 1.0 - smoothstep(0.02, 0.30, high_(cut_, at + up * t, size, px) - mix(high, 1.0, t)));
    }
    lit = mix(1.0, lit, near);
  }
  // (Low, and high things by it: little of the light all round gets there.)
  let by: f32 = high_(cut_, at, size, max(px, 0.0065));
  return Relief_(high, slope, lit, clamp(1.0 - 0.62 * (1.0 - high) * (0.45 + 0.9 * by), 0.25, 1.0));
}

// How big its unit is (forms::teltak::shape::SCALE); in m: how far along it the wall between its hold and the rest is; the middle of its windshield, of its hatch's way in, and how many m2
// each is. (Held to the ship's own: `its_lamps_are_told_where_it_has_them`.)
const UNIT_: f32 = 1.296;
const HOLD_: f32 = 0.005 * UNIT_;
const STEP_: f32 = (4.56 + 1.15) * UNIT_;
const WINDOW_: vec4f = vec4f(0.0, 2.78 * UNIT_, 7.46 * UNIT_, 3.3);
const HATCH_: vec4f = vec4f(-2.35 * UNIT_, 2.3 * UNIT_, 2.23 * UNIT_, 3.2);
// Its lamps: where each is, how strong. The hold's two and the four on its end walls; the pod room's two and the one on its pods; the cockpit's two; the passage's to its hatch; the strip
// along its front console, lit from as near along it as one is.
const LAMPS_: array<vec4f, 13> = array<vec4f, 13>(vec4f(1.475, 4.424, -2.261, 2.3), vec4f(-1.475, 4.424, -2.261, 2.3), vec4f(0.912, 2.869, -0.242, 0.116), vec4f(-0.912, 2.869, -0.242, 0.116), vec4f(1.359, 2.869, -4.281, 0.116), vec4f(-1.359, 2.869, -4.281, 0.116), vec4f(0.0, 4.20, 1.207, 1.3), vec4f(0.0, 4.95, 3.236, 1.5), vec4f(0.0, 4.246, 1.966, 0.9), vec4f(0.0, 4.39, 7.13, 1.3), vec4f(0.0, 2.63, 8.90, 0.30), vec4f(-2.566, 3.836, 2.89, 0.5), vec4f(0.0, 3.135, 9.885, 0.70));
fn lampFrom_(k: i32, p: vec3f) -> vec3f {
  return vec3f(select(LAMPS_[k].x, clamp(p.x, -0.65, 0.65), k == 12), LAMPS_[k].yz);
}
// Those a place gets light from: a wall stands between the hold and the rest.
fn lampsBy_(p: vec3f) -> vec2i {
  return select(vec2i(6, 13), vec2i(0, 6), p.z < HOLD_);
}
// How lit each group of its lights is, as its player has them (sim::craft::teltak's plan): its cockpit's, its console's, its pod room's, its pods', its hatchway's, its hold's. Which a lamp
// is of; which a panel lit by itself is of, by where it is.
fn grouped_(g: i32) -> f32 {
  return shp.u_groups[g / 4][g % 4];
}
// The panels by its doors: lit while any of it is.
fn powered_() -> f32 {
  let a: vec4f = shp.u_groups[0];
  let b: vec4f = shp.u_groups[1];
  return max(max(max(a.x, a.y), max(a.z, a.w)), max(b.x, b.y));
}
// How far the hood over the green ball is open.
fn hoodOpen_() -> f32 {
  return shp.u_groups[1].z;
}
fn groupOf_(k: i32) -> i32 {
  if (k < 6) { return 5; }
  if (k < 9) { return select(2, 3, k == 8); }
  return select(select(1, 4, k == 11), 0, k == 9);
}
fn litBy_(p: vec3f) -> i32 {
  if (p.z < HOLD_) { return 5; }
  if (p.z > 4.29) { return select(0, 1, p.y < 3.4); }
  if (p.x < -2.1 && p.z > 2.0) { return 4; }
  return select(2, 3, p.z < 0.95);
}
// What of one falls square on a face at a place. `power`: the hold's, the cockpit's.
fn lampAt_(k: i32, far: f32, power: vec2f) -> vec3f {
  // (Amber all, but the pods' own, a pale one: the owner, 2026-12-28, "dimmer, ambient and warm".)
  // (And the strip over its console's works, cold: the owner's recording of that day.)
  let tint: vec3f = select(select(select(vec3f(1.0, 0.70, 0.43), vec3f(1.0, 0.57, 0.30), k == 10), vec3f(0.74, 0.82, 1.0), k == 8), vec3f(0.66, 0.86, 1.08), k == 12);
  // (That strip's works stand right by it: down twice.)
  let left: vec3f = select(dimmed_(tint), dimmed_(dimmed_(tint)), k == 12);
  return left * grouped_(groupOf_(k)) * LAMPS_[k].w / (select(select(0.5, 0.012, k == 12), 0.05, k > 1 && k < 6) + far);
}
// The way most of their light comes from at a place.
fn lampMost_(p: vec3f) -> vec3f {
  var sum: vec3f = vec3f(0.0, 1e-4, 0.0);
  let by: vec2i = lampsBy_(p);
  for (var k: i32 = by.x; k < by.y; k++) {
    let d: vec3f = lampFrom_(k, p) - p;
    let far: f32 = dot(d, d);
    sum += d / sqrt(max(far, 1e-4)) * lampAt_(k, far, vec2f(1.0)).x;
  }
  return normalize(sum);
}
// Their light at a place, on a face turned `n`, so rough, seen from `v`: what falls there straight (1: a lit room's), what comes off the walls, what the face gives back of the lamps
// themselves.
struct RoomLit_ {
  falls: vec3f,
  round_: vec3f,
  shines: vec3f,
}
fn roomLit_(p: vec3f, n: vec3f, v: vec3f, rough: f32, power: vec2f) -> RoomLit_ {
  var all: RoomLit_ = RoomLit_(vec3f(0.0), vec3f(0.0), vec3f(0.0));
  // (None of them is a point: a hand or two wide.)
  let broad: f32 = sqrt(rough * rough + 0.03);
  let by: vec2i = lampsBy_(p);
  for (var k: i32 = by.x; k < by.y; k++) {
    let d: vec3f = lampFrom_(k, p) - p;
    let far: f32 = dot(d, d);
    let way: vec3f = d / sqrt(max(far, 1e-4));
    let lit: vec3f = lampAt_(k, far, power);
    // (The one over the cockpit looks down: its ceiling stays dark; the owner, 2026-12-28, "the ceiling shouldn't be that bright".)
    // (The strip by its front console is in under a shelf: little of it goes straight up.)
    let down: f32 = select(select(1.0, 0.6 * smoothstep(-0.75, -0.15, way.y), k == 12), smoothstep(0.02, 0.42, way.y), k == 9);
    let out: f32 = mix(select(0.22, 0.45, k == 12), 1.0, min(down * select(1.0, 1.667, k == 12), 1.0));
    // (That strip's rakes the works right under it: hardly any of it comes to them by the walls.)
    all.round_ += select(0.34, 0.12, k == 12) * lit * out;
    all.falls += 0.66 * lit * max(dot(n, way), 0.0) * out;
    // (Close by one, it is no point at all: its shine is spread.)
    all.shines += down * lit * (0.5 + far) / (1.9 + far) * lobe_(n, v, way, broad);
  }
  return all;
}
// The red ball before each of its seats (forms::teltak::cockpit), the one on a place's own side: its middle; the way its arm goes from it.
fn ember_(p: vec3f) -> vec3f {
  return vec3f(select(-0.47, 0.47, p.x > 0.0), 2.17, 7.47) * UNIT_;
}
const EMBER_ARM_: vec3f = vec3f(0.0, -0.379, 0.926);
// Its light on a face at a place: none on what its cup hides from it.
fn emberFalls_(p: vec3f, n: vec3f) -> vec3f {
  let d: vec3f = ember_(p) - p;
  let far: f32 = dot(d, d);
  let way: vec3f = d / sqrt(max(far, 1e-4));
  let out: f32 = smoothstep(0.55, 0.05, dot(-way, EMBER_ARM_)) * smoothstep(7.8, 8.66, p.z);
  return vec3f(1.0, 0.13, 0.07) * 0.06 / (0.02 + far) * max(dot(n, way), 0.0) * out;
}
// The lamp over its console (forms::teltak::cockpit, `LAMP`), golden (the owner, 2026-12-28): where it is, the way it looks; what of it comes to a place, a narrow
// cone's on its prow and its foot, soft at its edge, little of it round that; none in the shade of the console's top (`console::HIGH` over the deck) on what is fore of it.
const GOLDEN_: vec3f = vec3f(0.0, 4.92, 5.19);
const GOLDEN_WAY_: vec3f = vec3f(0.0, -0.7309, 0.6826);
fn golden_(p: vec3f) -> vec3f {
  let d: vec3f = p - GOLDEN_;
  let far: f32 = max(dot(d, d), 1e-4);
  let over: vec2f = (GOLDEN_ + d * ((GOLDEN_.y - 2.962) / max(-d.y, 0.01))).xz;
  let within: f32 = min(over.y - 7.591 + 0.888 * abs(over.x), min(8.186 - over.y, 0.358 + 0.375 * (8.186 - over.y) - abs(over.x)));
  let shade: f32 = smoothstep(0.0, 0.05, within) * smoothstep(2.94, 2.90, p.y);
  let off: f32 = dot(d, GOLDEN_WAY_) / sqrt(far);
  return vec3f(1.0, 0.60, 0.25) * (6.0 * smoothstep(0.930, 0.985, off) + 30.0 * smoothstep(0.980, 0.9955, off)) / (0.3 + far) * (1.0 - shade);
}
// The rose light up its cockpit's walls (the owner, 2026-12-28: "the red gentle light on the walls"), on a face at a place: from a strip behind its ledge's lip, and one behind the counter by each
// seat; strongest at their foot, gone a man's height over that. On the walls and what is let into them alone: the lips keep it from the rest of the room.
fn rose_(p: vec3f, n: vec3f) -> vec3f {
  if (p.z < 5.6) {
    return vec3f(0.0);
  }
  let here: vec2f = vec2f(abs(p.x), p.y);
  let face: vec2f = vec2f(n.x * sign(p.x), n.y);
  let z: f32 = p.z - 7.193;
  let ledge: vec2f = vec2f(1.690 - select(0.127, 0.382, z > 0.0) * z, 3.215 - 0.0895 * z);
  let desk: vec2f = vec2f(1.875 - 0.38 * z, 2.795);
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 2; k++) {
    let to: vec2f = select(ledge, desk, k == 1) - here;
    let far: f32 = length(to);
    // (Stronger by the seats, where the border's lip hides its foot: the owner, 2026-12-28, "let's keep your stronger pink".)
    let along: f32 = select(smoothstep(5.6, 6.1, p.z) * smoothstep(9.8, 8.9, p.z) * (1.0 + 1.1 * smoothstep(7.2, 8.1, p.z)), smoothstep(7.2, 7.4, p.z) * smoothstep(8.9, 8.4, p.z), k == 1);
    sum += along * max(dot(face, to) / max(far, 1e-3), 0.0) / (0.10 + far) * smoothstep(1.5, 0.25, far) * smoothstep(-0.03, 0.02, -to.y);
  }
  let by: f32 = smoothstep(-0.24, -0.08, here.x - ledge.x + 0.52 * max(here.y - ledge.y, 0.0));
  return vec3f(1.0, 0.29, 0.34) * 8.0 * sum * by;
}
// The green ball under its console's hood (forms::teltak::hood): its middle; its light on a face at a place, as much as the hood lets out.
const ORB_: vec3f = vec3f(0.0, 3.062, 7.642);
fn orbFalls_(p: vec3f, n: vec3f) -> vec3f {
  let d: vec3f = ORB_ - p;
  let far: f32 = dot(d, d);
  return vec3f(0.55, 1.0, 0.10) * 0.030 / (0.012 + far) * max(dot(n, d / sqrt(max(far, 1e-4))), 0.0) * smoothstep(3.005, 3.030, p.y);
}
// The lamp in each of its four open pods, over the petals at its back (forms::teltak::pod, pod_room): the nearest one's light on a face at a place, down from it; the arches keep it from the door's
// bay.
fn podFalls_(p: vec3f, n: vec3f) -> vec3f {
  let aside: f32 = abs(p.x);
  if (p.z < HOLD_ || p.z > 3.3) {
    return vec3f(0.0);
  }
  let d: vec3f = vec3f(sign(p.x) * select(1.10, 2.217, aside > 1.65), 4.014, 0.641) - p;
  let far: f32 = dot(d, d);
  let way: vec3f = d / sqrt(max(far, 1e-4));
  let out: f32 = smoothstep(-0.05, 0.35, way.y) * smoothstep(0.42, 0.68, aside) * smoothstep(3.3, 2.0, p.z);
  return vec3f(1.0, 0.86, 0.70) * 0.26 / (0.05 + far) * max(dot(n, way), 0.0) * out;
}
// What a polished face at a place gives back of the room along `r`, soft by how rough it is: the room as a box, its gold walls as high as they go, the pods, the dark over them, the floor;
// each as light as the room's two lamps make it there.
fn roomSeen_(p: vec3f, r: vec3f, rough: f32, power: vec2f) -> vec3f {
  let hold: bool = p.z < HOLD_;
  let up: bool = p.z > 4.28;
  var lo: vec3f = vec3f(-2.62, 1.944, 0.266);
  var hi: vec3f = vec3f(2.62, 5.20, 4.29);
  var lamps: vec2i = vec2i(6, 7);
  if (hold) {
    lo = vec3f(-2.75, 1.944, -4.342);
    hi = vec3f(2.75, 5.14, -0.065);
    lamps = vec2i(0, 1);
  }
  if (up) {
    lo = vec3f(-2.2, select(1.944, 2.162, p.z > STEP_), 4.29);
    hi = vec3f(2.2, 4.86, 9.89);
    lamps = vec2i(9, 9);
  }
  let d: vec3f = select(r, vec3f(1e-3), abs(r) < vec3f(1e-3));
  let to: vec3f = max((lo - p) / d, (hi - p) / d);
  let t: f32 = clamp(min(to.x, min(to.y, to.z)), 0.02, 9.0);
  let q: vec3f = p + r * t;
  let w: f32 = 0.05 + 1.5 * rough * rough * t;
  let gold: vec3f = vec3f(0.235, 0.130, 0.036);
  var wall: vec3f = vec3f(0.024, 0.020, 0.016);
  if (hold) {
    wall = mix(gold, vec3f(0.014, 0.019, 0.032), smoothstep(3.434 - w, 3.434 + w, q.y));
  } else if (!up) {
    wall = mix(gold, vec3f(0.012), smoothstep(4.60 - w, 4.60 + w, q.y));
    let x: f32 = abs(q.x);
    let pods: f32 = smoothstep(0.66 - w, 0.66 + w, x) * smoothstep(2.62 + w, 2.62 - w, x) * smoothstep(4.30 + w, 4.30 - w, q.y);
    wall = mix(wall, mix(vec3f(0.013), vec3f(0.085, 0.115, 0.175), pods), smoothstep(lo.z + 0.05 + w, lo.z + 0.02, q.z));
    wall = mix(wall, vec3f(0.012), smoothstep(hi.z - 0.05 - w, hi.z - 0.02, q.z));
  }
  wall = mix(wall, vec3f(0.009), smoothstep(lo.y + w, lo.y, q.y));
  wall = mix(wall, vec3f(0.016, 0.014, 0.012), smoothstep(hi.y - w, hi.y, q.y));
  var lit: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 2; k++) {
    let l: i32 = select(lamps.x, lamps.y, k == 1);
    let off: vec3f = LAMPS_[l].xyz - q;
    lit += lampAt_(l, dot(off, off), power) * select(0.62, 0.40, up);
  }
  return wall * lit;
}
// How open a place of its rooms is to the light all round: less by the foot of a wall, and on the floor by it.
fn roomOpen_(p: vec3f, n: vec3f) -> f32 {
  let up: bool = p.z > 4.28;
  let over: f32 = p.y - select(1.944, 2.162, p.z > STEP_);
  let foot: f32 = exp(-max(over, 0.0) / 0.20) * (1.0 - abs(n.y));
  // (How far its wall is.)
  let side: f32 = select(select(mix(2.70, 2.44, clamp(p.z / 4.29, 0.0, 1.0)), 2.75, p.z < HOLD_), mix(2.46, 2.12, clamp((p.z - 5.0) / 2.9, 0.0, 1.0)), up);
  let end: f32 = select(abs(p.z - 0.266), min(p.z + 4.342, -0.065 - p.z), p.z < -0.065);
  let by: f32 = max(min(side - abs(p.x), select(end, 9.0, up)), 0.0);
  return (1.0 - 0.45 * foot) * (1.0 - 0.45 * exp(-by / 0.22) * smoothstep(0.7, 0.95, n.y));
}
// How much of the open hatch a polished floor gives back at a place inside, looked at along `r` from it: its shape, soft at its edges.
fn hatchBack_(p: vec3f, r: vec3f) -> f32 {
  if (r.x > -0.02) {
    return 0.0;
  }
  let q: vec3f = p + r * ((-2.6 - p.x) / r.x);
  let d: vec2f = abs(q.zy - HATCH_.zy) / vec2f(1.0, 1.01);
  return smoothstep(1.12, 0.86, max(max(d.x, d.y), (d.x + d.y) / 1.56));
}
// How much of the day a place inside sees through an opening, its middle there, so many m².
fn dayIn_(p: vec3f, n: vec3f, by: vec4f) -> f32 {
  let d: vec3f = by.xyz - p;
  let far: f32 = max(dot(d, d), 1e-3);
  return min(by.w * (0.15 + 0.85 * max(dot(n, d / sqrt(far)), 0.0)) / (3.14159 * far + by.w), 1.0);
}
// The day's light once it is in: from all that its windshield looks on at once, and back and forth between gold and dark walls, so that little of a wood's green is left of it, and it is warmer (the
// owner, 2026-12-28: "it's really more dimmer, ambient and warm").
fn dayOf_(day: vec3f) -> vec3f {
  return mix(vec3f(dot(day, vec3f(0.2126, 0.7152, 0.0722))), day, 0.4) * vec3f(1.12, 1.0, 0.80);
}
// Its floor: dark slabs a pace wide, polished, scuffed where one walks; a fine joint between two.
fn floored_(col: vec3f, n: vec3f, p: vec3f, m: Metal_, px: f32) -> Skin_ {
  let q: vec2f = p.xz / 0.792 + vec2f(0.5, 0.1);
  let own: vec2f = inlayHash_(floor(q) + 11.0);
  let off: vec2f = (fract(q) - 0.5) * 0.792;
  let e: vec2f = 0.396 - abs(off);
  let far: f32 = min(e.x, e.y);
  let joint: f32 = grooved_(far, 0.0022, px);
  let near: f32 = smoothstep(0.006, 0.002, px);
  let lean: vec2f = select(vec2f(0.0, sign(off.y)), vec2f(sign(off.x), 0.0), e.x < e.y) * 0.35 * smoothstep(0.007, 0.002, far) * near;
  let a: vec3f = skinSlant_(p);
  let by: Close_ = close_(p, px);
  let scuffs: f32 = smoothstep(0.42, 0.74, 0.46 * metalNoise_(a * 1.7 + 8.0).w + 0.24 * metalNoise_(a * 6.1 + 3.0).w + 0.10 * metalNoise_(a * 26.0 + 5.0).w + 0.2 * m.rubs_ + 0.20 * by.high + 0.1);
  let tone: vec3f = col * (1.0 + 0.16 * (own.x - 0.5)) * (1.0 + 0.4 * (m.tones_ - 1.0)) * (1.0 + 0.25 * scuffs) * (1.0 + 0.30 * by.high) * (1.0 - 0.75 * joint);
  return Skin_(tone, normalize(metalOut_(n, 0.12 * m.slope + 0.012 * by.slope) + vec3f(lean.x, 0.0, lean.y)), clamp(0.17 + 0.05 * (own.y - 0.5) + 0.17 * scuffs + 0.08 * by.high + 0.4 * joint, 0.12, 0.8), 0.0, 1.0 - 0.6 * joint, 1.0);
}
// Plain grey stone, its stair's: matt, grained, a little pitted.
fn hewn_(col: vec3f, n: vec3f, p: vec3f, m: Metal_, rim: SkinRim_, w: SkinWays_, px: f32) -> Skin_ {
  let a: vec3f = skinSlant_(p);
  let cloud: f32 = 0.6 * metalNoise_(a * 2.3 + 6.0).w + 0.4 * metalNoise_(a * 9.1 + 1.0).w;
  let grit_: vec4f = metalNoise_(a * 71.0 + 5.0);
  let near: f32 = smoothstep(0.008, 0.003, px);
  let by: Close_ = close_(p, px);
  let pit: f32 = smoothstep(0.81 - clamp(100.0 * px, 0.03, 0.09), 0.83 + clamp(100.0 * px, 0.03, 0.09), grit_.w) * near;
  let tone: vec3f = col * (0.86 + 0.28 * cloud) * (1.0 + 0.5 * (m.tones_ - 1.0)) * (1.0 - 0.20 * pit) * (1.0 + 0.36 * by.high) * (1.0 - 0.25 * rim.dirt) * (1.0 + 0.22 * rim.bare);
  let out: vec3f = normalize(metalOut_(n, 1.2 * m.slope + 0.06 * near * grit_.xyz + 0.08 * by.slope) + w.along * rim.lean.x + w.up * rim.lean.y);
  return Skin_(tone, out, 0.78, 0.0, 1.0 - 0.3 * pit, 1.0);
}
