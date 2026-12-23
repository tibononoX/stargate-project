//! uses: lattice, made/blocks, made/turf

// What lies on the ground too small to be a thing of its own (rust-plan/06, 9c x; the plant maker's plan draws no stone under 0.3 m): its small stones, and
// the moss of its damp ground. Both are the ground's paint: its stones stand up by its parallax as the lips of soil do, never by its mesh.

// Its small stones: two sizes, a stone at most to a cell of 42 cm, 2 to 9 cm across its half, and to one of 15 cm, 1 to 3: each wholly within its own cell,
// so that one cell is read for each. How many cells have one: `litter_`, told once a pixel (littered).
var<private> litter_: f32 = 0.0;
const LITTER_CELL_: f32 = 0.42;
const LITTER_FINE_: f32 = 0.15;

fn litterHash_(c: vec2i, n: i32) -> vec4f {
  var h: u32 = (u32(c.x) * 374761393u) ^ (u32(c.y) * 668265263u) ^ (u32(n) * 2246822519u);
  h = (h ^ (h >> 13u)) * 1274126177u;
  h = h ^ (h >> 16u);
  let k: u32 = (h ^ 0x9e3779b9u) * 2654435761u;
  return vec4f(f32(h & 0xffffu), f32(h >> 16u), f32(k & 0xffffu), f32(k >> 16u)) / 65536.0;
}

// How many small stones lie there: hardly one in the grass, which hides them, more on bare gravel and by bare rock; none on snow, ice, sand or mud, nor once they are too small to see. How high over its soil the highest reaches: they lie sunk in it, flat, so
// that the ground's relief under its surface goes hardly deeper for them (what stands on it would float).
var<private> litterTop_: f32 = 0.0;

fn littered(gravel: f32, rocks: f32, clean: f32, px: f32) {
  litter_ = 0.0;
  litterTop_ = 0.0;
  if (fr.u_globe.w < 1.5 || px > 0.06) {
    return;
  }
  litter_ = clamp(0.015 + 0.40 * gravel + 0.20 * rocks, 0.0, 0.5) * (1.0 - clamp(clean, 0.0, 1.0));
  litterTop_ = 0.035 * smoothstep(0.0, 0.04, litter_) * (1.0 - smoothstep(0.03, 0.06, px));
}

// The stone at a place: how high it stands there, of the highest (0: none), how pale it is, 0 to 1.
fn litterAt(p: vec2f) -> vec2f {
  var top: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 2 + lattices.zero; k++) {
    let cell: f32 = select(LITTER_FINE_, LITTER_CELL_, k == 0);
    let c: vec2i = vec2i(floor(p / cell));
    let a: vec4f = litterHash_(c, 61 + k);
    if (a.x >= litter_) {
      continue;
    }
    // (Small ones many, large ones few.)
    let r: f32 = cell * mix(0.05, 0.22, a.y * a.y * a.y);
    let at: vec2f = (vec2f(c) + 0.5) * cell + (a.zw - 0.5) * (cell - 2.6 * r);
    let turn: f32 = 6.2832 * fract(a.x * 97.0 + a.y * 13.0);
    let e: vec2f = p - at;
    let q: vec2f = vec2f(dot(e, vec2f(cos(turn), sin(turn))), 1.35 * dot(e, vec2f(-sin(turn), cos(turn)))) / r;
    // (Broken, not round: six uneven sides, no two stones' alike, hardly worn at their corners; its top flat and leaning.)
    let k6: vec3f = 0.25 * (fract(a.w * vec3f(7.0, 31.0, 113.0)) - 0.5);
    let d: f32 = mix(length(q), max(abs(q.x + k6.x) + 0.3 * q.y, max(abs(1.1 * q.y - k6.y * q.x), 0.78 * abs(q.x) + (0.82 + k6.z) * abs(q.y))), 0.75);
    let high: f32 = 8.0 * r * min(1.25 * sqrt(max(0.0, 1.0 - d * d)), 0.85 + 0.12 * q.x);
    if (high > top.x) {
      top = vec2f(high, a.w);
    }
  }
  return top;
}

// The ground's relief at a place (h, 0 to 1 of `sole` m) with its small stones over it, of `sole` and as much more as they stand.
fn litterOver(h: f32, sole: f32, p: vec2f) -> f32 {
  if (litterTop_ <= 0.0) {
    return h;
  }
  return (h * sole + litterAt(p).x * litterTop_) / (sole + litterTop_);
}

// Whether one lies there (0 to 1, soft over a pixel), how pale it is, how its faces lean (rise over run, x and z).
fn litterLaid(p: vec2f, px: f32) -> vec4f {
  if (litterTop_ <= 0.0) {
    return vec4f(0.0);
  }
  let here: vec2f = litterAt(p);
  if (here.x <= 0.0) {
    return vec4f(0.0);
  }
  let by: f32 = max(0.004, px);
  let lean: vec2f = (vec2f(litterAt(p + vec2f(by, 0.0)).x, litterAt(p + vec2f(0.0, by)).x) - here.x) * litterTop_ / by;
  return vec4f(smoothstep(0.0, 0.08 + 6.0 * px, here.x) * litterTop_ / 0.035, here.y, clamp(lean, vec2f(-1.2), vec2f(1.2)));
}

// How much of its ground moss covers, 0 to 1: a damp climate's (own rain, m a year), on its humus and its litter under trees most, a little on its stony
// ground; in cushions some 0.7 m wide in patches of 3, soft-edged, their mean kept once too small to see.
fn mossed(p: vec2f, rain: f32, humus: f32, litter: f32, stones: f32, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return 0.0;
  }
  let on: f32 = smoothstep(0.7, 1.8, rain) * clamp(0.9 * humus + 0.6 * litter + 0.4 * stones, 0.0, 1.0);
  if (on <= 0.0) {
    return 0.0;
  }
  let n: f32 = 0.6 * mix(same(p / 3.1, 96), 0.5, lost(px, 3.1)) + 0.4 * mix(same(p / 0.7, 97), 0.5, lost(px, 0.7));
  return 0.8 * on * smoothstep(0.62 - 0.30 * on, 0.74 - 0.30 * on, n);
}

// Where a gap in a wood's closed roof ends on its ground, added to how much of its noise is under the roof (turf.wgsl woodsBy's m.z, by which its trees stand:
// they stay): that noise changes by some 0.06 a metre, so that its edge wanders by a metre and is broken down to a hand's width, the litter thinning out
// into the grass. Its mean kept; none once too small to see, nor in today's look.
fn gapEnds(p: vec2f, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || px > 1.4) {
    return 0.0;
  }
  let wide: f32 = (same(p / 1.8, 98) - 0.5) * (1.0 - lost(px, 1.8));
  let mid: f32 = (same(p / 0.55, 99) - 0.5) * (1.0 - lost(px, 0.55));
  let fine: f32 = (same(p / 0.13, 100) - 0.5) * (1.0 - lost(px, 0.13));
  return 0.10 * wide + 0.07 * mid + 0.06 * fine;
}
