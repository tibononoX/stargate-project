// Where a world's own stones lie (the plant maker's slice 5, docs/plant-maker-plan/06-stones.md and 13): of the cells what lies there is drawn in, each by
// a number of its own, apart from what else its cell would hold, so that nothing else moves; as many as each kind's law has there, by its cover, its
// slope, its gravel, a crater's throw, frost's rings. Its block's rows: world/src/numbers/stones.rs `laid`; none where its stoneMany_ is 0 (today's game).
//! uses: clusters, iceStands, iceYears, made/blocks, made/pieces, made/relief, stonesUnder, sums, world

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

// A cell's own number, 0 to 1; how stony its place is, how much a fresh crater threw there; how many gather there, of their mean (clusters.wgsl); whether
// something else may lie in it.
var<private> stoneU_: f32 = 2.0;
var<private> stoneBy_: vec4f = vec4f(0.0);
// How near it is to what stands on its ice; how bare that ice is, from what its land tells of its water (ice.wgsl `iceRead`); whether it is a glacier's or a
// sheet's at all, told 60 m under it, not cold ground's by a lake (1 where there is no water).
var<private> stoneBare_: f32 = 0.0;
var<private> stoneIced_: f32 = 0.0;
// What its land is to what broke off ice: 0 not read yet, 1 no ice, 2 ice, 3 the snow before a wall of it (glaciers.wgsl, told APRON_BARE_ bare, the more the nearer
// the wall, and nowhere across it, to a hair). There that wall's blocks lie, in heaps all along it and no towers, so many times as many of the small, and of the big, as elsewhere on ice.
var<private> stoneLand_: i32 = 0;
const FOOT_SHEDS_: vec2f = vec2f(4.0, 4.0);
// How near the wall, 0 to 1; how far across its glacier the place is told, by whoever asks (iceTold_), before that is put away.
var<private> stoneNears_: f32 = 1.0;
var<private> stoneAcross_: f32 = 0.0;
// Its warmest month, °C, as cold as its ice keeps it, and its rain, m a year: told by whoever asks, before `stoneHere_`.
var<private> stoneYear_: vec2f = vec2f(0.0);
var<private> stoneAt_: vec3f = vec3f(0.0);
var<private> stoneGroup_: f32 = 1.0;
var<private> stoneElse_: bool = true;

// How many lie in a cell, of 1, where so many would by their laws: `even` as they come, `many` in their groups.
fn stonesHere_(even: f32, many: f32) -> f32 {
  return stoneGathered_(even, many, stoneGroup_, select(GROUP_PEAK_.x, GROUP_PEAK_.y, fr.u_what == 1));
}
// As many as may lie in its cell at the most where its gravel is so much, of 1.
fn stoneMost_(gravel: f32) -> f32 {
  let t: vec4f = world_.stoneTop_[select(0, 1, fr.u_what == 1)];
  let many: f32 = fr.u_area * select(t.x * stoneBy_.x + t.y + t.z * stoneBy_.y, t.w, gravel > 0.45);
  // (On its ice, no other ground's: the more of the two.)
  let there: f32 = select(iceMost_(stoneBy_.z), 0.0, stoneLand_ == 1 || stoneLand_ == 3);
  let foot: f32 = select(select(FOOT_SHEDS_.x, FOOT_SHEDS_.y, fr.u_what == 1) * iceHeaps_(stoneBy_.z, stoneNears_), 0.0, stoneLand_ == 1 || stoneLand_ == 2 || world_.stoneIce_.z > 0.5);
  let ice: f32 = fr.u_area * select(world_.stoneIce_.x, world_.stoneIce_.y, fr.u_what == 1) * max(there, foot);
  return max(max(many, stonesHere_(0.0, many)), ice);
}
// Whether anything may lie in a cell: something else, or a stone, on gravel or off it, before its land is read. own: a number of its cell's own; free: no
// termite mound's.
fn stoneMay_(else_: bool, own: u32, free: bool, q: vec3f, up: vec3f) -> bool {
  stoneElse_ = else_;
  stoneU_ = 2.0;
  stoneLand_ = 0;
  stoneNears_ = 1.0;
  if (fr.u_what == 0 || world_.stoneMany_ <= 0.0 || !free) {
    return else_;
  }
  stoneU_ = f32(own >> 8u) / 16777216.0;
  stoneBy_ = vec4f(stonyPatch_(q), 0.0, 0.0, 1.0);
  if (world_.stoneIce_.x + world_.stoneIce_.y > 0.0) {
    stoneBy_.z = iceCrowd_(q);
    stoneAt_ = q;
  }
  let group: vec2f = gathered_(q).many;
  stoneGroup_ = select(group.x, group.y, fr.u_what == 1);
  if (world_.stoneTop_[0].z > 0.0) {
    stoneBy_.y = craterBlocks(q, up);
  }
  return else_ || stoneU_ < max(stoneMost_(0.0), stoneMost_(1.0));
}
// The same, its gravel known: what else lies there is none on gravel.
fn stoneStill_(gravel: f32) -> bool {
  stoneBare_ = clamp(0.25 * (-60.0 - lastWater.x), 0.0, 1.0);
  // (None in an open crack nor at its lip, told as little bare as can be: iceOpens.wgsl, made/pieces.wgsl.)
  let lip: bool = stoneBare_ > 0.002 && stoneBare_ < 0.03;
  stoneIced_ = select(0.0, 1.0, !lip && (lastWater.x < -59.0 || world_.stoneIce_.z > 0.5));
  stoneLand_ = select(1, 2, stoneIced_ > 0.5);
  let nears: f32 = (stoneBare_ - APRON_BARE_) / APRON_NEARS_;
  if (stoneIced_ > 0.5 && lastWater.x < -59.0 && abs(stoneAcross_) < 1e-5 && nears > -0.02 && nears < 1.02) {
    stoneLand_ = 3;
    stoneNears_ = clamp(nears, 0.0, 1.0);
  }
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

// How many of a kind's there are in a cell, of as many as its law has (stonesUnder.wgsl `stoneLies_`); big ones know no ring of frost's.
fn stoneThere_(pattern: i32, cover: i32, c: vec2i, f: vec2f, steep: f32, gravel: f32, seaOver: f32) -> f32 {
  var ring: f32 = 0.4;
  if (pattern == 5 && cover != 13 && fr.u_what != 1) {
    ring = frostRing_(c, f);
  }
  let many: f32 = stoneLies_(pattern, cover, steep, gravel, stoneBy_, seaOver, ring);
  // (No tower there, before its own wall.)
  if (stoneLand_ == 3 && pattern > 7) {
    return select(select(FOOT_SHEDS_.x, FOOT_SHEDS_.y, fr.u_what == 1) * iceHeaps_(stoneBy_.z, stoneNears_), 0.0, pattern == 8);
  }
  return many;
}
// Which stone lies in a cell, by its thing's number; what else would (kind) where none does, none of it on gravel. up: how its big forms and its own
// ground face the sky.
fn stoneHere_(kind: i32, cover: i32, c: vec2i, f: vec2f, up: vec2f, gravel: f32, seaOver: f32) -> i32 {
  let other: i32 = select(kind, -1, gravel > 0.45);
  if (fr.u_what == 0 || world_.stoneMany_ <= 0.0 || stoneU_ >= stoneMost_(gravel)) {
    return other;
  }
  let steep: vec2f = sqrt(max(vec2f(0.0), 1.0 - up * up)) / max(up, vec2f(1e-3));
  // (Under a wall of ice on steeper ground too: that wall in a cell's own slope left one of its blocks every 12 m.)
  let holds: vec2f = select(vec2f(0.9, 1.25), vec2f(1.3, 1.9), stoneLand_ == 3);
  let hold: f32 = fr.u_area * (1.0 - smoothstep(holds.x, holds.y, steep.y));
  if (cover == 0 && stoneBy_.z > 0.0) {
    let lasts: f32 = select(iceLasts_(stoneYear_.x, stoneYear_.y, stoneBare_), 1.0, world_.stoneIce_.z > 0.5);
    stoneBy_.w = stoneIced_ * lasts * iceBreaks_(stoneAt_, steep.x, stoneBare_);
  }
  // (Each kind's by its law, then those that gather as their groups have them.)
  var own: array<f32, 16>;
  var sum: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < 16; i++) {
    own[i] = 0.0;
    let r: vec4f = stoneRow_(i, 4);
    let sized: vec4f = stoneRow_(i, 0);
    let many: f32 = select(sized.z, sized.w, fr.u_what == 1);
    if (many > 0.0 && stoneOn_(r, cover)) {
      own[i] = hold * many * stoneThere_(i32(r.z) & 15, cover, c, f, steep.x, gravel, seaOver);
      sum += select(vec2f(own[i], 0.0), vec2f(0.0, own[i]), stoneGathers_(r));
    }
  }
  let by: f32 = stonesHere_(sum.x, sum.y) / max(1e-9, sum.y);
  var at: f32 = 0.0;
  for (var i: i32 = 0; i < 16; i++) {
    at += own[i] * select(1.0, by, stoneGathers_(stoneRow_(i, 4)));
    if (stoneU_ < at) {
      return stoneNumber_(i);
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
