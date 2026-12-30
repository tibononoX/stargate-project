//! uses: bound

// The sea's waves as they are read (docs/rust-plan/28-water, WA1): four pictures of 256 by 256 waves made each frame (pass/sea_waves.wgsl), some 1,400, 260, 47 and 9 m
// wide. None is ever seen to come round: each is laid by a net of triangles as wide as itself, every corner of it reading the picture from another place, one giving way to
// the next over a wave or two. A wave narrower than a pixel goes from the leaning into the roughness, by the pictures' smaller copies, from a boot to orbit.
struct SeaTold_ {
  // From the eye's chart to the sea's own, the same for all, and to the one it goes over to: turned by (cos, sin); how much of it is there.
  turns: array<vec4f, 2>,
  // Where the eye stands in each picture: across it, then in a cell of its net; which cell.
  at: array<vec4f, 8>,
  cells: array<vec4i, 8>,
  // The leanings' spread each picture has over the sea, and over a lake.
  sea: vec4f,
  lake: vec4f,
  // Whether any are told; how hard its air pushes, the Earth's 1; how much of the wind a lake has; free.
  world: vec4f,
}
@group(3) @binding(158) var<uniform> seaTold_: SeaTold_;
@group(3) @binding(159) var u_seaPictures: texture_2d_array<f32>;

// The pictures' widths, m; the longest wave of each.
const SEA_WIDES_: array<f32, 4> = array<f32, 4>(1400.0, 260.0, 47.0, 8.6);
const SEA_ENDS_: array<f32, 4> = array<f32, 4>(700.0, 43.3, 7.8, 1.43);
// How far a corner's picture falls short of the next: the more, the fewer are read at a place (1.7 of the three on the mean).
const SEA_APART_: f32 = 0.25;

// How far aside a cell's corner reads its picture (world/src/moment/waves.rs `aside`).
fn seaAside_(cell: vec2i, c: i32) -> vec2f {
  var h: u32 = (bitcast<u32>(cell.x) * 0x9E3779B1u) ^ (bitcast<u32>(cell.y) * 0x85EBCA77u) ^ (u32(c) * 0xC2B2AE3Du);
  h = (h ^ (h >> 15u)) * 0x2C1B3C6Du;
  h = (h ^ (h >> 12u)) * 0x297A2D39u;
  h ^= h >> 15u;
  return vec2f(f32(h & 65535u), f32(h >> 16u)) / 65536.0;
}

// How the surface leans at rel, m off the eye along its chart, and how high it stands there, m; the spread of the leanings left to its roughness, of `spread` in all.
// look: the way to the eye there; px: a pixel there, m, square to the view; lake: 1 on a lake.
struct SeaWaves_ { lean: vec2f, left: f32, high: f32 }
fn wavesAt(rel: vec2f, look: vec3f, px: f32, spread: f32, lake: f32) -> SeaWaves_ {
  var o: SeaWaves_ = SeaWaves_(vec2f(0.0), spread, 0.0);
  if (seaTold_.world.x == 0.0) {
    return o;
  }
  // (Where the wind is less than where the eye is, never more than its own.)
  var shares: vec4f = mix(seaTold_.sea, seaTold_.lake, lake);
  let all_: f32 = shares.x + shares.y + shares.z + shares.w;
  shares *= min(1.0, 0.85 * spread / max(all_, 1e-9));
  // (How wide a pixel lies on it across the view and along it: past eight times as long as wide its picture is read less sharp, all round.)
  let flat_: vec2f = look.xz / max(length(look.xz), 1e-4);
  let along: f32 = px / max(look.y, 0.01);
  let least: f32 = max(px, along / 8.0);
  for (var c: i32 = 0; c < 4; c++) {
    let wide: f32 = SEA_WIDES_[c];
    // (All of a picture's waves far under a pixel: its smallest copy has none left, and it is not read.)
    let keep: f32 = 1.0 - smoothstep(0.25, 0.5, least / SEA_ENDS_[c]);
    if (keep <= 0.0 || shares[c] <= 0.0) {
      continue;
    }
    var lean: vec2f = vec2f(0.0);
    var lost: f32 = 0.0;
    var high: f32 = 0.0;
    for (var n: i32 = 0; n < 2; n++) {
      let turn: vec4f = seaTold_.turns[n];
      if (turn.z <= 0.0) {
        continue;
      }
      let to: mat2x2f = mat2x2f(turn.xy, vec2f(-turn.y, turn.x));
      let q: vec2f = to * rel / wide;
      let dx: vec2f = to * vec2f(-flat_.y, flat_.x) * (px / wide);
      let dy: vec2f = to * flat_ * (along / wide);
      let at: vec4f = seaTold_.at[4 * n + c];
      let net: vec2f = at.zw + vec2f(q.x - q.y * 0.57735027, q.y * 1.1547005);
      let cell: vec2f = floor(net);
      let f: vec2f = net - cell;
      let over: bool = f.x + f.y > 1.0;
      let first: vec2i = seaTold_.cells[4 * n + c].xy + vec2i(cell);
      var w: vec3f = select(vec3f(1.0 - f.x - f.y, f.x, f.y), vec3f(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x), over);
      w = max(w - SEA_APART_, vec3f(0.0));
      w /= length(w);
      var s: vec2f = vec2f(0.0);
      for (var j: i32 = 0; j < 3; j++) {
        if (w[j] <= 0.0) {
          continue;
        }
        let corner: vec2i = first + select(select(vec2i(0, 1), vec2i(1, 0), j == 1), vec2i(select(0, 1, over)), j == 0);
        // (Half a point aside: the picture's first point is at nought.)
        let read: vec4f = textureSampleGrad(u_seaPictures, paint, at.xy + q + seaAside_(corner, c) + 0.5 / 256.0, c, dx, dy);
        s += w[j] * read.xy;
        lost += turn.z * w[j] * w[j] * max(read.z - dot(read.xy, read.xy), 0.0);
        high += sqrt(turn.z) * w[j] * read.w;
      }
      // (Back on the eye's own chart.)
      lean += sqrt(turn.z) * (s * to);
    }
    o.lean += sqrt(shares[c]) * keep * lean;
    o.high += sqrt(shares[c]) * keep * high;
    o.left -= shares[c] * keep * keep * (1.0 - min(lost, 1.0));
  }
  return o;
}
