// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, sums

// Which of them reach what is drawn here, a bit each (glTerrain.ts): the rest not asked.
var<private> fireMask_: i32 = -1;

var<private> fireYears_: f32 = 1000000000.0;

var<private> fireEdge_: f32 = 0.0;

var<private> fireThick_: f32 = 0.0;

var<private> fireMolten_: f32 = -1e5;

var<private> fireAsh_: f32 = 0.0;

var<private> fireAshYears_: f32 = 1000000000.0;

var<private> fireField_: f32 = -1e5;

var<private> firePool_: f32 = -1e5;

// The youngest flow a place is on: how far down it, m; how far to the side of its middle; how far within its edge; half as wide as that. How long it is.
var<private> lavaOn_: vec4f = vec4f(0.0);
var<private> lavaLong_: f32 = 1.0;

var<private> firePoolWide_: f32 = 1.0;

// Where it is from the nearest of them, its east and its north, m.
var<private> firePlace_: vec2f = vec2f(0.0);

fn fireMix(n: u32) -> u32 {
  var h: u32 = (n ^ (n >> 15u)) * 0x2c1b3c6du;
  h = (h ^ (h >> 12u)) * 0x297a2d39u;
  return h ^ (h >> 15u);
}

fn rag(p: vec2f, size: f32, s: f32) -> f32 {
  return 0.5 * sin_(p.x / size + 1.9 * sin_(p.y / (1.7 * size) + s) + s) + 0.5 * sin_(p.y / (0.83 * size) + 1.7 * sin_(p.x / (1.3 * size) - s) + 2.1 * s);
}

// How far out or in the edge of a pool or a fall so wide goes, a share of it, by bumps as big as it is: by bumps of 230 m alone a lake of lava 7 km across its middle was a disc
// drawn with a compass from 100 km up (2026-12-27).
fn fireBays_(p: vec2f, size: f32, at: f32) -> f32 {
  return 0.15 * rag(p, 0.45 * size, at + 7.0) + 0.08 * rag(p, 0.16 * size, at + 9.0);
}

fn fireAt(q: vec3f, px: f32) {
  fireYears_ = 1000000000.0;
  fireAsh_ = 0.0;
  fireThick_ = fireAsh_;
  fireEdge_ = fireThick_;
  firePool_ = -1e5;
  fireField_ = firePool_;
  fireMolten_ = fireField_;
  fireAshYears_ = 1000000000.0;
  var nearest_: f32 = 1e30;
  for (var n: i32 = 0; n < fr.u_fireCount; n++) {
    if ((fireMask_ & (1 << u32(n))) == 0) {
      continue;
    }
    let o: i32 = 21 * n;
    let A: vec4f = fr.u_fires[o];
    let to: vec3f = q - A.xyz;
    let foot: f32 = abs(A.w);
    let B: vec4f = fr.u_fires[o + 1];
    let C: vec4f = fr.u_fires[o + 2];
    let p: vec2f = vec2f(dot(to, B.xyz), dot(to, C.xyz));
    let r: f32 = length(p);
    if (r > 1.35 * foot + 900.0 || (r > 1000.0 && dot(to, to) > 1.1 * r * r)) {
      continue;
    }
    let live_: bool = A.w > 0.0;
    let D: vec4f = fr.u_fires[o + 3];
    let ash_: vec4f = fr.u_fires[o + 4];
    let crater: f32 = abs(C.w) - 1.0;
    // (Nothing of it near: none of its noise worked out: fireAt.)
    var by_: bool = r < 4.2 * max(crater, select(0.0, ash_.x, C.w > 0.0)) || (D.z > 0.0 && length(p - D.xy) < 1.3 * D.z + 130.0);
    for (var i: i32 = 0; !by_ && i < i32(D.w); i++) {
      let H: vec4f = fr.u_fires[o + 5 + 2 * i];
      let F: vec4f = fr.u_fires[o + 6 + 2 * i];
      let along: f32 = dot(p, F.xy) - H.x;
      by_ = along > -H.z - 130.0 && along < H.y + H.z + 130.0 && abs(p.y * F.x - p.x * F.y) < 0.115 * H.y + 1.6 * H.z + 130.0;
    }
    if (!by_) {
      continue;
    }
    if (r < nearest_) {
      nearest_ = r;
      firePlace_ = p;
    }
    let at: f32 = B.w;
    let wide: f32 = rag(p, 230.0, at) * 0.6 + rag(p, 87.0, at + 4.1) * 0.4;
    let fray: f32 = rag(p, 41.0, at + 1.3) * 0.6 + rag(p, 13.0, at + 2.9) * 0.4;
    for (var i: i32 = 0; i < i32(D.w); i++) {
      let H: vec4f = fr.u_fires[o + 5 + 2 * i];
      let F: vec4f = fr.u_fires[o + 6 + 2 * i];
      let along: f32 = dot(p, F.xy) - H.x;
      let long_: f32 = H.y;
      let half_: f32 = H.z;
      if (along < -half_ || along > long_ + half_) {
        continue;
      }
      let years: f32 = H.w;
      let first_: f32 = floor(F.w / 4096.0);
      let sways: vec2f = vec2f(first_, F.w - 4096.0 * first_) * 0.0015339807878856412;
      let t: f32 = clamp(along / long_, 0.0, 1.0);
      let off: f32 = p.y * F.x - p.x * F.y - long_ * t * (0.09 * sin_(along / (0.23 * long_) + sways.x) + 0.02 * sin_(along / (0.071 * long_) + sways.y));
      let w: f32 = half_ * (0.28 + 0.72 * smoothstep(0.0, 0.75, t)) * (1.0 + 0.5 * wide);
      let k: f32 = max(max((along - (long_ - 1.5 * w)) / (1.5 * w), -along / w), 0.0);
      let e: f32 = w * sqrt(max(0.0, 1.0 - k * k)) - abs(off) + 12.0 * fray;
      // (Molten in its channel alone, between its banks: rust-plan/20-the-ground, part 21.)
      if (years == 0.0) {
        fireMolten_ = max(fireMolten_, lavaChannel_(p, vec4f(along, off, e, w), long_));
      }
      if (e <= 0.0) {
        continue;
      }
      let high: f32 = F.z * smoothstep(0.0, max(22.0, WALL_POINTS_ * px), e);
      fireThick_ = max(fireThick_, high + 0.45 * smoothstep(0.0, 10.0, e) * (1.0 - smoothstep(1.5, 5.0, px)) * (0.6 * rag(p, 3.1, sways.x) + 0.4 * rag(p, 1.3, sways.x + 4.0)));
      if (years < fireYears_) {
        fireYears_ = years;
        fireEdge_ = e;
        lavaOn_ = vec4f(along, off, e, w);
        lavaLong_ = long_;
      }
    }
    if (live_ && ash_.w == 0.0 && crater > 0.0) {
      let e: f32 = 0.45 * crater * (1.0 + 0.12 * wide + fireBays_(p, 0.45 * crater, at)) - r;
      fireMolten_ = max(fireMolten_, e);
      if (e > 0.0) {
        fireYears_ = 0.0;
        fireEdge_ = e;
        // (Crusted over all of it but its seams, as a river far down its flow is: firePaint.wgsl.)
        lavaOn_ = vec4f(p.x + 4.0 * crater, 0.0, e, 0.45 * crater);
        lavaLong_ = crater;
        lavaAcross_ = 0.4 * p.y;
      }
    }
    if (live_ && C.w > 0.0) {
      let far: f32 = ash_.x * (1.0 + 0.25 * wide + fireBays_(p, ash_.x, at + 3.0));
      let to2: vec2f = ash_.yz;
      let down: f32 = dot(p, to2);
      let plume: f32 = length(vec3f(max(0.0, down) / 2.6, (p.y * to2.x - p.x * to2.y) / 0.5, min(0.0, down) * 3.0)) / far;
      let ash: f32 = 1.0 - smoothstep(0.75, 1.0, min(r / far, plume) + 0.06 * fray);
      if (ash > fireAsh_) {
        fireAsh_ = ash;
        fireAshYears_ = ash_.w;
      }
    }
    if (D.z > 0.0) {
      let s: vec2f = p - D.xy;
      let e: f32 = D.z * (1.0 + 0.14 * rag(p, 37.0, at)) - length(s);
      if (e > fireField_) {
        fireField_ = e;
        for (var i: i32 = 0; e > -30.0 && i < 8; i++) {
          let two_: vec4f = fr.u_fires[o + 17 + (i >> 1u)];
          let one_: vec2f = select(two_.zw, two_.xy, (i & 1) == 0);
          let w: f32 = one_.y;
          let east_: f32 = floor(one_.x / 4096.0);
          let off: f32 = length(s - (vec2f(east_, one_.x - 4096.0 * east_) - 2048.0) * 0.125);
          if (w * 1.14 - off < firePool_) {
            continue;
          }
          let in_: f32 = w * (1.0 + 0.13 * rag(s, 0.55 * w, f32(i))) - off;
          if (in_ > firePool_) {
            firePool_ = in_;
            firePoolWide_ = w;
          }
        }
      }
    }
  }
}

// Bare lava, lava its first plants are on, bare ash (fireShares), by its climate, the choosing field and whether nothing grows there.
fn fireShares(warm: f32, wets: f32, field: f32, noPlants: f32) -> vec3f {
  let lava: bool = fireYears_ < 1000000000.0 && fireEdge_ > 0.0;
  if (!lava && fireAsh_ <= 0.0) {
    return vec3f(0.0);
  }
  let back: f32 = 150.0 * exp2_(max(0.0, (24.0 - warm) / 6.0)) * (1.0 + 6.0 * (1.0 - smoothstep(0.3, 1.2, wets))) * (1.0 + 0.5 * field);
  let stage: f32 = select(fireYears_ / back, 0.0, noPlants > 0.5);
  var o: vec3f = select(vec3f(0.0), select(select(vec3f(0.0), vec3f(0.0, 1.0, 0.0), stage < 1.0), vec3f(1.0, 0.0, 0.0), stage < 0.18), lava);
  let ashes: f32 = select(fireAshYears_ / (0.5 * back), 0.0, noPlants > 0.5);
  if (fireAsh_ > 0.5 && !(lava && fireYears_ <= fireAshYears_)) {
    if (ashes < 0.18) {
      o = vec3f(0.0, 0.0, 1.0);
    } else if (ashes < 1.0 && o.x == 0.0) {
      o = vec3f(0.0, 1.0, 0.0);
    }
  }
  return o;
}

fn levelled() -> f32 {
  return 1.0 - smoothstep(-110.0, 10.0, fireField_);
}

fn pooled(px: f32) -> f32 {
  return select(0.22 * smoothstep(-2.0, -0.3, firePool_) * (1.0 - smoothstep(-0.3, 0.4, firePool_)) - 0.9 * smoothstep(0.0, max(1.5, 0.6 * firePoolWide_), firePool_), 0.0, firePool_ < -2.0 || px > 8.0);
}

// A lava field's own forms (rust-plan/20-the-ground, part 21), laid on its flows where they lie. A living one's: a channel, narrow and open by its vent, wider and crusted
// down its length, closed at its toe, between two banks it built itself; the rest rough clinker. A cooled one's: swollen domes split along their tops, sheets tilted one against
// another, a row of pits where a tube's roof fell in. All of it wears away with its years.
fn lavaSoft_(p: vec2f, size: f32, salt: f32) -> f32 {
  let g: vec2f = p / size + salt;
  let o: vec2f = floor(g);
  var f: vec2f = g - o;
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(lavaHash_(o), lavaHash_(o + vec2f(1.0, 0.0)), f.x), mix(lavaHash_(o + vec2f(0.0, 1.0)), lavaHash_(o + vec2f(1.0, 1.0)), f.x), f.y);
}
fn lavaHash_(c: vec2f) -> f32 {
  return f32(fireMix(u32(i32(c.x) * 73856093) ^ u32(i32(c.y) * 19349663)) & 0xffffu) / 65535.0;
}

// How far to the side of its channel's middle, m, as `lavaChannel_` found it last.
var<private> lavaAcross_: f32 = 0.0;
// How far within its living channel a place is, m (under 0, out of it): on: `lavaOn_` for that flow.
fn lavaChannel_(p: vec2f, on: vec4f, long_: f32) -> f32 {
  let t: f32 = on.x / long_;
  let half_: f32 = clamp(0.15 * on.w, 7.0, 30.0) * mix(0.7, 1.25, lavaSoft_(vec2f(on.x, 3.0), 60.0, 11.0)) * smoothstep(-0.02, 0.03, t);
  // (Its bends as long as its flow is big, a short one within each: 170 m long on a flow 1.8 km wide, they were a saw's teeth from above, 2026-12-27.)
  let bends: f32 = on.w * (0.3 * (lavaSoft_(vec2f(on.x, 9.0), clamp(0.03 * long_, 120.0, 620.0), 13.0) - 0.5) + 0.03 * (lavaSoft_(vec2f(on.x, 5.0), 130.0, 19.0) - 0.5));
  let ends_: f32 = 60.0 * smoothstep(0.84, 0.97, t);
  lavaAcross_ = on.y - bends;
  return min(half_ - abs(on.y - bends) + 1.2 * (lavaSoft_(p, 4.0, 17.0) - 0.5) - ends_, 0.5 * on.z);
}

// Ground parted into sheets with straight cracks: how far from the nearest, m; its sheet's own number.
fn lavaParted_(p: vec2f, size: f32, salt: f32) -> vec2f {
  let g: vec2f = p / size;
  let c0: vec2f = floor(g);
  var at: vec2f = vec2f(0.0);
  var own: vec2f = vec2f(0.0);
  var best: f32 = 1e9;
  for (var i: i32 = 0; i < 9 + fr.u_zero; i++) {
    let c: vec2f = c0 + vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let m: vec2f = c + 0.5 + 0.6 * (vec2f(lavaHash_(c + salt), lavaHash_(c + salt + 41.0)) - 0.5) - g;
    if (dot(m, m) < best) {
      best = dot(m, m);
      at = m;
      own = c;
    }
  }
  var near: f32 = 1e9;
  for (var i: i32 = 0; i < 9 + fr.u_zero; i++) {
    if (i == 4) {
      continue;
    }
    let c: vec2f = own + vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let m: vec2f = c + 0.5 + 0.6 * (vec2f(lavaHash_(c + salt), lavaHash_(c + salt + 41.0)) - 0.5) - g;
    let across: vec2f = m - at;
    near = min(near, 0.5 * dot(m + at, across) / length(across) * size);
  }
  return vec2f(near, lavaHash_(own + salt + 83.0));
}

// How deep a place lies in one of its splits or pits, 0 to 1, as `lavaShape_` found it: dark, damp, the first to be green.
var<private> lavaLow_: f32 = 0.0;
// How much higher its forms make it than a smooth flow, m, where `fireAt` was asked last.
fn lavaShape_(px: f32) -> f32 {
  lavaLow_ = 0.0;
  let e: f32 = lavaOn_.z;
  if (fireYears_ > 1e8 || e <= 0.0 || e != fireEdge_) {
    return 0.0;
  }
  let p: vec2f = firePlace_;
  let rough: f32 = 1.0 - smoothstep(0.5, 2.6, px);
  let on_: f32 = smoothstep(2.0, 16.0, e);
  if (fireYears_ == 0.0) {
    let within: f32 = lavaChannel_(p, lavaOn_, lavaLong_);
    // (Its banks as wide as the land's points can follow, all of it outside the lava: over a metre and a half their edge hung over it in saw teeth, ticket 212.)
    let wide: f32 = WALL_POINTS_ * apart_(px);
    let in_: f32 = smoothstep(-wide, 0.0, within);
    let bank: f32 = 3.0 * exp2_(-max(-within - wide, 0.0) / 6.0) * smoothstep(0.0, 0.1, lavaOn_.x / lavaLong_) * (1.0 - smoothstep(0.86, 0.97, lavaOn_.x / lavaLong_));
    let clinker: f32 = 1.5 * (lavaSoft_(p, 5.0, 23.0) - 0.5) + rough * 1.1 * (lavaSoft_(p, 1.7, 29.0) - 0.5);
    return on_ * (bank * (1.0 - in_) + 1.1 * in_ + clinker * (1.0 - in_));
  }
  let worn: f32 = 1.0 - smoothstep(2500.0, 40000.0, fireYears_);
  if (worn <= 0.0 || px > 12.0) {
    return 0.0;
  }
  let s: f32 = 43.0;
  let c0: vec2f = floor(p / s);
  var dome: f32 = 0.0;
  var split: f32 = 0.0;
  for (var i: i32 = 0; i < 9 + fr.u_zero; i++) {
    let c: vec2f = c0 + vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let own: f32 = lavaHash_(c + 301.0);
    if (own > 0.55) {
      continue;
    }
    let turn0: vec2f = vec2f(lavaHash_(c + 311.0), lavaHash_(c + 317.0)) - 0.5 + vec2f(1e-3, 0.0);
    let turn: vec2f = turn0 / max(length(turn0), 1e-4);
    let from_: vec2f = p - (c + 0.5 + 0.6 * (vec2f(lavaHash_(c + 331.0), lavaHash_(c + 337.0)) - 0.5)) * s;
    let o: vec2f = vec2f(from_.x * turn.y - from_.y * turn.x, dot(from_, turn));
    let f: vec2f = o / vec2f(6.0 + 4.0 * own, mix(8.0, 19.0, lavaHash_(c + 347.0)));
    let u: f32 = max(1.0 - dot(f, f), 0.0);
    let its: f32 = u * sqrt(u);
    if (its > dome) {
      dome = its;
      split = (1.0 - smoothstep(0.12, 0.7 * its + 0.2 + 0.8 * px, abs(o.x + 1.1 * (lavaSoft_(vec2f(o.y, own * 90.0), 3.0, 31.0) - 0.5)))) * smoothstep(0.05, 0.3, its);
    }
  }
  let sheet: vec2f = lavaParted_(p + 0.6 * (vec2f(lavaSoft_(p, 1.6, 37.0), lavaSoft_(p, 1.6, 43.0)) - 0.5), 13.0, 401.0);
  let joint: f32 = rough * step(0.6, sheet.y) * (1.0 - smoothstep(0.05, 0.35 + 0.5 * px, sheet.x)) * (1.0 - dome);
  // (Its tube: down a third of its width from its middle, bending; a low back, and where it fell in a pit with steep sides, one place in two or three of each 90 m.)
  let tube: f32 = lavaOn_.y - 0.33 * lavaOn_.w * (1.0 + 0.5 * (lavaSoft_(vec2f(lavaOn_.x, 5.0), 140.0, 47.0) - 0.5));
  let k: f32 = floor(lavaOn_.x / 90.0);
  let r: vec2f = vec2f(lavaHash_(vec2f(k, 353.0)), lavaHash_(vec2f(k, 359.0)));
  let size: vec2f = vec2f(mix(3.5, 7.0, r.y), mix(4.5, 21.0, r.y * r.y));
  let pit: f32 = step(r.x, 0.42) * smoothstep(0.0, 1.3 + px, (1.0 - length(vec2f(tube, lavaOn_.x - (k + 0.5) * 90.0) / size)) * size.x + 1.8 * (lavaSoft_(p, 3.4, 53.0) - 0.5)) * smoothstep(60.0, 90.0, lavaOn_.w);
  lavaLow_ = worn * max(pit, max(split, joint));
  let ropes: f32 = rough * 0.5 * (abs(lavaSoft_(p, 1.9, 59.0) - 0.5) - 0.2);
  let gentle: f32 = 1.1 * (lavaSoft_(p, 11.0, 61.0) - 0.5);
  return on_ * worn * (3.8 * dome - 2.6 * split - 0.5 * joint + 0.45 * (sheet.y - 0.5) * smoothstep(0.0, 1.6, sheet.x) * (1.0 - smoothstep(3.0, 7.0, px)) + 1.6 * exp2_(-tube * tube / 60.0) - 6.0 * pit + ropes + gentle);
}
