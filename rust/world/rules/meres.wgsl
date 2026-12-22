//! uses: kit, lattice, made/blocks, made/globe, made/inputs, made/pieces, made/relief, made/rivers, relief, world

// A lake district's smallest lakes drawn near (9b, q; the owner: the same lakes from orbit and on the ground). A district's lakes come in three sizes,
// 16, 4 and 1 km apart, each some 0.165 of its land where there is one (tileShapes.wgsl districtLake); a level of the map draws a lake only where it is
// wider than its cells, so the finest level (some 460 m a cell on world 3000) drew none of the smallest, 150 to 300 m from their middle to their shore,
// on a world over some 6,140 km of radius, and fewer the bigger the world: from afar their share was laid over the land (fromHigh.wgsl pondsFar), near
// nothing. Here the near land draws those its finest level leaves out (meres), by the same rule as the map's lakes: one in a cell of a lattice 1 km
// apart where its hash is under twice its district's share, its radius 0.15 to 0.3 of the lattice, its shore ragged by a noise its kind's (the ice's
// more than the frozen ground's), the ice's deeper and with islands; none where its middle is in the map's water, by its lakes (where they still calm
// the land: so that none meets one), in mountains or 2 m or less over its sea, nor where one of higher rank is so near that their water would
// meet. Each lies at one level, its ground's at its middle with its broadest hills (the map's height there, its rolling land and its hills of 2 km
// and more, as the near land has them), its water flat over its floor; its finer hills calmed round it to its level, at most some 8 % steep (its
// hollow, as a kettle's or a thaw lake's), its ground as the map's lakes have theirs (lakeGround: hollows filled, rises held to a slope of 12 %),
// its finest bumps none at its water's edge and whole 2 m over it, as by the map's water; its land let be towards another's. Walked into as any
// lake (landAt, so heightAt and bedAt on the processor too). Where it lies is told in the planet's own ways, not its map's, which are read aside (placeBy): so that its middle's
// place, its level and its land round it are worked out alike from each of its points. Where a piece's points are too far apart to hold one, none, and
// the near paint lays their share over its land as the far land does (meresPaint.wgsl). With world_.meres_ none, today's land.

// Its district there, as the map's tiles keep it (tile.wgsl besideOf): how much of it is lake, of what kind (1 the ice's, 2 the frozen ground's, 0 none).
var<private> mereShare_: f32 = 0.0;
var<private> mereKind_: f32 = 0.0;
// The most of a district's share kept, in 63 steps.
const MERE_SHARE_: f32 = 0.126;
// The lattice's cells, m; its lakes' hashes' salts, the map's (2053 + 31 * 2); how far round its shore a mere holds its land besides 0.8 of its radius,
// m, and its hills' hollow further at most (mereHills): its land within some 1,200 m of its middle, two of the lattice's cells at its faces' corners.
const MERE_G_: f32 = 1000.0;
const MERE_SALT_: i32 = 2115;
const MERE_HOLDS_: f32 = 60.0;
const MERE_REACH_: f32 = 300.0;
// How much of mountains its middle may be in at most (its map's fourth number, as landAt's up has it): where its finer crests of 860 and 340 m
// stand some 10 m high at most.
const MERE_MOUNTAINS_: f32 = 0.08;
// The map's finest level's cells along a face's side (tiles: 96 times 4 to the 4th).
const MERE_FINEST_: f32 = 24576.0;

// Before waterThere reads the cells round a place (rivers: its read for its rivers alone, a little aside: not kept).
fn meresCleared(rivers: bool) {
  if (world_.meres_ > 0.0 && !rivers) {
    mereShare_ = 0.0;
    mereKind_ = 0.0;
  }
}

// What it reads of a cell round it: b which of its rivers' layers, o which of the nine (the middle's (1, 1), the nearest), by its weight, z that layer's third.
fn meresRead(rivers: bool, b: i32, o: vec2i, by: f32, z: f32) {
  if (world_.meres_ <= 0.0 || rivers) {
    return;
  }
  let kept: f32 = z - 64.0 * floor(z / 64.0);
  if (b == 1) {
    mereShare_ += by * kept * (MERE_SHARE_ / 63.0);
  }
  if (b == 2 && o.x == 1 && o.y == 1) {
    mereKind_ = kept;
  }
}

// (As the map's lakes': tileShapes.wgsl hashed, noise.wgsl noise3, the same numbers under names of their own.)
fn mereHash(c: i32, n: i32) -> f32 {
  let h: u32 = ((u32(c + 1) * 0x9e3779b1u) ^ (u32(n) * 0x632be5abu)) * 0x85ebca6bu;
  return f32(h) / 4294967296.0;
}

fn mereHash3(i: vec3i, n: i32) -> f32 {
  var h: u32 = (((u32(i.x) * 374761393u) ^ (u32(i.y) * 668265263u)) ^ (u32(i.z) * 2246822519u)) ^ (u32(n) * 1274126177u);
  h = (h ^ (h >> 13u)) * 1103515245u;
  return f32(h ^ (h >> 16u)) / 4294967296.0;
}

fn mereNoise(p: vec3f, n: i32) -> f32 {
  let i: vec3i = vec3i(floor(p));
  var u: vec3f = p - floor(p);
  u = u * u * (3.0 - 2.0 * u);
  let a: f32 = mix(mereHash3(i, n), mereHash3(i + vec3i(1, 0, 0), n), u.x);
  let b: f32 = mix(mereHash3(i + vec3i(0, 1, 0), n), mereHash3(i + vec3i(1, 1, 0), n), u.x);
  let c: f32 = mix(mereHash3(i + vec3i(0, 0, 1), n), mereHash3(i + vec3i(1, 0, 1), n), u.x);
  let e: f32 = mix(mereHash3(i + vec3i(0, 1, 1), n), mereHash3(i + vec3i(1, 1, 1), n), u.x);
  return mix(mix(a, b, u.y), mix(c, e, u.y), u.z);
}

// The cube's face a way is on and where on it (cube.wgsl wayFace, faceVec: the map's tiles' faces).
fn mereFace(d: vec3f) -> vec3f {
  let a: vec3f = abs(d);
  if (a.x >= a.y && a.x >= a.z) {
    return vec3f(0.5 + 0.5 * vec2f(select(d.z, -d.z, d.x > 0.0), -d.y) / a.x, select(1.0, 0.0, d.x > 0.0));
  }
  if (a.y >= a.z) {
    return vec3f(0.5 + 0.5 * vec2f(d.x, select(-d.z, d.z, d.y > 0.0)) / a.y, select(3.0, 2.0, d.y > 0.0));
  }
  return vec3f(0.5 + 0.5 * vec2f(select(-d.x, d.x, d.z > 0.0), -d.y) / a.z, select(5.0, 4.0, d.z > 0.0));
}

fn mereFaceVec(face: i32, a: f32, b: f32) -> vec3f {
  if (face == 0) {
    return vec3f(1.0, -b, -a);
  }
  if (face == 1) {
    return vec3f(-1.0, -b, a);
  }
  if (face == 2) {
    return vec3f(a, 1.0, b);
  }
  if (face == 3) {
    return vec3f(a, -1.0, -b);
  }
  if (face == 4) {
    return vec3f(a, -b, 1.0);
  }
  return vec3f(-a, -b, -1.0);
}

// The mere by a place, if any: how much of it a piece so fine holds (0: none), its level (less from_), how far outside its shore (under 0, in it), m,
// how deep at most there, its island's knob, how far round it it holds its land.
var<private> mereHeld_: f32 = 0.0;
var<private> mereLevel_: f32 = 0.0;
var<private> mereOff_: f32 = 0.0;
var<private> mereDeep_: f32 = 0.0;
var<private> mereKnob_: f32 = 0.0;
var<private> mereHolds_: f32 = 0.0;

// Its lattice's meres near the way dm (the map's frame), two cells either way, as districtLake has a lake by a place (one whose place is past its
// face's edge: none, as the map's): the nearest whose land reaches here, mereHeld_ 1 where one is found, its radius and place left in mereR_ and
// mereAtSt_. Its land let be towards where another's is as near (mereBorder_), so that none ends at a step.
var<private> mereR_: f32 = 0.0;
var<private> mereAtSt_: vec2f = vec2f(0.0);
var<private> mereBorder_: f32 = 1.0;

// One of the lattice's cells (i, j, on a face of n a side): its mere's place on the face, radius (m) and rank, if it has one (its radius 0: none, or
// one the finest level of the map draws itself).
fn mereOf(face: i32, i: i32, j: i32, n: i32) -> vec4f {
  let G: f32 = f32(n);
  if (i < 0 || j < 0 || i >= n || j >= n) {
    return vec4f(0.0);
  }
  let id: i32 = (face * n + j) * n + i;
  if (mereHash(id, MERE_SALT_) > 2.0 * mereShare_) {
    return vec4f(0.0);
  }
  let r: f32 = MERE_G_ * (0.15 + 0.15 * mereHash(id, MERE_SALT_ + 3));
  let box: f32 = 1.5 * world_.R_ / MERE_FINEST_;
  if (MERE_G_ >= 2.0 * box && r >= 0.8 * box) {
    return vec4f(0.0);
  }
  return vec4f((vec2f(f32(i), f32(j)) + vec2f(mereHash(id, MERE_SALT_ + 1), mereHash(id, MERE_SALT_ + 2))) / G, r, mereHash(id, MERE_SALT_ + 5));
}

// Metres a step of a face's ways is at a place st on it, each way (as districtLake's).
fn mereSteps(st: vec2f) -> vec2f {
  let ab: vec2f = 2.0 * st - 1.0;
  return world_.R_ * 2.0 * sqrt(1.0 + vec2f(ab.y * ab.y, ab.x * ab.x)) / (1.0 + dot(ab, ab));
}

// Whether a mere (mereOf's, in cell i, j) gives way to one of higher rank so near that their water would meet or their shores come within 100 m:
// none then, so that each lake has one level.
fn mereGivesWay(face: i32, i: i32, j: i32, n: i32, own: vec4f) -> bool {
  let js: vec2f = mereSteps(own.xy);
  for (var k: i32 = 0; k < 25; k++) {
    let o: vec4f = mereOf(face, i + k % 5 - 2, j + k / 5 - 2, n);
    if (k != 12 && o.z > 0.0 && o.w < own.w && length((o.xy - own.xy) * js) < 1.3 * (own.z + o.z) + 100.0) {
      return true;
    }
  }
  return false;
}

fn mereNearest(dm: vec3f) -> i32 {
  let n: i32 = i32(world_.meres_);
  let fs: vec3f = mereFace(dm);
  let face: i32 = i32(fs.z);
  let js: vec2f = mereSteps(fs.xy);
  let cell: vec2i = vec2i(floor(fs.xy * world_.meres_));
  let ice: bool = mereKind_ < 1.5;
  var nearest: f32 = 1e9;
  var next: f32 = 1e9;
  for (var k: i32 = 0; k < 25; k++) {
    let i: i32 = cell.x + k % 5 - 2;
    let j: i32 = cell.y + k / 5 - 2;
    let m: vec4f = mereOf(face, i, j, n);
    let r: f32 = m.z;
    let holds: f32 = 0.8 * r + MERE_HOLDS_;
    if (r <= 0.0 || length((m.xy - fs.xy) * js) > 1.3 * r + holds + MERE_REACH_) {
      continue;
    }
    let edge: f32 = length((m.xy - fs.xy) * js) / r + select(0.15, 0.55, ice) * (mereNoise(dm * (world_.R_ / (0.6 * r)), 2057) - 0.5);
    let off: f32 = (edge - 1.0) * r;
    if (off >= holds + MERE_REACH_ || off >= next || mereGivesWay(face, i, j, n, m)) {
      continue;
    }
    if (off >= nearest) {
      next = off;
      continue;
    }
    next = nearest;
    nearest = off;
    let deep: f32 = select(0.0, select(1.0 + 2.0 * mereHash((face * n + j) * n + i, MERE_SALT_ + 4), 4.0 + 16.0 * mereHash((face * n + j) * n + i, MERE_SALT_ + 4), ice) * (1.0 - edge * edge), edge < 1.0);
    var t: f32 = 0.0;
    if (ice && edge < 1.0) {
      t = mereNoise(dm * (world_.R_ / (0.25 * r)), 2065);
    }
    mereOff_ = off;
    mereDeep_ = deep * (1.0 - smoothstep(0.7, 0.8, t));
    mereKnob_ = 20.0 * max(0.0, t - 0.8);
    mereHolds_ = holds;
    mereR_ = r;
    mereAtSt_ = m.xy;
    mereHeld_ = 1.0;
  }
  mereBorder_ = smoothstep(0.0, 100.0, next - nearest);
  return face;
}

// Its middle's water, as the map's tile there has it once mapThere has found it (waterThere's first reads): its surface (far under where none), how
// much of its relief its lakes let be there.
fn mereMiddle() -> vec2f {
  if (read_ < 0 || isDry() > 0.5) {
    return vec2f(-30000.0, 1.0);
  }
  let z: i32 = read_ + 128;
  let a: f32 = mix(mix(fetch_u_tiles(vec3i(readAt_, z), 0).x, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 0), z), 0).x, readIn_.x), mix(fetch_u_tiles(vec3i(readAt_ + vec2i(0, 1), z), 0).x, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 1), z), 0).x, readIn_.x), readIn_.y);
  let mid: vec2i = clamp(readAt_ + vec2i(step(vec2f(0.5), readIn_)), vec2i(1), vec2i(64));
  let t: vec2f = vec2f(readAt_ - mid) + readIn_;
  let wx: vec3f = vec3f(0.5 * (0.5 - t.x) * (0.5 - t.x), 0.75 - t.x * t.x, 0.5 * (0.5 + t.x) * (0.5 + t.x));
  let wy: vec3f = vec3f(0.5 * (0.5 - t.y) * (0.5 - t.y), 0.75 - t.y * t.y, 0.5 * (0.5 + t.y) * (0.5 + t.y));
  var calm: f32 = 0.0;
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let o: vec2i = vec2i(k % 3, k / 3);
    let v: vec4f = fetch_u_tiles(vec3i(mid + o - 1, z + 128), 0);
    calm += wx[o.x] * wy[o.y] * (v.z - 64.0 * floor(v.z / 64.0)) / 63.0;
  }
  return vec2f(a, calm);
}

// The mere by a place: d its way (the gate's land's frame), own its step from the frame's middle (m), w its map's water there (landAt's, less
// from_), px the spacing of what draws it (m), level its map's level, gate how far from the gate (m: none within 500 m of it). Where the map is read
// is put back as it was.
fn mereAt(d: vec3f, own: vec3f, w: Water_, px: f32, level: i32, gate: f32) {
  mereHeld_ = 0.0;
  if (world_.meres_ <= 0.0 || mereShare_ <= 0.0 || mereKind_ < 0.5 || w.a.x > -1000.0) {
    return;
  }
  let face: i32 = mereNearest(fr.u_toMap * d);
  if (mereHeld_ <= 0.0) {
    return;
  }
  let kept: vec4f = vec4f(way_, readCell_);
  let keptAt: vec4i = vec4i(axis_, read_, readAt_);
  let keptIn: vec4f = vec4f(local_, readIn_);
  let middle: vec3f = transpose(fr.u_toMap) * normalize(mereFaceVec(face, 2.0 * mereAtSt_.x - 1.0, 2.0 * mereAtSt_.y - 1.0));
  let x: vec3f = own + world_.R_ * (middle - d);
  placeBy(x);
  let there: vec4f = mapThere(level);
  let water: vec2f = mereMiddle();
  way_ = kept.xyz;
  readCell_ = kept.w;
  axis_ = keptAt.x;
  read_ = keptAt.y;
  readAt_ = keptAt.zw;
  local_ = keptIn.xy;
  readIn_ = keptIn.zw;
  let land: vec2f = vec2f(there.w * fr.u_land.y, ruggedHere(x, there + vec4f(fr.u_high, 0.0, 0.0, 0.0)));
  if (there.x + fr.u_high <= 2.0 || water.x > -1000.0 || water.y < 0.999 || land.x > MERE_MOUNTAINS_) {
    mereHeld_ = 0.0;
    return;
  }
  // (Its ground there with its broadest hills, landAt's: its finer ones calmed round it.)
  mereHill_ = mereBroad(x, land, 0.44 * px);
  mereLevel_ = there.x + shored(overWater(there.x + fr.u_high, water.x, water.y), midHere(x, 0.44 * px) * water.y, mereHill_, mereHill_);
  mereHeld_ = smoothstep(1.0, 2.0, mereR_ / max(px, 1e-3)) * smoothstep(500.0, 1500.0, gate) * mereBorder_;
}

// Its broadest hills at a step q from the frame's middle (m), its map's land (landAt's up) there and a piece so fine (relief.wgsl reliefOf's, the
// same, down to its crests of 2.1 km: its rolling hills of 1.9 km, its crests of 9 and 3.7 km where its land is rugged, its ranges' and its
// mountains' of 25.6, 5.2 and 2.1 km where there are some): what its finer ones rise and fall about, by a mere so many some 860, 620, 340 and 210 m
// across, and as many under it as over it.
var<private> mereHill_: f32 = 0.0;

fn mereBroad(q: vec3f, land_: vec2f, px: f32) -> f32 {
  if (hilly_() <= 0.0) {
    return 0.0;
  }
  let land: vec2f = land_ * hilly_();
  let hk: f32 = (0.45 + 0.55 * smoothstep(0.0, 0.6, land.x)) * hilly_();
  let A: vec4f = softFrom_(latticeIf_(Q_LAT_[0], R_ALL_[Q_LAT_[0]], SIZE_ALL_[Q_LAT_[0]], q, Q_SEED_[0], px, 0), 1900.0, px);
  var h: f32 = hk * 400.0 * (A.x - 0.34);
  var sq: f32 = sq_(hk * 400.0, A.yzw);
  if (land.x <= 0.0 && land.y <= 0.0) {
    return h;
  }
  let w0: vec4f = softFrom_(latticeIf_(Q_LAT_[1], R_ALL_[Q_LAT_[1]], SIZE_ALL_[Q_LAT_[1]], q, Q_SEED_[1], px, 1), 3900.0, px);
  let w1: vec4f = softFrom_(latticeIf_(Q_LAT_[2], R_ALL_[Q_LAT_[2]], SIZE_ALL_[Q_LAT_[2]], q, Q_SEED_[2], px, 2), 3900.0, px);
  let w2: vec4f = softFrom_(latticeIf_(Q_LAT_[3], R_ALL_[Q_LAT_[3]], SIZE_ALL_[Q_LAT_[3]], q, Q_SEED_[3], px, 3), 3900.0, px);
  let w: vec3f = q + 2600.0 * (vec3f(w0.x, w1.x, w2.x) - 0.5);
  let J: mat3x3f = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0) + 2600.0 * transpose(mat3x3f(w0.yzw, w1.yzw, w2.yzw));
  if (land.y > 0.0) {
    let a: vec4f = crestFrom_(latticeIf_(W_LAT_[0], R_ALL_[W_LAT_[0]], SIZE_ALL_[W_LAT_[0]], w, W_SEED_[0], px, 7), 9000.0, px, J);
    let b: vec4f = crestFrom_(latticeIf_(W_LAT_[1], R_ALL_[W_LAT_[1]], SIZE_ALL_[W_LAT_[1]], w, W_SEED_[1], px, 8), 3700.0, px, J);
    h += land.y * 420.0 * (0.6 * a.x + 0.4 * b.x - 0.648);
    sq += sq_(land.y * 420.0 * 0.6, transpose(J) * a.yzw) + sq_(land.y * 420.0 * 0.4, transpose(J) * b.yzw);
  }
  if (land.x > 0.0) {
    let G: vec4f = crestFrom_(rangesRead_(w, land, px), 25600.0, px, J);
    h += land.x * world_.ranges_ * (G.x - 0.648);
    sq += sq_(land.x * world_.ranges_, transpose(J) * G.yzw);
    let mx: f32 = land.x * roughBy_(G.x, land);
    let C: vec4f = crestFrom_(latticeIf_(W_LAT_[2], R_ALL_[W_LAT_[2]], SIZE_ALL_[W_LAT_[2]], w, W_SEED_[2], px, 9), 5200.0, px, J);
    h += mx * 2500.0 * (0.17 + 0.38 * C.x * C.x);
    sq += sq_(mx * 2500.0 * 0.76 * C.x, transpose(J) * C.yzw);
    let S: vec4f = crestFrom_(latticeIf_(W_LAT_[3], R_ALL_[W_LAT_[3]], SIZE_ALL_[W_LAT_[3]], w, W_SEED_[3], px, 10), 2100.0, px, J);
    h += mx * 2500.0 * 0.25 * (0.3 + 0.7 * C.x) * (0.648 + held_(sq) * (S.x - 0.648));
  }
  return h;
}

// Its hills (hilly's) calmed round its mere to its broadest there (its level's): to them at its shore, all of them from as far as it holds its land,
// or as far as they let its ground rise or fall from there at some 8 % (its hollow, as a kettle's or a thaw lake's), MERE_REACH_ further at most.
// How far that is kept for mereGround.
var<private> mereReach_: f32 = 0.0;

fn mereHills(hills: vec2f) -> vec2f {
  if (mereHeld_ <= 0.0) {
    return hills;
  }
  mereReach_ = mereHolds_ + min(abs(hills.x - mereHill_) / 0.08, MERE_REACH_);
  return mereHill_ + (hills - mereHill_) * mix(1.0, smoothstep(0.0, mereReach_, mereOff_), mereHeld_);
}

// Its ground h (less from_, its relief laid, its finest bumps not yet) in its mere and round it, as the map's lakes have theirs (tileShapes.wgsl
// lakeGround): its floor under its level, its island's knob over it; round it, its rises held to a slope of 12 % from its shore and its hollows
// filled, from half as far as it holds its land falling at 12 %; its own ground again from three quarters of its hills' reach to all of it.
fn mereGround(h: f32) -> f32 {
  if (mereHeld_ <= 0.0) {
    return h;
  }
  let level: f32 = mereLevel_;
  let off: f32 = mereOff_;
  var g: f32 = select(level - max(0.2, mereDeep_), level + mereKnob_, mereKnob_ > 0.0);
  if (off >= 0.0) {
    let low: f32 = level + min(0.6, 0.03 * off) - 0.12 * max(0.0, off - 0.5 * mereHolds_);
    g = mix(min(level + 0.6 + 0.12 * off, max(low, h)), h, smoothstep(0.75 * mereReach_, mereReach_, off));
  }
  return mix(h, g, mereHeld_);
}

// How much of its finest bumps, its frost's cracks and its peat's gullies its ground h (mereGround's) keeps by its mere: none at its level and
// under it, all of them 2 m over it (as by the map's water: landAt's over) and from as far as its hills are calmed.
fn mereShore(h: f32) -> f32 {
  if (mereHeld_ <= 0.0) {
    return 1.0;
  }
  return mix(1.0, clamp((h - mereLevel_) / 2.0, 0.0, 1.0), mereHeld_ * (1.0 - smoothstep(0.75 * mereReach_, mereReach_, mereOff_)));
}

// Its water as waterOn reads it: its mere's level its surface there.
fn mereWater(w: Water_) -> Water_ {
  var out: Water_ = w;
  if (mereHeld_ > 0.0) {
    out.a.x = max(w.a.x, mereLevel_ + fr.u_high);
  }
  return out;
}

// What waterOn made of it (its ground, its water's surface, how deep, whether a river's): none of its mere's outside its shore, so that no hollow round
// it is filled from it, and how far under its ground the water would be told as it rises from its shore.
fn mereWet(wet: vec4f) -> vec4f {
  if (mereHeld_ <= 0.0 || mereOff_ < 0.0 || wet.w > 0.5) {
    return wet;
  }
  let deep: f32 = min(wet.z, -0.05 - 0.03 * mereOff_);
  return vec4f(wet.x, select(-30000.0, wet.y, deep > 0.0), deep, wet.w);
}
