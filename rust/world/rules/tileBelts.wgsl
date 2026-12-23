//! uses: cube, noise, sums, tileNumbers

// What its plates' edges make of a place's land, each belt of mountains its own (world/src/map/belts.rs and edges.rs, the same numbers).

// How high, m; how mountainous; how much its land is bent down beside them, for its plains.
var<private> b_high: f32;
var<private> b_rough: f32;
var<private> b_bent: f32;

// Where a place is by the edge of two plates: how far from it and how far along it, km; the way across it there.
struct Edge { off: f32, along: f32, across: vec3f }

struct Belt { id: i32, age: f32, tall: f32, wide: f32, plateau: f32, far: f32, over: f32 }

// How much of the land each two of the three nearest plates make: the first and the second, the first and the third, the second and the third.
fn threeOf(off: vec3f) -> vec3f {
  let e: vec3f = off * (tile_.radiusKm / 2.0);
  let p: vec3f = vec3f(smooth_(-300.0, 300.0, e.z - e.y), smooth_(-300.0, 300.0, e.y - e.z), smooth_(-300.0, 300.0, e.x - e.z));
  return p / (p.x + p.y + p.z);
}

fn toward(p: vec3f, w: vec3f) -> vec3f { return unit(p - dot(p, w) * w); }

fn edgeOf(a: vec3f, b: vec3f, w: vec3f, more: f32) -> Edge {
  let t: vec3f = toward(b, w) - toward(a, w);
  let turn: f32 = length(t);
  let middle: vec3f = unit(a + b);
  let pole: vec3f = unit(cross(a, b));
  return Edge((more * tile_.radiusKm) / max(turn, 0.12), tile_.radiusKm * atan2_(dot(w, pole), dot(w, middle)), unit(t));
}

fn bent(u: f32, by: f32) -> f32 { return u + by * u * (1.0 - u); }

fn beltOf(i: i32, j: i32) -> Belt {
  let id: i32 = i * 64 + j;
  let draw: i32 = 1024 * (1 + tile_.plateDraw[i].x) + tile_.plateDraw[j].x;
  let salt: i32 = tile_.beltSalt;
  let age: f32 = bent(hash3(vec3i(id, 1, draw), salt), tile_.beltLean);
  return Belt(
    id,
    age,
    mix(0.38, 1.1, 0.7 * age + 0.3 * hash3(vec3i(id, 2, draw), salt)),
    mix(0.8, 2.0, hash3(vec3i(id, 3, draw), salt)),
    smooth_(0.25, 0.8, hash3(vec3i(id, 4, draw), salt)),
    mix(220.0, 1300.0, bent(hash3(vec3i(id, 5, draw), salt), -0.4)),
    select(1.0, -1.0, hash3(vec3i(id, 6, draw), salt) < 0.5),
  );
}

// A belt's own noise along it, -1 to 1, then over its insides, along it and across it.
fn alongIt(id: i32, s: f32, which: i32) -> f32 {
  let i: i32 = i32(floor(s));
  let u: f32 = s - floor(s);
  return 2.0 * mix(hash3(vec3i(i, id, which), tile_.beltSalt), hash3(vec3i(i + 1, id, which), tile_.beltSalt), u * u * (3.0 - 2.0 * u)) - 1.0;
}

fn insideIt(id: i32, s: f32, x: f32, which: i32) -> f32 {
  let i: i32 = i32(floor(s));
  let j: i32 = i32(floor(x));
  let k: i32 = 16 + 8 * id + which;
  var u: vec2f = vec2f(s - floor(s), x - floor(x));
  u = u * u * (3.0 - 2.0 * u);
  let a: f32 = mix(hash3(vec3i(i, j, k), tile_.beltSalt), hash3(vec3i(i + 1, j, k), tile_.beltSalt), u.x);
  let b: f32 = mix(hash3(vec3i(i, j + 1, k), tile_.beltSalt), hash3(vec3i(i + 1, j + 1, k), tile_.beltSalt), u.x);
  return 2.0 * mix(a, b, u.y) - 1.0;
}

// A belt across, `s` km along it, `y` km behind its crest: how high (of its world's highest), how mountainous, how far its high land goes there, km.
fn acrossIt(b: Belt, s: f32, y: f32, part: f32) -> vec3f {
  let knot: f32 = alongIt(b.id, s / 380.0, 1);
  let side: f32 = alongIt(b.id, s / 230.0, select(7, 6, y < 0.0));
  let x: f32 = y / (b.wide * (1.0 + 0.28 * alongIt(b.id, s / 700.0, 2) + 0.3 * side));
  let far: f32 = part * b.far * (1.0 + 0.5 * alongIt(b.id, s / 900.0, 3) + 0.25 * alongIt(b.id, s / 260.0, 4));
  let zone: f32 = smooth_(-120.0, 60.0, y) * (1.0 - smooth_(0.75 * far, 1.25 * far + 160.0, y));
  let ranges: f32 = 0.65 * insideIt(b.id, s / 520.0, y / 190.0, 0) + 0.35 * insideIt(b.id, s / 260.0 + 9.5, y / 105.0, 1);
  let crest: f32 = bell(x, select(180.0, 112.0, x < 0.0));
  let rim: f32 = (0.3 + 0.7 * b.plateau) * bell(y - far - 50.0, 115.0);
  return vec3f(
    b.tall * (0.5 * crest * (0.9 + 0.7 * knot) + zone * (0.155 + 0.21 * b.plateau + 0.21 * ranges * (1.0 - 0.4 * b.plateau)) + 0.18 * rim * (1.0 + 0.8 * ranges)),
    (0.5 + 0.5 * b.age) * (0.78 * crest * (1.0 + 0.3 * knot) + zone * (0.24 + 0.4 * ranges) * (1.0 - 0.35 * b.plateau) + 0.45 * rim * (1.0 + ranges)),
    1.2 * far,
  );
}

fn trench(over: f32) -> f32 {
  return bell(over, select(45.0, 60.0, over > 0.0));
}

// Two plates pushed together: `here` and `there` how much of a continent each brings, `side` 1 on the first listed's side, `stray` how far its lines stray, km.
fn together(b: Belt, e: Edge, push: f32, part: f32, side: f32, here: f32, there: f32, stray_: f32, deep: f32) {
  let much: f32 = sqrt(min(1.0, (push - 0.05) / 0.7));
  let stray: f32 = 150.0 * alongIt(b.id, e.along / 450.0, 0) + stray_;
  let over: f32 = side * b.over * e.off;
  let both: f32 = here * there;
  let landward: f32 = here * (1.0 - there);
  let seaward: f32 = (1.0 - here) * there;
  let seas: f32 = (1.0 - here) * (1.0 - there);
  let y: vec3f = vec3f(over + stray - 50.0, e.off + stray - 150.0, -e.off + stray - 150.0);
  let a: vec3f = both * acrossIt(b, e.along, y.x, 1.0);
  let c: vec3f = acrossIt(b, e.along, y.y, 0.65);
  let f: vec3f = acrossIt(b, e.along, y.z, 0.65);
  let isles: f32 = 0.7 * much * seas * (1.0 + 0.6 * alongIt(b.id, e.along / 190.0, 4)) * bell(over + stray - 140.0, 95.0);
  let sunk: f32 = 3500.0 * min(1.0, push) * (landward * trench(e.off) + seaward * trench(-e.off) + seas * trench(over));
  let bent_: f32 = both * bell(y.x + 340.0, 150.0) + 0.8 * (landward * bell(y.y - c.z - 430.0, 190.0) + seaward * bell(y.z - f.z - 430.0, 190.0));
  b_high += part * (much * tile_.peak * (a.x + landward * c.x + seaward * f.x) + (deep + 900.0) * 1.3 * isles - sunk);
  b_rough += part * (much * (a.y + landward * c.y + seaward * f.y) + isles);
  b_bent += part * much * bent_;
}

// Two plates parting, in a continent: a broad swell, its shoulders, a valley along it here and there.
fn apart(b: Belt, e: Edge, push: f32, part: f32) {
  let much: f32 = sqrt(min(1.0, push)) * part;
  let long_: f32 = 0.5 + 0.5 * alongIt(b.id, e.along / 420.0, 5);
  let shoulder: f32 = bell(e.off - 190.0, 120.0) * (0.3 + 0.7 * long_);
  b_high += much * (500.0 * bell(e.off, 420.0) * (0.4 + 0.6 * long_) + 350.0 * shoulder - 900.0 * bell(e.off, 95.0) * smooth_(0.25, 0.7, long_));
  b_rough += much * 0.4 * shoulder;
}
