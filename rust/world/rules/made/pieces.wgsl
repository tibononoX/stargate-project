// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, canyons, forms, glaciers, gullies, iceOpens, kit, made/blocks, made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends, made/rivers, made/sky, meres, overBeds, relief, shallows, sheet, shores, slabs, steps, sums, world

// The coldest a point keeps its warmth as, °C: nothing is colder. (From -200 on, a moon whose ice begins colder than that had none of it near, all of it from
// afar: 2026-12-25.)
const KEPT_COLDEST_: f32 = -273.0;

fn climateKept(k: vec2u) -> vec2f {
  return vec2f(f32(k.x & 1048575u) / 2048.0 + KEPT_COLDEST_, f32(k.y & 1048575u) / 65536.0);
}

fn shapeKept(k: vec2u) -> vec3f {
  let lie: f32 = (f32(k.y >> 20u) - 2048.0) / 2047.0;
  return vec3f(max(lie, 0.0), max(-lie, 0.0), f32(k.x >> 20u) / 64.0);
}

fn poleOf() -> vec3f {
  return select(vec3f(fr.u_toMap[0][1], fr.u_toMap[1][1], fr.u_toMap[2][1]), transpose(fr.u_toMap) * world_.sunward_, world_.locked_ > 0.5);
}

fn northBy(lat: f32) -> f32 {
  return select(lat, -sqrt(max(0.0, 1.0 - lat * lat)) * smoothstep(-0.1, 0.05, lat), world_.locked_ > 0.5);
}

// Its way, and how far that is from its middle's (terrain.ts wayOf).
fn offOf(ab: vec2f, d: ptr<function, vec3f>) -> vec3f {
  let m: vec3f = a_middle.xyz;
  let x: vec3f = (ab.x - 16.0) * a_along.xyz + (ab.y - 16.0) * a_across.xyz;
  let L: f32 = length(m);
  let Lq: f32 = length(m + x);
  let off: vec3f = x / Lq - m * (2.0 * dot(m, x) + dot(x, x)) / ((L + Lq) * L * Lq);
  *d = m / L + off;
  return off;
}

fn heightOf(at: vec2i, k: f32) -> f32 {
  let v: vec2u = fetch_u_atlas(at, 0).xy;
  return mix(bitcast<f32>(v.x), bitcast<f32>(v.y), k);
}

fn slopesRaw(v: vec2u) -> vec4f {
  // (Its big forms' in 12 bits each, brought to the others' steps; how low and how high it lies by its own in the last eight: `formFrom_`.)
  return vec4f(vec2f(f32(v.x & 65535u), f32(v.x >> 16u)), 16.007328 * vec2f(f32(v.y & 4095u), f32((v.y >> 12u) & 4095u)) - 15.008);
}

fn slopesFrom(raw: vec4f) -> vec4f {
  return raw * 0.00003051850947599719 - 1.000030518509476;
}

// How low and how high a point lies by its land's own forms (forms.wgsl), from the word its big slopes are in.
fn formFrom_(v: u32) -> vec2f {
  return vec2f(f32((v >> 24u) & 15u), f32(v >> 28u)) / 15.0;
}
fn formKept_() -> u32 {
  return (u32(clamp(formLow_, 0.0, 1.0) * 15.0 + 0.5) << 24u) | (u32(clamp(formHigh_, 0.0, 1.0) * 15.0 + 0.5) << 28u);
}

fn cratersKept() -> bool {
  return isDry() > 0.5 && world_.craterRule_.x > 0.0;
}

fn cratersFrom(v: u32) -> vec2f {
  return vec2f((f32(v >> 8u) - 8388608.0) / 256.0, f32(v & 255u) / 255.0);
}

fn waterKept() -> bool {
  return isDry() < 0.5;
}

// Whether the eye is under water (`u_seaWaves.w`: how deep, m, 0 over it): the land is then drawn by its bed, no water over it (pass/smooth.wgsl has it seen
// through the water), as deep as DEEPEST_ at the most (`Under::DEEPEST`, the same: a point keeps its water's depth no deeper than 256 m).
const DEEPEST_: f32 = 250.0;
fn drowned() -> bool {
  return fr.u_seaWaves.w > 0.0;
}

// The deepest that is an ice's: 60.03 m under it; dry land's 60 is the next.
const ICE_PACKED_: u32 = 86u;
// Where a point of a piece keeps the number of its river, over its water's own bits (pass_maker, inputs.wgsl slopesAt).
const RIVER_BITS_: u32 = 507904u;
// Whether a river is near a point of a piece: the highest of them.
const RIVER_NEAR_: u32 = 262144u;
// A point's water as a piece keeps it, with its river's number and what it tells of a crack (`cutPacked_`), 0 where it has none. An ice's with neither keeps in their place four of the
// five last bits of how far across its tongue it is: without them that went by steps of a 256th, a metre or two, and clear ice's edges were a saw's (ticket 280).
fn waterOfPiece_(w: vec4f, river: u32, cut: u32) -> u32 {
  let v: u32 = waterPacked(w.x, w.y, w.z, w.w);
  let last: u32 = select(0u, ((v >> 15u) & 15u) << 14u, river == 0u && cut == 0u);
  return (select(v, (v & ~RIVER_BITS_) | last, (v >> 19u) <= ICE_PACKED_) | river) | cut;
}
fn iceAlone_(v: u32) -> bool { return (v >> 19u) <= ICE_PACKED_ && (v & (RIVER_NEAR_ | CUT_BITS_)) == 0u; }
// Read back as `waterFrom` reads it: no river's number in it, an ice's last bits in their place, or the middle of what they may be.
fn waterOfPoint_(v: u32) -> u32 {
  let last: u32 = select(select(0u, 16u, (v >> 19u) <= ICE_PACKED_), ((v >> 14u) & 15u) * 2u + 1u, iceAlone_(v));
  return (v & ~RIVER_BITS_) | (last << 14u);
}
// Its river's number, with what else is kept there: none of an ice's.
fn riverOfPoint_(v: u32) -> u32 { return select(v, v & ~RIVER_BITS_, iceAlone_(v)); }
// What a point of a piece's ice tells of a crack it is in or beside, in the bits an ice leaves free there, its gravel's and its river's: a depth `m`, the finer the less it is;
// at the corners of its triangles how much lower than its ground they are, at the points between how deep the crack is so far along it (iceOpens.wgsl). Read back, under 0: none is near.
const CUT_BITS_: u32 = 15u;
const CUT_MOST_: f32 = 36.0;
fn cutPacked_(m: f32) -> u32 {
  let k: u32 = u32(sqrt(clamp(m / CUT_MOST_, 0.0, 1.0)) * 239.0 + 0.5);
  return ((k / 15u) << 14u) | (k % 15u + 1u);
}
fn cutOf_(v: u32) -> f32 {
  if ((v >> 19u) > ICE_PACKED_ || (v & CUT_BITS_) == 0u) {
    return -1.0;
  }
  let k: f32 = f32(((v >> 14u) & 15u) * 15u + (v & CUT_BITS_) - 1u) / 239.0;
  return CUT_MOST_ * k * k;
}

fn waterPacked(deep: f32, river: f32, salt: f32, gravel: f32) -> u32 {
  let root: f32 = sign(deep) * sqrt(abs(deep));
  let d: u32 = u32(clamp((root - -8.0) / 24.0, 0.0, 1.0) * 8191.0 + 0.5);
  // (A glacier's ice, told more than 60 m under it (glaciers.wgsl iceTold_): it has no river, whose bits go to how far across it, in its salt's place: in steps
  // of a 63rd its streaks had straight edges, two metres apart. The finest five of its fourteen where a point of a piece keeps its river's number, RIVER_BITS_.)
  if (d <= ICE_PACKED_) {
    let across: u32 = u32(clamp(0.5 + 0.5 * salt, 0.0, 1.0) * 16383.0 + 0.5);
    // (No gravel of its own: cutPacked_.)
    return (((d << 19u) | ((across >> 5u) << 5u)) | ((across & 31u) << 14u)) | select(0u, 16u, gravel < -0.5);
  }
  return ((((d << 19u) | (u32(clamp(river, 0.0, 1.0) * 127.0 + 0.5) << 12u)) | (u32(clamp(salt, -1.0, 1.0) * 63.0 + 63.5) << 5u)) | select(0u, 16u, gravel < -0.5)) | u32(clamp(select(gravel, -1.0 - gravel, gravel < -0.5), 0.0, 1.0) * 15.0 + 0.5);
}

fn waterFrom(v: u32) -> vec4f {
  let root: f32 = f32(v >> 19u) * 0.002930045171529728 + -8.0;
  if ((v >> 19u) <= ICE_PACKED_) {
    return vec4f(root * abs(root), 0.0, f32((((v >> 5u) & 511u) << 5u) | ((v >> 14u) & 31u)) / 8191.5 - 1.0, select(0.0, -1.0, (v & 16u) != 0u));
  }
  return vec4f(root * abs(root), f32((v >> 12u) & 127u) / 127.0, (f32((v >> 5u) & 127u) - 63.0) / 63.0, select(f32(v & 15u) / 15.0, -1.0 - f32(v & 15u) / 15.0, (v & 16u) != 0u));
}

// Its gravel, and whether its sea does not reach there, from the last of the four (mixed between its places).
fn gravelOf(w: f32) -> f32 {
  return max(0.0, select(w, -1.0 - w, w < -0.5));
}

// The place being read: its face's axis and its finest level's cells from the whole one there; its way, only to read the first map by.
var<private> axis_: i32;

var<private> local_: vec2f;

var<private> way_: vec3f;

// Where mapThere read last: its tile's layer (-1: none, the first map), its cell there, how far between its cells.
var<private> read_: i32 = -1;

var<private> readAt_: vec2i;

var<private> readIn_: vec2f;

// Which of its level's tiles that is, and the row of u_where its level and face have there.
var<private> readTile_: vec3i;

// How wide its cells are, m.
var<private> readCell_: f32;

// Whether any river is near where its water was read last (waterThere).
var<private> met_: bool;

// The map read last (landAt): its climate is kept for the vertex (pass 0); and where it lies (shapeFrom).
var<private> lastMap: vec4f;

var<private> lastShape: vec3f;

// Its water there: how deep (m; under 0, how high the ground stands over it), what a river covers that the piece can't hold, its salt, its gravel (nearWater.ts).
var<private> lastWater: vec4f;

// Its gravel but for its rivers' beds, and those rivers (riverPixels.ts): what each pixel draws them by.
var<private> mapGravel_: f32;

var<private> lastRivers: vec3u;

// Its two rivers' numbers, and how wide each runs by itself, m, half of it (flow.wgsl).
var<private> lastRuns_: vec4f;
var<private> lastOffs_: vec2f;

// Whether its sea reaches there: not in a hollow lower than it (globeMap.ts SEA_OVER).
var<private> seaHere_: bool;

// The map's place at a point round the middle (a, b: a patch's grid steps), between the nine (terrain.ts exactAt): its finest level's cells from the whole one.
fn localAt(ab: vec2f) -> vec2f {
  let t: vec2f = (ab - 16.0) / 16.0;
  let wa: vec3f = vec3f(0.5 * t.x * (t.x - 1.0), 1.0 - t.x * t.x, 0.5 * t.x * (t.x + 1.0));
  let wb: vec3f = vec3f(0.5 * t.y * (t.y - 1.0), 1.0 - t.y * t.y, 0.5 * t.y * (t.y + 1.0));
  var r: vec2f = vec2f(0.0);
  for (var j: i32 = 0; j < 3; j++) {
    for (var i: i32 = 0; i < 3; i++) {
      r += wa[i] * wb[j] * fr.u_local[j * 3 + i].xy;
    }
  }
  return r;
}

// A vector's parts along the face's s, its t and out of it (terrain.ts onFace), the face way_ is on.
fn onFace(v: vec3f) -> vec3f {
  let s: f32 = select(1.0, -1.0, way_[axis_] < 0.0);
  return select(select(vec3f(s * v.x, -v.y, s * v.z), vec3f(v.x, s * v.z, s * v.y), axis_ == 1), vec3f(-s * v.z, -v.y, s * v.x), axis_ == 0);
}

// The map's place at a step x from the middle on the sphere (m, the gate's land's frame), in small numbers alone (terrain.ts steppedTo).
fn placeBy(x: vec3f) {
  let step_: vec3f = fr.u_toMap * (x / world_.R_);
  var v: vec3f = vec3f(0.0);
  for (var j: i32 = 0; j < 3 + fr.u_zero; j++) {
    v[j] = same3In(fr.u_warpCell[j], fr.u_warpIn[j] + step_ * world_.warpK_, 72 + j);
  }
  var by: vec3f = step_ + ASIDE_ * (v - fr.u_warpAt);
  way_ = fr.u_aside + by;
  let a: vec3f = abs(way_);
  axis_ = select(select(2, 1, a.y >= a.z), 0, a.x >= a.y && a.x >= a.z);
  let was: vec3f = onFace(fr.u_aside);
  by = onFace(by);
  local_ = fr.u_inBase[axis_].xy + 12288.0 * (by.xy * was.z - was.xy * by.z) / (was.z * (was.z + by.z));
}

// The map's numbers there at a level (lod.ts whole, the same): the finest that has its tile there (never a coarser, once the patch is made: glTerrain.ts),
// whole, between its cells, read exactly (as the processor does, not by the card's filtering); its height from u_high.
fn mapThere(level: i32) -> vec4f {
  let from_: vec4f = vec4f(fr.u_high, 0.0, 0.0, 0.0);
  read_ = -1;
  if (level <= 0) {
    return look_u_map(way_, 0.0) - from_;
  }
  let base: vec3i = fr.u_base[axis_];
  // (The finest level that has its tile there: found first, read once after. Read inside the loop and returned from it, the card's compiler
  // gave a wrong cell at lines of single points, some hundreds of metres off: the owner's spikes, 2026-12-10.)
  var found: i32 = 0;
  var tile: vec2i = vec2i(0);
  var ix: vec2i = vec2i(0);
  var fx: vec2f = vec2f(0.0);
  var slot: u32 = 0u;
  for (var l: i32 = level; l >= 1; l--) {
    // (A level's whole cells apart, as integers: its places small numbers.)
    let k: i32 = 2 * (4 - l);
    let whole: vec2i = base.yz >> vec2u(u32(k));
    let at: vec2f = (vec2f(base.yz - (whole << vec2u(u32(k)))) + 0.5 + local_) / exp2_(f32(k)) - 0.5;
    let low: vec2f = floor(at);
    ix = whole + vec2i(low);
    fx = at - low;
    let tiles: i32 = (96 << u32((2 * l))) / 64;
    tile = clamp(ix / 64, vec2i(0), vec2i(tiles - 1));
    slot = fetch_u_where(vec3i(tile, (l - 1) * 6 + base.x), 0).x;
    if (slot != 0u) {
      found = l;
      break;
    }
  }
  if (found == 0) {
    return look_u_map(way_, 0.0) - from_;
  }
  let at: vec2i = ix - tile * 64 + 1;
  let i: vec2i = min(vec2i(64), at);
  let w: vec2f = vec2f(at - i) + fx;
  let z: i32 = i32(slot) - 1;
  read_ = z;
  readTile_ = vec3i(tile, (found - 1) * 6 + base.x);
  readAt_ = i;
  readIn_ = w;
  readCell_ = 1.5707963267948966 * world_.R_ / f32(96 << u32((2 * found)));
  let c: vec4f = mix(fetch_u_tiles(vec3i(i, z), 0) - from_, fetch_u_tiles(vec3i(i + vec2i(1, 0), z), 0) - from_, w.x);
  let e: vec4f = mix(fetch_u_tiles(vec3i(i + vec2i(0, 1), z), 0) - from_, fetch_u_tiles(vec3i(i + vec2i(1, 1), z), 0) - from_, w.x);
  return mix(c, e, w.y);
}

// What the map's numbers are more there read by a curve over its nine cells round it, in place of straight lines between four (mapThere's last read): by those
// its land's slope jumped along each line through its cells' middles, a third of a km apart, and where stones, soil and plants go by the slope that line was an
// edge drawn with a ruler (ticket 170). None by a lake (calm: how far its land is let be), whose bank is laid by the straight ones,
// till it stands some metres over that water, and never down to it: smooth snow showed the cells of a whole valley as a quilt (ticket 199). A tile holds one cell past
// its own: its last half cell is read from the tile beside, held wherever a place so near it is read (held.rs `under_at`); it was let go of there, and a bog ended on
// that edge as by a ruler (ticket 186). How its land lies there the same (`lieMore_`, for `lieThere`): its spurs rise by how high it stands over its stream. Towards an edge of the cube alone, less and less, as the face beside has it too. Today's land: none.
var<private> lieMore_: vec4f;
fn curved_(calm: f32) -> vec4f {
  lieMore_ = vec4f(0.0);
  if (world_.ranges_ <= 0.0 || read_ < 0 || calm <= 0.0) {
    return vec4f(0.0);
  }
  let last: vec2i = vec2i((96 << u32(2 * (readTile_.z / 6 + 1))) / 64 - 1);
  let before: vec2f = select(vec2f(2.0), vec2f(readAt_ - 1) + readIn_, readTile_.xy == vec2i(0));
  let after: vec2f = select(vec2f(2.0), vec2f(64 - readAt_) + 0.5 - readIn_, readTile_.xy == last);
  let k: f32 = calm * smoothstep(0.0, 2.0, min(min(before.x, before.y), min(after.x, after.y)));
  if (k <= 0.0) {
    return vec4f(0.0);
  }
  var mid: vec2i = max(readAt_ + vec2i(step(vec2f(0.5), readIn_)), vec2i(1));
  let t: vec2f = vec2f(readAt_ - mid) + readIn_;
  let wx: vec3f = vec3f(0.5 * (0.5 - t.x) * (0.5 - t.x), 0.75 - t.x * t.x, 0.5 * (0.5 + t.x) * (0.5 + t.x));
  let wy: vec3f = vec3f(0.5 * (0.5 - t.y) * (0.5 - t.y), 0.75 - t.y * t.y, 0.5 * (0.5 + t.y) * (0.5 + t.y));
  // (The straight ones' shares of the same nine: what is left is the difference alone.)
  let on: vec2i = readAt_ - mid + 1;
  var z: i32 = read_;
  let beside: vec2i = vec2i(vec2f(mid) / 65.0);
  if (beside.x + beside.y > 0) {
    let slot: u32 = fetch_u_where(vec3i(readTile_.xy + beside, readTile_.z), 0).x;
    if (slot == 0u) {
      return vec4f(0.0);
    }
    z = i32(slot) - 1;
    mid -= 64 * beside;
  }
  let own: vec4f = fetch_u_tiles(vec3i(mid, z), 0);
  let lies: vec4f = fetch_u_tiles(vec3i(mid, z + LIES_), 0);
  var sum: vec4f = vec4f(0.0);
  for (var i: i32 = 0; i < 9 + fr.u_zero; i++) {
    let o: vec2i = vec2i(i % 3, i / 3);
    let lx: f32 = select(select(0.0, readIn_.x, o.x == on.x + 1), 1.0 - readIn_.x, o.x == on.x);
    let ly: f32 = select(select(0.0, readIn_.y, o.y == on.y + 1), 1.0 - readIn_.y, o.y == on.y);
    let by: f32 = wx[o.x] * wy[o.y] - lx * ly;
    sum += by * (fetch_u_tiles(vec3i(mid + o - 1, z), 0) - own);
    lieMore_ += k * by * (fetch_u_tiles(vec3i(mid + o - 1, z + LIES_), 0) - lies);
  }
  return k * sum;
}

// By a lake's shore (so far over its water, its water so high over the sea, m) how much of the curve its land has all the same, and how far down that may bring it, m: by the straight lines
// alone a small lake was a polygon, a corner at each of the map's cells. None by the sea, nor in deep water.
fn lakeShore_(stands: f32, level: f32) -> vec2f {
  let lake: f32 = smoothstep(2.0, 4.0, level);
  return lake * vec2f(1.0 - smoothstep(4.0, 8.0, abs(stands)), 2.0 * (1.0 - smoothstep(0.5, 3.0, stands)));
}

// How its land lies at a point x from the middle (m, on the sphere), by the square its map was read from last, its map so high there (overBeds.wgsl), with what
// the curve adds to it (`curved_`, asked there first).
fn lieThere(x: vec3f, high: f32) {
  if (world_.ranges_ <= 0.0) {
    return;
  }
  let step_: vec3f = fr.u_toMap * (x / world_.R_);
  let q: vec3f = fr.u_toMap * (fr.u_middle / length(fr.u_middle)) + step_;
  var lie: vec4f = levelAt_(q);
  if (read_ >= 0) {
    let z: i32 = read_ + LIES_;
    let c: vec4f = mix(fetch_u_tiles(vec3i(readAt_, z), 0), fetch_u_tiles(vec3i(readAt_ + vec2i(1, 0), z), 0), readIn_.x);
    let e: vec4f = mix(fetch_u_tiles(vec3i(readAt_ + vec2i(0, 1), z), 0), fetch_u_tiles(vec3i(readAt_ + vec2i(1, 1), z), 0), readIn_.x);
    lie = mix(c, e, readIn_.y) + lieMore_;
  }
  let by: vec3f = step_ * world_.warpK_;
  lieBy_(lie, high, q, same3Of(fr.u_warpCell[0], fr.u_warpIn[0] + by, 72), same3Of(fr.u_warpCell[1], fr.u_warpIn[1] + by, 73), same3Of(fr.u_warpCell[2], fr.u_warpIn[2] + by, 74));
}

// From the middle to a point x from it on the cube (the gate's land's frame), on the planet's sphere, m: in small numbers, exactly
// (TERRAIN_VS offOf). Where its own relief is read, from its middle's point (relief.ts: u_cell and u_in its cells).
fn stepTo(x: vec3f) -> vec3f {
  let L: f32 = length(fr.u_middle);
  let Lq: f32 = length(fr.u_middle + x);
  return world_.R_ * (x / Lq - fr.u_middle * (2.0 * dot(fr.u_middle, x) + dot(x, x)) / ((L + Lq) * L * Lq));
}

fn landAt(d: vec3f, x: vec3f, ab: vec2f, px: f32, level: i32, gatePx: f32) -> f32 {
  let own: vec3f = stepTo(x);
  // (How far from the gate, on the planet.)
  let gate: f32 = world_.R_ * angleOf(length(d.xz), d.y);
  // Its map there, then at the six places round it, by which it lies in a valley or on a ridge: each read in one loop, compiled once.
  let ring: mat3x3f = ringFrame(d);
  var m: vec4f = vec4f(0.0);
  var sum: f32 = 0.0;
  var low: f32 = 1e9;
  var water: Water_ = noWater();
  var curve: vec4f = vec4f(0.0);
  var bends_: bool = false;
  // (Its own place on the map, read aside as the map is: its climate's, for its frost.)
  var mapWay: vec3f = vec3f(0.0);
  for (var i: i32 = 0; i < 8 + fr.u_zero; i++) {
    // (Last, its rivers read a little aside, their bends: riverBends.ts; globe.ts waterBent, the same. Wherever there may be one: read only where the straight reading met one, a river still told
    // aside was let go of on that reading's last cell, and its valley ended there in a wall along the map's cells, up to 240 m high: ticket 203.)
    if (i == 7 && !bends_) {
      break;
    }
    let here_: bool = i == 0 || i == 7;
    let k: i32 = clamp(i - 1, 0, 5);
    var t1_: vec3f;
    if (here_) {
      t1_ = own;
    } else {
      t1_ = own + ringStep(ring, k);
    }
    let at: vec3f = t1_;
    if (fr.u_exact.x == 1) {
      axis_ = fr.u_exact.y;
      var t2_: vec2f;
      if (here_) {
        t2_ = vec2f(0.0);
      } else {
        t2_ = ringAt(k, ab);
      }
      local_ = localAt(ab) + t2_;
      way_ = fr.u_aside + fr.u_toMap * (at / world_.R_);
    } else {
      placeBy(at);
    }
    if (i == 7) {
      local_ += bendsAt(own);
    }
    let r: vec4f = mapThere(level);
    if (here_) {
      let read: Water_ = waterThere(i == 7);
      if (i == 0) {
        m = r;
        mapWay = way_;
        water = read;
        let stands: f32 = r.x + fr.u_high - read.a.x;
        let shore: vec2f = lakeShore_(stands, read.a.x);
        curve = curved_(max(max(read.calm, shore.x), smoothstep(1.0, 8.0, stands)));
        curve.x = max(curve.x, -0.5 * max(stands, 0.0) - 1000.0 * read.calm - shore.y);
        lieThere(own, r.x + curve.x + fr.u_high);
        bends_ = read_ >= 0 && isDry() <= 0.5;
        canyonThere_();
      } else if (read_ >= 0) {
        water.r = read.r;
        water.threads = read.threads;
        water.mate = read.mate;
        water.whose = read.whose;
      }
    } else {
      sum += r.x - m.x;
      low = min(low, r.x - m.x);
    }
  }
  lastShape = shapeFrom(sum / 6.0, low);
  glacierDeep_ = sum / 6.0;
  shallowsLow_ = low;
  let year: vec4f = look_u_climate(mapWay, 0.0);
  mereAt(d, own, water, px, level, gate, m.y, m.y + year.x, year.y);
  m += curve;
  lastMap = m + vec4f(fr.u_high, 0.0, 0.0, 0.0);
  let up: vec2f = vec2f(m.w * fr.u_land.y, ruggedHere(own, lastMap));
  // (Each noise kept whole down to some two of the piece's spacings, gone by about a half: GEOMETRY. Faded as a pixel is, from four and a half and
  // its hills from fourteen, the far land lost much of its height and grew back as one came near: the owner's "pumping", 2026-12-10.)
  let g: f32 = 0.44 * px;
  // (Its lava over it, its springs' ground smooth, none round the gate: fire.ts, land.ts landOf.)
  let off_: f32 = smoothstep(20.0, 50.0, gate);
  fireAt(own, px);
  let even_: f32 = 1.0 - (1.0 - levelled()) * off_;
  let held_: f32 = g + 160.0 * (1.0 - even_);
  // (Its relief kept to its mean on a valley's floor: docs/LAND_UP_CLOSE_PLAN.md phase 2, relief.ts floored.)
  // (Both less near its sea: relief.ts shored.)
  // (Its hills by its climate, its map's there: relief.ts FORMED.)
  formBy(lastMap.y, lastMap.z, year.y);
  gullyUp_ = d;
  var rises: f32 = reliefOf(own, up, held_, held_);
  // (Its climate's wets, and how level its forms leave its hills: forms.wgsl.)
  let wets: f32 = lastMap.z / max(0.02, 0.02 * lastMap.y + year.y);
  formsTold_(lastMap.y, lastMap.y + year.x, wets, dot(uphill_, uphill_), slopes_);
  rises = mix(rises, mean_, formsLevel_());
  let relief: f32 = footed(rises, mean_);
  // (Less of it by its own water, its rivers' plains and its salt flats none: nearWater.ts, land.ts shoredOver.)
  water = stepped_(linedWater(water, m.x, fr.u_high), px, own, d);
  let banks: vec4f = banksAt(water, m.x, fr.u_high);
  let over: f32 = overWater(banks.x + fr.u_high, water.a.x, water.calm);
  let hills: vec2f = mereHills(hilly(floored(relief, lastShape.x), mean_, lowOf(mean_, up.y), water.a.z, banks));
  var h: f32 = banks.x + shored(over, streamed(midHere(own, g), over, min(bedUnder_, overLine_)) * banks.y, hills.x, hills.y);
  h = mereGround(h);
  let mereBy_: f32 = mereShore(h);
  // (Its finest bumps evened out round the gate; none at its sea's level: relief.ts BY_SEA.)
  let fine: f32 = fineOf(own, g);
  h += (fireThick_ + lavaShape_(px) + pooled(px)) * off_;
  // (Its small bumps let be where its forms are, to their own mean: to the gate's own bump, all such land stood metres off, and an island of a small lake rose sheer from it, 2026-12-26.)
  let plain: f32 = 1.0 - max(formsLevel_(), 0.6 * formsBy_.y);
  glacierBumps_ = bumped(over) * mereBy_ * banks.w * even_ * mix(fr.u_fine, FINE_MEAN_ + plain * (fine - FINE_MEAN_), smoothstep(20.0, 50.0, gate));
  h += glacierBumps_;
  // (Its frost's cracks where its year is cold, its peat's gullies where it is wet and cool, none round the gate: relief.ts frostOf, peatOf, its map's
  // year, summer and rain, globe.ts yearOf; its relief's slopes as reliefOf left them.)
  // (Cut into its ground alone, after its glaciers are laid by it: their ice had the same net of cracks over it.)
  // (By how high its land really stands over its water, not its map alone: where its hills dip under the sea its thaw's channels went on as trenches 2 m deep in the sea's floor.)
  let stands_: f32 = min(over, overWater(h + fr.u_high, water.a.x, water.calm));
  let kept_: f32 = clamp(stands_ / 2.0, 0.0, 1.0) * mereBy_ * banks.w * smoothstep(20.0, 50.0, gate);
  var cut: f32 = 0.0;
  formLow_ = 0.0;
  formHigh_ = 0.0;
  slabIs_ = 0.0;
  if (world_.ownForms_ > 0.0) {
    badOver_ = over;
    cut = kept_ * formsOf_(own, d, g);
    formLow_ *= kept_;
    formHigh_ *= kept_;
  } else {
    cut = kept_ * (frostOf(own, g, lastMap.y, lastMap.y + year.x) + peatOf(own, g, lastMap.y, lastMap.y + year.x, wets, slopes_));
  }
  // (Its craters, as a piece so coarse sees them, none round the gate: relief.ts cratersOf, by its ground's age there, its map's height over its sea.)
  h += cratersOf(own, d, lastMap.x, g) * smoothstep(20.0, 50.0, gate);
  // (Little of them on a canyon's sides: the badlands' even ridges cut its walls into a comb.)
  let left_: f32 = 1.0 - 0.9 * canyonSide_();
  formLow_ *= left_;
  formHigh_ *= left_;
  h = glacierTrough(water, h, lastMap, year.x, px, gate, fr.u_high, own) + left_ * cut;
  if (canyon_ > 0.0) {
    h += canyonWalls_(own, d, banks.x + fr.u_high, canyonClimb_(water, m.x, fr.u_high), overLine_ + h - banks.x, px) * off_;
    // (Its walls and its fallen stones, told as low and high at once but more low: canyons.wgsl `canyonTold_`.)
    // (The land's own hollows and backs end where a wall begins: the two told together were neither.)
    let bare_: f32 = 1.0 - smoothstep(0.0, 0.2, canyonTold_.x * off_);
    formLow_ = max(formLow_ * bare_, canyonTold_.x * off_);
    formHigh_ = max(formHigh_ * bare_, canyonTold_.y * off_);
  }
  if (slabIs_ > 0.0 && canyon_ <= 0.0) {
    slabMarks_(kept_ * left_);
  }
  // (Its sea's shore, by how high it stands over it: shores.wgsl. None on lava, by a river's mouth, in a canyon, nor round the gate.)
  shoreBy_ = 0.0;
  if (world_.ownForms_ > 0.0 && isDry() <= 0.5 && abs(water.a.x) <= 0.5 && canyon_ <= 0.0 && fireThick_ <= 0.0) {
    let sea: f32 = water.a.x - fr.u_high;
    if (h - sea < SHORE_MOST_ && h - sea > -40.0) {
      let clear: f32 = off_ * banks.w * mereBy_;
      shoreBy_ = clear * shoreLand_(sheetAt_(own, d), lastMap.y + year.x);
      let growth: f32 = smoothstep(0.35, 0.7, wets) * smoothstep(5.0, 9.0, lastMap.y + year.x);
      h = mix(h, sea + shoreOn_(h - sea, own, d, px, growth), select(clear, 1.0, h > sea));
      shoreMarks_();
    }
  }
  h = shallowsOver(water, h, lastMap, year.x, d, gate, fr.u_high);
  h = onLines(water, h, fr.u_high);
  water = drowned_(water, h + fr.u_high);
  // (Its rivers' beds cut into it, its water: nearWater.ts.)
  let lies: vec2f = threadsOf(own, water);
  let wet: vec4f = mereWet(waterOn(mereWater(water), h, lies, px, fr.u_high));
  // (A river's, told from a lake's by the least of its share: RIVER_TOLD.)
  lastWater = vec4f(wet.z, 0.023622047244094488 * wet.w, water.a.z, max(water.a.w, bedGravel(water)));
  mapGravel_ = water.a.w;
  lastRivers = riversKept(water, lies, px);
  lastOffs_ = vec2f(water.r[0].x, water.r[1].x);
  lastRuns_ = vec4f(water.whose.xy, ownOf(water.r[0].y, water.threads[0]), ownOf(water.r[1].y, water.threads[1]));
  seaHere_ = water.a.x > -0.5;
  h = glacierOn(wet.x, wet.w < 0.5);
  // (Its ice's open cracks: iceOpens.wgsl.)
  // (No deeper than its ground stands over its water, none at its lake's or its river's edge, but in a glacier, whose ice hides them.)
  let iced: f32 = select(h - wet.x, 0.0, lastWater.x > 0.0);
  let room: f32 = max(0.9 * overWater(h + fr.u_high, water.a.x, water.calm) * mereBy_ * banks.w, 4.0 * iced);
  let opens: f32 = iceOpens_(own, d, iced, room, lastMap.y + year.x + glacierCold_ - fr.u_land.z * (h + fr.u_high - lastMap.x), slopes_, px, gate);
  h -= opens;
  // (Told, so that its walls are painted as its ice's, from their very lip: ice.wgsl iceWall_; as little bare as is told.)
  if (iceLip_ && lastWater.x < -5.0) {
    if (lastWater.x > -60.08) {
      lastWater = iceTold_(0.02, 0.0, 0.0);
    }
    lastRivers = vec3u(0u);
  }
  // (The gate on its own ground from any distance: round it, as far as the piece is coarse, its land at the gate's height, so that the triangles
  // under the gate lie there; some 1 degree across from wherever such a piece is drawn, a few tens of metres high. None at the finest: the land
  // walked on. docs/PLANET_TERRAIN_PLAN.md phase 3: 89 m over it from 100 km before.)
  if (gatePx > 0.0) {
    h = mix(-level_(), h, smoothstep(1.5 * gatePx, 3.0 * gatePx, gate));
  }
  // (Its sea's surface, but for a point of a coarse piece whose ground is under it: so much under it as that ground is, no more than DIPS of its spacing,
  // a tenth of a pixel from where such a piece is drawn. Level, its shore was drawn from one of its points to the next, in steps.)
  // (Its lake's and its river's surface the same: whichever is there, nearWater.ts. None in a dry hollow lower than the sea.)
  return max(h, wet.y - 0.01 * max(0.0, px - 20.0));
}

// (Pass 1's rivers, a point's two: riverPixels.ts. Pass 2 lays them beside its slopes.)
var<private> rivers_: vec4u;

fn stepOf(ab: vec2f) -> vec3f {
  return (ab.x - 16.0) * fr.u_along + (ab.y - 16.0) * fr.u_across;
}

// The sine and cosine of the angle between the ways to two of the patch's points, from their steps (terrain.ts sineBetween).
fn between(x: vec3f, y: vec3f) -> vec2f {
  let s: f32 = length(cross(fr.u_middle, y - x) + cross(x, y)) / (length(fr.u_middle + x) * length(fr.u_middle + y));
  return vec2f(s, sqrt(max(0.0, 1.0 - s * s)));
}

// Where the straight line between two of the parent's points crosses this one's way (terrain.ts chordHeight).
fn chordHeight(x: vec3f, x1: vec3f, h1: f32, x2: vec3f, h2: f32) -> f32 {
  let a: vec2f = between(x1, x);
  let b: vec2f = between(x, x2);
  let sine: f32 = a.x * b.y + a.y * b.x;
  let a1: f32 = a.x / sine;
  let a2: f32 = b.x / sine;
  let rest: f32 = -(a.x * (b.x * b.x / (1.0 + b.y)) + b.x * (a.x * a.x / (1.0 + a.y))) / sine;
  let u1: f32 = h1 / world_.R_;
  let u2: f32 = h2 / world_.R_;
  return (world_.R_ * rest + a2 * h1 / (1.0 + u1) + a1 * h2 / (1.0 + u2)) / (a2 / (1.0 + u1) + a1 / (1.0 + u2));
}

// A point of its heights at twice its resolution, from its middle on the sphere as high as level_() (m; t: its slope point, -1 to SLOPES): as finely as can
// be (big false) or its big forms alone (true: as a mesh BIG_FORMS m apart holds them, pass 1's second height).
fn finePoint(t: vec2i, big: bool) -> vec3f {
  let x: vec3f = stepOf(vec2f(t) * 0.5);
  let h: vec2u = fetch_u_fineHeights(t + 1, 0).xy;
  return stepTo(x) * (1.0 + level_() / world_.R_) + bitcast<f32>(select(h.x, h.y, big)) * normalize(fr.u_middle + x);
}

// Its slopes there along the slope frame's axes (terrain.ts slopeFrame), packed in 16 bits each (SLOPE_PACK_GLSL).
fn slopeKept(s: vec2f) -> u32 {
  let u: vec2u = vec2u(clamp(s, vec2f(-1.0), vec2f(1.0)) * 32767.0 + 32768.5);
  return u.x | (u.y << 16u);
}

// Its big forms' alone, in 12 bits each.
fn slopeKeptBig_(s: vec2f) -> u32 {
  let u: vec2u = vec2u(clamp(s, vec2f(-1.0), vec2f(1.0)) * 2047.0 + 2048.5);
  return u.x | (u.y << 12u);
}

fn cratersPacked(high: f32, fresh: f32) -> u32 {
  return (u32(clamp(high, -32000.0, 32000.0) * 256.0 + 8388608.5) << 8u) | u32(clamp(fresh, 0.0, 1.0) * 255.0 + 0.5);
}

fn slopeAt(t: vec2i, big: bool) -> u32 {
  var n: vec3f = cross(finePoint(t + vec2i(0, 1), big) - finePoint(t - vec2i(0, 1), big), finePoint(t + vec2i(1, 0), big) - finePoint(t - vec2i(1, 0), big));
  let d: vec3f = normalize(fr.u_middle + stepOf(vec2f(t) * 0.5));
  n = normalize(n) * sign(dot(n, d));
  let e1: vec3f = normalize(fr.u_along - d * dot(d, fr.u_along));
  let s: vec2f = vec2f(dot(n, e1), dot(n, cross(d, e1)));
  return select(slopeKept(s), slopeKeptBig_(s), big);
}

// What a point keeps besides its heights (terrain.ts KEPT): its warmth at the sea's level and its rain; a valley's floor, a ridge, a hollow's depth.
fn keptOf(warmth: f32, rain: f32, shape: vec3f) -> vec2u {
  let v: vec4f = vec4f((warmth - KEPT_COLDEST_) * 2048.0, rain * 65536.0, shape.z * 64.0, (shape.x - shape.y) * 2047.0 + 2048.0);
  let i: vec4u = vec4u(clamp(v + 0.5, vec4f(0.0), vec4f(1048575.0, 1048575.0, 4095.0, 4095.0)));
  return vec2u(i.x | (i.z << 20u), i.y | (i.w << 20u));
}
