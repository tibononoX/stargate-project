// Where a world's own stones lie (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md and 13): of the cells what lies there is drawn in, each by
// a number of its own, apart from what else its cell would hold, so that nothing else moves; as many as each kind's law has there, by its cover, its
// slope, its gravel, a crater's throw, frost's rings. Its block's rows: world/src/numbers/stones.rs `laid`; none where its stoneMany_ is 0 (today's game).
//! uses: ledges, made/blocks, made/inputs, made/look, made/relief, soils, sums, world

// The things' numbers they have (forms::things::STONES), in their order: 1 to 8, 11, 12, 50 to 55. Which of them a thing's number is; under 0: none.
fn stoneNth_(kind: i32) -> i32 {
  if (world_.stoneMany_ <= 0.0) {
    return -1;
  }
  if (kind > 0 && kind < 9) {
    return kind - 1;
  }
  return select(select(-1, kind - 40, kind > 49 && kind < 56), kind - 3, kind == 11 || kind == 12);
}
fn isStone_(kind: i32) -> bool {
  return stoneNth_(kind) >= 0;
}
fn stoneNumber_(nth: i32) -> i32 {
  return select(select(nth + 40, nth + 3, nth < 10), nth + 1, nth < 8);
}
fn stoneRow_(nth: i32, k: i32) -> vec4f {
  return world_.stoneKinds_[5 * clamp(nth, 0, 15) + k];
}

// A cell's own number, 0 to 1; how stony its place is, how much a fresh crater threw there; whether something else may lie in it.
var<private> stoneU_: f32 = 2.0;
var<private> stoneBy_: vec2f = vec2f(0.0);
var<private> stoneElse_: bool = true;

// As many as may lie in its cell at the most where its gravel is so much, of 1.
fn stoneMost_(gravel: f32) -> f32 {
  let t: vec4f = world_.stoneTop_[select(0, 1, fr.u_what == 1)];
  return fr.u_area * select(t.x * stoneBy_.x + t.y + t.z * stoneBy_.y, t.w, gravel > 0.45);
}
// Whether anything may lie in a cell: something else, or a stone, on gravel or off it, before its land is read. own: a number of its cell's own; free: no
// termite mound's.
fn stoneMay_(else_: bool, own: u32, free: bool, q: vec3f, up: vec3f) -> bool {
  stoneElse_ = else_;
  stoneU_ = 2.0;
  if (fr.u_what == 0 || world_.stoneMany_ <= 0.0 || !free) {
    return else_;
  }
  stoneU_ = f32(own >> 8u) / 16777216.0;
  stoneBy_ = vec2f(0.1 + 1.9 * smoothstep(0.46, 0.74, lookAt_(26, LOOK26_, q, 8)), 0.0);
  if (world_.stoneTop_[0].z > 0.0) {
    stoneBy_.y = craterBlocks(q, up);
  }
  return else_ || stoneU_ < max(stoneMost_(0.0), stoneMost_(1.0));
}
// The same, its gravel known: what else lies there is none on gravel.
fn stoneStill_(gravel: f32) -> bool {
  return (stoneElse_ && gravel <= 0.45) || stoneU_ < stoneMost_(gravel);
}

// Frost's rings [F196]: 1 on the borders of cells some 4 m wide, 0 on the fine soil between; c: the cell of small things, f: where in it.
fn frostRing_(c: vec2i, f: vec2f) -> f32 {
  let square: vec2i = c / 3;
  let p: vec2f = (vec2f(c - 3 * square) + f) / 3.0;
  var near: vec2f = vec2f(9.0);
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let o: vec2i = vec2i(k % 3 - 1, k / 3 - 1);
    let s: vec2i = square + o;
    var h: u32 = (u32(s.x) * 374761393u) ^ (u32(s.y) * 668265263u) ^ 3266489909u;
    h = (h ^ (h >> 13u)) * 1103515245u;
    h = h ^ (h >> 16u);
    let d: f32 = length(vec2f(o) + 0.15 + 0.7 / 256.0 * vec2f(f32(h & 255u), f32((h >> 8u) & 255u)) - p);
    near = select(vec2f(near.x, min(near.y, d)), vec2f(d, near.x), d < near.x);
  }
  return 1.0 - smoothstep(0.16, 0.3, near.y - near.x);
}

// How many of a kind's there are at a place, of as many as its law has: by its way's pattern (world/src/numbers/stones.rs `Pattern`).
fn stoneThere_(pattern: i32, cover: i32, c: vec2i, f: vec2f, steep: f32, gravel: f32, seaOver: f32) -> f32 {
  if (pattern == 4) {
    return select(0.0, 1.0, gravel > 0.45);
  }
  if (gravel > 0.45) {
    return 0.0;
  }
  if (pattern == 0 || pattern == 1) {
    // (Out of the soil, in its stony patches; the bedrock itself there too, more of it on a slope.)
    return stoneBy_.x * min(1.0, rockyOf(cover)) * select(1.0, mix(0.5, 1.0, smoothstep(0.1, 0.4, steep)), pattern == 1);
  }
  if (pattern == 2) {
    return stoneBy_.y;
  }
  if (pattern == 3) {
    // (Fallen ones by the ground's own truth, soils.wgsl and ledges.wgsl: where the slope is painted stony, and under its cliffs' feet.)
    return max(smoothstep(0.28, 0.6, steep), max(stony_, scree_));
  }
  if (pattern == 5) {
    if (cover == 13 || fr.u_what == 1) {
      return select(0.4, 1.0, cover == 13);
    }
    return frostRing_(c, f);
  }
  if (pattern == 6) {
    return smoothstep(3.5, 1.5, seaOver) * 0.5 * stoneBy_.x;
  }
  return 1.0;
}
// Which stone lies in a cell, by its thing's number; what else would (kind) where none does, none of it on gravel. up: how its big forms and its own
// ground face the sky.
fn stoneHere_(kind: i32, cover: i32, c: vec2i, f: vec2f, up: vec2f, gravel: f32, seaOver: f32) -> i32 {
  let other: i32 = select(kind, -1, gravel > 0.45);
  if (fr.u_what == 0 || world_.stoneMany_ <= 0.0 || stoneU_ >= stoneMost_(gravel)) {
    return other;
  }
  let steep: vec2f = sqrt(max(vec2f(0.0), 1.0 - up * up)) / max(up, vec2f(1e-3));
  let hold: f32 = fr.u_area * (1.0 - smoothstep(0.9, 1.25, steep.y));
  var at: f32 = 0.0;
  for (var i: i32 = 0; i < i32(world_.stoneMany_) + fr.u_zero; i++) {
    let r: vec4f = stoneRow_(i, 4);
    let bits: u32 = u32(select(r.x, r.y, cover > 15));
    if (((bits >> u32(cover & 15)) & 1u) == 0u) {
      continue;
    }
    let sized: vec4f = stoneRow_(i, 0);
    let many: f32 = select(sized.z, sized.w, fr.u_what == 1);
    if (many > 0.0) {
      at += hold * many * stoneThere_(i32(r.z), cover, c, f, steep.x, gravel, seaOver);
      if (stoneU_ < at) {
        return stoneNumber_(i);
      }
    }
  }
  return other;
}

// Its size, by a number of its own, 0 to 1: a share of the way from its kind's least to its most by its logarithm, as its law has as many of each size
// (`forms::rocks::laws::KNOTS`), on the small cells and on the big ones.
fn stoneSize_(nth: i32, r: f32) -> f32 {
  let big: bool = fr.u_what == 1;
  let k: vec4f = stoneRow_(nth, select(1, 2, big));
  let ends: vec2f = select(stoneRow_(nth, 3).xy, stoneRow_(nth, 3).zw, big);
  if (r < 0.4) {
    return mix(ends.x, k.x, r / 0.4);
  }
  if (r < 0.7) {
    return mix(k.x, k.y, (r - 0.4) / 0.3);
  }
  if (r < 0.9) {
    return mix(k.y, k.z, (r - 0.7) / 0.2);
  }
  return select(mix(k.w, ends.y, (r - 0.98) / 0.02), mix(k.z, k.w, (r - 0.9) / 0.08), r < 0.98);
}
// The same as metres, from its share.
fn stoneWide_(nth: i32, share: f32) -> f32 {
  let r: vec4f = stoneRow_(nth, 0);
  return r.x * pow_(r.y, share);
}

// A small stone wholly in its cell: how far its place goes toward the cell's middle, so that two never meet, of a cell; none for what else lies there.
fn stoneHeld_(kind: i32, in_: vec2u, share: f32) -> vec2i {
  let nth: i32 = stoneNth_(kind);
  if (nth < 0 || fr.u_what != 2) {
    return vec2i(0);
  }
  let slack: f32 = max(0.0, 1.0 - stoneWide_(nth, share) / sqrt(fr.u_area));
  return vec2i(floor((vec2f(in_) - 127.5) * (slack - 1.0) + 0.5));
}
