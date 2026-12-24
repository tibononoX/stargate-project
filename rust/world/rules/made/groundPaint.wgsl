// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/blocks, made/cover, made/ground, sums

const G_REPEAT: array<f32, 3> = array<f32, 3>(1.7, 7.3, 31.0);

const G_TURN: array<f32, 3> = array<f32, 3>(0.0, 2.17, 4.41);

const G_TONE: array<f32, 75> = array<f32, 75>(0.35, 0.55, 0.6, 0.6, 0.55, 0.45, 0.6, 0.45, 0.35, 0.55, 0.7, 0.6, 0.7, 0.5, 0.4, 0.25, 0.35, 0.4, 0.4, 0.3, 0.25, 0.55, 0.5, 0.4, 0.65, 0.5, 0.35, 0.5, 0.5, 0.4, 0.5, 0.5, 0.45, 0.25, 0.35, 0.4, 0.25, 0.35, 0.4, 0.25, 0.35, 0.4, 0.6, 0.55, 0.45, 0.6, 0.55, 0.45, 0.4, 0.3, 0.25, 0.4, 0.3, 0.25, 0.55, 0.7, 0.6, 0.55, 0.7, 0.6, 0.7, 0.5, 0.4, 0.65, 0.5, 0.35, 0.5, 0.5, 0.4, 0.5, 0.5, 0.45, 0.25, 0.35, 0.4);

const G_BUMP: array<f32, 75> = array<f32, 75>(0.35, 0.3, 0.2, 0.6, 0.5, 0.3, 0.4, 0.3, 0.15, 1.0, 0.8, 0.45, 0.8, 0.6, 0.3, 0.5, 0.3, 0.2, 0.7, 0.3, 0.2, 0.6, 0.45, 0.25, 0.85, 0.6, 0.3, 0.7, 0.55, 0.3, 0.4, 0.3, 0.2, 0.5, 0.3, 0.2, 0.5, 0.3, 0.2, 0.5, 0.3, 0.2, 0.6, 0.5, 0.3, 0.6, 0.5, 0.3, 0.7, 0.3, 0.2, 0.7, 0.3, 0.2, 1.0, 0.8, 0.45, 1.0, 0.8, 0.45, 0.8, 0.6, 0.3, 0.85, 0.6, 0.3, 0.7, 0.55, 0.3, 0.4, 0.3, 0.2, 0.5, 0.3, 0.2);

// (How many hexagons' rows to a repeat: 2√3, some two hexagons across it.)
const G_HEX: f32 = 3.4641016151377544;

// Material m's height there (0 to 1), as groundRead lays it (its hexagons, the higher over the lower), at the size its shapes are a hand to a stride across
// (DEPTH_SIZE: the middle one, its stones some 30 cm; sand's ripples at the smallest), a pixel px m wide: what its relief is seen in depth by (glTrial.ts
// GROUND_LAY's parallax).
const G_DEPTH: array<f32, 25> = array<f32, 25>(0.02, 0.035, 0.03, 0.06, 0.06, 0.03, 0.015, 0.04, 0.04, 0.02, 0.03, 0.03, 0.03, 0.03, 0.035, 0.035, 0.015, 0.015, 0.06, 0.06, 0.06, 0.04, 0.02, 0.03, 0.03);

fn gMixed(v_in: vec3u) -> u32 {
  var v = v_in;
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return (v.x ^ v.y) ^ v.z;
}

// Where in the texture the hexagon round corner shows from (repeats), for material m at size s.
fn gPart(corner: vec2i, s: i32, m: i32) -> vec2f {
  let h: u32 = gMixed(vec3u(vec2u(corner), u32(s * 11 + m)));
  let r: vec2f = vec2f(f32(h & 0xffffu), f32(h >> 16u)) / 65536.0;
  // (Sand's ripples along their crests alone, so many a layer, slanted so much.)
  if (s == 0 && (m == 6 || m == 16)) {
    return r.x * vec2f(1.0, -2.0 / 18.0);
  }
  return r;
}

// One plane's reading of material m at size s, p its place on that plane (m), dx and dy its steps a pixel: its brightness's step from its mean
// (vec3.x) and its slope along the plane's two axes (vec3.yz).
// How much one part of a ground counts where it meets another: the higher over the lower, or stones and leaves of both were seen through one another.
fn onTop_(h: f32) -> f32 {
  let k: f32 = (0.25 + h) * (0.25 + h);
  return k * k;
}
fn groundRead(m: i32, s: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec3f {
  let c: f32 = cos(G_TURN[s]);
  let sn: f32 = sin(G_TURN[s]);
  let r: mat2x2f = mat2x2f(c, sn, -sn, c);
  let k: f32 = 1.0 / G_REPEAT[s];
  let layer: i32 = m * 2 + select(min(s, 1), s & 1, m == 0 || m == 2 || m == 7);
  let uv: vec2f = r * p * k;
  let gx: vec2f = r * dx * k;
  let gy: vec2f = r * dy * k;
  // (The triangle of the hexagons' grid uv is in: its corners, each a hexagon's middle, and how near each is.)
  let sk: vec2f = G_HEX * vec2f(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);
  let base: vec2i = vec2i(floor(sk));
  let t: vec2f = fract(sk);
  let z: f32 = 1.0 - t.x - t.y;
  let up: i32 = select(0, 1, z < 0.0);
  let s2: f32 = f32(2 * up - 1);
  let w: vec3f = max(vec3f(-z * s2, f32(up) - t.y * s2, f32(up) - t.x * s2), vec3f(0.0));
  // (Sharpened: most of each hexagon its own part alone.)
  var sharp: vec3f = w * w * w;
  sharp *= sharp * w;
  sharp /= sharp.x + sharp.y + sharp.z;
  var sum: vec3f = vec3f(0.0);
  var total: f32 = 0.0;
  // (Its three corners written out, not looped: the card fetches them together, not one after another; none indexed (a GPU keeps no array
  // it indexes as it runs in its registers). Where two meet, the higher shapes over the lower.)
  if (sharp.x >= 0.02) {
    let tx: vec4f = lookBy_u_ground(vec3f(uv + gPart(base + vec2i(up, up), s, m), f32(layer)), gx, gy);
    let kx: f32 = sharp.x * onTop_(tx.y);
    sum += kx * vec3f(tx.x, tx.zw);
    total += kx;
  }
  if (sharp.y >= 0.02) {
    let ty: vec4f = lookBy_u_ground(vec3f(uv + gPart(base + vec2i(up, 1 - up), s, m), f32(layer)), gx, gy);
    let ky: f32 = sharp.y * onTop_(ty.y);
    sum += ky * vec3f(ty.x, ty.zw);
    total += ky;
  }
  if (sharp.z >= 0.02) {
    let tz: vec4f = lookBy_u_ground(vec3f(uv + gPart(base + vec2i(1 - up, up), s, m), f32(layer)), gx, gy);
    let kz: f32 = sharp.z * onTop_(tz.y);
    sum += kz * vec3f(tz.x, tz.zw);
    total += kz;
  }
  sum /= max(total, 1e-6);
  let mean: vec4f = fr.u_groundMeans[layer];
  // (Its bumps faded where its texels are magnified, each spanning many pixels: BUMP_MAGNIFIED.)
  let texel: f32 = G_REPEAT[s] / 512.0 / max(length(dx), 1e-5);
  let bump: f32 = G_BUMP[m * 3 + s] * (1.0 - smoothstep(4.0, 16.0, texel));
  return vec3f(G_TONE[m * 3 + s] * (sum.x / max(mean.x, 0.05) - 1.0), bump * 2.0 * (transpose(r) * (sum.yz - mean.zw)));
}

fn groundHeight(m: i32, p: vec2f, px: f32) -> f32 {
  let s: i32 = select(0, 1, m == 0 || m == 2 || m == 7);
  let c: f32 = cos(G_TURN[s]);
  let sn: f32 = sin(G_TURN[s]);
  let uv: vec2f = mat2x2f(c, sn, -sn, c) * p / G_REPEAT[s];
  let layer: i32 = m * 2 + select(min(s, 1), s & 1, m == 0 || m == 2 || m == 7);
  let lod: f32 = max(0.0, log2(px * 512.0 / G_REPEAT[s]));
  let sk: vec2f = G_HEX * vec2f(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);
  let base: vec2i = vec2i(floor(sk));
  let t: vec2f = fract(sk);
  let z: f32 = 1.0 - t.x - t.y;
  let up: i32 = select(0, 1, z < 0.0);
  let s2: f32 = f32(2 * up - 1);
  let w: vec3f = max(vec3f(-z * s2, f32(up) - t.y * s2, f32(up) - t.x * s2), vec3f(0.0));
  var sharp: vec3f = w * w * w;
  sharp *= sharp * w;
  sharp /= sharp.x + sharp.y + sharp.z;
  var sum: f32 = 0.0;
  var total: f32 = 0.0;
  if (sharp.x >= 0.02) {
    let hx: f32 = look_u_ground(vec3f(uv + gPart(base + vec2i(up, up), s, m), f32(layer)), lod).y;
    let kx: f32 = sharp.x * onTop_(hx);
    sum += kx * hx;
    total += kx;
  }
  if (sharp.y >= 0.02) {
    let hy: f32 = look_u_ground(vec3f(uv + gPart(base + vec2i(up, 1 - up), s, m), f32(layer)), lod).y;
    let ky: f32 = sharp.y * onTop_(hy);
    sum += ky * hy;
    total += ky;
  }
  if (sharp.z >= 0.02) {
    let hz: f32 = look_u_ground(vec3f(uv + gPart(base + vec2i(1 - up, up), s, m), f32(layer)), lod).y;
    let kz: f32 = sharp.z * onTop_(hz);
    sum += kz * hz;
    total += kz;
  }
  return sum / max(total, 1e-6);
}

// A place's two materials (mats, their shares; untextured: the share of what has none, a far wood's canopy) at all their sizes there (at, the
// chart's metres; dx and dy its steps a pixel; planes the planes' shares: the ground's, then the walls' facing x and z; px a pixel's width):
// their brightness against their mean, then how they tilt the ground's normal (x, y, z).
fn groundOf(mats: vec2i, shares: vec2f, untextured: f32, at: vec3f, dx: vec3f, dy: vec3f, planes: vec3f, px: f32) -> vec4f {
  var tone: vec2f = vec2f(1.0);
  var tiltA: vec3f = vec3f(0.0);
  var tiltB: vec3f = vec3f(0.0);
  for (var s: i32 = 0; s < 3 + fr.u_zero; s++) {
    // (Its shapes gone under the pixel: left unread, their mean.)
    let keep: f32 = 1.0 - smoothstep(G_REPEAT[s] / 24.0, G_REPEAT[s] / 12.0, px);
    if (keep <= 0.0) {
      continue;
    }
    var g: vec2f = vec2f(0.0);
    // (Each material, each plane in turn, chosen, not indexed: j a material, pl a plane.)
    for (var i: i32 = 0; i < 6 + fr.u_zero; i++) {
      let first: bool = i < 3;
      let pl: i32 = select(i - 3, i, first);
      let wp: f32 = select(select(planes.z, planes.y, pl == 1), planes.x, pl == 0);
      if (wp <= 0.02 || select(shares.y, shares.x, first) <= 0.0) {
        continue;
      }
      let pp: vec2f = select(select(at.xy, at.zy, pl == 1), at.xz, pl == 0);
      let px_: vec2f = select(select(dx.xy, dx.zy, pl == 1), dx.xz, pl == 0);
      let py_: vec2f = select(select(dy.xy, dy.zy, pl == 1), dy.xz, pl == 0);
      let r: vec3f = groundRead(select(mats.y, mats.x, first), s, pp, px_, py_);
      let t: vec3f = keep * wp * select(select(vec3f(r.y, r.z, 0.0), vec3f(0.0, r.z, r.y), pl == 1), vec3f(r.y, 0.0, r.z), pl == 0);
      if (first) {
        g.x += wp * r.x;
        tiltA += t;
      } else {
        g.y += wp * r.x;
        tiltB += t;
      }
    }
    tone *= 1.0 + keep * g;
  }
  let all_: f32 = shares.x + shares.y + untextured;
  return vec4f((tone.x * shares.x + tone.y * shares.y + untextured) / all_, (tiltA * shares.x + tiltB * shares.y) / all_);
}

// The planes' shares by the land's normal n: the ground's (its own up), the walls' where it is steep, sharply (seldom more than one read).
fn groundPlanes(n: vec3f) -> vec3f {
  let a: vec3f = pow(abs(vec3f(n.y, n.x, n.z)), vec3f(6.0));
  return a / (a.x + a.y + a.z);
}

const SIDE: f32 = 512.0;

// A cell's own random, k its use: the lattice wrapped at period cells.
fn rnd(c_in: vec2i, period: i32, k: i32) -> f32 {
  var c = c_in;
  c = ((c % period) + period) % period;
  return f32(mixed(vec3u(vec2u(c), fr.u_paint_seed ^ u32(k * 7919 + fr.u_paint_variant * 104729 + fr.u_paint_material * 1299709))) & 0xffffffu) / 16777215.0;
}

// Noise over the layer, its coarsest period cells a side, four octaves.
fn fbm(uv: vec2f, period: i32, k: i32) -> f32 {
  var s: f32 = 0.0;
  var a: f32 = 0.5;
  var n: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    let pe: i32 = period << u32(i);
    s += a * vnoise(uv * f32(pe), pe, k + 11 * i);
    n += a;
    a *= 0.5;
  }
  return s / n;
}

fn cells(uv: vec2f, period: i32, k: i32, rel: ptr<function, vec2f>) -> vec3f {
  let p: vec2f = uv * f32(period);
  let i: vec2i = vec2i(floor(p));
  let t: vec2f = fract(p);
  var d1: f32 = 9.0;
  var d2: f32 = 9.0;
  var id: f32 = 0.0;
  *rel = vec2f(0.0);
  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      let c: vec2i = i + vec2i(x, y);
      let pt: vec2f = vec2f(f32(x), f32(y)) + 0.15 + 0.7 * vec2f(rnd(c, period, k), rnd(c, period, k + 1));
      let d: f32 = length(pt - t);
      if (d < d1) {
        d2 = d1;
        d1 = d;
        id = rnd(c, period, k + 2);
        *rel = t - pt;
      } else if (d < d2) {
        d2 = d;
      }
    }
  }
  return vec3f(d1, d2, id);
}

// A dome over a cell's point (rel, in cells), so wide: 1 at its middle, 0 at its edge.
fn dome(rel: vec2f, wide: f32) -> f32 {
  return sqrt(max(0.0, 1.0 - dot(rel, rel) / (wide * wide)));
}

// A stick lying in a cell, turned by its own random (id), half so long and so thick (in cells): how high it stands, rounded.
fn stick(rel: vec2f, id: f32, half_: f32, thick: f32) -> f32 {
  let a: f32 = 6.283 * id;
  let r: vec2f = vec2f(rel.x * cos_(a) + rel.y * sin_(a), rel.y * cos_(a) - rel.x * sin_(a));
  let d: f32 = length(vec2f(max(abs(r.x) - half_, 0.0), r.y));
  return sqrt(max(0.0, 1.0 - (d * d) / (thick * thick)));
}
