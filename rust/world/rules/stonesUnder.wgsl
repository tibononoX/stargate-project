// How a world's stones lie over a place, whether they are things (stonePlaces.wgsl) or too small for it, which its ground is painted with
// (docs/rust-plan/20, small stones): one law for both, so that a ground is as stony in its paint as in what stands on it. By kind, in the order of its
// block's rows (world/src/numbers/stones.rs `laid`).
//! uses: clusters, iceStands, ledges, made/inputs, made/look, soils, world

// How stony its place is, some 26 m wide, 0.1 to 2: read by the way on the globe (q as lookAt_ takes it).
fn stonyPatch_(q: vec3f) -> f32 {
  return 0.1 + 1.9 * smoothstep(0.46, 0.74, lookAt_(26, LOOK26_, q, 8));
}

// How many of a kind's there are at a place, of as many as its law has: by its way's pattern (world/src/numbers/stones.rs `Pattern`). by: how stony its
// place is, how much a fresh crater threw there, how near what stands on its ice, how far its land breaks that ice (iceStands.wgsl); seaOver: how high over the sea, m; ring: how much on the border of one of frost's rings, 0 to 1.
fn stoneLies_(pattern: i32, cover: i32, steep: f32, gravel: f32, by: vec4f, seaOver: f32, ring: f32) -> f32 {
  if (pattern == 4) {
    return select(0.0, 1.0, gravel > 0.45);
  }
  if (gravel > 0.45) {
    return 0.0;
  }
  if (pattern == 0 || pattern == 1) {
    // (Out of the soil, in its stony patches; the bedrock itself there too, more of it on a slope.)
    return by.x * min(1.0, rockyOf(cover)) * select(1.0, mix(0.5, 1.0, smoothstep(0.1, 0.4, steep)), pattern == 1);
  }
  if (pattern == 10) {
    // (What is left of a wall of rock: one leg of it would stand clear of a slope.)
    return by.x * min(1.0, rockyOf(cover)) * smoothstep(0.24, 0.1, steep);
  }
  if (pattern == 2) {
    return by.y;
  }
  if (pattern == 3) {
    // (Fallen ones by the ground's own truth, soils.wgsl and ledges.wgsl: where the slope is painted stony, and under its cliffs' feet.)
    return max(smoothstep(0.28, 0.6, steep), max(max(stony_, scree_), fell_));
  }
  if (pattern == 5) {
    return select(ring, 1.0, cover == 13);
  }
  if (pattern == 6) {
    return smoothstep(3.5, 1.5, seaOver) * 0.5 * by.x;
  }
  if (pattern == 8 || pattern == 9) {
    return by.w * select(iceShed_(by.z), iceStood_(by.z), pattern == 8);
  }
  return 1.0;
}
// Whether a kind lies on a cover: r, its row of its covers.
fn stoneOn_(r: vec4f, cover: i32) -> bool {
  return ((u32(select(r.x, r.y, cover > 15)) >> u32(cover & 15)) & 1u) != 0u;
}

// Whether a kind's gather in groups (clusters.wgsl): not the wind's pavement, nor frost's, nor ice's, alone anywhere, nor what stands on ice; r: as above.
fn stoneGathers_(r: vec4f) -> bool {
  return r.z > 15.5;
}
// How much there is at a place of what gathers, `many` on the mean, beside so much that does not, of 1 that there may be at the most: as its groups have it
// (`group`: of its mean, `peak` at the most); the nearer to full the less it gathers, so that none is lost and as much lies there as before.
fn stoneGathered_(even: f32, many: f32, group: f32, peak: f32) -> f32 {
  return many + min(many, max(0.0, 1.0 - even - many) / (peak - 1.0)) * (group - 1.0);
}

// Whether any of a cover's are thrown out of craters: how much of them lies there is dear to tell (craters.wgsl).
fn stonesThrown_(cover: i32) -> bool {
  for (var i: i32 = 0; i < min(i32(world_.stoneMany_), 16); i++) {
    let r: vec4f = world_.stoneKinds_[5 * i + 4];
    if (world_.stoneUnder_[i].x > 0.0 && (i32(r.z) & 15) == 2 && stoneOn_(r, cover)) {
      return true;
    }
  }
  return false;
}

// The share of the ground under the stones it is painted with, at a place: its large ones (14 cm to where things begin), its middle ones (6 to 14), its small
// ones (2 to 6), and how round they are, 0 as they broke to 1: with none of those that gather there (clusters.wgsl), and with their mean, both off one
// walk through its kinds. Asked as stoneLies_, once stony_ and scree_ are known there.
struct Under_ {
  none: vec4f,
  mean: vec4f,
}
fn stonesUnder_(cover: i32, steep: f32, gravel: f32, by: vec4f, seaOver: f32, ring: f32) -> Under_ {
  var even: vec4f = vec4f(0.0);
  var grouped: vec4f = vec4f(0.0);
  for (var i: i32 = 0; i < min(i32(world_.stoneMany_), 16); i++) {
    let own: vec4f = world_.stoneUnder_[i];
    let r: vec4f = world_.stoneKinds_[5 * i + 4];
    if (own.x <= 0.0 || !stoneOn_(r, cover)) {
      continue;
    }
    let all: vec3f = own.xyz * stoneLies_(i32(r.z) & 15, cover, steep, gravel, by, seaOver, ring);
    let more: vec4f = vec4f(all, own.w * (all.x + all.y + all.z));
    if (stoneGathers_(r)) {
      grouped += more;
    } else {
      even += more;
    }
  }
  let many: f32 = grouped.x + grouped.y + grouped.z;
  let least: f32 = stoneGathered_(even.x + even.y + even.z, many, 0.0, GROUP_PEAK_.x) / max(1e-6, many);
  return Under_(underOf_(even + least * grouped), underOf_(even + grouped));
}
fn underOf_(sum: vec4f) -> vec4f {
  return vec4f(min(sum.xyz, vec3f(1.0)), sum.w / max(1e-6, sum.x + sum.y + sum.z));
}
