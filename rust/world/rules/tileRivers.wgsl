//! uses: cube, sums, tileNumbers, tilePlates

// Rivers' valleys, from their pieces' lists; the rivers beside a place.

const PI: f32 = 3.14159265;

// How far a river has still to go is told round and round, m: far wider than three cells of the widest tiles, 80 km. Its fall from so little up, each step that
// much of its logarithm (runs.wgsl, the same).
const FAR_ROUND: f32 = 262144.0;
const FALL_LEAST: f32 = 1e-5;
const FALL_STEP: f32 = 0.18274421;

// The bed of the one that keeps it so low.
var<private> v_foot: f32;
// The lowest its valleys let the ground be; the nearest river's bed, how far off, its floor, its width, its pattern, its phase, its side, its steps, its slope.
var<private> v_low: f32;
var<private> v_bed: f32;
var<private> v_off: f32;
var<private> v_floor_: f32;
var<private> v_wide: f32;
// The river nearest a place of those that run lower than a lake's level (`v_rim`, m; none as it is): how far off, its bed, its floor or its water, the wider.
var<private> v_rim: f32 = -1.0e30;
var<private> v_out: vec3f;
var<private> v_phase: f32;
var<private> v_side: f32;
var<private> v_pattern: i32;
var<private> v_stepHigh: f32;
var<private> v_slope: f32;

// The rivers beside a place (valleys.ts besideAt): the nearest piece of each, the nearest rivers alone, in one go through the lists: how far off each's banks are, where its piece is
// in the lists, its river's number.
var<private> nearOff_: array<f32, 3>;

var<private> nearest_: array<vec2i, 3>;

// (The way they were looked for from, wandered aside.)
var<private> nearWay_: vec3f;

fn besides(at: i32, p0: vec4f, p1: vec4f, p2: vec4f, d: vec3f, box: f32) {
  if (p2.w < 1.5) {
    return;
  }
  let R: f32 = tile_.radiusKm * 1000.0;
  let ab: vec3f = p1.xyz - p0.xyz;
  let len2: f32 = dot(ab, ab);
  let reach: f32 = 5.0 * box + p2.w * 6.0;
  let md: vec3f = d - (p0.xyz + p1.xyz) / 2.0;
  let far: f32 = reach / R + sqrt(len2) / 2.0;
  if (dot(md, md) > far * far) {
    return;
  }
  let ad: vec3f = d - p0.xyz;
  let along: f32 = select(0.0, dot(ad, ab) / len2, len2 > 0.0);
  let off: f32 = length(ad - clamp(along, 0.0, 1.0) * ab) * R;
  let banks: f32 = off - p2.w;
  if (off > reach || banks >= nearOff_[2]) {
    return;
  }
  let bits: i32 = i32(listed(at + 3).x);
  let stem: i32 = (bits >> 7u) & 2047;
  var was: i32 = 2;
  for (var j: i32 = 0; j < 3; j++) {
    if (nearest_[j].y == stem) {
      if (banks >= nearOff_[j]) {
        return;
      }
      was = j;
      break;
    }
  }
  var to: i32 = was;
  for (var j: i32 = 2; j > 0; j--) {
    if (j > was) {
      continue;
    }
    if (banks >= nearOff_[j - 1]) {
      break;
    }
    nearOff_[j] = nearOff_[j - 1];
    nearest_[j] = nearest_[j - 1];
    to = j - 1;
  }
  nearOff_[to] = banks;
  nearest_[to] = vec2i(at, stem);
}

// One of them as a tile keeps it (globeMap.ts NEAR), from its piece: how far off it is as it wanders, its width and how much of a river it is yet (its source: HEAD), its bed, its numbers.
fn riverKept(at: i32, d: vec3f, box: f32, calm: f32) -> vec4f {
  let R: f32 = tile_.radiusKm * 1000.0;
  let p0: vec4f = listed(at);
  let p1: vec4f = listed(at + 1);
  let p2: vec4f = listed(at + 2);
  let p3: vec4f = listed(at + 3);
  // (Whole, to 2^24: half more would round it up.)
  let bits: i32 = i32(p3.x);
  let pattern: i32 = bits & 15;
  let ab: vec3f = p1.xyz - p0.xyz;
  let len2: f32 = dot(ab, ab);
  let length_: f32 = sqrt(len2) * R;
  let ad: vec3f = d - p0.xyz;
  let along: f32 = select(0.0, dot(ad, ab) / len2, len2 > 0.0);
  let t: f32 = clamp(along, 0.0, 1.0);
  let ov: vec3f = ad - t * ab;
  let left: vec3f = cross(p0.xyz, ab);
  // (Before its source and past its mouth by its line gone on straight.)
  let past: bool = (along > 1.0 && (bits & 32) != 0) || (along < 0.0 && (bits & 16) != 0 && (bits >> 19u) == 0);
  var s: f32 = select(length(ov) * R * select(1.0, -1.0, dot(ov, left) < 0.0), dot(ad, left) / length(left) * R, past);
  // (Past a corner sharper than a right angle all lies on its outer side. By the piece's own line gone on, cells side by side out there had the river on other hands, hundreds of metres off:
  // between them the near land drew it, 2026-12-27.)
  let ends: vec4f = listed(at + 4);
  let turns: f32 = select(select(0.0, ends.z, along >= 1.0), ends.y, along <= 0.0);
  if (turns != 0.0 && !past) {
    s = abs(s) * turns;
  }
  if (pattern == 2 && (bits & 64) != 0) {
    // (Its bends only where a tile's cells can hold them, all of them from ten cells a wave: from five they were a saw's teeth, 2027-01-01, ticket 303.)
    let wave: f32 = 20.0 * p2.w;
    let p: f32 = p3.y + (2.0 * PI * (1.0 - t) * length_) / wave;
    s -= 2.5 * 2.0 * p2.w * smooth_(5.0, 10.0, wave / box) * sin_(p + 0.9 * sin_(p / 3.7)) * (0.75 + 0.25 * sin_(p / 5.3));
  }
  let fed: f32 = f32(bits >> 19u) / 31.0;
  var t1_: f32;
  if ((bits & 16) != 0) {
    t1_ = smooth_(0.0, min(3500.0, 0.8 * length_), t * length_);
  } else {
    t1_ = 1.0;
  }
  let grown: f32 = t1_;
  // (From its source as nothing; or, fed there, all of a river, as wide as the stream that feeds it brings.)
  var full: f32 = select(grown, 1.0, fed > 0.0);
  let wide: f32 = select(p2.w, p2.w * (fed + (1.0 - fed) * grown), fed > 0.0);
  if (ends.z > 1.0) {
    // (Under the one it ran into: `Chord::whole`.)
    full *= 1.0 - smooth_(0.25, 1.25, (along * length_) / box);
  } else if (along > 1.0 && (bits & 32) != 0) {
    full *= 1.0 - smooth_(1.0, 2.5, (along - 1.0) * length_ / box);
  }
  let threads: f32 = select(select(1.0, 0.0, pattern == 4 && p2.w >= 60.0), 2.0, pattern == 3 && p2.w >= 12.0);
  return vec4f(floor(s * 10.0 + 0.5) / 10.0, floor(wide * 10.0 + 0.5) * 128.0 + floor(full * 127.0 + 0.5), floor((p0.w + (p1.w - p0.w) * t - -12000.0) * 8.0 + 0.5) * 64.0 + floor(calm * 63.0 + 0.5), f32((bits >> 7u) & 2047) + 2048.0 * f32(i32(p3.z + 0.5) & 1023) + select(0.0, 2097152.0, (bits & 262144) != 0) + 4194304.0 * threads);
}

// How one of them runs, as a tile keeps it: how far its water has still to go there, a metre at a time, over its fall, m/m, in 63 steps (runs.wgsl unpacks both).
fn runsKept(at: i32, d: vec3f) -> f32 {
  let p0: vec4f = listed(at);
  let p1: vec4f = listed(at + 1);
  let bits: i32 = i32(listed(at + 3).x);
  let ab: vec3f = p1.xyz - p0.xyz;
  let len2: f32 = dot(ab, ab);
  let length_: f32 = sqrt(len2) * tile_.radiusKm * 1000.0;
  let along: f32 = select(0.0, dot(d - p0.xyz, ab) / len2, len2 > 0.0);
  // (Before its source and past its mouth by its line gone on straight, as riverKept.)
  let past: bool = (along > 1.0 && (bits & 32) != 0) || (along < 0.0 && (bits & 16) != 0 && (bits >> 19u) == 0);
  let far: f32 = floor(listed(at + 4).x + (1.0 - select(clamp(along, 0.0, 1.0), along, past)) * length_ + 0.5);
  let fall: f32 = max(0.0, p0.w - p1.w) / max(1.0, length_);
  return (far - FAR_ROUND * floor(far / FAR_ROUND)) * 64.0 + floor(clamp(log_(1.0 + fall / FALL_LEAST) / FALL_STEP, 0.0, 63.0) + 0.5);
}

// How much of a river there still is past its mouth, where one of its place's two others is the one it runs into: which (-1: none of them, or it is not past it), how much.
// (Its line goes on straight there, for that one's to be reached as that one wanders: where it bent away a dead arm was left, up to two cells long, its end higher than its mouth.)
fn pastIt_(k: i32, d: vec3f, box: f32) -> vec2f {
  if (nearest_[k].y == 0) {
    return vec2f(-1.0, 1.0);
  }
  let at: i32 = nearest_[k].x;
  let p0: vec3f = listed(at).xyz;
  let ab: vec3f = listed(at + 1).xyz - p0;
  let p3: vec4f = listed(at + 3);
  let len2: f32 = dot(ab, ab);
  let past: f32 = (dot(d - p0, ab) / max(len2, 1e-20) - 1.0) * sqrt(len2) * tile_.radiusKm * 1000.0 / box;
  let into: i32 = i32(p3.z) & 1023;
  if ((i32(p3.x) & 32) == 0 || past <= 0.0 || into == 0) {
    return vec2f(-1.0, 1.0);
  }
  for (var j: i32 = 0; j < 3; j++) {
    if (j != k && nearest_[j].y == into) {
      return vec2f(f32(j), (1.0 - smooth_(0.5, 1.5, past)) * (1.0 - smooth_(0.25, 0.75, max(0.0, nearOff_[j]) / box)));
    }
  }
  return vec2f(-1.0, 1.0);
}

// The same in a glacier's trough: from its floor's edge up a parabola so wide, then as steep as its side (map/ice.rs `over_floor`).
fn riseIn(x: f32, floor_: f32, side: f32, up: f32, trough: f32) -> f32 {
  let y: f32 = abs(x) - floor_;
  let whole_: f32 = 0.5 * side * trough;
  let top: f32 = select(sqrt(2.0 * trough * up / side), 0.5 * trough + up / side, up > whole_);
  let t: f32 = clamp(y, 0.0, top);
  let u: f32 = min(t, trough);
  let v: f32 = max(0.0, t - trough);
  let g: f32 = side * u * (u / trough) * u / 6.0 + v * (whole_ + 0.5 * side * v) + up * max(0.0, y - top);
  return select(g, -g, x < 0.0);
}

fn rise(x: f32, floor_: f32, side: f32, up: f32, trough: f32) -> f32 {
  if (trough > 0.0) { return riseIn(x, floor_, side, up, trough); }
  let y: f32 = abs(x);
  let top: f32 = floor_ + up / side;
  let g: f32 = select(select((up * up) / (2.0 * side) + up * (y - top), (side * (y - floor_) * (y - floor_)) / 2.0, y <= top), 0.0, y <= floor_);
  return select(g, -g, x < 0.0);
}

fn valleys(list: vec2i, d: vec3f, box: f32, h: f32) {
  let R: f32 = tile_.radiusKm * 1000.0;
  for (var n: i32 = 0; n < list.y; n++) {
    let at: i32 = list.x + n * 5;
    let p0: vec4f = listed(at);
    let p1: vec4f = listed(at + 1);
    let p2: vec4f = listed(at + 2);
    let trough: f32 = listed(at + 4).w;
    // (A world's own land's over a cell and a half, a fold that runs slantwise over the cells stood in teeth; and a wide floor's foot over more than half
    // of it, its bed left flat: its two edges ran on as straight lines.)
    let half_: f32 = select(0.5 * box, max(0.75 * box, 0.6 * p2.y), tile_.meant > 0);
    if (tile_.beside > 0) {
      besides(at, p0, p1, p2, d, box);
    }
    let ab: vec3f = p1.xyz - p0.xyz;
    let len2: f32 = dot(ab, ab);
    let halfLen: f32 = sqrt(len2) / 2.0;
    let reach: f32 = (min(p2.z, max((h - min(p0.w, p1.w)) / p2.x + p2.y + 0.5 * trough, p2.y + box)) + half_) / R + halfLen;
    let md: vec3f = d - (p0.xyz + p1.xyz) / 2.0;
    if (dot(md, md) > reach * reach) {
      continue;
    }
    let ad: vec3f = d - p0.xyz;
    let t: f32 = select(0.0, clamp(dot(ad, ab) / len2, 0.0, 1.0), len2 > 0.0);
    let ov: vec3f = ad - t * ab;
    let off: f32 = length(ov) * R;
    let bed: f32 = p0.w + (p1.w - p0.w) * t;
    if (bed < v_rim - 1.0 && off < v_out.x) { v_out = vec3f(off, bed, max(p2.y, p2.w)); }
    let up: f32 = h - bed;
    if (up <= 0.0) {
      continue;
    }
    // (A world's own land: as steep as told and no steeper, its ridge where the next stream's side comes up; past where any is known, up to its summits.)
    let ours: bool = tile_.meant > 0;
    let side: f32 = select(max(p2.x, up / max(1.0, p2.z - p2.y)), p2.x, ours);
    var low: f32 = bed + (rise(off + half_, p2.y, side, up, trough) - rise(off - half_, p2.y, side, up, trough)) / (2.0 * half_);
    if (ours) { low += max(0.0, h - low) * smooth_(0.8 * p2.z, p2.z, off); }
    if (low < v_low) {
      v_low = low;
      v_foot = bed;
    }
    if (off < v_off) {
      let p3: vec4f = listed(at + 3);
      v_off = off;
      v_bed = bed;
      v_floor_ = p2.y;
      v_wide = p2.w;
      v_pattern = i32(p3.x) & 15;
      v_phase = select(0.0, p3.y + (2.0 * PI * (1.0 - t) * 2.0 * halfLen * R) / (20.0 * p2.w), (i32(p3.x) & 64) != 0);
      v_side = select(1.0, -1.0, dot(ov, cross(p0.xyz, ab)) < 0.0);
      v_stepHigh = p3.w;
      v_slope = select(side, side * clamp((off - p2.y) / max(trough, 1.0), 0.2, 1.0), trough > 0.0);
    }
  }
}

// The list of a river level's cell (tileLists.ts): where it begins, how many pieces.
fn listOf(level: i32, cell: vec3i) -> vec2i {
  for (var r: i32 = 0; r < 3; r++) {
    let q: vec4i = tile_.rects[level * 3 + r];
    let e: vec2i = tile_.rectsAt[level * 3 + r].xy;
    if (q.w == 0) {
      break;
    }
    if (q.x != cell.z) {
      continue;
    }
    let xy: vec2i = cell.xy - q.yz;
    if (xy.x < 0 || xy.y < 0 || xy.x >= q.w || xy.y >= e.x) {
      continue;
    }
    let t: vec4f = listed(e.y + xy.y * q.w + xy.x);
    return vec2i(i32(t.x + 0.5), i32(t.y + 0.5));
  }
  return vec2i(0);
}
