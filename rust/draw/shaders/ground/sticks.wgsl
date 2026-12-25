//! uses: bound, ground/fallen, ground/laid

// Dead sticks on a wood's floor (rust-plan/20, part 10): broken twigs of three straight lengths, thinner to one end, a side shoot on some; from 13 to 60 cm long, two
// centimetres thick at most. Painted in the ground, never things standing on it; many in the thick of a wood, few at its edge.

// Four grids askew of one another, two under the leaves and two over them: how wide a cell is, m, how it is turned.
fn stickGrid_(k: i32) -> vec2f {
  switch (k) {
    case 0: { return vec2f(0.62, 0.7); }
    case 1: { return vec2f(0.41, 2.6); }
    case 2: { return vec2f(0.52, 4.5); }
    default: { return vec2f(0.30, 6.4); }
  }
}
// One straight length of one, from a to b: how far outside it, m; the way off its middle line; how thick it is there.
fn stickOn_(at: vec2f, a: vec2f, b: vec2f, ra: f32, rb: f32) -> vec4f {
  let run: vec2f = b - a;
  let t: f32 = clamp(dot(at - a, run) / dot(run, run), 0.0, 1.0);
  let off: vec2f = at - a - run * t;
  return vec4f(length(off) - mix(ra, rb, t), off, mix(ra, rb, t));
}
// A whole one, `long_` m, `thick` m at its thick end, its middle at nought, by four chances of its own.
fn stickAt_(at: vec2f, long_: f32, thick: f32, own: vec4f) -> vec4f {
  let a: vec2f = vec2f(-0.5 * long_, 0.0);
  let b: vec2f = vec2f(mix(-0.2, 0.05, own.x), (own.y - 0.5) * 0.13) * long_;
  let c: vec2f = vec2f(mix(0.12, 0.3, own.y), (own.x - 0.5) * 0.16) * long_;
  let d: vec2f = vec2f(0.5, (own.z - 0.5) * 0.20) * long_;
  var s: vec4f = stickOn_(at, a, b, thick, 0.86 * thick);
  let second: vec4f = stickOn_(at, b, c, 0.86 * thick, 0.62 * thick);
  s = select(s, second, second.x < s.x);
  let last: vec4f = stickOn_(at, c, d, 0.62 * thick, 0.35 * thick);
  s = select(s, last, last.x < s.x);
  if (own.w > 0.45) {
    let shoot: vec2f = b + onSpun_(select(-0.7, 0.7, own.x > 0.5)) * (c - b) * mix(0.5, 1.0, own.y);
    let side: vec4f = stickOn_(at, b, shoot, 0.5 * thick, 0.25 * thick);
    s = select(s, side, side.x < s.x);
  }
  return s;
}

// Those of two grids, the first of them `k0`, over a ground's colour and its slopes. `share`: how many cells hold one, 0 to 1; `floor_`: the woods' own floor's colour.
fn sticks_(o_in: Fell_, p: vec2f, px: f32, share: f32, k0: i32, floor_: vec3f) -> Fell_ {
  var o: Fell_ = o_in;
  // (A stick is thinner than a pixel long before it is short: past 3 cm a pixel none is left, and nothing is worked out.)
  if (px >= 0.03 || share <= 0.0) {
    return o;
  }
  for (var n: i32 = 0; n < 8; n++) {
    let k: i32 = k0 + n / 4;
    let grid: vec2f = stickGrid_(k);
    let g: vec2f = onSpun_(grid.y) * p;
    let cell: vec2i = vec2i(floor(g / grid.x - 0.5)) + vec2i(n & 1, (n >> 1u) & 1);
    let id: vec2u = vec2u(cell + 1048576);
    let one: vec2f = onTwo_(gMixed(vec3u(id, u32(501 + k))));
    if (one.x >= 1.5 * share) {
      continue;
    }
    let mid: vec2f = (vec2f(cell) + 0.15 + 0.7 * onTwo_(gMixed(vec3u(id, u32(511 + k))))) * grid.x;
    let long_: f32 = grid.x * mix(0.42, 0.98, one.y);
    // (Gathered here, few there.)
    if (length(g - mid) > 0.62 * long_ + 0.02 || one.x >= share * mix(0.35, 1.5, smoothstep(0.25, 0.75, onDrift_(onSpun_(-grid.y) * mid / 2.3, 97u)))) {
      continue;
    }
    let two: vec2f = onTwo_(gMixed(vec3u(id, u32(521 + k))));
    let own: vec4f = vec4f(onTwo_(gMixed(vec3u(id, u32(531 + k)))), onTwo_(gMixed(vec3u(id, u32(541 + k)))));
    let turn: mat2x2f = onSpun_(6.28318530718 * two.x);
    let at: vec2f = turn * (g - mid);
    let s: vec4f = stickAt_(at, long_, mix(0.0032, 0.0105, two.y * two.y) * (0.6 + 0.4 * long_ / 0.6), own);
    let soft: f32 = max(0.0006, 0.6 * px);
    let is: f32 = (1.0 - smoothstep(-soft, soft, s.x)) * min(1.0, 2.0 * s.w / max(px, 1e-5)) * (1.0 - smoothstep(0.012, 0.03, px));
    let shade: f32 = (1.0 - smoothstep(0.0, 1.7 * s.w + soft, s.x)) * (1.0 - smoothstep(0.008, 0.02, px)) * 0.45;
    // (Dead wood by its woods' own floor: brown bark, grey where it has lain long; ragged along it.)
    let grey: f32 = dot(floor_, vec3f(0.3, 0.55, 0.15));
    let bark: vec3f = mix(floor_, vec3f(grey) * vec3f(1.08, 1.0, 0.90), 0.6) * 1.7;
    var its: vec3f = mix(bark, vec3f(grey) * vec3f(2.15, 1.80, 1.35), smoothstep(0.45, 0.95, own.z)) * mix(0.7, 1.2, own.w);
    its *= 0.82 + 0.36 * onDrift_(vec2f(at.x / 0.028, at.y / 0.005), 98u);
    let lean: vec2f = transpose(turn * onSpun_(grid.y)) * (s.yz / max(s.w, 1e-4)) * 0.9;
    o.c = mix(o.c * (1.0 - shade), its, is);
    o.tilt = mix(o.tilt, lean, is);
  }
  return o;
}
