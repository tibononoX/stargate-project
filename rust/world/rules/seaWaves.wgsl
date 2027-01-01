//! uses: bound

// The sea's waves as they are read (docs/rust-plan/28-water, WA1): four pictures of 256 by 256 waves, and their white, made each frame (pass/sea_waves.wgsl), some 1,400, 260, 47 and 9 m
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
  // How much of the sea is white by the crests of each of the first three pictures, and by all.
  white: vec4f,
  // What the storms where the eye is add to the wind that always blows, in its map's frame, m/s.
  // In its fourth, how long the edges of the finest of its moved top are, m (pass/water_corners.wgsl).
  storm: vec4f,
  // How high the waves of each picture stand for how they lean, m.
  tall: vec4f,
}
@group(3) @binding(158) var<uniform> seaTold_: SeaTold_;
@group(3) @binding(159) var u_seaPictures: texture_2d_array<f32>;

// The pictures' widths, m; the longest wave of each.
const SEA_WIDES_: array<f32, 4> = array<f32, 4>(1400.0, 260.0, 47.0, 8.6);
const SEA_ENDS_: array<f32, 4> = array<f32, 4>(700.0, 43.3, 7.8, 1.43);
// How far a corner's picture falls short of the next: the more, the fewer are read at a place (1.7 of the three on the mean).
const SEA_APART_: f32 = 0.25;

// How much of a sea is white by its wind, m/s (Monahan and O'Muircheartaigh 1980): none till its first crests break (world/src/moment/waves.rs `whitened`).
fn seaWhite_(wind: f32) -> f32 {
  return min(3.84e-6 * pow(max(wind, 0.0), 3.41) * smoothstep(3.4, 5.0, wind), 0.35);
}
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
// blows: how much whiter its own wind makes it than where the eye is (`seaWhite_`); white: how much of the pixel its broken crests and what they left behind cover;
// thick: how thick that lies, 1 where it breaks.
struct SeaWaves_ { lean: vec2f, left: f32, high: f32, white: f32, thick: f32 }
// How much of it is white where so much of it is by its waves (much), once their field (torn; tears: its spread squared, how much of it a pixel shows) has torn it into patches.
fn seaTorn_(much: f32, torn: f32, tears: vec2f) -> f32 {
  if (tears.x <= 0.0 || much <= 0.0) {
    return much;
  }
  // (Thick where it broke, it opens into patches as it goes: as much of it as before, where the field stands under it. The field as evenly spread as a share is,
  // by the bell curve to its very ends (Bowling and others 2009): thin white lies there, and by a rougher one half of it was lost.)
  let z: f32 = clamp(torn / sqrt(tears.x), -4.0, 4.0);
  let at: f32 = 1.0 / (1.0 + exp(-z * (1.5976 + 0.07056 * z * z)));
  // (Its edges no softer than there is white, or bare water, to have them in: thin white was lost whole.)
  let soft: f32 = max(min(0.3, min(much, 1.0 - much)), 1e-4);
  // (An eighth of it a thin film between its flakes, or they lay on the water like cut paper.)
  return mix(much, smoothstep(at - soft, at + soft, much), 0.88 * tears.y);
}

// The three corners of the net's triangle a place lies in, q the picture's width from the eye, and how much each one's picture is read there.
struct SeaNet_ { w: vec3f, first: vec2i, over: bool }
fn seaNet_(eye: vec2f, q: vec2f, from_: vec2i) -> SeaNet_ {
  let net: vec2f = eye + vec2f(q.x - q.y * 0.57735027, q.y * 1.1547005);
  let cell: vec2f = floor(net);
  let f: vec2f = net - cell;
  let over: bool = f.x + f.y > 1.0;
  var w: vec3f = select(vec3f(1.0 - f.x - f.y, f.x, f.y), vec3f(f.x + f.y - 1.0, 1.0 - f.y, 1.0 - f.x), over);
  w = max(w - SEA_APART_, vec3f(0.0));
  return SeaNet_(w / length(w), from_ + vec2i(cell), over);
}
fn seaCorner_(net: SeaNet_, j: i32) -> vec2i {
  return net.first + select(select(vec2i(0, 1), vec2i(1, 0), j == 1), vec2i(select(0, 1, net.over)), j == 0);
}

// How far its waves move a point of the surface at rel, m off the eye along its chart: up, and towards the crests, which are sharper than the troughs. Those four edges long
// and more alone (edge, m: how far the points beside it are); deep: its water's depth, m: they are as high as over the deep until their
// height is six tenths of it, and break down to that from there (Thornton and Guza 1983), as those the water simulated near the eye breaks itself.
const SEA_PINCHED_: f32 = 0.7;
fn waveMoved_(rel: vec2f, edge: f32, lake: f32, deep: f32) -> vec3f { return waveMovedOf_(rel, edge, lake, deep, vec2i(0, 4)); }
// Of some of its pictures alone, from one to another: the water simulated near the eye has the long ones' (draw/shaders/pass/ran.wgsl).
fn waveMovedOf_(rel: vec2f, edge: f32, lake: f32, deep: f32, some_: vec2i) -> vec3f {
  var o: vec3f = vec3f(0.0);
  if (seaTold_.world.x == 0.0) {
    return o;
  }
  let shares: vec4f = mix(seaTold_.sea, seaTold_.lake, lake);
  let least: f32 = 2.0 * edge;
  for (var c: i32 = some_.x; c < some_.y; c++) {
    let wide: f32 = SEA_WIDES_[c];
    let keep: f32 = sqrt(shares[c]) * (1.0 - smoothstep(0.25, 0.5, least / SEA_ENDS_[c]));
    if (keep <= 0.0) {
      continue;
    }
    let lod: f32 = max(log2(least * 256.0 / wide), 0.0);
    for (var n: i32 = 0; n < 2; n++) {
      let turn: vec4f = seaTold_.turns[n];
      if (turn.z <= 0.0) {
        continue;
      }
      let to: mat2x2f = mat2x2f(turn.xy, vec2f(-turn.y, turn.x));
      let q: vec2f = to * rel / wide;
      let at: vec4f = seaTold_.at[4 * n + c];
      let net: SeaNet_ = seaNet_(at.zw, q, seaTold_.cells[4 * n + c].xy);
      for (var j: i32 = 0; j < 3; j++) {
        if (net.w[j] <= 0.0) {
          continue;
        }
        let read: vec4f = textureSampleLevel(u_seaPictures, paint, at.xy + q + seaAside_(seaCorner_(net, j), c) + 0.5 / 256.0, c, lod);
        let by: f32 = keep * sqrt(turn.z) * net.w[j];
        let aside: vec2f = SEA_PINCHED_ * seaTold_.tall[c] * (read.xy * to);
        o += by * vec3f(aside.x, read.w, aside.y);
      }
    }
  }
  let high: f32 = 4.0 * sqrt(dot(shares, seaTold_.tall * seaTold_.tall));
  let may: f32 = clamp(0.6 * deep / max(high, 1e-3), 0.0, 100.0);
  return o * (may / sqrt(sqrt(1.0 + may * may * may * may)));
}

// How much of its long waves is there (its first two pictures'), where the water simulated near the eye has the rest; and how much of a place is white by that water's own breaking.
var<private> seaKeeps_: f32 = 1.0;
var<private> seaBroken_: f32 = 0.0;

fn wavesAt(rel: vec2f, look: vec3f, px: f32, spread: f32, lake: f32, blows: f32) -> SeaWaves_ {
  var o: SeaWaves_ = SeaWaves_(vec2f(0.0), spread, 0.0, 0.0, 0.0);
  if (seaTold_.world.x == 0.0) {
    return o;
  }
  // (Where the wind is less than where the eye is, never more than its own.)
  var shares: vec4f = mix(seaTold_.sea, seaTold_.lake, lake);
  let all_: f32 = shares.x + shares.y + shares.z + shares.w;
  shares *= min(1.0, 0.85 * spread / max(all_, 1e-9));
  // (What the simulated water has of them is seen by its own lean, and is no roughness.)
  o.left -= (1.0 - seaKeeps_ * seaKeeps_) * (shares.x + shares.y);
  shares = vec4f(seaKeeps_ * seaKeeps_ * shares.xy, shares.zw);
  // (How wide a pixel lies on it across the view and along it: past eight times as long as wide its picture is read less sharp, all round.)
  let flat_: vec2f = look.xz / max(length(look.xz), 1e-4);
  let along: f32 = px / max(look.y, 0.01);
  let least: f32 = max(px, along / 8.0);
  let whitens: bool = (seaTold_.white.w > 0.0 && blows > 0.0) || seaBroken_ > 0.0;
  // (What is left bare by each picture's white, and by the haze of what of it is under a pixel; the field that tears it, and how much of that is not too fine for the pixel.)
  var bare: f32 = 1.0;
  var clear: f32 = 1.0;
  var torn: f32 = 0.0;
  var tears: vec2f = vec2f(0.0);
  for (var c: i32 = 0; c < 4; c++) {
    let wide: f32 = SEA_WIDES_[c];
    // (All of a picture's waves far under a pixel: its smallest copy has none left, and it is not read.)
    let keep: f32 = 1.0 - smoothstep(0.25, 0.5, least / SEA_ENDS_[c]);
    let share: f32 = select(0.0, seaTold_.white[c], c < 3);
    if (keep <= 0.0 || shares[c] <= 0.0) {
      clear *= 1.0 - share;
      continue;
    }
    // (Its white and its field in the second four pictures: the first where it whitens, the second only where there is white to tear.)
    let foams: bool = whitens && (share > 0.0 || (c > 0 && (bare < 0.997 || seaBroken_ > 0.0)));
    var foam: vec2f = vec2f(0.0);
    // (At one's feet the smallest's field once more, five times as fine: bubbles.)
    let small: f32 = select(0.0, 1.0 - smoothstep(0.7, 2.0, least / (wide / 320.0)), foams && c == 3);
    var bubbles: f32 = 0.0;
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
      let net: SeaNet_ = seaNet_(at.zw, q, seaTold_.cells[4 * n + c].xy);
      let w: vec3f = net.w;
      var s: vec2f = vec2f(0.0);
      for (var j: i32 = 0; j < 3; j++) {
        if (w[j] <= 0.0) {
          continue;
        }
        let corner: vec2i = seaCorner_(net, j);
        // (Half a point aside: the picture's first point is at nought.)
        let read: vec4f = textureSampleGrad(u_seaPictures, paint, at.xy + q + seaAside_(corner, c) + 0.5 / 256.0, c, dx, dy);
        s += w[j] * read.xy;
        lost += turn.z * w[j] * w[j] * max(read.z - dot(read.xy, read.xy), 0.0);
        high += sqrt(turn.z) * w[j] * read.w;
        if (foams) {
          let white: vec2f = textureSampleGrad(u_seaPictures, paint, at.xy + q + seaAside_(corner, c) + 0.5 / 256.0, c + 4, dx, dy).xy;
          foam += vec2f(turn.z * w[j] * w[j] * white.x, sqrt(turn.z) * w[j] * white.y);
          if (small > 0.0) {
            bubbles += sqrt(turn.z) * w[j] * textureSampleGrad(u_seaPictures, paint, 5.0 * (at.xy + q + seaAside_(corner, c)), c + 4, 5.0 * dx, 5.0 * dy).y;
          }
        }
      }
      // (Back on the eye's own chart.)
      lean += sqrt(turn.z) * (s * to);
    }
    o.lean += sqrt(shares[c]) * keep * lean;
    o.high += sqrt(shares[c]) * keep * high;
    o.left -= shares[c] * keep * keep * (1.0 - min(lost, 1.0));
    bare *= 1.0 - foam.x * keep;
    clear *= 1.0 - share * (1.0 - keep);
    if (foams && c > 0) {
      // (Its smallest patches are four points wide: the finest of them that a pixel can show tears it the most, the widest from high up alone.)
      let seen: f32 = 1.0 - smoothstep(0.7, 2.0, least / (wide / 64.0));
      let fine: f32 = seen * (0.1 + 0.3 * f32(c));
      torn += fine * foam.y + small * bubbles;
      tears = vec2f(tears.x + fine * fine + small * small, max(tears.y, seen));
    }
  }
  if (whitens) {
    let much: f32 = 1.0 - (1.0 - min((1.0 - bare) * blows, 1.0) * seaKeeps_) * (1.0 - seaBroken_);
    let haze: f32 = min((1.0 - clear) * blows, 1.0) * seaKeeps_;
    let white: f32 = seaTorn_(much, torn, tears);
    // (The haze over it whole, never torn: so thin, no patch of it would stand. As thick as white is on the whole.)
    o.white = 1.0 - (1.0 - white) * (1.0 - haze);
    o.thick = mix(0.5, much, white / max(white + haze, 1e-9));
  }
  return o;
}
