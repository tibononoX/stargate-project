//! uses: bound

// What a ground's square is painted with (rust-plan/20, part 9): things laid one by one, over one another, a noise with no blocks, broken plates, slabs, cracks,
// the wind's ripples. Each meets itself at the square's edges: `n` is so many cells a side.
const TAU_: f32 = 6.28318530718;
// An edge is no sharper than this, of the square's side: two and a half of its picture's 512 points.
const RIM_: f32 = 0.005;

// How high a thing of `n` cells a side stands in a square's heights, whose 1 is 1.2 % of its side: truly so at its foot, `most` at its top however tall it is.
fn stands_(h: f32, n: i32, most: f32) -> f32 {
  return most * (1.0 - exp(-83.0 * max(h, 0.0) / (f32(n) * most)));
}
// 0 at a line that far off (in cells of `n` a side), 1 from an edge's width on.
fn clear_(off: f32, n: i32) -> f32 {
  return smoothstep(0.0, RIM_ * f32(n), off);
}

// Four numbers, 0 to 1, of a cell.
fn dice_(cell: vec2i, n: i32, salt: i32) -> vec4f {
  let c: vec2u = vec2u((cell % n + n) % n) + 1u;
  var v: vec3u = vec3u(c, u32(salt * 7919 + n) ^ fr.u_paint_seed);
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  let a: u32 = v.x ^ v.y ^ v.z;
  let b: u32 = v.x ^ (v.y >> 7u) ^ (v.z * 31u);
  return vec4f(vec4u(a & 0xffffu, a >> 16u, b & 0xffffu, b >> 16u)) / 65536.0;
}

// A noise by its slopes at the grid's points, about 0, from some -0.7 to 0.7: none of the grid's blocks show.
fn slopeAt_(cell: vec2i, n: i32, salt: i32, off: vec2f) -> f32 {
  let a: f32 = TAU_ * dice_(cell, n, salt).x;
  return cos(a) * off.x + sin(a) * off.y;
}
fn swell_(uv: vec2f, n: i32, salt: i32) -> f32 {
  let p: vec2f = uv * f32(n);
  let i: vec2i = vec2i(floor(p));
  let f: vec2f = p - floor(p);
  let t: vec2f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let low: f32 = mix(slopeAt_(i, n, salt, f), slopeAt_(i + vec2i(1, 0), n, salt, f - vec2f(1.0, 0.0)), t.x);
  let high: f32 = mix(slopeAt_(i + vec2i(0, 1), n, salt, f - vec2f(0.0, 1.0)), slopeAt_(i + vec2i(1, 1), n, salt, f - vec2f(1.0, 1.0)), t.x);
  return mix(low, high, t.y);
}
// The same with finer ones on it, each half as wide and half as strong.
fn swells_(uv: vec2f, n: i32, salt: i32, many: i32) -> f32 {
  var sum: f32 = 0.0;
  var by: f32 = 1.0;
  for (var k: i32 = 0; k < many; k++) {
    sum += by * swell_(uv, n << u32(k), salt + k);
    by *= 0.5;
  }
  return sum;
}
// A place moved a little by a noise, so that no line runs straight along the grid.
fn bent_(uv: vec2f, by: f32, n: i32, salt: i32) -> vec2f {
  return uv + by * vec2f(swell_(uv, n, salt), swell_(uv, n, salt + 1));
}

// Things of one kind laid on a square: how many of its cells have one, from how wide to how wide (in cells), how much rarer the wide ones (a power), how much
// longer than wide at most, how many sides, how round their corners (0 to 1); how tall for their width, how much of it is sunk, how far their tops lean, how
// flat they are (a power: 2 a dome, 4 a slab), how wide the shade at their foot (in cells); where they crowd: by a noise of `crowdN` cells, so few of them
// where it is under `crowd.y`, all from `crowd.z`; how broken they are: 0 their round shape, 1 flat faces that meet along edges, some steep, one side of
// them in the light and one out of it.
struct Things_ {
  share: f32,
  least: f32,
  most: f32,
  few: f32,
  long_: f32,
  sides: i32,
  round_: f32,
  tall: f32,
  sunk: f32,
  lean: f32,
  flat_: f32,
  foot: f32,
  crowd: vec3f,
  crowdN: i32,
  cut: f32,
}
// The one that shows there: how high it stands there, in cells (0: none), and at its top; its own number; how near the foot of one is where none is (1 at it).
struct Laid_ {
  h: f32,
  top: f32,
  id: f32,
  foot: f32,
}
// How high it stands in a square's heights: lower if it is tall, its own round shape kept (cut off at a height they were flat, a line round each).
fn rests_(l: Laid_, n: i32, most: f32) -> f32 {
  return stands_(l.top, n, most) * l.h / max(l.top, 1e-4);
}
// How light a thing is there for its shape alone: its sides see less of the sky than its top. About 0: from -1 at its foot to 0.5.
fn rounded_(l: Laid_) -> f32 {
  let up: f32 = clamp(l.h / max(l.top, 1e-4), 0.0, 1.0);
  return 1.5 * smoothstep(0.0, 0.85, up) - 1.0;
}
// How sharp the edges between a broken thing's faces are.
const FACE_: f32 = 11.0;
// One thing's shape, `r` a place from its middle in its own half widths, `b` its numbers: how far out that is (1: its outline), how high it stands there, 1 its
// top or so, 0 past its outline.
fn shaped_(r: vec2f, cell: vec2i, salt: i32, b: vec4f, o: Things_) -> vec2f {
  // (Its outline: so many flat sides, each its own way off.)
  let power: f32 = mix(10.0, 3.0, o.round_);
  var out: f32 = 0.0;
  var faces: f32 = 0.0;
  for (var k: i32 = 0; k < o.sides; k++) {
    let w: vec4f = dice_(cell * vec2i(3, 5) + vec2i(k, 0), 4096, salt + 31);
    let turn: f32 = TAU_ * (f32(k) + 0.7 * (w.x - 0.5)) / f32(o.sides);
    let along: f32 = (cos(turn) * r.x + sin(turn) * r.y) / (0.78 + 0.34 * w.y);
    out += pow(max(0.0, along), power);
    // (A face up from that side, steep or slanting; the lowest of them all is the stone's.)
    faces += exp(-FACE_ * (0.5 + 2.6 * w.z * w.z) * (1.0 - along));
  }
  out = pow(out, 1.0 / power);
  if (out >= 1.0) {
    return vec2f(out, 0.0);
  }
  let way: vec2f = vec2f(cos(TAU_ * b.z), sin(TAU_ * b.z));
  let shape: f32 = sqrt(1.0 - pow(out, o.flat_)) * (1.0 + o.lean * (0.4 + 0.6 * b.w) * dot(way, r));
  if (o.cut <= 0.0) {
    return vec2f(out, shape);
  }
  // (Its top: two flat pieces that lean apart, an edge between them.)
  let one: f32 = 0.95 + 0.4 * dot(way, r);
  let turn: f32 = TAU_ * (b.z + 0.3 + 0.4 * fract(b.w * 7.7));
  let two: f32 = 0.85 + 0.55 * fract(b.x * 5.3) * dot(vec2f(cos(turn), sin(turn)), r);
  return vec2f(out, mix(shape, max(0.0, -log(faces + exp(-FACE_ * one) + exp(-FACE_ * two)) / FACE_), o.cut));
}
fn things_(uv: vec2f, n: i32, salt: i32, o: Things_) -> Laid_ {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var best: Laid_ = Laid_(0.0, 0.0, 0.0, 0.0);
  let reach: i32 = i32(ceil(0.62 * o.most * o.long_));
  for (var y: i32 = -reach; y <= reach; y++) {
    for (var x: i32 = -reach; x <= reach; x++) {
      let cell: vec2i = at + vec2i(x, y);
      let a: vec4f = dice_(cell, n, salt);
      let b: vec4f = dice_(cell, n, salt + 5);
      let half_: f32 = 0.5 * mix(o.least, o.most, pow(a.w, o.few));
      let long_: f32 = mix(1.0, o.long_, b.x);
      let away: vec2f = p - vec2f(cell) - a.xy;
      if (dot(away, away) > 2.9 * half_ * half_ * long_ * long_) {
        continue;
      }
      let there: f32 = o.crowd.x + (1.0 - o.crowd.x) * smoothstep(o.crowd.y, o.crowd.z, swell_((vec2f(cell) + a.xy) / f32(n), o.crowdN, salt + 9));
      if (a.z > o.share * there) {
        continue;
      }
      let c: f32 = cos(TAU_ * b.y);
      let s: f32 = sin(TAU_ * b.y);
      let r: vec2f = vec2f((c * away.x + s * away.y) / long_, c * away.y - s * away.x) / half_;
      let s_: vec2f = shaped_(r, cell, salt, b, o);
      let out: f32 = s_.x;
      if (out >= 1.0) {
        best.foot = max(best.foot, 1.0 - clamp((out - 1.0) * half_ / o.foot, 0.0, 1.0));
        continue;
      }
      let tall: f32 = o.tall * half_ * (0.7 + 0.6 * b.w);
      // (Up from its rim over two of the picture's points and more: a step stood in teeth.)
      let rim: f32 = smoothstep(0.0, RIM_, (1.0 - out) * half_ / f32(n));
      let h: f32 = tall * rim * (s_.y - o.sunk);
      if (h > best.h) {
        best.h = h;
        best.top = tall * (1.0 - o.sunk);
        best.id = fract(a.z * 91.7 + b.z);
      }
    }
  }
  // (Shade lies on the ground, not on what stands over it.)
  best.foot *= 1.0 - step(1e-5, best.h);
  return best;
}

// A square broken in plates: how far its nearest edge is, in cells, the plate's own number, where in it one is.
struct Plate_ {
  edge: f32,
  id: f32,
  in_: vec2f,
}
fn corner_(cell: vec2i, n: i32, salt: i32) -> vec3f {
  let a: vec4f = dice_(cell, n, salt);
  return vec3f(vec2f(cell) + 0.5 + 0.97 * (a.xy - 0.5), a.z);
}
fn plates_(uv: vec2f, n: i32, salt: i32) -> Plate_ {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var own: vec3f = vec3f(0.0);
  var near: f32 = 1e9;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let d: f32 = dot(c.xy - p, c.xy - p);
    if (d < near) {
      near = d;
      own = c;
    }
  }
  var edge: f32 = 9.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let way: vec2f = c.xy - own.xy;
    let l: f32 = length(way);
    // (Two corners close together are one plate: a crack between them ran beside the next, like a ladder's sides.)
    if (l > 0.42) {
      edge = min(edge, dot(0.5 * (c.xy + own.xy) - p, way) / l);
    }
  }
  return Plate_(edge, own.z, p - own.xy);
}
// Broken faces: each plate a flat piece that leans its own way (`lean` a cell) and lies higher or lower (`up`), two that meet going into each other over an
// edge's width, with no groove. Its height about 0, its number, how far its nearest edge is.
fn faces_(uv: vec2f, n: i32, salt: i32, lean: f32, up: f32) -> vec3f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var near: vec2f = vec2f(9.0);
  var id: f32 = 0.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let d: f32 = length(c.xy - p);
    if (d < near.x) {
      near = vec2f(d, near.x);
      id = c.z;
    } else {
      near.y = min(near.y, d);
    }
  }
  var sum: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let w: f32 = exp((near.x - length(c.xy - p)) / (0.35 * RIM_ * f32(n)));
    sum += w * vec2f(lean * leaning_(Plate_(0.0, c.z, p - c.xy)) + up * (fract(c.z * 5.7) - 0.5), 1.0);
  }
  return vec3f(sum.x / sum.y, id, 0.5 * (near.y - near.x));
}
// How a plate leans: its own way, so much a cell.
fn leaning_(p: Plate_) -> f32 {
  let a: f32 = TAU_ * fract(p.id * 7.31);
  return cos(a) * p.in_.x + sin(a) * p.in_.y;
}

// A bed of slabs, each there or gone (`from`: the higher, the fewer): how far inside its broken edge one is (under 0: past it), how far the slab's own joint.
struct Slab_ {
  inside: f32,
  joint: f32,
  id: f32,
  in_: vec2f,
}
fn slabThere_(c: vec3f, n: i32, from_: f32) -> bool {
  return swells_(c.xy / f32(n), 2, 141, 2) + 0.22 * (fract(c.z * 13.7) - 0.5) > from_;
}
fn slabs_(uv: vec2f, n: i32, salt: i32, from_: f32) -> Slab_ {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var own: vec3f = vec3f(0.0);
  var near: f32 = 1e9;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let d: f32 = dot(c.xy - p, c.xy - p);
    if (d < near) {
      near = d;
      own = c;
    }
  }
  let here: bool = slabThere_(own, n, from_);
  var joint: f32 = 9.0;
  var edge: f32 = 9.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let way: vec2f = c.xy - own.xy;
    let l: f32 = length(way);
    if (l > 1e-4) {
      let e: f32 = dot(0.5 * (c.xy + own.xy) - p, way) / l;
      joint = min(joint, e);
      if (slabThere_(c, n, from_) != here) {
        edge = min(edge, e);
      }
    }
  }
  return Slab_(select(-edge, edge, here), joint, own.z, p - own.xy);
}

// Long cracks, each a run of five pieces that turn a little where they meet, thinner to its ends, lying near one of two ways: how deep in one, 0 to 1.
fn splits_(uv: vec2f, n: i32, salt: i32, share: f32, long_: f32, wide: f32) -> f32 { return splitsFrom_(uv, n, salt, share, long_, wide, 1e-4); }
// The same, drawn no thinner than `least` (in cells), only fainter: a pale line thinner than its picture's points came out in beads.
fn splitsFrom_(uv: vec2f, n: i32, salt: i32, share: f32, long_: f32, wide: f32, least: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let reach: i32 = i32(ceil(0.5 * long_ + 0.3));
  var most: f32 = 0.0;
  for (var y: i32 = -reach; y <= reach; y++) {
    for (var x: i32 = -reach; x <= reach; x++) {
      let cell: vec2i = at + vec2i(x, y);
      let a: vec4f = dice_(cell, n, salt);
      if (a.z > share) {
        continue;
      }
      let b: vec4f = dice_(cell, n, salt + 1);
      let way: f32 = 0.5 + select(1.15, 0.0, b.x < 0.5) + 0.5 * (b.y - 0.5);
      let l: f32 = long_ * (0.5 + 0.5 * a.w);
      let r: vec2f = p - vec2f(cell) - a.xy;
      let s: f32 = (cos(way) * r.x + sin(way) * r.y) / l + 0.5;
      if (s <= 0.0 || s >= 1.0) {
        continue;
      }
      let k: i32 = i32(floor(5.0 * s));
      let from_: f32 = dice_(cell + vec2i(7 * k, 0), 4096, salt + 2).x;
      let to: f32 = dice_(cell + vec2i(7 * k + 7, 0), 4096, salt + 2).x;
      let off: f32 = abs(cos(way) * r.y - sin(way) * r.x - 0.09 * l * (mix(from_, to, 5.0 * s - f32(k)) - 0.5));
      let own: f32 = wide * (1.0 - pow(abs(2.0 * s - 1.0), 3.0));
      let w: f32 = max(own, least);
      most = max(most, min(1.0, own / w) * (1.0 - smoothstep(0.3 * w, w, off)));
    }
  }
  return most;
}

// Joints: the edges of a pavement of blocks, some open (so many of them: `share`), the rest shut and unseen; each its own width, thinner and wider as it
// goes, stopping on its way here and there, its lips chipped, the thin ones shallow. How deep in one, 0 to 1; how near one is, 1 at its lip; the block's own number.
fn joints_(uv: vec2f, n: i32, salt: i32, share: f32, wide: f32) -> vec3f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var own: vec3f = vec3f(0.0);
  var near: f32 = 1e9;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let d: f32 = dot(c.xy - p, c.xy - p);
    if (d < near) {
      near = d;
      own = c;
    }
  }
  let chip: f32 = 0.5 + 1.1 * swell_(uv, 60, salt + 3) + 0.9 * swell_(uv, 17, salt + 4);
  let alive: f32 = smoothstep(-0.22, 0.14, swell_(uv, 11, salt + 5));
  var deep: f32 = 0.0;
  var lip: f32 = 0.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let way: vec2f = c.xy - own.xy;
    let l: f32 = length(way);
    let pair: f32 = fract((c.z + own.z) * 43.7);
    if (l < 1e-4 || pair > share) {
      continue;
    }
    let off: f32 = dot(0.5 * (c.xy + own.xy) - p, way) / l;
    let w: f32 = wide * (0.35 + 1.3 * fract(pair * 91.3)) * clamp(chip, 0.12, 1.4) * alive;
    let much: f32 = clamp(1.6 * w / wide, 0.0, 1.0);
    deep = max(deep, much * (1.0 - smoothstep(0.25 * w, w + 0.5 * RIM_ * f32(n), off)));
    lip = max(lip, much * (1.0 - smoothstep(w, 3.5 * w + RIM_ * f32(n), off)));
  }
  return vec3f(deep, lip, own.z);
}

// Rock in beds: a pavement each of whose blocks lies on a bed of its own, one of `many` by the land's swell and its own chance; two on one bed are one. How
// high, in beds; the block's own number; how near the foot of a higher one is, 1 at it; how near its own broken lip is, 1 at it.
fn bedOf_(c: vec3f, n: i32, salt: i32, many: f32) -> f32 {
  return clamp(floor(many * (0.5 + 0.95 * swell_(c.xy / f32(n), 2, salt + 7) + 0.3 * (fract(c.z * 13.7) - 0.5))), 0.0, many - 1.0);
}
fn beds_(uv: vec2f, n: i32, salt: i32, many: f32, foot: f32) -> vec4f {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var own: vec3f = vec3f(0.0);
  var near: f32 = 1e9;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let d: f32 = dot(c.xy - p, c.xy - p);
    if (d < near) {
      near = d;
      own = c;
    }
  }
  let mine: f32 = bedOf_(own, n, salt, many);
  var under: f32 = 9.0;
  var over: f32 = 9.0;
  var up: f32 = mine;
  var down: f32 = mine;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(at + vec2i(k % 5 - 2, k / 5 - 2), n, salt);
    let way: vec2f = c.xy - own.xy;
    let l: f32 = length(way);
    if (l < 1e-4) {
      continue;
    }
    let off: f32 = dot(0.5 * (c.xy + own.xy) - p, way) / l;
    // (A bed is asked only of a block near enough to matter.)
    if (off < foot) {
      let its: f32 = bedOf_(c, n, salt, many);
      if (its > mine && off < under) {
        under = off;
        up = its;
      }
      if (its < mine && off < over) {
        over = off;
        down = its;
      }
    }
  }
  // (Half its step on either side of the edge: sharp where it broke of late, worn to a slope elsewhere.)
  let rim: f32 = min(foot, RIM_ * f32(n) * mix(0.5, 3.4, smoothstep(-0.12, 0.3, swell_(uv, 9, salt + 8))));
  let h: f32 = mine + 0.5 * (up - mine) * (1.0 - smoothstep(0.0, rim, under)) - 0.5 * (mine - down) * (1.0 - smoothstep(0.0, rim, over));
  return vec4f(h, own.z, 1.0 - smoothstep(0.0, foot, under), 1.0 - smoothstep(0.0, foot, over));
}

// What the wind leaves behind each of the things `things_` lays by the same numbers, on sand: a low tail that thins out down the wind (along v), and a hollow
// scooped before it. How high, 0 to 1, less than 0 in the hollow; `long_`: a tail's length, in the thing's own half widths.
fn tails_(uv: vec2f, n: i32, salt: i32, o: Things_, long_: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let far: i32 = i32(ceil(0.5 * o.most * long_));
  var high: f32 = 0.0;
  var low: f32 = 0.0;
  for (var y: i32 = -far; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      let cell: vec2i = at + vec2i(x, y);
      let a: vec4f = dice_(cell, n, salt);
      let half_: f32 = 0.5 * mix(o.least, o.most, pow(a.w, o.few));
      let r: vec2f = (p - vec2f(cell) - a.xy) / half_;
      if (abs(r.x) > 1.8 || r.y < -2.2 || r.y > long_) {
        continue;
      }
      let there: f32 = o.crowd.x + (1.0 - o.crowd.x) * smoothstep(o.crowd.y, o.crowd.z, swell_((vec2f(cell) + a.xy) / f32(n), o.crowdN, salt + 9));
      if (a.z > o.share * there) {
        continue;
      }
      let s: f32 = clamp(r.y / long_, 0.0, 1.0);
      let across: f32 = r.x / (1.05 - 0.75 * s);
      high = max(high, half_ * (1.0 - s) * exp(-2.2 * across * across) * smoothstep(-0.6, 0.5, r.y));
      let before: vec2f = vec2f(r.x, r.y + 1.05);
      low = max(low, half_ * exp(-1.6 * dot(before, before)));
    }
  }
  return high - 0.7 * low;
}

// The wind's ripples: three waves of nearly one length and way (each so many a square across and along), each stronger here and weaker there: where they fall out
// of step a crest forks or ends. Where in one, 0 to 1 from its trough up its long side; how strong they are.
fn ripples_(uv: vec2f, a: vec3f, b: vec3f, c: vec3f, salt: i32) -> vec2f {
  let bend: f32 = 1.1 * swell_(uv, 4, salt + 9);
  var sum: vec2f = vec2f(0.0);
  var waves: array<vec3f, 3> = array<vec3f, 3>(a, b, c);
  for (var k: i32 = 0; k < 3; k++) {
    let w: vec3f = waves[k];
    let t: f32 = TAU_ * dot(w.xy, uv) + bend;
    sum += w.z * clamp(0.55 + 1.3 * swell_(uv, 3, salt + k), 0.0, 1.4) * vec2f(cos(t), sin(t));
  }
  return vec2f(atan2(sum.y, sum.x) / TAU_ + 0.5, length(sum) / (a.z + b.z + c.z));
}
// A ripple's side: the wind climbs its long one, steeper to its crest, and the sand falls from its short one.
fn rippled_(x: f32) -> f32 {
  let up: f32 = clamp(x / 0.7, 0.0, 1.0);
  let down: f32 = clamp((x - 0.7) / 0.3, 0.0, 1.0);
  return (0.35 * up + 0.65 * up * up) * (1.0 - smoothstep(0.0, 1.0, down));
}
// Fine pits, some so many a square across, where the noise is under `from_`: small dents with an edge, in patches, smooth ground between. How deep, 0 to 1.
fn pits_(uv: vec2f, n: i32, salt: i32, from_: f32) -> f32 {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var deep: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    let cell: vec2i = at + vec2i(k % 3 - 1, k / 3 - 1);
    let b: vec4f = dice_(cell, n, salt + 1);
    let mid: vec2f = vec2f(cell) + 0.5 + 0.9 * (b.xy - 0.5);
    if (swell_(mid / f32(n), 5, salt) + 0.5 * (b.w - 0.5) < from_) {
      continue;
    }
    let turn: f32 = TAU_ * fract(b.w * 13.7);
    let off: vec2f = p - mid;
    let r: vec2f = vec2f(cos(turn) * off.x + sin(turn) * off.y, 1.5 * (cos(turn) * off.y - sin(turn) * off.x));
    deep = max(deep, (0.45 + 0.55 * b.z) * (1.0 - smoothstep(0.35, 1.0, length(r) / mix(0.2, 0.62, b.z * b.z))));
  }
  return deep;
}
// Thin things lying over one another: blades, needles, fibres. The one on top there: how high it lies, 0 to 1 (0: none); its own number; where along it, from its
// root to its tip; how far across it, -1 to 1. `n` cells a side with one in so many (`share`), so long and so wide at its thickest (in cells), so bent, combed one
// way (0: every way; 1: all as the ground there has it), so tapered to its tip (0: a needle, one width to its end).
struct Strand_ {
  h: f32,
  id: f32,
  along: f32,
  out_: f32,
}
struct Strands_ {
  share: f32,
  long_: f32,
  wide: f32,
  bend: f32,
  comb: f32,
  taper: f32,
}
fn strands_(uv: vec2f, n: i32, salt: i32, o: Strands_) -> Strand_ {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  let reach: i32 = i32(ceil(0.5 * o.long_ + 0.1));
  var best: Strand_ = Strand_(0.0, 0.0, 0.0, 0.0);
  for (var y: i32 = -reach; y <= reach; y++) {
    for (var x: i32 = -reach; x <= reach; x++) {
      let cell: vec2i = at + vec2i(x, y);
      let a: vec4f = dice_(cell, n, salt);
      if (a.w > o.share) {
        continue;
      }
      let b: vec4f = dice_(cell, n, salt + 5);
      let l: f32 = o.long_ * (0.65 + 0.35 * b.w);
      let r: vec2f = p - vec2f(cell) - a.xy;
      if (dot(r, r) > 0.3 * l * l) {
        continue;
      }
      // (Combed: a tuft of a few cells lies one way, the next another.)
      let mid: vec2f = (vec2f(cell) + 0.5) / f32(n);
      let way: f32 = mix(TAU_ * b.x, 7.0 * swell_(mid, 3, salt + 9) + 1.3 * (b.x - 0.5), o.comb);
      let s: f32 = (cos(way) * r.x + sin(way) * r.y) / l + 0.5;
      if (s <= 0.0 || s >= 1.0) {
        continue;
      }
      let q: f32 = cos(way) * r.y - sin(way) * r.x - o.bend * l * (b.y - 0.5) * (4.0 * (s - 0.5) * (s - 0.5) - 0.4);
      let w: f32 = o.wide * (0.7 + 0.6 * b.z) * mix(smoothstep(0.0, 0.05, min(s, 1.0 - s)), smoothstep(0.0, 0.12, s) * pow(1.0 - s, 0.7) * 1.35, o.taper);
      if (abs(q) >= w) {
        continue;
      }
      let c: f32 = q / w;
      let h: f32 = (0.3 + 0.55 * a.z) * (0.5 + 0.5 * sin(3.14159 * min(1.0, 0.15 + 0.85 * s))) + 0.16 * sqrt(1.0 - c * c);
      if (h > best.h) {
        best = Strand_(h, fract(a.z * 91.7 + b.w), s, c);
      }
    }
  }
  return best;
}

// A second face, laid 7.3 m wide and again 31 m (a point of it is 14 mm, then 6 cm: no line nor stone holds in it): long swells, with lumps on them so rough,
// patches so stained where water runs or the ground lies damp, specks so many where what the first face has is thick.
fn broad_(uv: vec2f, salt: i32, rough: f32, stain: f32, specks: f32) -> vec2f {
  let low: f32 = swells_(uv, 4, salt, 3);
  let mid: f32 = swells_(bent_(uv, 0.02, 7, salt + 4), 13, salt + 6, 4);
  let fine: f32 = swells_(uv, 64, salt + 11, 3);
  let wet: f32 = smoothstep(0.0, 0.36, swells_(bent_(uv, 0.03, 6, salt + 15), 6, salt + 17, 3));
  let speck: f32 = smoothstep(0.12, 0.34, swells_(uv, 38, salt + 21, 2)) * smoothstep(-0.12, 0.25, swell_(uv, 5, salt + 23));
  return vec2f(0.5 + 0.08 * low + 0.09 * mid + 0.1 * rough * fine - 0.1 * stain * wet + 0.11 * specks * speck,
    clamp(0.5 + 0.36 * low + 0.2 * mid + 0.09 * rough * fine + 0.05 * specks * speck, 0.0, 1.0));
}
// A grain of sand to each of the picture's points.
fn grain_(uv: vec2f, salt: i32) -> f32 {
  return dice_(vec2i(floor(uv * 512.0)), 512, salt).x - 0.5;
}
