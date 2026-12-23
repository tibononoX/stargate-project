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
      if (years == 0.0) {
        fireMolten_ = max(fireMolten_, e);
      }
      if (e <= 0.0) {
        continue;
      }
      let high: f32 = F.z * smoothstep(0.0, max(22.0, 2.0 * px), e);
      fireThick_ = max(fireThick_, high + 0.45 * smoothstep(0.0, 10.0, e) * (1.0 - smoothstep(1.5, 5.0, px)) * (0.6 * rag(p, 3.1, sways.x) + 0.4 * rag(p, 1.3, sways.x + 4.0)));
      if (years < fireYears_) {
        fireYears_ = years;
        fireEdge_ = e;
      }
    }
    if (live_ && ash_.w == 0.0 && crater > 0.0) {
      let e: f32 = 0.45 * crater * (1.0 + 0.12 * wide) - r;
      fireMolten_ = max(fireMolten_, e);
      if (e > 0.0) {
        fireYears_ = 0.0;
        fireEdge_ = e;
      }
    }
    if (live_ && C.w > 0.0) {
      let far: f32 = ash_.x * (1.0 + 0.25 * wide);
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
