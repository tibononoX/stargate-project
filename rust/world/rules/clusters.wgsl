//! uses: made/blocks, made/look

// Where stones gather (docs/rust-plan/20-the-ground/13-small-stones.md; the owner, 2026-12-24, "Yes, gather them"): in ragged groups 2 to 6 m wide, bare ground
// between. One rule for the solid stones (stonePlaces.wgsl) and the painted ones, read at a place by its way on the globe alone (`q`, as `lookAt_` takes it),
// so that both find the same groups with neither told of the other. Nothing of the land is read: it may be asked before the land is.

// A group: a ball in the look's lattice 10, whose cells are 5.1 m, one to a cell, its middle within the cell's middle 0.6, so far across at the most (of a cell):
// the eight cells nearest a place have all that reach it. The ground cuts them as it lies: many pieces of them are small. Each is drawn out along a way of its
// own; the place read is bent by the lattice 8 (3.7 m) and their edges eaten into by the lattice 4 (1.9 m), or they would be round. (The edges alone: eaten through,
// a middle had nothing in it, and a stone moved to it left its group.)
const GROUP_REACH_: f32 = 0.7;
// The squared width of a cell of lattice 10, m²: from the lattice back to metres.
const GROUP_CELL2_: f32 = 26.01;
// How thick the groups lie on the mean, 0 to 1, for small stones and for large ones: what they are divided by for the mean to be 1 (held by
// world/tests/clusters.rs). How many lie between the groups, of the mean.
const GROUP_MEAN_: vec2f = vec2f(0.142, 0.069);
const GROUP_REST_: vec2f = vec2f(0.15, 0.08);
// The most of each there can be anywhere, of its mean, in a group's middle.
const GROUP_PEAK_: vec2f = vec2f(6.136, 13.414);

fn groupMixed_(h: u32) -> u32 {
  let g: u32 = (h ^ (h >> 15u)) * 2246822519u;
  return g ^ (g >> 13u);
}
fn groupHash_(c: vec3i, salt: u32) -> u32 {
  return groupMixed_((u32(c.x) * 374761393u) ^ (u32(c.y) * 668265263u) ^ (u32(c.z) * 3266489917u) ^ salt);
}
// Three numbers of a hash, 0 to 1.
fn groupThree_(h: u32) -> vec3f {
  return vec3f(f32(h & 1023u), f32((h >> 10u) & 1023u), f32((h >> 20u) & 1023u)) / 1023.0;
}
// A soft noise of three numbers at once, of the look's lattice `i`, its way `m`.
fn groupSoft_(i: i32, m: mat3x3f, q: vec3f, salt: u32) -> vec3f {
  let p: vec3f = fr.u_lookIn[i] + m * q;
  let cell: vec3f = floor(p);
  let c: vec3i = fr.u_lookCell[i] + vec3i(cell);
  let f: vec3f = smoothstep(vec3f(0.0), vec3f(1.0), p - cell);
  let x0: vec3f = mix(groupThree_(groupHash_(c, salt)), groupThree_(groupHash_(c + vec3i(1, 0, 0), salt)), f.x);
  let x1: vec3f = mix(groupThree_(groupHash_(c + vec3i(0, 1, 0), salt)), groupThree_(groupHash_(c + vec3i(1, 1, 0), salt)), f.x);
  let x2: vec3f = mix(groupThree_(groupHash_(c + vec3i(0, 0, 1), salt)), groupThree_(groupHash_(c + vec3i(1, 0, 1), salt)), f.x);
  let x3: vec3f = mix(groupThree_(groupHash_(c + vec3i(0, 1, 1), salt)), groupThree_(groupHash_(c + vec3i(1, 1, 1), salt)), f.x);
  return mix(mix(x0, x1, f.y), mix(x2, x3, f.y), f.z);
}

// How many small stones lie at a place, and how many large ones, of as many as their law has (its mean 1; none over GROUP_PEAK_): the large nearer their group's
// middle. How near that middle is, 0 (no group) to 1. The way to it, m, in `q`'s own axes: its part along the ground is the way to go.
struct Gathered_ {
  many: vec2f,
  near: f32,
  mid: vec3f,
}
fn gathered_(q: vec3f) -> Gathered_ {
  let p: vec3f = fr.u_lookIn[10] + LOOK10_ * q + 0.5 * (groupSoft_(8, LOOK8_, q, 6054u) - 0.5);
  // (How far its edge is eaten into there: asked once a group reaches the place, beyond its middle.)
  var eaten: f32 = -1.0;
  let from_: vec3f = floor(p - 0.5);
  let first: vec3i = fr.u_lookCell[10] + vec3i(from_);
  var none: vec2f = vec2f(1.0);
  var near: f32 = 0.0;
  var mid: vec3f = vec3f(0.0);
  for (var k: i32 = 0; k < 8; k++) {
    let o: vec3i = vec3i(k & 1, (k >> 1u) & 1, k >> 2u);
    let h: u32 = groupHash_(first + o, 6053u);
    let r: vec3f = from_ + vec3f(o) + 0.2 + 0.6 * groupThree_(h) - p;
    // (Too far off, however wide it is: no more is asked of it.)
    if (0.9 * dot(r, r) >= GROUP_REACH_ * GROUP_REACH_) {
      continue;
    }
    let g: u32 = groupMixed_(h ^ 2654435769u);
    let u: f32 = f32(g & 1023u) / 1023.0;
    let wide: f32 = GROUP_REACH_ * (0.7 + 0.3 * u * u);
    let long_: vec3f = vec3f(f32((g >> 10u) & 255u), 2.0 * f32((g >> 18u) & 127u), 2.0 * f32(g >> 25u)) - 127.3;
    let along: f32 = dot(r, long_);
    // (As far along its own way as it is wide, nearer across it.)
    let own: f32 = along * along / dot(long_, long_);
    let whole: f32 = sqrt(own + 0.9 * max(0.0, dot(r, r) - own)) / wide;
    if (whole >= 1.0) {
      continue;
    }
    if (whole > 0.3 && eaten < 0.0) {
      eaten = 1.2 * smoothstep(0.3, 0.8, groupSoft_(4, LOOK4_, q, 6055u).x);
    }
    let d: f32 = whole * (1.0 + max(eaten, 0.0) * smoothstep(0.3, 0.8, whole));
    if (d < 1.0) {
      none *= smoothstep(vec2f(0.2, 0.05), vec2f(1.0, 0.8), vec2f(d));
      if (1.0 - d > near) {
        near = 1.0 - d;
        mid = r;
      }
    }
  }
  return Gathered_(GROUP_REST_ + (1.0 - GROUP_REST_) / GROUP_MEAN_ * (1.0 - none), near, GROUP_CELL2_ * (transpose(LOOK10_) * mid));
}
// The same for the processor: how many small, how many large, how near a group's middle is, how far that is along the ground, m (up: the way up there).
fn gathersAt(q: vec3f, up: vec3f) -> vec4f {
  let g: Gathered_ = gathered_(q);
  let flat_: vec3f = g.mid - up * dot(up, g.mid);
  return vec4f(g.many, g.near, length(flat_));
}
