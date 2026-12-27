//! uses: tileNumbers

// The planet's cube, its faces and a level's cells on them; the first level's numbers read between its cells.

// The cube (globeMap.ts faceWay, wayFace, cellOf, cellAround).
fn faceVec(face: i32, a: f32, b: f32) -> vec3f {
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

fn wayFace(d: vec3f, face: ptr<function, i32>, st: ptr<function, vec2f>) {
  let a: vec3f = abs(d);
  var sc: f32;
  var tc: f32;
  var ma: f32;
  if (a.x >= a.y && a.x >= a.z) {
    ma = a.x;
    tc = -d.y;
    if (d.x > 0.0) {
      *face = 0;
      sc = -d.z;
    } else {
      *face = 1;
      sc = d.z;
    }
  } else if (a.y >= a.z) {
    ma = a.y;
    sc = d.x;
    if (d.y > 0.0) {
      *face = 2;
      tc = d.z;
    } else {
      *face = 3;
      tc = -d.z;
    }
  } else {
    ma = a.z;
    tc = -d.y;
    if (d.z > 0.0) {
      *face = 4;
      sc = d.x;
    } else {
      *face = 5;
      sc = -d.x;
    }
  }
  *st = (vec2f(sc, tc) / ma + 1.0) / 2.0;
}

// The cell of a level of so many cells a side the way d is in: (i, j, face).
fn cellIn(d: vec3f, size: i32) -> vec3i {
  var face: i32;
  var st: vec2f;
  wayFace(d, &face, &st);
  // (Never under 0: at a cube's corner a number over itself may come out a hair over 1 here, and a cell numbered -1 reads as nothing.)
  return vec3i(clamp(vec2i(floor(st * f32(size))), vec2i(0), vec2i(size - 1)), face);
}

fn around(face: i32, i: i32, j: i32, size: i32) -> vec3i {
  if (i >= 0 && j >= 0 && i < size && j < size) {
    return vec3i(i, j, face);
  }
  return cellIn(faceVec(face, (2.0 * (f32(i) + 0.5)) / f32(size) - 1.0, (2.0 * (f32(j) + 0.5)) / f32(size) - 1.0), size);
}

fn cell(which: i32, c: vec3i) -> vec4f { return planes[(which * 6 + c.z) * tile_.size * tile_.size + c.y * tile_.size + c.x]; }

fn plane(which: i32, d: vec3f) -> vec4f {
  var face: i32;
  var st: vec2f;
  wayFace(d, &face, &st);
  let xy: vec2f = st * f32(tile_.size) - 0.5;
  let ij: vec2i = vec2i(floor(xy));
  let uv: vec2f = xy - floor(xy);
  let a: vec4f = cell(which, around(face, ij.x, ij.y, tile_.size));
  let b: vec4f = cell(which, around(face, ij.x + 1, ij.y, tile_.size));
  let c: vec4f = cell(which, around(face, ij.x, ij.y + 1, tile_.size));
  let e: vec4f = cell(which, around(face, ij.x + 1, ij.y + 1, tile_.size));
  return (a * (1.0 - uv.x) + b * uv.x) * (1.0 - uv.y) + (c * (1.0 - uv.x) + e * uv.x) * uv.y;
}

// How much of a lake there is the way d, its level (globeMap.ts lakeAt): its own cells' alone; how much of its sea's level.
fn lakeAt(d: vec3f) -> vec3f {
  var face: i32;
  var st: vec2f;
  wayFace(d, &face, &st);
  let xy: vec2f = st * f32(tile_.size) - 0.5;
  let ij: vec2i = vec2i(floor(xy));
  let uv: vec2f = xy - floor(xy);
  var sum: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 4; k++) {
    let c: vec4f = cell(WATERS_, around(face, ij.x + (k & 1), ij.y + (k >> 1u), tile_.size));
    let by: f32 = select(1.0 - uv.x, uv.x, (k & 1) == 1) * select(1.0 - uv.y, uv.y, (k >> 1u) == 1);
    sum += by * vec3f(c.z, c.z * c.w, select(0.0, 1.0, c.z == 0.0 && c.w >= 0.0));
  }
  return vec3f(sum.x, select(0.0, sum.y / sum.x, sum.x > 0.0), sum.z);
}

// The lake nearest the way d, told by the nine cells round it, on a world's own land: how much of what lies round is its (1 in its middle, a half at its cells' edge, 0 a cell off), less what is
// another's at another height: between two there is a shore of each; its level; how deep it is on the whole, m; how near the middle of a cell of its own.
fn lakeRound(d: vec3f) -> vec4f {
  var face: i32;
  var st: vec2f;
  wayFace(d, &face, &st);
  let xy: vec2f = st * f32(tile_.size);
  let ij: vec2i = vec2i(floor(xy));
  let t: vec2f = xy - floor(xy) - 0.5;
  let low: vec2f = 0.5 * (0.5 - t) * (0.5 - t);
  let mid: vec2f = 0.75 - t * t;
  let top: vec2f = 0.5 * (0.5 + t) * (0.5 + t);
  var most: f32 = 0.0;
  var level: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let c: vec4f = cell(WATERS_, around(face, ij.x + k % 3 - 1, ij.y + k / 3 - 1, tile_.size));
    let by: f32 = c.z * select(select(top.x, mid.x, k % 3 == 1), low.x, k % 3 == 0) * select(select(top.y, mid.y, k / 3 == 1), low.y, k / 3 == 0);
    level = select(level, c.w, by > most);
    most = max(most, by);
  }
  if (most <= 0.0) { return vec4f(0.0); }
  var its: f32 = 0.0;
  var other: f32 = 0.0;
  var deep: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let c: vec4f = cell(WATERS_, around(face, ij.x + k % 3 - 1, ij.y + k / 3 - 1, tile_.size));
    let by: f32 = c.z * select(select(top.x, mid.x, k % 3 == 1), low.x, k % 3 == 0) * select(select(top.y, mid.y, k / 3 == 1), low.y, k / 3 == 0);
    let same: bool = abs(c.w - level) < 0.5;
    its += select(0.0, by, same);
    other += select(by, 0.0, same);
    deep += select(0.0, by * max(0.0, c.w - c.y), same);
  }
  let own: vec4f = cell(WATERS_, around(face, ij.x, ij.y, tile_.size));
  let core: f32 = select(0.0, 1.0 - smooth_(0.1, 0.4, length(t)), own.z > 0.0 && abs(own.w - level) < 0.5);
  return vec4f(max(0.0, its - other), level, deep / its, core);
}

fn unit(v: vec3f) -> vec3f {
  let l: f32 = length(v);
  return select(v, v / l, l > 0.0);
}

fn smooth_(a: f32, b: f32, v: f32) -> f32 {
  let t: f32 = clamp((v - a) / (b - a), 0.0, 1.0);
  return t * t * (3.0 - 2.0 * t);
}
