//! uses: forms, meres, sheet, world

// A frozen plain's lakes (rust-plan/20-the-ground, part 22): where the ice in its ground melted, long ovals all one way, across its wind, some twice as long as wide, 120 to 300 m;
// most in plains of lakes a few km across, few between. One in three has drained: a flat wet floor a little lower than the plain, no water. They are meres of another
// lattice, a flat sheet's (sheet.wgsl), and are laid, filled and walked into as they are (meres.wgsl); none where another mere is.

const THAW_: i32 = 4;
const THAW_LONG_: f32 = 1.9;

// A cell's lake, if it has one: its middle, m on the sheet from the corner of the place's cell; half its width, m (0: none); its rank. by: how much of a frozen plain its climate makes it.
fn thawOf_(c: vec2i, by: f32) -> vec4f {
  let wide: f32 = SHEET_ / f32(THAW_);
  let h: vec4f = sheetFour_(c, 7121);
  if (h.z > by) {
    return vec4f(0.0);
  }
  let corner: vec2f = vec2f(c - sheetCell_.xy * THAW_) * wide;
  let many: f32 = mix(0.07, 1.0, smoothstep(0.46, 0.62, sheetSoft_(corner, 1, 7122).x));
  // (Smaller to nothing as its chance goes: by its climate, a line of equal warmth would cut it.)
  let half_: f32 = (32.0 + 46.0 * h.w * h.w) * smoothstep(0.0, 0.12, many * by - h.z - 0.002);
  if (half_ < 3.0) {
    return vec4f(0.0);
  }
  let r: vec4f = sheetFour_(c, 7123);
  return vec4f(corner + wide * h.xy, half_, r.x + r.y / 256.0 + r.z / 65536.0);
}

// Whether one gives way to one of higher rank too near it.
fn thawGivesWay_(c: vec2i, own: vec4f, along: vec2f, by: f32) -> bool {
  for (var k: i32 = 0; k < 25 + lattices.zero; k++) {
    let o: vec4f = thawOf_(c + vec2i(k % 5 - 2, k / 5 - 2), by);
    if (k != 12 && o.z > 0.0 && o.w < own.w) {
      let to: vec2f = o.xy - own.xy;
      if (length(vec2f(dot(to, along) / THAW_LONG_, to.x * along.y - to.y * along.x)) < 1.1 * (o.z + own.z) + 8.0) {
        return true;
      }
    }
  }
  return false;
}

// The nearest one to a place, told as mereNearest tells its own; the step from the frame's middle to its middle, m. q, d: the place's; north: its way north along the ground.
fn thawNearest_(q: vec3f, d: vec3f, north: vec3f, by: f32) -> vec3f {
  let p: vec2f = sheetAt_(q, d);
  let edge_: f32 = smoothstep(500.0, 900.0, sheetEdge_);
  let to_: vec2f = sheetAt_(q + 20.0 * north, d) - p;
  let along: vec2f = to_ / max(length(to_), 1e-3);
  let c0: vec2i = sheetCell_.xy * THAW_ + vec2i(floor(p * (f32(THAW_) / SHEET_)));
  let rough: f32 = 0.16 * (sheetSoft_(p, 26, 7124).x - 0.5) + 0.06 * (sheetSoft_(p, 90, 7125).x - 0.5);
  var nearest: f32 = 1e9;
  var next: f32 = 1e9;
  var its: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 25 + lattices.zero; k++) {
    let c: vec2i = c0 + vec2i(k % 5 - 2, k / 5 - 2);
    let m: vec4f = thawOf_(c, by * edge_);
    if (m.z <= 0.0) {
      continue;
    }
    let to: vec2f = p - m.xy;
    let e: vec2f = vec2f(dot(to, along) / THAW_LONG_, to.x * along.y - to.y * along.x) / m.z;
    // (A little squarer than an oval.)
    let edge: f32 = sqrt(sqrt(dot(e * e, e * e) + 1.4 * e.x * e.x * e.y * e.y)) + rough;
    let off: f32 = (edge - 1.0) * m.z;
    if (off >= 90.0 || off >= next || thawGivesWay_(c, m, along, by * edge_)) {
      continue;
    }
    if (off >= nearest) {
      next = off;
      continue;
    }
    next = nearest;
    nearest = off;
    its = m.xy;
    let own: vec4f = sheetFour_(c, 7126);
    formFloor_ = select(0.0, 1.0, own.x < 0.34);
    mereOff_ = off;
    mereDeep_ = select(0.0, mix(1.0, 2.6, own.y) * min(1.0, m.z / 30.0) * (1.0 - edge * edge * edge * edge), edge < 1.0);
    mereKnob_ = 0.0;
    mereHolds_ = 24.0;
    mereR_ = m.z;
    mereHeld_ = 1.0;
  }
  mereBorder_ = select(mix(smoothstep(0.0, 1.0, (next - nearest) / max(next + nearest, 1.0)), 1.0, smoothstep(45.0, 85.0, next)), 1.0, nearest <= 0.0);
  return sheetTo_(its);
}

// How much of a frozen plain's land is these lakes on the mean, that a piece whose points are so far apart (m) leaves out.
fn thawLeft_(plain: f32, flat_: f32, spacing: f32) -> f32 {
  return 0.10 * plain * (1.0 - smoothstep(0.0002, 0.0008, flat_)) * smoothstep(16.0, 60.0, spacing);
}
