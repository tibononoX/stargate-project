//! uses: bound, ground/painting, stones/crystals

// Rock in uneven courses, level across its square: `n` of them a square up, each broken along it in blocks some `long_` times as long as thick, every joint going
// its own way; each block stands out or lies back by its own number and by how the rock swells there, so that some neighbours are one.
struct Block_ {
  // How high it stands, about 0; its own number; how far its nearest end is, in courses, and how high the one past it stands.
  high: f32,
  own: f32,
  end: f32,
  next: f32,
}
// Where course `k` begins, there.
fn joint_(x: f32, k: i32, n: i32, salt: i32) -> f32 {
  return f32(k) + 0.62 * dice_(vec2i(3, k), n, salt).x + 0.2 * swell_(vec2f(x, 0.37 + 0.11 * f32((k % n + n) % n)), 3, salt + 1) + 0.12 * swell_(vec2f(x, 0.71 + 0.07 * f32((k % n + n) % n)), 11, salt + 2);
}
fn stood_(id: i32, row: i32, n: i32, many: i32, salt: i32) -> f32 {
  let own: vec4f = dice_(vec2i(id, row), many, salt + 31 + row);
  let swells: f32 = swell_(vec2f((f32(id) + 0.5) / f32(many), (f32(row) + 0.5) / f32(n)), 3, salt + 3);
  // (One in two stands as its bed does.)
  let bed: f32 = dice_(vec2i(7, row), n, salt + 4).x - 0.5;
  return 0.55 * bed + 0.7 * swells + select(0.0, 0.8 * (own.x - 0.5), own.y > 0.5);
}
fn block_(p: vec2f, k: i32, n: i32, many: i32, salt: i32) -> Block_ {
  let x: f32 = p.x * f32(many);
  let slant: f32 = 1.1 * (p.y * f32(n) - f32(k) - 0.5) * f32(many) / f32(n);
  let row: i32 = ((k % n) + n) % n;
  let from_: i32 = i32(floor(x));
  var in_: vec2f = vec2f(9.0);
  var id: i32 = from_;
  for (var j: i32 = -1; j < 2; j++) {
    let a: vec4f = dice_(vec2i(from_ + j, row), many, salt + 5 + row);
    let b: vec4f = dice_(vec2i(from_ + j + 1, row), many, salt + 5 + row);
    let lo: f32 = f32(from_ + j) + 0.8 * a.x + slant * (a.y - 0.5);
    let hi: f32 = f32(from_ + j + 1) + 0.8 * b.x + slant * (b.y - 0.5);
    if (x >= lo && x < hi) {
      in_ = vec2f(x - lo, hi - x);
      id = from_ + j;
    }
  }
  let own: vec4f = dice_(vec2i(id, row), many, salt + 31 + row);
  return Block_(stood_(id, row, n, many, salt), own.z, min(in_.x, in_.y) * f32(n) / f32(many), stood_(select(id + 1, id - 1, in_.x < in_.y), row, n, many, salt));
}
// How high it stands there, about 0; the block's own number; how near a joint one is, 1 at it, each `wide` courses wide. The one that stands out is worn over
// its edge by `worn` courses.
fn courses_(uv: vec2f, n: i32, many: i32, salt: i32, worn: f32, wide: f32) -> vec3f {
  let y: f32 = uv.y * f32(n);
  var k: i32 = i32(floor(y)) - 1;
  for (var j: i32 = 0; j < 3; j++) {
    if (joint_(uv.x, k + 1, n, salt) <= y) { k++; }
  }
  let under: f32 = y - joint_(uv.x, k, n, salt);
  let over: f32 = joint_(uv.x, k + 1, n, salt) - y;
  let me: Block_ = block_(uv, k, n, many, salt);
  let next: Block_ = block_(uv, select(k + 1, k - 1, under < over), n, many, salt);
  let off: f32 = min(under, over);
  // (Two of its picture's points and a half to go from one to the other: a step in none stood in stitches.)
  let rim: f32 = 1.3 * RIM_ * f32(n);
  let turned: f32 = 1.0 - clamp(off / max(worn, 1e-3), 0.0, 1.0);
  let ends: f32 = 1.0 - clamp(me.end / max(worn, 1e-3), 0.0, 1.0);
  // (Two that stand alike are one: no joint shows between them.)
  let apart: f32 = smoothstep(0.06, 0.22, abs(me.high - me.next));
  let level: f32 = me.high - 0.5 * max(me.high - next.high, 0.0) * turned * turned - 0.5 * max(me.high - me.next, 0.0) * ends * ends;
  let across: f32 = min(me.high, next.high) + 0.25 * abs(me.high - next.high);
  let along: f32 = min(me.high, me.next) + 0.25 * abs(me.high - me.next);
  let h: f32 = mix(across, mix(along, level, smoothstep(0.0, rim, me.end)), smoothstep(0.0, rim, off));
  return vec3f(h, me.own, max((1.0 - smoothstep(0.0, wide, off)) * (0.35 + 0.65 * smoothstep(0.03, 0.2, abs(me.high - next.high))), apart * (1.0 - smoothstep(0.0, wide, me.end))));
}
// Flakes that broke off its face, some `n` a square across: 1 where the old face still stands, 0 where it is gone, straight edges and sharp corners between.
// Gone where a surface of flat sides (facets_) dips under `from_`, about 0: a few large, many small.
fn flakes_(uv: vec2f, n: i32, salt: i32, from_: f32) -> f32 {
  let f: f32 = facets_(uv, n, salt, 1.0).x * 0.012 * f32(n);
  return smoothstep(0.0, 0.9 * RIM_ * f32(n), f - from_);
}
// How far a place is moved so that what is drawn there crumbles along its edges, straight bit by straight bit: `by` of a square, the bits some `n` a square across.
fn crumbs_(uv: vec2f, by: f32, n: i32, salt: i32) -> vec2f {
  return uv + 2.0 * by * 0.012 * f32(n) * vec2f(facets_(uv, n, salt, 1.0).x, facets_(uv + 0.37, n, salt + 2, 1.0).x);
}
// How rough the face of a break is, about 0, in a picture's heights (its 1 a twentieth of its side): alike at every size, from `n` a square across down.
fn rough_(uv: vec2f, n: i32, salt: i32) -> f32 {
  var h: f32 = 0.0;
  var a: f32 = 1.6 / f32(n);
  var k: i32 = n;
  for (var i: i32 = 0; i < 5; i++) {
    h += a * swell_(uv, k, salt + i);
    a *= 0.58;
    k *= 2;
  }
  return h;
}
