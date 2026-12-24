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
// where it is under `crowd.y`, all from `crowd.z`.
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
}
// The one that shows there: how high its top stands, in cells (0: none), its own number, how near the foot of one is where none is (1 at it).
struct Laid_ {
  h: f32,
  id: f32,
  foot: f32,
}
fn things_(uv: vec2f, n: i32, salt: i32, o: Things_) -> Laid_ {
  let p: vec2f = uv * f32(n);
  let at: vec2i = vec2i(floor(p));
  var best: Laid_ = Laid_(0.0, 0.0, 0.0);
  let reach: i32 = i32(ceil(0.62 * o.most * o.long_));
  let power: f32 = mix(10.0, 3.0, o.round_);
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
      // (Its outline: so many flat sides, each its own way off.)
      var out: f32 = 0.0;
      for (var k: i32 = 0; k < o.sides; k++) {
        let w: vec4f = dice_(cell * vec2i(3, 5) + vec2i(k, 0), 4096, salt + 31);
        let turn: f32 = TAU_ * (f32(k) + 0.7 * (w.x - 0.5)) / f32(o.sides);
        out += pow(max(0.0, (cos(turn) * r.x + sin(turn) * r.y) / (0.78 + 0.34 * w.y)), power);
      }
      out = pow(out, 1.0 / power);
      if (out >= 1.0) {
        best.foot = max(best.foot, 1.0 - clamp((out - 1.0) * half_ / o.foot, 0.0, 1.0));
        continue;
      }
      let lean: f32 = o.lean * (0.4 + 0.6 * b.w) * dot(vec2f(cos(TAU_ * b.z), sin(TAU_ * b.z)), r);
      let tall: f32 = o.tall * half_ * (0.7 + 0.6 * b.w);
      // (Up from its rim over two of the picture's points and more: a step stood in teeth.)
      let rim: f32 = smoothstep(0.0, RIM_, (1.0 - out) * half_ / f32(n));
      let h: f32 = tall * rim * (sqrt(1.0 - pow(out, o.flat_)) * (1.0 + lean) - o.sunk);
      if (h > best.h) {
        best.h = h;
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
    if (l > 1e-4) {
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
fn splits_(uv: vec2f, n: i32, salt: i32, share: f32, long_: f32, wide: f32) -> f32 {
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
      let w: f32 = wide * (1.0 - pow(abs(2.0 * s - 1.0), 3.0));
      most = max(most, 1.0 - smoothstep(0.3 * w, max(w, 1e-4), off));
    }
  }
  return most;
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
// A ripple's side: the wind climbs its long one, falls from its short one.
fn rippled_(x: f32) -> f32 {
  return select(1.0 - smoothstep(0.66, 1.0, x), smoothstep(0.0, 0.72, x), x < 0.66);
}
// A grain of sand to each of the picture's points.
fn grain_(uv: vec2f, salt: i32) -> f32 {
  return dice_(vec2i(floor(uv * 512.0)), 512, salt).x - 0.5;
}
