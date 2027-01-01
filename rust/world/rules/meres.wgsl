//! uses: forms, gullies, kit, lattice, lined, made/blocks, made/globe, made/inputs, made/pieces, made/relief, made/riverBends, made/rivers, oldBends, overBeds, relief, thaw, world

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
// its finest bumps none at its water's edge and whole 2 m over it, as by the map's water; its land let be towards another's; by the edge of its district it
// draws back from its shore till there is none (mereThere_). Walked into as any
// lake (landAt, so heightAt and bedAt on the processor too). Where it lies is told in the planet's own ways, not its map's, which are read aside (placeBy): so that its middle's
// place, its level and its land round it are worked out alike from each of its points. Where a piece's points are too far apart to hold one, none, and
// the near paint lays their share over its land as the far land does (meresPaint.wgsl). With world_.meres_ none, today's land.

// Its district there, as the map's tiles keep it (tile.wgsl besideOf): how much of it is lake, and how much of that the ice's, the rest the frozen ground's (a cell's
// kind 1 or 2, 0 none), all of it between its cells: by its nearest cell's kind alone, a lake changed its shape along the line between two.
var<private> mereShare_: f32 = 0.0;
var<private> mereIced_: f32 = 0.0;
var<private> mereCell_: f32 = 0.0;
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
    mereIced_ = 0.0;
  }
}

// What it reads of a cell round it: b which of its rivers' layers, one after another, o which of the nine, by its weight, z that layer's third.
fn meresRead(rivers: bool, b: i32, o: vec2i, by: f32, z: f32) {
  if (world_.meres_ <= 0.0 || rivers) {
    return;
  }
  let kept: f32 = z - 64.0 * floor(z / 64.0);
  if (b == 1) {
    mereCell_ = by * kept * (MERE_SHARE_ / 63.0);
  }
  if (b == 2 && kept > 0.5) {
    mereShare_ += mereCell_;
    mereIced_ += select(0.0, mereCell_, kept < 1.5);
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

// How much of a cell's mere there is, 0 to 1, by the share of lake where one stands: whole up to that share, then less and less, not at once. A mere was there or not by the share
// at each place of its own land, and where that passed its number its hollow ended in a wall, up to 15 m high (ticket 116).
const MERE_FADES_: f32 = 0.05;
fn mereThere_(id: i32) -> f32 {
  let share: f32 = 2.0 * mereShare_;
  return clamp((share - mereHash(id, MERE_SALT_)) / clamp(share, 1e-6, MERE_FADES_) + 1.0, 0.0, 1.0);
}

// One of the lattice's cells (i, j, on a face of n a side): its mere's place on the face, radius (m) and rank, if it has one (its radius 0: none, or
// one the finest level of the map draws itself). Its rank is its fourth; how much of it there is where one stands: mereThere_.
fn mereOf(face: i32, i: i32, j: i32, n: i32) -> vec4f {
  let G: f32 = f32(n);
  if (i < 0 || j < 0 || i >= n || j >= n) {
    return vec4f(0.0);
  }
  let id: i32 = (face * n + j) * n + i;
  if (mereThere_(id) <= 0.0) {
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

// How much of a mere (mereOf's, in cell i, j) is left by those of higher rank so near that their water would meet or their shores come within 300 m:
// none by a whole one, so that each lake has one level.
fn mereLeft_(face: i32, i: i32, j: i32, n: i32, own: vec4f) -> f32 {
  var left: f32 = mereThere_((face * n + j) * n + i);
  let js: vec2f = mereSteps(own.xy);
  for (var k: i32 = 0; k < 25; k++) {
    let o: vec4f = mereOf(face, i + k % 5 - 2, j + k / 5 - 2, n);
    if (k != 12 && o.z > 0.0 && o.w < own.w && length((o.xy - own.xy) * js) < 1.3 * (own.z + o.z) + 300.0) {
      left = min(left, 1.0 - mereThere_((face * n + j + k / 5 - 2) * n + i + k % 5 - 2));
    }
  }
  return left;
}

fn mereNearest(dm: vec3f) -> i32 {
  let n: i32 = i32(world_.meres_);
  let fs: vec3f = mereFace(dm);
  let face: i32 = i32(fs.z);
  let js: vec2f = mereSteps(fs.xy);
  let cell: vec2i = vec2i(floor(fs.xy * world_.meres_));
  let ice: f32 = mereIced_ / max(mereShare_, 1e-9);
  // (How far off each is by how far its land goes, 1 at its end, where one more or less in the list is nothing.)
  var nearest: f32 = 1.0;
  var next: f32 = 1.0;
  for (var k: i32 = 0; k < 25; k++) {
    let i: i32 = cell.x + k % 5 - 2;
    let j: i32 = cell.y + k / 5 - 2;
    let m: vec4f = mereOf(face, i, j, n);
    let r: f32 = m.z;
    let holds: f32 = 0.8 * r + MERE_HOLDS_;
    let ends: f32 = holds + MERE_REACH_;
    if (r <= 0.0 || length((m.xy - fs.xy) * js) > 1.3 * r + ends) {
      continue;
    }
    var edge: f32 = length((m.xy - fs.xy) * js) / r + mix(0.15, 0.55, ice) * (mereNoise(dm * (world_.R_ / (0.6 * r)), 2057) - 0.5);
    if ((edge - 1.0) * r >= next * ends) {
      continue;
    }
    // (The less of it there is, the further its shore draws back, till none of its land is held.)
    edge += (1.0 - mereLeft_(face, i, j, n, m)) * (1.0 + mix(0.075, 0.275, ice) + ends / r);
    let off: f32 = (edge - 1.0) * r;
    let share: f32 = off / ends;
    if (share >= next) {
      continue;
    }
    if (share >= nearest) {
      next = share;
      continue;
    }
    next = nearest;
    nearest = share;
    let deeper: f32 = mereHash((face * n + j) * n + i, MERE_SALT_ + 4);
    let deep: f32 = select(0.0, mix(1.0 + 2.0 * deeper, 4.0 + 16.0 * deeper, ice) * (1.0 - edge * edge), edge < 1.0);
    var t: f32 = 0.0;
    if (ice > 0.0 && edge < 1.0) {
      t = ice * mereNoise(dm * (world_.R_ / (0.25 * r)), 2065);
    }
    // (Its islands' sides no steeper than one climbs, and none by its shore, where one ended as a step.)
    mereOff_ = off;
    mereDeep_ = deep * (1.0 - smoothstep(0.55, 0.8, t));
    mereKnob_ = 20.0 * max(0.0, t - 0.8) * smoothstep(0.0, 0.3, 1.0 - edge);
    mereHolds_ = holds;
    mereR_ = r;
    mereAtSt_ = m.xy;
    mereHeld_ = 1.0;
  }
  // (Slowly from its shore to half way to the other's, whose land ends in its turn: within 50 m, a cliff stood between two of them, ticket 148.)
  mereBorder_ = select(mix(smoothstep(0.0, 1.0, (next - nearest) / max(next + nearest, 1e-3)), smoothstep(0.0, 0.2, next - nearest), smoothstep(0.5, 1.0, next)), 1.0, nearest <= 0.0);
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
  let wx: vec3f = nineBy_(readAt_.x, mid.x, readIn_.x);
  let wy: vec3f = nineBy_(readAt_.y, mid.y, readIn_.y);
  var calm: f32 = 0.0;
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let o: vec2i = vec2i(k % 3, k / 3);
    let v: vec4f = fetch_u_tiles(vec3i(mid + o - 1, z + 128), 0);
    calm += wx[o.x] * wy[o.y] * (v.z - 64.0 * floor(v.z / 64.0)) / 63.0;
  }
  return vec2f(a, calm);
}

// Over how much more than a river draws land in is a mere by it there or not, m.
const MERE_CLEAR_: f32 = 100.0;
// The river nearest a mere's middle x (its step from the frame's middle, m), read a little aside as the land by it reads it (landAt's last reading): how far off its bed's edge, m; its line,
// m over its sea; how much it holds of its land; half its width, m. (Its middle knew of none: a mere stood at its hill's height by a stream, whose valley was then cut down through it to that
// stream's line, and its water was left in the air on teeth of the mesh, up to 100 m over the land beside it: world 14, 16.46 S 141.45 E, ticket 223.)
fn mereRiver_(x: vec3f, level: i32) -> vec4f {
  local_ += bendsAt(x);
  let there: vec4f = mapThere(level);
  if (read_ < 0 || there.x < -20000.0) {
    return vec4f(0.0);
  }
  let mid: vec2i = clamp(readAt_ + vec2i(step(vec2f(0.5), readIn_)), vec2i(1), vec2i(64));
  let wx: vec3f = nineBy_(readAt_.x, mid.x, readIn_.x);
  let wy: vec3f = nineBy_(readAt_.y, mid.y, readIn_.y);
  var some: f32 = 0.0;
  var held: f32 = 0.0;
  var off: vec2f = vec2f(0.0);
  var runs: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let o: vec2i = vec2i(k % 3, k / 3);
    let v: vec4f = fetch_u_tiles(vec3i(mid + o - 1, read_ + 256), 0);
    if (v.y > 0.0) {
      let by: f32 = wx[o.x] * wy[o.y];
      let wide: f32 = floor(v.y / 128.0);
      some += by;
      held += by * holds_((v.y - 128.0 * wide) / 127.0);
      off += by * vec2f(v.x, abs(v.x));
      runs += by * vec2f(floor(v.z / 64.0) / 8.0 - 12000.0, 0.1 * wide);
    }
  }
  if (some <= 0.0) {
    return vec4f(0.0);
  }
  off /= some;
  runs /= some;
  // (Of one river, as far as it is; of two, either hand of it, as far as they are on the mean, less what cells on both sides of one say too much.)
  return vec4f(max(abs(off.x), off.y - 0.75 * world_.R_ / MERE_FINEST_) - bedOf(runs.y, 0.0) - bankOf(runs.y) / 0.35, runs.x, held, runs.y);
}

// Which of its kinds is nearest a place, mereAt's: a district's, a frozen plain's (mereThawed_) or a river's old bend (mereOld_); the step from the frame's middle to its middle, m.
var<private> mereOld_: bool = false;
var<private> mereThawed_: bool = false;

fn mereWhich_(d: vec3f, own: vec3f, w: Water_, px: f32, mean: f32, summer: f32) -> vec3f {
  // (The sea's level is told some 200 km inland, over land that stands dry: no water for a river's old bends, or none lay on a coast's plains. Its other small lakes keep off it.)
  let told: bool = w.a.x > -0.5;
  var x: vec3f = vec3f(0.0);
  if (!told && world_.meres_ > 0.0 && mereShare_ > 0.0) {
    let face: i32 = mereNearest(fr.u_toMap * d);
    x = own + world_.R_ * (transpose(fr.u_toMap) * normalize(mereFaceVec(face, 2.0 * mereAtSt_.x - 1.0, 2.0 * mereAtSt_.y - 1.0)) - d);
  }
  // (Fewer to none where a district has lakes of its own, whose land would end across them.)
  let thaws: f32 = frozenPlain_(mean, summer, 0.0) * (1.0 - smoothstep(0.0, 0.01, mereShare_));
  mereThawed_ = !told && mereHeld_ <= 0.0 && thaws > 0.0 && px < 60.0 && length(uphill_) < 0.1;
  if (mereThawed_) {
    let north: vec3f = transpose(fr.u_toMap) * vec3f(0.0, 1.0, 0.0);
    x = thawNearest_(own, d, normalize(north - d * dot(north, d) + vec3f(1e-6, 0.0, 0.0)), thaws);
    mereMost_ = 60.0;
  }
  // (A river's old bends, where there is neither: oldBends.wgsl.)
  // (Fewer to none towards both, not at once: one was cut where a frozen plain began.)
  let olds: f32 = world_.ownForms_ * (1.0 - smoothstep(0.05, 0.1, length(uphill_))) * (1.0 - smoothstep(0.0, 0.01, mereShare_)) * max(smoothstep(-3.0, -2.0, mean), 1.0 - smoothstep(-3.0, -2.0, summer));
  mereOld_ = world_.meres_ > 0.0 && mereHeld_ <= 0.0 && !mereThawed_ && olds > 0.0 && px < 60.0 && isDry() <= 0.5 && oldBendsBy_(w, olds);
  if (mereOld_) {
    x = oldNearest_(own, d);
    mereMost_ = 160.0;
  }
  return x;
}

// The mere by a place: d its way (the gate's land's frame), own its step from the frame's middle (m), w its map's water there (landAt's, less
// from_), px the spacing of what draws it (m), level its map's level, gate how far from the gate (m: none within 500 m of it). Where the map is read
// is put back as it was.
// A frozen plain's lakes the same, where no other is (thaw.wgsl): mean and summer, its climate's, °C; rains, how much rain its year takes from its warmest months (landAt's).
fn mereAt(d: vec3f, own: vec3f, w: Water_, px: f32, level: i32, gate: f32, mean: f32, summer: f32, rains: f32) {
  mereHeld_ = 0.0;
  formFloor_ = 0.0;
  mereMost_ = MERE_REACH_;
  mereUnder_ = 0.0;
  if (w.a.x > 0.5) {
    return;
  }
  let x: vec3f = mereWhich_(d, own, w, px, mean, summer);
  let old: bool = mereOld_;
  if (mereHeld_ <= 0.0) {
    return;
  }
  let kept: vec4f = vec4f(way_, readCell_);
  let keptAt: vec4i = vec4i(axis_, read_, readAt_);
  let keptIn: vec4f = vec4f(local_, readIn_);
  let keptTile: vec3i = readTile_;
  placeBy(x);
  let there: vec4f = mapThere(level);
  let water: vec2f = mereMiddle();
  let thereAt: vec2i = readAt_;
  let thereIn: vec2f = readIn_;
  let thereRead: i32 = read_;
  let thereTile: vec3i = readTile_;
  let river: vec4f = mereRiver_(x, level);
  var offs: vec3f = vec3f(river.x);
  if (old) {
    placeBy(oldAside_);
    offs.y = mereRiver_(oldAside_, level).x;
    placeBy(oldAlong_);
    offs.z = mereRiver_(oldAlong_, level).x;
  }
  way_ = kept.xyz;
  readCell_ = kept.w;
  axis_ = keptAt.x;
  read_ = keptAt.y;
  readTile_ = keptTile;
  readAt_ = keptAt.zw;
  local_ = keptIn.xy;
  readIn_ = keptIn.zw;
  let land: vec2f = vec2f(there.w * fr.u_land.y, ruggedHere(x, there + vec4f(fr.u_high, 0.0, 0.0, 0.0)));
  // (Each over a little, not at once: its middle is worked out from wherever one stands, to a few decimetres, and at the very limit it was there or not from
  // one step to the next. The map's own water where one stands takes it away the same, as its surface comes up out of the land.)
  let dry: vec2f = 1.0 - smoothstep(vec2f(select(-60.0, 0.2, old)), vec2f(select(-0.5, 0.5, old)), vec2f(water.x, w.a.x));
  let may: f32 = dry.x * dry.y * smoothstep(2.0, 4.0, there.x + fr.u_high) * smoothstep(0.99, 0.9995, water.y) * (1.0 - smoothstep(0.9 * MERE_MOUNTAINS_, MERE_MOUNTAINS_, land.x));
  if (may <= 0.0) {
    mereHeld_ = 0.0;
    return;
  }
  // (Its ground there with its broadest hills, landAt's: its finer ones calmed round it.)
  // (As its own land lies; the place's put back.)
  gullyUp_ = d;
  let lies: vec4f = vec4f(uphill_, overBed_);
  let high: vec2f = vec2f(mapHigh_, bedUnder_);
  readAt_ = thereAt;
  readIn_ = thereIn;
  read_ = thereRead;
  readTile_ = thereTile;
  // (As high as the land round it is told, by the curve.)
  var high_: f32 = there.x + curved_(water.y).x;
  lieThere(x, high_ + fr.u_high);
  let over: f32 = overWater(high_ + fr.u_high, water.x, water.y);
  let rolls: f32 = streamed(midHere(x, 0.44 * px), over, bedUnder_);
  read_ = keptAt.y;
  readTile_ = keptTile;
  readAt_ = keptAt.zw;
  readIn_ = keptIn.zw;
  let steep: f32 = length(uphill_);
  mereHill_ = mereBroad(x, land, 0.44 * px);
  // (Its hills levelled as the land's are there.)
  mereHill_ = mix(mereHill_, mereMean_, levelsAt_(there.y, there.y + summer - mean, there.z / max(0.02, 0.02 * there.y + rains), steep * steep));
  // (By a river, as low as its valley leaves the land there, and as little of its hills: rivers.wgsl banksAt.)
  let line: f32 = river.y - fr.u_high;
  high_ += river.z * (1.0 - smoothstep(0.0, max(max(450.0, 2.0 * river.w), min(min(1900.0, reaches_()), 1.3 * (high_ - line))), river.x)) * min(0.0, line - high_);
  mereHill_ *= 1.0 - river.z * (1.0 - smoothstep(0.0, 800.0 + 2.0 * river.w, river.x));
  uphill_ = lies.xyz;
  overBed_ = lies.w;
  mapHigh_ = high.x;
  bedUnder_ = high.y;
  mereLevel_ = high_ + shored(over, rolls * water.y, mereHill_, mereHill_);
  // (None whose shore that river would draw to its line, lined.wgsl broughtTo_: its shore draws back from it, and so where it may not lie, till none of its land is held. By less of its ground alone
  // its water stood over what was left.)
  let pulls: f32 = min(40.0 + 6.0 * abs(mereLevel_ - line), reaches_());
  var whole: f32 = may * (1.0 - river.z * (1.0 - smoothstep(0.0, MERE_CLEAR_, river.x - 1.3 * mereR_ - pulls)));
  if (old) {
    // (Level with its river, a little under it: its line does not draw it.)
    whole = may * smoothstep(0.6, 0.95, river.z) * oldOpen_(offs) * oldMay_(river.x, river.w, mereLevel_ - line);
    mereUnder_ = max(0.001, abs(mereLevel_ - line + 0.3));
    mereLevel_ = line - 0.3;
  }
  let was: f32 = mereOff_;
  mereOff_ += (1.0 - whole) * (mereR_ + mereHolds_ + mereMost_);
  let left: f32 = clamp(mereOff_ / min(was, -1e-3), 0.0, 1.0);
  mereDeep_ *= left;
  mereKnob_ *= left;
  // (A frozen plain's lakes on its level ground alone.)
  mereHeld_ = smoothstep(1.0, 2.0, mereR_ / max(px, 1e-3)) * smoothstep(500.0, 1500.0, gate) * mereBorder_ * select(1.0, step(steep, 0.022), mereThawed_) * select(1.0, 1.0 - smoothstep(0.04, 0.07, steep), old);
}

// Its broadest hills at a step q from the frame's middle (m), its map's land (landAt's up) there and a piece so fine (relief.wgsl reliefOf's, the
// same, down to its crests of 2.1 km: its rolling hills of 1.9 km, its uplands where its land is rugged, its mountains' side valleys where there are
// some; today's its crests of 9, 5.2, 3.7 and 2.1 km): what its finer ones rise and fall about, by a mere so many some 860, 620, 340 and 210 m
// across, and as many under it as over it.
var<private> mereHill_: f32 = 0.0;
// What they rise and fall about there, on level land.
var<private> mereMean_: f32 = 0.0;

fn mereBroad(q: vec3f, land_: vec2f, px: f32) -> f32 {
  if (hilly_() <= 0.0) {
    return 0.0;
  }
  let land: vec2f = land_ * hilly_();
  let hk: f32 = hillsBy_(land);
  mereMean_ = hk * 64.0;
  var Q: array<vec4f, 7>;
  for (var k: i32 = 0; k < 4 + lattices.zero; k++) {
    let i: i32 = Q_LAT_[k];
    Q[k] = vec4f(0.5, 0.0, 0.0, 0.0);
    if (k == 0 || ((land.x > 0.0 || land.y > 0.0) && !carved_())) {
      Q[k] = latticeIf_(i, R_ALL_[i], SIZE_ALL_[i], q, Q_SEED_[k], px, k);
    }
  }
  let A: vec4f = softFrom_(Q[0], 1900.0, px);
  let o: vec3f = vec3f(0.0);
  var z: Rise_ = Rise_(hk * 400.0 * (A.x - 0.34), hk * 400.0 * A.yzw, sq_(hk * 400.0, A.yzw), hk * 400.0 * A.yzw, land.x, 0.0, o, o);
  if (land.x <= 0.0 && land.y <= 0.0) {
    return z.h;
  }
  let was: f32 = mean_;
  if (carved_()) {
    roughened_(q, land, px, &z);
    mereMean_ += mean_;
    mean_ = was;
    return z.h;
  }
  var w: vec3f = q;
  let J: mat3x3f = warped_(q, land, &Q, px, &w);
  var W: array<vec4f, 5>;
  for (var k: i32 = 0; k < 4 + lattices.zero; k++) {
    let i: i32 = W_LAT_[k];
    W[k] = vec4f(0.5, 0.0, 0.0, 0.0);
    if (select(land.x > 0.0, land.y > 0.0, k < 2)) {
      W[k] = latticeIf_(i, R_ALL_[i], SIZE_ALL_[i], w, W_SEED_[k], px, 7 + k);
    }
  }
  risen_(q, land, px, J, &W, &z);
  mean_ = was;
  return z.h;
}

// Its hills (hilly's) calmed round its mere to its broadest there (its level's): to them at its shore, all of them from as far as it holds its land,
// or as far as they let its ground rise or fall from there at some 8 % (its hollow, as a kettle's or a thaw lake's), MERE_REACH_ further at most.
// How far that is kept for mereGround.
var<private> mereReach_: f32 = 0.0;
var<private> mereMost_: f32 = 300.0;
// How far its level is off its land's own, m (a river's old bend, as low as its river): its bank is as much longer.
var<private> mereUnder_: f32 = 0.0;

fn mereHills(hills: vec2f) -> vec2f {
  if (mereHeld_ <= 0.0) {
    return hills;
  }
  mereReach_ = mereHolds_ + min((abs(hills.x - mereHill_) + mereUnder_) / 0.08, mereMost_);
  return mereHill_ + (hills - mereHill_) * mix(1.0, smoothstep(0.0, mereReach_, mereOff_), mereHeld_);
}

// Its ground h (less from_, its relief laid, its finest bumps not yet) in its mere and round it, as the map's lakes have theirs (tileShapes.wgsl
// lakeGround): its floor under its level, its island's knob over it; round it, its rises held to a slope of 12 % from its shore and its hollows
// filled, from half as far as it holds its land falling at 12 %; its own ground again from three tenths of its hills' reach to all of it. Its bank rises
// from its water's own level, by 3 % for its first MERE_BANK_ metres: begun 0.6 m over it, with the bumps let be at that height, it stood in teeth of the
// mesh's (ticket 166).
const MERE_BANK_: f32 = 20.0;

fn mereGround(h: f32) -> f32 {
  if (mereHeld_ <= 0.0) {
    return h;
  }
  let level: f32 = mereLevel_;
  let off: f32 = mereOff_;
  // (A river's old bend lies on its river's level, its plain tilts: its bank as long as the ground there stands off it, not as it does at its middle. By that, it ended in a step of 3.6 m.)
  if (mereUnder_ > 0.0) {
    mereReach_ = max(mereReach_, mereHolds_ + min(abs(h - level) / 0.08, mereMost_));
  }
  var g: f32 = select(level - max(0.2, mereDeep_), level + mereKnob_, mereKnob_ > 0.0);
  if (off >= 0.0) {
    let low: f32 = level + min(0.6, 0.03 * off) - 0.12 * max(0.0, off - 0.5 * mereHolds_);
    g = mix(min(level + 0.03 * off + 0.12 * max(0.0, off - MERE_BANK_), max(low, h)), h, smoothstep(0.3 * mereReach_, mereReach_, off));
  }
  return mix(h, g, mereHeld_);
}

// How much of its finest bumps, its frost's cracks and its peat's gullies its ground h (mereGround's) keeps by its mere: none at its level and
// under it, all of them 2 m over it (as by the map's water: landAt's over), so far from its shore, m, and from as far as its hills are calmed: they are
// some 13 m high, and let be within a few metres of its water they stood up in teeth there (ticket 166). (A frozen plain's small lakes: its cracks up to their banks.)
const MERE_BUMPS_: f32 = 80.0;

fn mereShore(h: f32) -> f32 {
  if (mereHeld_ <= 0.0 || formFloor_ > 0.0) {
    return 1.0;
  }
  // (By a river's old bend, whose hills hardly stand off it, over 60 m at least: given back over 9 m, 4 m of them stood as a step round it.)
  let ends: f32 = select(mereReach_, max(mereReach_, min(OLD_REACH_, 0.75 * mereReach_ + 60.0)), mereUnder_ > 0.0);
  return mix(1.0, clamp((h - mereLevel_) / 2.0, 0.0, 1.0) * smoothstep(0.0, select(10.0, MERE_BUMPS_, mereMost_ > 100.0), abs(mereOff_)), mereHeld_ * (1.0 - smoothstep(0.75 * mereReach_, ends, mereOff_)));
}

// Its water as waterOn reads it: its mere's level its surface there; further out than its shore ever is read, lower and lower: none of it. (Where its land was held it stood as a lake there over a
// river lower than it, whose water was then taken for its own and put away by mereWet: a bar of dry sand 100 m wide across it, world 8, 62.568 N 117.198 E, 2026-12-30.)
fn mereWater(w: Water_) -> Water_ {
  var out: Water_ = w;
  if (mereHeld_ > 0.0 && formFloor_ <= 0.0) {
    out.a.x = max(w.a.x, mereLevel_ + fr.u_high - 0.5 * max(0.0, mereOff_ - 30.0));
  }
  return out;
}

// What waterOn made of it (its ground, its water's surface, how deep, whether a river's): none of its mere's outside its shore, so that no hollow round
// it is filled from it, and how far under its ground the water would be told as it rises from its shore.
fn mereWet(wet: vec4f) -> vec4f {
  if (mereHeld_ <= 0.0 || formFloor_ > 0.0 || mereOff_ < 0.0 || wet.w > 0.5) {
    return wet;
  }
  let deep: f32 = min(wet.z, -0.05 - 0.03 * mereOff_);
  return vec4f(wet.x, select(-30000.0, wet.y, deep > 0.0), deep, wet.w);
}
