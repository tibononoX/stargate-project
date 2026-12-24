//! uses: ground/ice_tones, ground/looks, ground/scale

// The ground's colour by its tone (rust-plan/20, part 16): an ice's by its own scale, the others' by the grounds' (ground/scale.wgsl), its world's
// `stone` in it; times it for the kinds that have no looks of their own yet. All about its mean: near is as far.
// `dyed`: `c` with its patches, for those the scale is for (snow has none).
fn scales_(k: i32) -> bool { return k != 0 && k != 2 && k != 7 && k < 11; }
fn stains_(k: i32) -> bool { return scales_(k) && k != 5; }
fn tonedAs_(c: vec3f, dyed: vec3f, stone: vec3f, t: f32, k: i32, share: f32, p: vec2f, px: f32) -> vec3f {
  if (k > 10) {
    return iceToned_(c, t, k, share, p, px);
  }
  if (scales_(k)) {
    return scaled_(select(dyed, c, k == 5), stone, t, k);
  }
  return c * t;
}
// Where its patches of colour are read at a place `at`, by how much of it each of its three planes has (groundPlanes): on the one that has the most, and as from so far
// off (z, m) that there are none where two share it, or they would be cut there. (All on its ground's plane, they ran down a cliff in streaks.)
fn stainsAt_(at: vec3f, planes: vec3f) -> vec3f {
  let most: f32 = max(planes.x, max(planes.y, planes.z));
  let p: vec2f = select(select(at.xy, at.zy, planes.y >= most), at.xz, planes.x >= most);
  return vec3f(p, 4.0 * (1.0 - smoothstep(0.52, 0.8, most)));
}
// Where two of them meet, `a` (so much of it, `share`) and `b`. `own`: how much of the colour is the ground's, the rest being the crowns that hide it: no patch of
// soil shows on a wood seen from far off.
fn groundToned_(c: vec3f, stone: vec3f, t: f32, a: i32, b: i32, share: f32, own: f32, at: vec3f, planes: vec3f, px: f32) -> vec3f {
  let ka: i32 = kindOfLook_(a);
  let kb: i32 = kindOfLook_(b);
  // (Two looks of one kind are of one colour; one that is hardly there is not asked for.)
  let by: f32 = select(select(share, 0.0, share < 0.005), 1.0, (ka == kb && ka < 11) || share > 0.995);
  var dyed: vec3f = c;
  if ((by > 0.0 && stains_(ka)) || (by < 1.0 && stains_(kb))) {
    let on: vec3f = stainsAt_(at, planes);
    dyed = stained_(c, stone, on.xy, max(px, on.z), 1);
  }
  var o: vec3f = vec3f(0.0);
  if (by > 0.0) {
    o += by * tonedAs_(c, dyed, stone, t, ka, by, at.xz, px);
  }
  if (by < 1.0) {
    o += (1.0 - by) * tonedAs_(c, dyed, stone, t, kb, 1.0 - by, at.xz, px);
  }
  return mix(c * t, o, own);
}
