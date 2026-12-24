// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, bound, culms, dhd, fungi, horizon, made/air, made/airNear, made/blocks, made/cover, made/crowns, made/globe, made/groundPaint, made/inputs, made/lamps, made/light, made/sky, ship, shrubs, herbs, climbers, chollas, remains, trip, world

var<private> p_at: vec4f;

var<private> p_normal: vec4f;

var<private> p_colour: vec4f;

var<private> p_uv: vec2f;

// Each leaf's own number (make.ts treeOf, loose: when it falls, whether it flowers or fruits: its year_trees, treeYear.ts), its half of the planet.
var<private> v_k_trees: f32;

var<private> v_h: i32;

var<private> v_local: vec3f;

var<private> v_normal: vec3f;

var<private> v_colour: vec3f;

var<private> v_mat: i32;

var<private> v_uv: vec2f;

var<private> v_how: vec4f;

var<private> v_air_trees: vec4f;

var<private> v_shine_trees: vec4f;

fn landOpen_trees(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  // (Read some three quarters of a point of its picture off the ground, 30 m where it reaches 40 km: its points are as wide as its height asks.)
  let off: f32 = 0.00075 / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * off, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__trees(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_trees = airAt(at, way, off, 1.0, &through);
  v_shine_trees = vec4f(through, landOpen_trees(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

fn spin(v: vec3f, a: f32) -> vec3f {
  let c: f32 = cos(a);
  let s: f32 = sin(a);
  return vec3f(v.x * c - v.z * s, v.y, v.x * s + v.z * c);
}

fn shownBy(shown: vec2f) -> bool {
  let n: f32 = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))));
  return n >= shown.x && n < shown.y;
}

fn h_trees(p: vec2f) -> f32 {
  return fract(sin_(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn vn2(p: vec2f) -> f32 {
  let i: vec2f = floor(p);
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h_trees(i), h_trees(i + vec2f(f32(1), f32(0))), f.x), mix(h_trees(i + vec2f(f32(0), f32(1))), h_trees(i + vec2f(f32(1), f32(1))), f.x), f.y);
}

fn fbm_trees(p: vec2f) -> f32 {
  return 0.55 * vn2(p) + 0.3 * vn2(p * 2.03 + 7.1) + 0.15 * vn2(p * 4.1 + 3.3);
}

fn h3_trees(p: vec3f) -> f32 {
  return fract(sin(dot(p, vec3f(127.1, 311.7, 74.7))) * 43758.5453);
}

fn vn3(p: vec3f) -> f32 {
  let i: vec3f = floor(p);
  var f: vec3f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3_trees(i), h3_trees(i + vec3f(f32(1), f32(0), f32(0))), f.x), mix(h3_trees(i + vec3f(f32(0), f32(1), f32(0))), h3_trees(i + vec3f(f32(1), f32(1), f32(0))), f.x), f.y), mix(mix(h3_trees(i + vec3f(f32(0), f32(0), f32(1))), h3_trees(i + vec3f(f32(1), f32(0), f32(1))), f.x), mix(h3_trees(i + vec3f(f32(0), f32(1), f32(1))), h3_trees(i + vec3f(f32(1), f32(1), f32(1))), f.x), f.y), f.z);
}

fn fbm3(p: vec3f) -> f32 {
  return 0.55 * vn3(p) + 0.3 * vn3(p * 2.03 + 7.1) + 0.15 * vn3(p * 4.1 + 3.3);
}

// Cells in 3D: the gap to the nearest edge, and the cell's own number.
fn vor3(p: vec3f) -> vec2f {
  let i: vec3f = floor(p);
  var d1: f32 = 9.0;
  var d2: f32 = 9.0;
  var id: f32 = 0.0;
  for (var z: i32 = -1; z <= 1 + fr.u_zero; z++) {
    for (var y: i32 = -1; y <= 1 + fr.u_zero; y++) {
      for (var x: i32 = -1; x <= 1 + fr.u_zero; x++) {
        let g: vec3f = vec3f(f32(x), f32(y), f32(z));
        let c: vec3f = g + vec3f(h3_trees(i + g), h3_trees(i + g + 19.7), h3_trees(i + g + 41.3)) * 0.85;
        let d: f32 = length(c - fract(p));
        if (d < d1) {
          d2 = d1;
          d1 = d;
          id = h3_trees(i + g + 5.3);
        } else if (d < d2) {
          d2 = d;
        }
      }
    }
  }
  return vec2f(d2 - d1, id);
}

// Each leaf card cut_trees to its leaf: u along it, v across (-1 to 1).
fn cut_trees(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 12) {
    var w: f32 = pow(max(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.0), 0.75) * (1.0 - 0.35 * u);
    w *= 0.86 + 0.14 * abs(sin(u * 21.0));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 15) {
    let x: f32 = clamp((u - 0.08) / 0.92, 0.0, 1.0);
    var w: f32 = pow(max(sin(3.1416 * x), 0.0), 0.6) * (1.0 - 0.25 * x) * (0.62 + 0.38 * pow(abs(sin(x * 3.1416 * 3.5)), 0.6));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 17) {
    let x: f32 = clamp((u - 0.1) / 0.9, 0.0, 1.0);
    var w: f32 = min(x * 2.2, (1.0 - x) * 1.35) * 0.95;
    w *= 0.88 + 0.12 * abs(sin(x * 30.0));
    return select(v > w, v > 0.06, u < 0.1);
  }
  if (m == 13) {
    var w: f32 = (1.0 - pow(u, 1.4)) * 0.95 + 0.05;
    let s: f32 = fract(u * 6.5 - v * 1.1);
    return v > w || (v > 0.22 && s > 0.58) || u > 0.98;
  }
  return false;
}

// A tree's colour before the light, from its material: at its place in the tree's own frame, m; colour the corner's (the wood's: the way it
// runs); sun the way to the sun in the same frame; n its surface's way (the bark's relief bends it); whether it is a leaf.
fn painted_trees(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>) -> vec3f {
  let n0: vec3f = (*n);
  var col: vec3f = colour;
  *foliage = 0.0;
  if (mat == 7) {
    col = tr.u_bark * (0.9 + 0.18 * fbm_trees(uv * vec2f(8.0, 3.0)));
  }
  if (mat == 28 || mat == 29 || mat == 23) {
    // The wood: the way it runs in the colour; the bark painted_trees in 3D along it.
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    col = tr.u_bark;
    if (mat == 28) {
      // Oak, after the owner's photograph, kept quiet: long narrow ridges up the wood, splitting and joining, soft fissures between, now and then
      // a faint crack across a ridge; the tops a little greyer; hardly any relief.
      var qq: vec3f = q * vec3f(15.0, 15.0, 0.9);
      let t1_: vec2f = 0.35 * vec2f(vn3(q * vec3f(2.0, 2.0, 0.4)), vn3(q * vec3f(2.0, 2.0, 0.4) + 5.0));
      qq.x += t1_.x;
      qq.y += t1_.y;
      let pl: vec2f = vor3(qq);
      let id: f32 = pl.y;
      let along: f32 = q.z * (2.0 + 1.2 * fract(id * 13.7)) + id * 9.0;
      let crack: f32 = smoothstep(0.06, 0.0, abs(fract(along) - 0.5) * 2.0 - 0.9) * step(0.8, fract(id * 7.3 + floor(along) * 0.37));
      let rough: f32 = vn3(q * vec3f(30.0, 30.0, 6.0));
      let H: f32 = smoothstep(0.0, 0.16, pl.x) * (1.0 - 0.3 * crack) * (0.95 + 0.05 * rough);
      let dpx: vec3f = dpdx(at);
      let dpy: vec3f = dpdy(at);
      let r1: vec3f = cross(dpy, (*n));
      let r2: vec3f = cross((*n), dpx);
      let det: f32 = dot(dpx, r1);
      *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * 0.0015);
      let deep: vec3f = tr.u_bark * 0.84;
      let top: vec3f = mix(tr.u_bark * 1.04, vec3f(0.42, 0.39, 0.35), 0.06 + 0.08 * vn3(q * vec3f(3.0, 3.0, 0.8)));
      col = mix(deep, top * (0.97 + 0.05 * rough), H) * (0.97 + 0.06 * id);
      let moss: f32 = smoothstep(1.4, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
      col = mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.6);
    }
    if (mat == 29) {
      // Beech: smooth, cool silver-grey; soft round patches a little lighter or darker, laid where they are on the wood, never streaked along it
      // (streaks swirled at the forks: no marbling, the owner's); a few dark eyes where branches were; faint green algae on the shaded side; moss
      // low down.
      col *= 0.82 + 0.3 * fbm3(at * 1.4);
      col = mix(col, col * 1.15 + vec3f(0.02, 0.025, 0.03), smoothstep(0.56, 0.7, fbm3(at * 2.9 + 4.0)) * 0.6);
      col = mix(col, col * vec3f(0.74, 0.74, 0.74), smoothstep(0.6, 0.72, fbm3(at * 2.2 + 9.0)) * 0.55);
      col *= 0.97 + 0.05 * vn3(at * 16.0);
      let e: vec3f = q * vec3f(2.6, 2.6, 0.9);
      let f: vec3f = fract(e) - 0.5;
      let eye: f32 = step(0.84, h3_trees(floor(e))) * smoothstep(1.05, 0.75, length(f / vec3f(0.3, 0.3, 0.06)));
      col = mix(col, col * 0.5, eye * 0.75);
      let green: f32 = smoothstep(0.58, 0.76, fbm3(at * 1.8 + 2.0)) * smoothstep(0.3, -0.4, dot(n0, sun));
      col = mix(col, col * vec3f(0.88, 0.96, 0.86), green * 0.5);
      col = mix(col, vec3f(0.32, 0.44, 0.18), smoothstep(1.2, 0.0, at.y) * smoothstep(0.5, 0.72, fbm3(at * 4.0)) * 0.7);
    }
    if (mat == 23) {
      // Birch: white, its dashes across, dark marks, black at the foot.
      let dash: f32 = step(0.74, vn3(q * vec3f(9.0, 9.0, 32.0)));
      let mark: f32 = smoothstep(0.66, 0.72, fbm3(q * vec3f(4.0, 4.0, 1.3)));
      let foot: f32 = smoothstep(1.8, 0.2, at.y) * smoothstep(0.35, 0.6, fbm3(q * vec3f(6.0, 6.0, 4.0)));
      col = vec3f(0.9, 0.88, 0.82) * (0.94 + 0.08 * vn3(q * vec3f(14.0, 14.0, 3.0)));
      col = mix(col, vec3f(0.12, 0.11, 0.1), max(max(dash * 0.85, mark), foot));
    }
  }
  if (mat == 15 || mat == 17 || mat == 12) {
    let v: f32 = abs(uv.y);
    col *= 1.0 + 0.1 * smoothstep(0.06, 0.0, v) * step(0.08, uv.x);
    col *= 0.94 + 0.12 * uv.x;
    *foliage = 1.0;
  }
  if (mat == 13) {
    let v: f32 = abs(uv.y);
    col *= 0.9 + 0.2 * uv.x;
    col *= 1.0 + 0.08 * smoothstep(0.05, 0.0, v);
    *foliage = 1.0;
  }
  return col;
}

// Inside the crown it is darker and cooler: the light left there, 0.42 to 1.
fn crownShade(at: vec3f, foliage: f32) -> f32 {
  return select(1.0, mix(0.42, 1.0, smoothstep(0.25, 1.0, length((at - tr.u_crown) / tr.u_crownSize))), foliage > 0.5);
}

// Whether a point is in a leaf: x along it, y across, both shares of its length.
fn inBlade(x: f32, y: f32) -> bool {
  if (x < 0.0 || x > 1.0) {
    return false;
  }
  if (x < tr.u_leafC.z) {
    return y < 0.022;
  }
  let t: f32 = (x - tr.u_leafC.z) / (1.0 - tr.u_leafC.z);
  let n: f32 = tr.u_leafC.x;
  if (n > 0.5) {
    // (Leaflets in pairs along its stalk, slanting forward, shorter towards its ends.)
    if (y < 0.014) {
      return true;
    }
    let at: f32 = t * n - y * 0.55 * n;
    let cell: f32 = floor(at);
    if (cell < 0.0 || at > n) {
      return false;
    }
    let reach: f32 = tr.u_leafA.z * pow(sin(3.1416 * (cell + 0.75) / (n + 0.6)), 0.4);
    return y < reach && abs(fract(at) - 0.5) < 0.46 * pow(max(sin(3.1416 * y / reach), 0.0), 0.6);
  }
  let body: f32 = 1.0 - 0.2 * tr.u_leafB.w;
  var w: f32 = select(0.0, pow(max(sin(3.1416 * pow(t / body, tr.u_leafC.y)), 0.0), 0.72), t < body);
  if (tr.u_leafB.x > 0.5) {
    w *= 1.0 - tr.u_leafB.y * (1.0 - abs(sin(3.1416 * (t * tr.u_leafB.x + 0.15))));
  }
  w *= 1.0 - tr.u_leafB.z * fract(t * 13.0);
  w = max(w, tr.u_leafB.w * 0.16 * (1.0 - t));
  return y < w * tr.u_leafA.z;
}

// How much of its pixel a line covers: from a to b on the card, its half widths at either end, the card's way across a pixel (x, y). Thinner than a pixel, so
// much fainter, never narrower: it stays a line.
fn lineCover(p: vec2f, a: vec2f, b: vec2f, w: vec2f, x: vec2f, y: vec2f) -> f32 {
  var t: vec2f = b - a;
  let long_: f32 = length(t);
  t /= long_;
  let s: f32 = dot(p - a, t) / long_;
  if (s < 0.0 || s > 1.0) {
    return 0.0;
  }
  let n: vec2f = vec2f(-t.y, t.x);
  let px: f32 = max(length(vec2f(dot(x, n), dot(y, n))), 1e-5);
  let half_: f32 = mix(w.x, w.y, s) / px;
  let wide: f32 = max(half_, 0.5);
  return clamp(wide + 0.5 - abs(dot(p - a, n)) / px, 0.0, 1.0) * half_ / wide;
}

// A bare twig's cover: its stem and four side twigs (as cutFlora's), thinner while its leaves are on.
fn twigCover(uv: vec2f) -> f32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.34);
  let x: vec2f = dpdx(p);
  let y: vec2f = dpdy(p);
  // (Its card's own number: how thick its wood is against its length.)
  let thick: f32 = select(1.0, v_k_trees, v_k_trees > 0.0);
  var c: f32 = lineCover(p, vec2f(0.0), vec2f(0.97, 0.0), vec2f(0.014, 0.004) * thick, x, y);
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let u0: f32 = 0.16 + 0.19 * f32(i);
    c = max(c, lineCover(p, vec2f(u0, 0.0), vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_trees(vec2f(f32(i), 2.0)))), vec2f(0.008, 0.0025) * thick, x, y));
  }
  // (None in full leaf: they stood round the crown as hairs.)
  return c * (1.0 - smoothstep(0.35, 0.95, tr.u_shares[v_h].x));
}

// A tuft's leaves (fronds.ts, its numbers frondNumbers in u_leafA: which, how many leaflets along it, how broad each in its own room, how far they slant forwards): whether a point is off them.
// uv: along the frond and from its rib out; a fan's, round it and out; a sword is whole.
fn offPlume(uv: vec2f) -> bool {
  if (tr.u_leafA.x > 3.5 || uv.y < 0.03) {
    return false;
  }
  let px: vec2f = fwidth(uv);
  // (From further each leaflet stands for two, then four: never a shimmer, nor one flat blade.)
  let lod: f32 = clamp(ceil(log2(max((px.x + px.y * tr.u_leafA.w / max(tr.u_leafA.y, 1.0)) * tr.u_leafA.y * 2.6, 1e-3))), 0.0, 2.0);
  let n: f32 = tr.u_leafA.y * exp2(-lod);
  let v: f32 = uv.y;
  if (tr.u_leafA.x > 2.5) {
    return v > 0.5 && abs(fract(uv.x * n) - 0.5) * 2.0 > 1.02 - 1.0 * pow((v - 0.5) / 0.5, 1.4);
  }
  let at: f32 = abs(fract(uv.x * n - v * tr.u_leafA.w * exp2(-lod)) - 0.5) * 2.0;
  if (tr.u_leafA.x > 1.5) {
    // (Lace: each leaflet a small frond, cut_trees again along its own length.)
    let broad: f32 = tr.u_leafA.z * pow(max(0.0, 1.0 - v), 0.45);
    return at > broad || (at > 0.2 && lod < 1.5 && abs(fract(v * 13.0 - at * 0.5) - 0.5) * 2.0 > 0.7);
  }
  return at > tr.u_leafA.z * min(1.0, 4.0 * v + 0.4) * pow(max(0.0, 1.0 - v * v * v), 0.8);
}

// Needles: whether a point is among those of a shoot: s along it (0 to 1), d off it, both as the card's length is 1; long_ the shoot's length, w how far they stand out.
// fine: how far past telling needles apart the eye is (0 to 1), dens: how many to the card's length, by how near it is: from further each stands for two, then four.
fn amongNeedles(s: f32, d: f32, long_: f32, w: f32, fine: f32, dens: f32) -> bool {
  if (s < 0.0 || s > 1.02) {
    return false;
  }
  // (Rounded off at its end, where the last point forwards; thinner at its foot.)
  var env: f32 = w * sqrt(max(0.0, 1.0 - pow(max(0.0, (s - 0.72) / 0.3), 2.0))) * smoothstep(-0.06, 0.16, s);
  if (tr.u_leafC.w > 2.5 && tr.u_leafC.w < 3.5) {
    env *= 0.35 + 0.9 * abs(sin(3.1416 * s * long_ * 22.0));
  }
  if (d > env) {
    return false;
  }
  // (Each needle its own, pointing forwards, near by; from further the comb closes into one soft edge.)
  let comb: f32 = abs(fract((s * long_ - 0.75 * d) * dens) - 0.5) * 2.0;
  let gap: f32 = 0.75 * (d / max(env, 1e-4)) * (1.25 - 0.6 * tr.u_leafB.y);
  return d < 0.16 * w || comb > gap * (1.0 - fine) || (fine > 0.5 && d < env * 0.86);
}

fn needlesOf(uv: vec2f, q: ptr<function, vec2f>) -> i32 {
  let p: vec2f = vec2f(uv.x, abs(uv.y) * tr.u_leafA.w);
  let px: vec2f = fwidth(uv);
  let side: f32 = select(1.0, 0.0, uv.y < 0.0);
  let w: f32 = tr.u_leafA.z;
  let fit: f32 = max(px.x, px.y * tr.u_leafA.w) * tr.u_leafB.z * select(1.0, 1.5, tr.u_leafC.w > 1.5 && tr.u_leafC.w < 2.5);
  let lod: f32 = clamp(ceil(log2(max(fit * 3.0, 1e-3))), 0.0, 2.0);
  let dens: f32 = tr.u_leafB.z * exp2(-lod);
  let fine: f32 = smoothstep(0.3, 0.6, fit * exp2(-lod));
  *q = vec2f(p.x, p.y / w);
  if (tr.u_leafC.w > 1.5 && tr.u_leafC.w < 2.5) {
    // (Brushes at the ends of its twig and of two side shoots: needles bursting forwards from the last of each, every one its own length; from afar their thick of it alone.)
    for (var k: i32 = -1; k < 2 + fr.u_zero; k++) {
      let i: f32 = f32(k);
      var t1_: f32;
      if (k < 0) {
        t1_ = 0.0;
      } else {
        t1_ = tr.u_leafB.x * (0.8 + 0.5 * h_trees(vec2f(i, side + 2.0)));
      }
      let a: f32 = t1_;
      var t2_: f32;
      if (k < 0) {
        t2_ = 1.0;
      } else {
        t2_ = 0.46 + 0.2 * h_trees(vec2f(i, side + 5.0));
      }
      let l: f32 = t2_;
      let way: vec2f = vec2f(cos(a), sin(a));
      let o: vec2f = p - vec2f(select(0.1 + 0.2 * i + 0.12 * side, 0.0, k < 0), 0.0);
      let x: f32 = dot(o, way);
      let e: f32 = abs(dot(o, vec2f(-way.y, way.x)));
      let end: f32 = l - w * 0.92;
      let start: f32 = end - min(0.42 * l, 1.9 * w);
      if (x > 0.0 && x < end && e < 0.0065 * (1.4 - x / l)) {
        *q = vec2f(0.0);
        return 20;
      }
      let foot: f32 = x - 0.8 * e;
      var n: f32 = foot * dens * 1.5;
      var r: f32 = e * 1.28;
      // (Past its end they fan round it.)
      if (foot > end) {
        let turn: f32 = atan2(e, x - end);
        r = length(vec2f(x - end, e));
        n = (end + turn * 0.16) * dens * 1.5 + 40.0;
      }
      if (foot < start || r > w * (0.72 + 0.4 * h_trees(vec2f(floor(n), side + i * 7.0)))) {
        continue;
      }
      if (abs(fract(n) - 0.5) * 2.0 > (0.18 + 0.62 * r / w) * (1.1 - 0.35 * tr.u_leafB.y) * (1.0 - fine) && (fine < 0.5 || r < 0.8 * w)) {
        *q = vec2f(clamp(r / w, 0.0, 1.0), 0.6);
        return select(k * 2 + i32(side), 18, k < 0);
      }
    }
    return -1;
  }
  if (amongNeedles(p.x, p.y, 1.0, w, fine, dens)) {
    return select(18, 20, p.y < 0.006);
  }
  let gap: f32 = 0.82 / tr.u_leafA.x;
  let last: f32 = floor((p.x - 0.08 - 0.5 * gap * side) / gap);
  for (var d: i32 = 0; d < 5 + fr.u_zero; d++) {
    let j: f32 = last - f32(d);
    if (j < 0.0) {
      break;
    }
    if (j >= tr.u_leafA.x) {
      continue;
    }
    let i: f32 = j * 2.0 + side;
    let foot: f32 = 0.08 + gap * (j + 0.5 * side + 0.5 * (h_trees(vec2f(i, 6.7)) - 0.5));
    let a: f32 = tr.u_leafB.x * (0.8 + 0.4 * h_trees(vec2f(i, 4.1)));
    // (Long and short as they come, not a fern's even taper; a cypress's fans even.)
    var t3_: f32;
    if (tr.u_leafC.w > 3.5) {
      t3_ = (0.82 + 0.36 * h_trees(vec2f(i, 9.3))) * (1.0 - 0.78 * foot);
    } else {
      t3_ = (0.55 + 0.85 * h_trees(vec2f(i, 9.3))) * (1.0 - 0.5 * foot);
    }
    let l: f32 = tr.u_leafA.y * t3_;
    let way: vec2f = vec2f(cos(a), sin(a));
    let o: vec2f = p - vec2f(foot, 0.0);
    let s: f32 = dot(o, way) / l;
    let e: f32 = abs(dot(o, vec2f(-way.y, way.x)));
    if (amongNeedles(s, e, l, w * (0.95 - 0.25 * foot), fine, dens)) {
      *q = vec2f(s, e / w);
      return i32(i);
    }
    // (Cords fork again: two or three small ones along each.)
    if (tr.u_leafC.w > 3.5) {
      for (var b: i32 = 0; b < 3; b++) {
        let f: f32 = 0.28 + 0.2 * f32(b);
        let s2: f32 = select(-1.0, 1.0, b % 2 == 0);
        let w2: vec2f = vec2f(cos(a + 0.6 * s2), sin(a + 0.6 * s2));
        let o2: vec2f = o - way * f * l;
        if (amongNeedles(dot(o2, w2) / (0.42 * l), abs(dot(o2, vec2f(-w2.y, w2.x))), 0.42 * l, 0.85 * w, 1.0, dens)) {
          *q = vec2f(s, 0.5);
          return i32(i);
        }
      }
    }
  }
  return -1;
}

// Which leaf of the card a point is in (20: its twig), or -1; q: where on it, along and across.
fn sprayOf(uv: vec2f, q: ptr<function, vec2f>) -> i32 {
  if (tr.u_leafC.w > 0.5) {
    return needlesOf(uv, q);
  }
  let p: vec2f = vec2f(uv.x, abs(uv.y) * tr.u_leafA.w);
  let each: f32 = tr.u_leafA.y;
  let side: f32 = select(1.0, 0.0, uv.y < 0.0);
  *q = vec2f(0.0);
  // (The one at its end; then, of the pairs, only those on this side whose feet are near: a leaf stays on its own side of its twig.)
  *q = vec2f((p.x - 1.0 + each) / each, p.y / each);
  if (inBlade((*q).x, (*q).y)) {
    return 18;
  }
  let gap: f32 = (0.9 - each) / tr.u_leafA.x;
  let last: f32 = floor((p.x - 0.1 - 0.4 * gap * side) / gap);
  for (var d: i32 = 0; d < 4 + fr.u_zero; d++) {
    let j: f32 = last - f32(d);
    if (j < 0.0) {
      break;
    }
    if (j >= tr.u_leafA.x) {
      continue;
    }
    let i: f32 = j * 2.0 + side;
    let h1: f32 = h_trees(vec2f(i, 4.1));
    let h2: f32 = h_trees(vec2f(i, 9.3));
    let a: f32 = 0.94 + 0.24 * (h1 - 0.5);
    let reach: f32 = each * (0.84 + 0.3 * h2) * select(1.0, 0.85, j < 0.5);
    let way: vec2f = vec2f(cos(a), sin(a));
    let o: vec2f = p - vec2f(0.1 + gap * (j + 0.4 * side), 0.0);
    let along: f32 = dot(o, way) / reach;
    let across: f32 = abs(dot(o, vec2f(-way.y, way.x))) / reach;
    if (inBlade(along, across)) {
      *q = vec2f(along, across);
      return i32(i);
    }
  }
  if (p.y < 0.0075 * (1.3 - p.x) && p.x < 1.0 - 0.8 * each) {
    return 20;
  }
  return -1;
}

// Wood torn open (breaks.ts): pale, streaked along its grain, darker in its depth.
fn tornWood(at: vec3f, runs: vec3f) -> vec3f {
  let A: vec3f = normalize(runs);
  let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
  let s2: vec3f = cross(A, s1);
  let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
  return mix(tr.u_bark, vec3f(0.5, 0.42, 0.32), 0.6) * (0.66 + 0.34 * vn3(q * vec3f(38.0, 38.0, 2.5)) + 0.16 * vn3(q * vec3f(9.0, 9.0, 1.2)));
}

fn grownBark(at: vec3f, runs: vec3f, sun: vec3f, n: ptr<function, vec3f>) -> vec3f {
  let A: vec3f = normalize(runs);
  let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
  let s2: vec3f = cross(A, s1);
  let n0: vec3f = (*n);
  let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
  var col: vec3f = tr.u_bark * (0.84 + 0.3 * fbm3(at * 1.5)) * (0.96 + 0.08 * vn3(at * 17.0));
  // (Finer than a pixel, its detail goes: it would only tremble.)
  let step_: f32 = length(fwidth(at));
  let near: f32 = smoothstep(0.9, 0.3, step_ / tr.u_barkA.y);
  // (Where the way its wood runs turns fast, at a root's or a fork's shoulder, its ridges would swirl round it: there they run straight up, whatever the wood does. Faded there, as they were at first,
  // an old trunk's shoulders were blots.)
  let turns: f32 = smoothstep(1.15, 1.9, length(fwidth(q)) / max(step_, 1e-6));
  var H: f32 = 1.0;
  var shed: f32 = 0.0;
  // (Rings where leaves have stood, all the way up: a palm's.)
  if (tr.u_barkC.z > 0.0) {
    let ring: f32 = abs(fract(q.z / tr.u_barkC.z + 0.22 * vn3(at * 2.2)) - 0.5) * 2.0;
    let line: f32 = smoothstep(0.72, 0.97, ring) * tr.u_barkC.w * smoothstep(0.9, 0.25, step_ / (0.4 * tr.u_barkC.z));
    col *= 1.0 - 0.5 * line;
    H -= 0.6 * line;
  }
  if (tr.u_barkA.w > 0.01) {
    let p: f32 = fbm3(at * vec3f(3.1, 2.2, 3.1) + 4.0);
    let t: f32 = mix(0.74, 0.3, tr.u_barkA.w);
    shed = smoothstep(t, t + 0.025, p);
    col = mix(col, tr.u_barkB.xyz * (0.9 + 0.18 * vn3(at * 6.0)), shed);
    col *= 1.0 - 0.3 * near * smoothstep(0.03, 0.0, abs(p - t - 0.012));
    H -= 0.5 * shed;
  }
  if (tr.u_barkA.x > 0.01) {
    var qq: vec3f = q / vec3f(tr.u_barkA.yy, tr.u_barkA.y * tr.u_barkA.z);
    let t1_: vec2f = 0.3 * vec2f(vn3(q * vec3f(2.0, 2.0, 0.4)), vn3(q * vec3f(2.0, 2.0, 0.4) + 5.0));
    qq.x += t1_.x;
    qq.y += t1_.y;
    var cell: vec2f = vor3(qq);
    var ridge: f32 = smoothstep(0.0, 0.1 + 0.16 * tr.u_barkA.x, cell.x);
    if (turns > 0.01) {
      let up: vec2f = vor3(at.xzy / vec3f(tr.u_barkA.yy, tr.u_barkA.y * min(tr.u_barkA.z, 3.0)) + 7.3);
      ridge = mix(ridge, smoothstep(0.0, 0.1 + 0.16 * tr.u_barkA.x, up.x), turns);
      cell.y = mix(cell.y, up.y, turns);
    }
    let deep: f32 = tr.u_barkA.x * (1.0 - 0.8 * shed);
    ridge = mix(0.8, ridge, near);
    col = mix(mix(col, tr.u_barkB.xyz * 0.9, 0.85 * deep), col * (0.95 + 0.1 * cell.y * near), ridge);
    H += deep * (ridge - 1.0);
  }
  if (tr.u_barkB.w > 0.01) {
    col = mix(col, tr.u_barkB.xyz * 0.6, 0.8 * near * (1.0 - turns) * smoothstep(1.0 - 0.3 * tr.u_barkB.w, 1.06 - 0.3 * tr.u_barkB.w, vn3(q * vec3f(9.0, 9.0, 34.0))));
  }
  let dpx: vec3f = dpdx(at);
  let dpy: vec3f = dpdy(at);
  let r1: vec3f = cross(dpy, (*n));
  let r2: vec3f = cross((*n), dpx);
  let det: f32 = dot(dpx, r1);
  *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * 0.05 * tr.u_barkA.y * near);
  col = mix(col, vec3f(0.5, 0.53, 0.44), 0.55 * smoothstep(0.82 - 0.3 * tr.u_barkC.y, 0.88 - 0.3 * tr.u_barkC.y, fbm3(at * 5.0 + 11.0)));
  let shade: f32 = smoothstep(0.25, -0.4, dot(n0, sun));
  let low: f32 = smoothstep(0.6 + 3.0 * tr.u_barkC.x, 0.05, at.y);
  return mix(col, vec3f(0.28, 0.38, 0.15) * (0.8 + 0.4 * vn3(at * 24.0)), 0.75 * tr.u_barkC.x * max(low, 0.5 * shade) * smoothstep(0.4, 0.62, fbm3(at * 3.6)));
}

fn leafy(m: i32) -> bool {
  return m == 55 || m == 58 || m == 12 || m == 15 || m == 17 || m == 13 || m == 18 || m == 19 || m == 21 || m == 22 || m == 24 || m == 25 || m == 26 || m == 27 || m == 34 || m == 38 || m == 39 || head(m) || m == 46 || m == 48 || m == 49 || m == 50 || m == 51 || m == 53;
}

// A flower's head: a cup, a spike, an umbel, a globe (make.ts, flower), a bud of its form.
fn head(m: i32) -> bool {
  return m == 40 || m == 41 || m == 42 || m == 43 || m == 61;
}

// What its year_trees makes of a card, by its own number: 2 a fruit, 1 a flower, 0 as it is, -1 fallen. Bark and twigs stay.
fn yearOf(m: i32, k: f32) -> i32 {
  if (!leafy(m)) {
    return 0;
  }
  // (A bud is a flower or a fruit, else nothing; so is a flower's head. Grass blades, an agave's swords, a mushroom never flower themselves, nor
  // any leaf of a look whose flowers are its buds, u_buds: their flowers are their buds.)
  let bud: bool = m == 34 || head(m);
  // (Beards of moss stay all year_trees, on a bare tree too.)
  if (m == 51) {
    return 0;
  }
  if (!bud && (m == 38 || m == 39 || m == 46 || m == 48 || m == 51 || tr.u_budsOf[v_h].x > 0.5)) {
    return select(-1, 0, k < tr.u_shares[v_h].x);
  }
  if (k < tr.u_fruits[v_h].w) {
    return 2;
  }
  if (k < tr.u_fruits[v_h].w + tr.u_blooms[v_h].w) {
    return 1;
  }
  return select(-1, 0, !bud && k < tr.u_shares[v_h].x);
}

// Round heads of flowers, or of berries, in cells along the card.
fn heads(uv: vec2f, cells: vec2f, r: f32) -> bool {
  let g: vec2f = vec2f(uv.x, uv.y * 0.5 + 0.5) * cells;
  let i: vec2f = floor(g);
  let f: vec2f = fract(g) - 0.5;
  let c: vec2f = (vec2f(h_trees(i + 1.3), h_trees(i + 7.9)) - 0.5) * 0.35;
  return length(f - c) > r * (0.8 + 0.4 * h_trees(i + 3.1));
}

// The distance from a point to a segment, in the card's own measure (its length along u, so many times less across v).
fn toSegment(p: vec2f, a: vec2f, b: vec2f) -> f32 {
  let pa: vec2f = p - a;
  let ba: vec2f = b - a;
  return length(pa - ba * clamp(dot(pa, ba) / dot(ba, ba), 0.0, 1.0));
}

// A card of leaves (the flora's broadleaves): a twig along it with four pairs of leaves and one at its end, each about a third of the card long, a
// little wider than life: smaller than Play in 3D's one leaf a card, bigger than real ones, the card as full (the owner, 2026-12-13: one big leaf
// too big beside a man; real-size ones too small, the crown too thin, and dear). An oak's lobed, a beech's oval, a birch's toothed, an acacia's
// narrow feathers, combed. A point's pair found from where it is: five leaves tested a pixel, whatever the card. Which leaf (9: the twig), or -1.
fn leafWidth(m: i32, x: f32) -> f32 {
  if (x < 0.1) {
    return 0.04;
  }
  if (m == 21) {
    return 0.2 * pow(sin(3.1416 * x), 0.5) * (0.6 + 0.4 * abs(sin(x * 48.0)));
  }
  if (m == 26) {
    return 0.14 * pow(sin(3.1416 * x), 0.6) * (1.0 - 0.2 * x);
  }
  if (m == 15) {
    return 0.36 * pow(sin(3.1416 * x), 0.7) * (0.6 + 0.4 * abs(sin(x * 11.0)));
  }
  if (m == 17) {
    return 0.44 * min(x * 2.3, (1.0 - x) * 1.4) * (0.88 + 0.12 * abs(sin(x * 30.0)));
  }
  return 0.34 * pow(sin(3.1416 * x), 0.8) * (1.0 - 0.3 * x);
}

fn inLeaf(m: i32, p: vec2f, base: vec2f, d: vec2f, l: f32) -> bool {
  let q: vec2f = p - base;
  let x: f32 = dot(q, d) / l;
  return x >= 0.0 && x <= 1.0 && abs(dot(q, vec2f(-d.y, d.x))) / l < leafWidth(m, x);
}

fn leafOf(m: i32, uv: vec2f) -> i32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.42);
  if (abs(p.y) < 0.012 * (1.3 - uv.x) && uv.x > 0.02 && uv.x < 0.8) {
    return 9;
  }
  let oak: bool = m == 15;
  // (The pairs' feet along the twig at 0.06, 0.22, 0.38, 0.54; a leaf reaches some 0.22 further along: this pair and the one before.)
  let last: f32 = clamp(floor((uv.x - 0.06) / 0.16), 0.0, 3.0);
  for (var dj: i32 = 0; dj < 2; dj++) {
    let j: f32 = last - f32(dj);
    if (j < 0.0) {
      break;
    }
    for (var s: i32 = 0; s < 2; s++) {
      let i: i32 = i32(j) * 2 + s;
      let h1: f32 = h_trees(vec2f(f32(i), 4.1));
      let h2: f32 = h_trees(vec2f(f32(i), 9.3));
      let d: vec2f = normalize(vec2f(0.62 + 0.3 * (h1 - 0.5), select(-1.0, 1.0, s == 0) * (0.72 + 0.2 * (h2 - 0.5))));
      let l: f32 = 0.36 * (0.88 + 0.24 * h2) * select(1.0 - 0.15 * j / 3.0, 0.9 + 0.2 * j / 3.0, oak);
      if (inLeaf(m, p, vec2f(0.06 + 0.16 * j + 0.05 * f32(s), 0.0), d, l)) {
        return i;
      }
    }
  }
  return select(-1, 8, inLeaf(m, p, vec2f(0.62, 0.0), vec2f(1.0, 0.0), 0.38));
}

fn smallLeaves(m: i32) -> bool {
  return m == 15 || m == 12 || m == 17 || m == 21 || m == 26;
}

// The jungle's big leaves, one a card (the flora's): a feather palm's frond, its leaflets combed forwards from a bare stalk; a fan palm's fan, pleated,
// cut_trees into points to half way; a tree fern's frond, cut_trees three times over into lace; cecropia's hand of deep lobes. Whether a point is off it.
fn offBigLeaf(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 22) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.5);
    return u < 0.08 || v > w || fract(u * 34.0 - v * 2.2) > 0.5;
  }
  if (m == 25) {
    if (v < 0.035) {
      return false;
    }
    let w: f32 = 0.9 * pow(sin(3.1416 * clamp((u - 0.05) / 0.95, 0.0, 1.0)), 0.7) * (1.0 - 0.3 * u);
    return u < 0.05 || v > w || fract(u * 26.0 - v * 0.8) > 0.46 || fract(v * 17.0 + u * 9.0) > 0.68;
  }
  let p: vec2f = vec2f(u, uv.y * 0.8);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x);
  if (m == 24) {
    return r > 0.95 || abs(a) > 1.4 || (r > 0.5 && fract(a * 5.2 + 0.5) < 0.12);
  }
  // (Cecropia's hand round the card's middle, its stalk under it: nine lobes cut_trees nearly to the centre.)
  let c: vec2f = vec2f((u - 0.5) * 2.0, uv.y);
  let rc: f32 = length(c);
  let ac: f32 = atan2(c.y, c.x);
  if (m == 27) {
    return rc > 0.95 * (0.3 + 0.7 * pow(abs(cos(ac * 4.5)), 0.5));
  }
  if (m == 49) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.03) / 0.97, 0.0, 1.0)), 0.35);
    let tear: f32 = floor(u * 11.0);
    return v > w || (v > 0.2 + 0.5 * h_trees(vec2f(tear, 5.0)) && abs(fract(u * 11.0) - 0.5) < 0.04);
  }
  if (m == 50) {
    return v > 0.95 * pow(sin(3.1416 * (0.1 + 0.9 * u)), 0.65) * (1.0 - 0.3 * u) || (u < 0.16 && v < 0.3 * (1.0 - u / 0.16));
  }
  return false;
}

fn bigLeaf(m: i32) -> bool {
  return m == 22 || m == 24 || m == 25 || m == 27 || m == 49 || m == 50;
}

// A banana's paddle, rounded at both ends, torn from its edge towards its midrib in strips; an elephant ear's heart, its two lobes either side of
// the stalk; a beard of moss, strands hanging, ragged at their ends; cast-up weed, forked straps with bladders.
fn offStrips(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 51) {
    return fract(uv.y * 4.0 + 0.3 * sin(u * 9.0)) > 0.55 || u > 0.55 + 0.45 * h_trees(vec2f(floor(uv.y * 4.0 + 0.3 * sin(u * 9.0)), 2.0));
  }
  let x: f32 = clamp(u * 5.0, 0.0, 5.0);
  let cell: f32 = floor(x);
  let strap: f32 = abs(uv.y - (h_trees(vec2f(cell, 1.0)) - 0.5) * 1.2) * 4.0;
  return (strap > 0.5 && length(vec2f(fract(x) - 0.5, strap - 0.9)) > 0.3) || u > 0.98;
}

// A flower's head, in flower (is 1) or gone to seed (is 2): a cup of five petals; an umbel, a plate of small flowers; a globe, ragged; a spike, florets
// narrowing up its card (u: 0 at its foot). Their seed heads smaller: a round pod, brown dots, white fluff, thin pods.
fn offHead(m: i32, uv: vec2f, is: i32) -> bool {
  let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x);
  if (m == 40) {
    return select(r > 0.35, r > 0.95 * (0.68 + 0.32 * abs(cos(a * 2.5))), is == 1);
  }
  if (m == 42) {
    let g: vec2f = fract(p * 5.0) - 0.5;
    return r > 0.95 || length(g) > select(0.26, 0.44, is == 1);
  }
  if (m == 43) {
    return r > select(0.85 * (0.78 + 0.22 * sin(a * 30.0)), 0.9 * (0.84 + 0.16 * sin(a * 18.0)), is == 1);
  }
  let w: f32 = select(0.35 * (1.0 - uv.x), 0.95 * pow(1.0 - uv.x, 0.45) * (0.6 + 0.4 * abs(sin(uv.x * 26.0))), is == 1);
  return abs(uv.y) > w || uv.x < 0.02;
}

// An agave's or aloe's sword: thick, tapering to a dark point, toothed along its edges. Grass: three blades a card, tapering, spreading a little.
fn offBlade(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 38) {
    return v > 0.95 * pow(1.0 - u, 0.7) * (0.93 + 0.07 * abs(sin(u * 70.0))) || u > 0.99;
  }
  let c: f32 = select(sign(uv.y) * 0.62, 0.0, abs(uv.y) < 0.33) * (0.45 + 0.55 * u);
  return abs(uv.y - c) > 0.3 * (1.0 - 0.9 * u) || u > 0.985;
}

fn cutFlora(m: i32, uv: vec2f, is: i32) -> bool {
  if (is < 0) {
    return true;
  }
  if (m >= 64) {
    return climbCut_(m, uv, v_k_trees, tr.u_shares[v_h].x);
  }
  if (head(m)) {
    return offHead(m, uv, is);
  }
  // (A bud card's flowers or fruit fewer and bigger: three along it, a cactus's flower, an agave's plate, a grass head's tuft.)
  if (m == 34 && is > 0) {
    return heads(uv, vec2f(3.0, 1.0), select(0.32, 0.44, is == 1));
  }
  if (is == 1) {
    return uv.x < 0.05 || heads(uv, vec2f(5.0, 2.0), 0.4);
  }
  if (is == 2) {
    return uv.x < 0.12 || heads(uv, vec2f(7.0, 2.5), 0.22);
  }
  if (m == 55) {
    var q: vec2f;
    return sprayOf(uv, &q) < 0;
  }
  if (m == 58) {
    return offPlume(uv);
  }
  if (smallLeaves(m)) {
    return leafOf(m, uv) < 0;
  }
  if (m == 51 || m == 52) {
    return offStrips(m, uv);
  }
  // (A lily's pad: round, a notch cut_trees into it from its edge to its middle.)
  if (m == 53) {
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return length(p) > 0.96 || (p.x > 0.0 && abs(p.y) < 0.12 * p.x + 0.01);
  }
  if (bigLeaf(m)) {
    return offBigLeaf(m, uv);
  }
  if (m == 38 || m == 39) {
    return offBlade(m, uv);
  }
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  // Pine needles: a brush, long needles fanning forward from the twig, densest at its end.
  // (Three brushes along a twig, to one side and the other: each a pine's shoot, its needles a few centimetres, not one brush the card's size.)
  if (m == 18) {
    if (abs(uv.y) < 0.035 * (1.0 - 0.5 * u) && u < 0.95) {
      return false;
    }
    let tile: f32 = floor(u * 3.0);
    let uu: f32 = fract(u * 3.0);
    let side: f32 = select(-1.0, 1.0, (tile - 2.0 * floor(tile / 2.0)) < 0.5);
    let vv: f32 = abs((uv.y - side * 0.38) * 1.9);
    let w: f32 = 0.96 * smoothstep(0.0, 0.42, uu) * (1.0 - 0.28 * uu);
    let s: f32 = fract(uu * 6.5 - vv * 1.3);
    return vv > w || (vv > 0.06 && s > 0.42) || uu > 0.985;
  }
  // Larch: soft tufts of needles in a row along a thin twig.
  // (Twelve small tufts on short spurs either side of a thin twig: a larch's, a few centimetres across, not five the card's width.)
  if (m == 19) {
    if (v < 0.03 && u < 0.97) {
      return false;
    }
    let n: f32 = 10.0;
    var i: f32 = floor(u * n);
    let c: f32 = (i + 0.5) / n;
    let side: f32 = select(-1.0, 1.0, (i - 2.0 * floor(i / 2.0)) < 0.5);
    let p: vec2f = vec2f((u - c) * n * 0.8, (uv.y - side * 0.24) * 1.05);
    return length(p) > 0.5 + 0.12 * sin(atan2(p.y, p.x) * 13.0);
  }
  // A bare twig: its stem, and four side twigs forking off it, fine, never thinner than half a pixel: far off, a haze. (Their shadow as fine as they
  // are: laid flat on the ground, a card's pixels are no measure.)
  if (m == 20) {
    let p: vec2f = vec2f(u, uv.y * 0.34);
    let aa: f32 = select(0.45 * fwidth(p.y), 0.0, 0 == 1);
    // (Thinner while its leaves are on, far off too: under them, twigs are hardly seen; bare, they are a haze.)
    let bare: f32 = 1.0 - 0.6 * tr.u_shares[v_h].x;
    if (abs(p.y) < max(mix(0.014, 0.004, u), aa) * bare && u < 0.97) {
      return false;
    }
    for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
      let u0: f32 = 0.16 + 0.19 * f32(i);
      let a: vec2f = vec2f(u0, 0.0);
      let b: vec2f = vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_trees(vec2f(f32(i), 2.0))));
      if (toSegment(p, a, b) < max(mix(0.008, 0.0025, (u - u0) / 0.32), aa) * bare) {
        return false;
      }
    }
    return true;
  }
  return cut_trees(m, uv);
}

// A leaf's colour at this moment of its year_trees: a flower's, a fruit's, or its own times the season's tone.
fn year_trees(col: vec3f, uv: vec2f, k: f32, is: i32) -> vec3f {
  if (is == 1) {
    return tr.u_blooms[v_h].xyz * (0.86 + 0.2 * uv.x);
  }
  if (is == 2) {
    return tr.u_fruits[v_h].xyz * (0.82 + 0.36 * h_trees(floor(uv * vec2f(7.0, 2.5))));
  }
  return col * mix(tr.u_toneAs[v_h], tr.u_toneBs[v_h], k);
}

// As painted_trees(), with the flora's barks (small scales; a pine's grey plates below, thin orange flakes above), twigs and needles, and the year_trees.
fn paintedFlora(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {
  *foliage = 0.0;
  if (mat == 59) {
    return culmPaint(uv, at, colour, tr.u_bark, tr.u_barkA, tr.u_barkB, tr.u_barkC, n);
  }
  if (mat == 56 && tr.u_barkC.w < 0.0) {
    return culmTwig(at, tr.u_bark);
  }
  if (mat == 30 || mat == 31) {
    let n0: vec3f = (*n);
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    var q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    let upper: f32 = select(0.0, smoothstep(0.3, 0.55, at.y / max(1.0, tr.u_crown.y + tr.u_crownSize.y)), mat == 31);
    let pl: vec2f = vor3(q * mix(select(vec3f(11.0, 11.0, 6.0), vec3f(5.0, 5.0, 1.7), mat == 31), vec3f(13.0, 13.0, 5.0), upper));
    let H: f32 = smoothstep(0.0, select(0.18, 0.12, mat == 31), pl.x);
    let dpx: vec3f = dpdx(at);
    let dpy: vec3f = dpdy(at);
    let r1: vec3f = cross(dpy, (*n));
    let r2: vec3f = cross((*n), dpx);
    let det: f32 = dot(dpx, r1);
    *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * mix(select(0.0012, 0.003, mat == 31), 0.0005, upper));
    let grey: vec3f = select(tr.u_bark, vec3f(0.37, 0.32, 0.28), mat == 31);
    var col: vec3f = mix(grey * 0.72, grey * (0.96 + 0.14 * pl.y), H);
    col = mix(col, tr.u_bark * (0.9 + 0.2 * pl.y) * (0.9 + 0.15 * vn3(q * vec3f(22.0, 22.0, 5.0))), upper);
    let moss: f32 = smoothstep(1.3, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
    return mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.55);
  }
  if (mat == 20) {
    return colour * (0.82 + 0.3 * uv.x);
  }
  // A palm's or bamboo's ringed trunk (v, metres along it): a darker ring every 22 cm. A mossy bark: moss over most of it, all round.
  if (mat == 32) {
    let d: f32 = abs(fract(uv.y / 0.22) - 0.5);
    return tr.u_bark * (0.92 + 0.14 * fbm_trees(vec2f(uv.x * 3.0, uv.y * 0.6))) * (1.0 - 0.35 * smoothstep(0.43, 0.5, d));
  }
  if (mat == 33) {
    var q: vec3f = at * 4.0;
    let f: f32 = fbm3(q);
    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3(q * 3.0)), smoothstep(0.3, 0.55, f) * 0.8 + 0.12);
  }
  // A cactus's skin: ribs (u: a crest at each whole number), pale stars of spines along their crests every few centimetres; a pad's, dotted
  // all over with them (uv: metres on the pad). Red earth: crumbly, streaked by the rain running down, damp at its foot.
  if (mat == 35 || mat == 36) {
    var skin: vec3f = tr.u_bark * (0.88 + 0.2 * fbm_trees(uv * vec2f(3.0, 1.2)));
    var spine: f32;
    if (mat == 35) {
      let crest: f32 = 1.0 - smoothstep(0.03, 0.12, abs(fract(uv.x + 0.5) - 0.5));
      spine = crest * smoothstep(0.22, 0.08, abs(fract(uv.y / 0.04) - 0.5));
      skin *= 0.86 + 0.14 * crest;
    } else {
      let g: vec2f = fract(uv / 0.035) - 0.5;
      spine = smoothstep(0.16, 0.06, length(g));
    }
    return mix(skin, vec3f(0.86, 0.82, 0.66), spine * 0.6);
  }
  if (mat == 37) {
    let streak: f32 = fbm_trees(vec2f(atan2(at.z, at.x) * 4.0, at.y * 0.4));
    return tr.u_bark * (0.78 + 0.3 * fbm3(at * 3.0)) * (0.9 + 0.18 * streak) * (0.82 + 0.18 * smoothstep(0.0, 0.5, at.y));
  }
  // A flower's head as the year_trees says, a cup's heart yellow. A cushion: tiny rosettes, pink stars over it while the year_trees has flowers. Pale lichen:
  // a grey-white sponge. A mushroom: its cap's colour, white spots on a red one, its gills darker. A fallen trunk's bark, moss on what faces the sky.
  if (head(mat)) {
    *foliage = 1.0;
    var c: vec3f = year_trees(colour, uv, k, is);
    return select(c, mix(c, vec3f(0.95, 0.78, 0.2), smoothstep(0.3, 0.14, length(vec2f((uv.x - 0.5) * 2.0, uv.y)))), mat == 40 && is == 1);
  }
  if (mat == 44) {
    var c: vec3f = tr.u_bark * (0.78 + 0.32 * vn3(at * 70.0)) * (0.9 + 0.15 * fbm3(at * 12.0));
    var t1_: vec3f;
    if (tr.u_blooms[v_h].w > 0.0) {
      t1_ = mix(c, tr.u_blooms[v_h].xyz, smoothstep(0.6, 0.68, vn3(at * 55.0 + 3.1)) * min(1.0, tr.u_blooms[v_h].w * 2.0));
    } else {
      t1_ = c;
    }
    return t1_;
  }
  if (mat == 45) {
    return tr.u_bark * (0.72 + 0.36 * fbm3(at * 30.0)) * (0.85 + 0.2 * vn3(at * 95.0));
  }
  // (A glasswort's beads, fleshy, the season's colour: green, then red to purple.)
  if (mat == 48) {
    return year_trees(colour * (0.9 + 0.15 * vn3(at * 40.0)), uv, k, is);
  }
  if (mat == 46) {
    var c: vec3f = colour * (0.9 + 0.15 * fbm_trees(uv * vec2f(6.0, 30.0)));
    if (colour.x > 0.55 && colour.y < 0.3 && (*n).y > 0.3) {
      c = mix(c, vec3f(0.95, 0.93, 0.88), smoothstep(0.62, 0.68, vn3(at * 80.0)));
    }
    return select(c, c * 0.7, (*n).y < -0.3);
  }
  if (mat == 47) {
    let bark: vec3f = tr.u_bark * (0.8 + 0.3 * fbm3(at * vec3f(6.0, 2.0, 6.0)));
    return mix(bark, vec3f(0.24, 0.36, 0.12) * (0.8 + 0.4 * vn3(at * 9.0)), smoothstep(0.25, 0.75, (*n).y + 0.3 * (fbm3(at * 3.0) - 0.5)));
  }
  // Its buds: as the year_trees says, flowers or fruit. An agave's swords paler down their middle, dark at their points; grass green at its foot, straw
  // at its tips.
  if (mat == 34) {
    *foliage = 1.0;
    return year_trees(colour, uv, k, is);
  }
  if (mat == 38) {
    *foliage = 1.0;
    return year_trees(mix(colour * (0.9 + 0.16 * (1.0 - abs(uv.y))), colour * 0.45, smoothstep(0.88, 0.99, uv.x)), uv, k, is);
  }
  // (A blade redder than green is a dead one: the season does not turn it.)
  if (mat == 39) {
    *foliage = 1.0;
    var c: vec3f = mix(colour, colour * vec3f(1.35, 1.25, 0.75), 0.6 * uv.x * uv.x);
    var t2_: vec3f;
    if (colour.x > colour.y) {
      t2_ = c;
    } else {
      t2_ = year_trees(c, uv, k, is);
    }
    return t2_;
  }
  // Beards of moss grey-green, paler at their ends; cast-up weed dark and wet-shining, its card's own colour.
  if (mat == 51) {
    *foliage = 1.0;
    return year_trees(colour * (0.85 + 0.3 * uv.x), uv, k, is);
  }
  // The mats' own stone, banded like an onion (its bands straight and faint, uneven: never a marbled swirl, the owner's rule); the living mat on
  // what faces the sky, its share the season's (u_leaves): thick and bright in the warm season, grey and cracked in the dry; its colour the
  // corner's times the season's tone.
  if (mat == 54) {
    let band: f32 = 0.5 + 0.3 * sin(at.y * 170.0) + 0.2 * sin(at.y * 61.0 + 1.3);
    let stone: vec3f = tr.u_bark * (0.9 + 0.1 * band) * (0.9 + 0.12 * fbm3(at * 4.0));
    let top: f32 = smoothstep(0.25, 0.75, (*n).y) * smoothstep(1.0 - tr.u_shares[v_h].x, 1.25 - tr.u_shares[v_h].x, 0.55 + 0.45 * fbm3(at * 5.0));
    var t3_: f32;
    if (tr.u_shares[v_h].x < 0.6) {
      t3_ = smoothstep(0.05, 0.0, abs(fract(fbm3(at * 9.0) * 4.0) - 0.5));
    } else {
      t3_ = 0.0;
    }
    let crack: f32 = t3_;
    return mix(stone, colour * mix(tr.u_toneAs[v_h], tr.u_toneBs[v_h], 0.5) * (0.8 + 0.3 * vn3(at * 30.0)), top * (1.0 - 0.7 * crack));
  }
  if (mat == 53) {
    *foliage = 1.0;
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return year_trees(colour * (0.85 + 0.15 * length(p) + 0.08 * sin(atan2(p.y, p.x) * 14.0)), uv, k, is);
  }
  if (mat == 52) {
    return colour * (0.8 + 0.3 * vn3(at * 20.0));
  }
  // A banana's midrib pale; an elephant ear's veins.
  if (mat == 49 || mat == 50) {
    *foliage = 1.0;
    let rib: f32 = select(smoothstep(0.05, 0.0, abs(abs(uv.y) - 0.5 * uv.x) * (1.0 - uv.x)) * 0.5, smoothstep(0.07, 0.03, abs(uv.y)), mat == 49);
    return year_trees(mix(colour * (0.88 + 0.2 * uv.x), colour * 1.45 + 0.08, rib), uv, k, is);
  }
  // The big leaves: paler towards their tips, a fan's pleats in light and shade.
  if (bigLeaf(mat)) {
    *foliage = 1.0;
    let pleat: f32 = select(1.0, 0.9 + 0.2 * abs(sin(atan2(uv.y * 0.8, uv.x) * 26.0)), mat == 24);
    return year_trees(colour * (0.86 + 0.22 * uv.x) * pleat, uv, k, is);
  }
  if (mat >= 64) {
    return climbPaint_(mat, uv, colour, k, year_trees(vec3f(1.0), uv, k, is), foliage);
  }
  if (mat == 18 || mat == 19) {
    *foliage = 1.0;
    return year_trees(colour * (0.88 + 0.22 * uv.x) * (1.0 + 0.08 * smoothstep(0.05, 0.0, abs(uv.y))), uv, k, is);
  }
  // (Its leaves each a little lighter or darker, its twig darker.)
  if (mat == 56) {
    *foliage = 0.0;
    return grownBark(at, colour, sun, n);
  }
  if (mat == 57) {
    *foliage = 0.0;
    return tornWood(at, colour);
  }
  if (mat == 58) {
    *foliage = 1.0;
    // (Each leaflet, each fold of a fan, a little lighter or darker; a sword's edges paler.)
    var n: f32 = select(tr.u_leafA.y, 1.0, tr.u_leafA.x > 3.5);
    let strip: f32 = floor(uv.x * n - uv.y * select(0.0, tr.u_leafA.w, tr.u_leafA.x < 2.5));
    let fold: f32 = select(0.0, 0.16 * (fract(uv.x * n) - 0.5), tr.u_leafA.x > 2.5 && tr.u_leafA.x < 3.5);
    var t4_: f32;
    if (tr.u_leafA.x > 3.5) {
      t4_ = 0.14 * smoothstep(0.55, 1.0, abs(uv.y)) - 0.06;
    } else {
      t4_ = 0.18 * (h_trees(vec2f(strip, 3.3)) - 0.5) + fold;
    }
    let own: f32 = t4_;
    return year_trees(colour * (0.98 + own - 0.1 * uv.x * f32(tr.u_leafA.x > 3.5)), uv, k, is);
  }
  if (mat == 55) {
    *foliage = 1.0;
    var q: vec2f;
    let i: i32 = sprayOf(uv, &q);
    if (i == 20) {
      return colour * 0.55;
    }
    // (Each leaf a little lighter or darker, paler along its midrib and towards its tip.)
    let rib: f32 = select(smoothstep(0.03, 0.0, q.y) * 0.14, 0.0, tr.u_leafC.x > 0.5 || tr.u_leafC.w > 0.5);
    // (Needles: each shoot's end, this year_trees's, paler; its heart dark.)
    if (tr.u_leafC.w > 0.5) {
      return year_trees(colour * (0.74 + 0.16 * h_trees(vec2f(f32(i), 1.7)) + 0.34 * smoothstep(0.55, 1.0, q.x) + 0.14 * q.y), uv, k, is);
    }
    return year_trees(colour * (0.84 + 0.24 * h_trees(vec2f(f32(i), 1.7)) + 0.1 * q.x + rib), uv, k, is);
  }
  if (smallLeaves(mat)) {
    *foliage = 1.0;
    let i: i32 = leafOf(mat, uv);
    var t5_: vec3f;
    if (i == 9) {
      t5_ = colour * 0.62;
    } else {
      t5_ = colour * (0.86 + 0.26 * h_trees(vec2f(f32(i), 1.7)));
    }
    return year_trees(t5_, uv, k, is);
  }
  var col: vec3f = painted_trees(mat, uv, at, colour, sun, n, foliage);
  var t6_: vec3f;
  if ((*foliage) > 0.5) {
    t6_ = year_trees(col, uv, k, is);
  } else {
    t6_ = col;
  }
  return t6_;
}

fn litLight_trees(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = fr.u_ambient * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + fr.u_direct * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * fr.u_direct * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * fr.u_direct * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * fr.u_groundLight * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

fn litBy_trees(col: vec3f, facing: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  return richer(litLight_trees(col, litFacing(facing, foliage), up, foliage, ao, through, open_));
}

fn litTree(col: vec3f, n: vec3f, foliage: f32, ao: f32, way: vec3f, open_: f32) -> vec3f {
  return litBy_trees(col, dot(n, fr.u_sunTo), n.y, foliage, ao, max(dot(way, fr.u_sunTo), 0.0), open_);
}

// (Its light through the air before it, as the land's: what the air leaves of it by colour and adds of its own, before the eye's curve: glsl.ts airAt.)
fn aired(c: vec3f, air: vec4f, shine: vec4f) -> vec3f {
  return asSeen(c * shine.xyz + air.xyz);
}

// Molten rock's light at rel from the eye on what faces n (lavaLight.ts): each a patch of it, its light on what is turned to it, some round what faces away.
fn lavaLit(rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  var e: f32 = 0.0;
  for (var i: i32 = 0; i < 8; i++) {
    if (f32(i) >= gate_.lavaOn_.x) {
      break;
    }
    let v: vec3f = gate_.lavaAt_[i].xyz - rel;
    let d2: f32 = dot(v, v);
    e += gate_.lavaAt_[i].w * clamp((dot(n, v) / sqrt(d2 + 0.01) + 0.35 + wrap) / (1.35 + wrap), 0.0, 1.0) / (d2 + 0.3183 * gate_.lavaAt_[i].w + 1.0) * (1.0 - smoothstep(70.0, 140.0, sqrt(d2)));
  }
  return vec3f(1.0, 0.36, 0.08) * (0.00751913 * gate_.lavaOn_.y * e);
}

fn lampsOn_1_trees(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn lampsOn_2_trees(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_trees(rel, n, wrap, gateLight_2(at, n));
}

fn dithered_2(c: vec3f) -> vec3f {
  let n: vec3f = fract(52.9829189 * fract(gl_FragCoord.x * vec3f(0.06711056, 0.00583715, 0.04113713) + gl_FragCoord.y * vec3f(0.00583715, 0.06711056, 0.07193321)));
  return c + (n - 0.5) / 255.0;
}

var<private> v_k_bake: f32;

fn turnedBy(v: vec3f, a: f32) -> vec3f {
  let c: f32 = cos(a);
  let s: f32 = sin(a);
  return vec3f(c * v.x + s * v.z, v.y, -s * v.x + c * v.z);
}

fn landAt_bake(p: vec2f) -> f32 {
  return bk.u_land.x * (4.4 * (sin(0.052 * p.x + 0.021 * p.y + 0.6) - sin(0.6)) + 2.6 * sin(0.071 * p.y - 0.033 * p.x)) + bk.u_land.y * 27.0 * sin(0.0094 * p.x + 0.0126 * p.y);
}

fn shadowOn(q: vec3f, sun: vec3f) -> vec3f {
  if (all(bk.u_land == vec2f(0.0))) {
    return vec3f(q.x - sun.x / sun.y * q.y, 0.002, q.z - sun.z / sun.y * q.y);
  }
  var p: vec3f = q;
  for (var i: i32 = 0; i < 6; i++) {
    p -= sun * ((p.y - landAt_bake(p.xz)) / sun.y);
  }
  return vec3f(p.x, landAt_bake(p.xz) + 0.04, p.z);
}

var<private> o1: vec4f;

fn paint_bake(col: vec3f, n: vec3f, foliage: f32, ao: f32) -> vec3f {
  let nl: f32 = dot(n, bk.u_sun);
  let d: f32 = select(smoothstep(-0.05, 0.6, nl), smoothstep(-0.25, 0.75, nl), foliage > 0.5);
  let shade: vec3f = col * vec3f(0.34, 0.44, 0.62) * ao;
  var sunny: vec3f = col * vec3f(1.28, 1.2, 0.9);
  if (foliage > 0.5) {
    sunny = mix(sunny, sunny * vec3f(1.12, 1.14, 0.7) + vec3f(0.03, 0.04, 0.0), 0.4);
  }
  var lit: vec3f = mix(shade, sunny * mix(0.75, 1.0, ao), d);
  lit += (1.0 - d) * foliage * 0.1 * col * vec3f(0.9, 1.1, 0.4);
  let lum: f32 = dot(lit, vec3f(0.3, 0.59, 0.11));
  lit = mix(vec3f(lum), lit, 1.1);
  return pow(max(lit, vec3f(0.0)), vec3f(0.9));
}

fn h_bake(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn vn2_bake(p: vec2f) -> f32 {
  let i: vec2f = floor(p);
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h_bake(i), h_bake(i + vec2f(f32(1), f32(0))), f.x), mix(h_bake(i + vec2f(f32(0), f32(1))), h_bake(i + vec2f(f32(1), f32(1))), f.x), f.y);
}

fn fbm_bake(p: vec2f) -> f32 {
  return 0.55 * vn2_bake(p) + 0.3 * vn2_bake(p * 2.03 + 7.1) + 0.15 * vn2_bake(p * 4.1 + 3.3);
}

fn h3_bake(p: vec3f) -> f32 {
  return fract(sin(dot(p, vec3f(127.1, 311.7, 74.7))) * 43758.5453);
}

fn vn3_bake(p: vec3f) -> f32 {
  let i: vec3f = floor(p);
  var f: vec3f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3_bake(i), h3_bake(i + vec3f(f32(1), f32(0), f32(0))), f.x), mix(h3_bake(i + vec3f(f32(0), f32(1), f32(0))), h3_bake(i + vec3f(f32(1), f32(1), f32(0))), f.x), f.y), mix(mix(h3_bake(i + vec3f(f32(0), f32(0), f32(1))), h3_bake(i + vec3f(f32(1), f32(0), f32(1))), f.x), mix(h3_bake(i + vec3f(f32(0), f32(1), f32(1))), h3_bake(i + vec3f(f32(1), f32(1), f32(1))), f.x), f.y), f.z);
}

fn fbm3_bake(p: vec3f) -> f32 {
  return 0.55 * vn3_bake(p) + 0.3 * vn3_bake(p * 2.03 + 7.1) + 0.15 * vn3_bake(p * 4.1 + 3.3);
}

// Cells in 3D: the gap to the nearest edge, and the cell's own number.
fn vor3_bake(p: vec3f) -> vec2f {
  let i: vec3f = floor(p);
  var d1: f32 = 9.0;
  var d2: f32 = 9.0;
  var id: f32 = 0.0;
  for (var z: i32 = -1; z <= 1 + fr.u_zero; z++) {
    for (var y: i32 = -1; y <= 1 + fr.u_zero; y++) {
      for (var x: i32 = -1; x <= 1 + fr.u_zero; x++) {
        let g: vec3f = vec3f(f32(x), f32(y), f32(z));
        let c: vec3f = g + vec3f(h3_bake(i + g), h3_bake(i + g + 19.7), h3_bake(i + g + 41.3)) * 0.85;
        let d: f32 = length(c - fract(p));
        if (d < d1) {
          d2 = d1;
          d1 = d;
          id = h3_bake(i + g + 5.3);
        } else if (d < d2) {
          d2 = d;
        }
      }
    }
  }
  return vec2f(d2 - d1, id);
}

// Each leaf card cut_bake to its leaf: u along it, v across (-1 to 1).
fn cut_bake(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 12) {
    var w: f32 = pow(max(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.0), 0.75) * (1.0 - 0.35 * u);
    w *= 0.86 + 0.14 * abs(sin(u * 21.0));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 15) {
    let x: f32 = clamp((u - 0.08) / 0.92, 0.0, 1.0);
    var w: f32 = pow(max(sin(3.1416 * x), 0.0), 0.6) * (1.0 - 0.25 * x) * (0.62 + 0.38 * pow(abs(sin(x * 3.1416 * 3.5)), 0.6));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 17) {
    let x: f32 = clamp((u - 0.1) / 0.9, 0.0, 1.0);
    var w: f32 = min(x * 2.2, (1.0 - x) * 1.35) * 0.95;
    w *= 0.88 + 0.12 * abs(sin(x * 30.0));
    return select(v > w, v > 0.06, u < 0.1);
  }
  if (m == 13) {
    var w: f32 = (1.0 - pow(u, 1.4)) * 0.95 + 0.05;
    let s: f32 = fract(u * 6.5 - v * 1.1);
    return v > w || (v > 0.22 && s > 0.58) || u > 0.98;
  }
  return false;
}

// A tree's colour before the light, from its material: at its place in the tree's own frame, m; colour the corner's (the wood's: the way it
// runs); sun the way to the sun in the same frame; n its surface's way (the bark's relief bends it); whether it is a leaf.
fn painted_bake(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>) -> vec3f {
  let n0: vec3f = (*n);
  var col: vec3f = colour;
  *foliage = 0.0;
  if (mat == 7) {
    col = tr.u_bark * (0.9 + 0.18 * fbm_bake(uv * vec2f(8.0, 3.0)));
  }
  if (mat == 28 || mat == 29 || mat == 23) {
    // The wood: the way it runs in the colour; the bark painted_bake in 3D along it.
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    col = tr.u_bark;
    if (mat == 28) {
      // Oak, after the owner's photograph, kept quiet: long narrow ridges up the wood, splitting and joining, soft fissures between, now and then
      // a faint crack across a ridge; the tops a little greyer; hardly any relief.
      var qq: vec3f = q * vec3f(15.0, 15.0, 0.9);
      let t1_: vec2f = 0.35 * vec2f(vn3_bake(q * vec3f(2.0, 2.0, 0.4)), vn3_bake(q * vec3f(2.0, 2.0, 0.4) + 5.0));
      qq.x += t1_.x;
      qq.y += t1_.y;
      let pl: vec2f = vor3_bake(qq);
      let id: f32 = pl.y;
      let along: f32 = q.z * (2.0 + 1.2 * fract(id * 13.7)) + id * 9.0;
      let crack: f32 = smoothstep(0.06, 0.0, abs(fract(along) - 0.5) * 2.0 - 0.9) * step(0.8, fract(id * 7.3 + floor(along) * 0.37));
      let rough: f32 = vn3_bake(q * vec3f(30.0, 30.0, 6.0));
      let H: f32 = smoothstep(0.0, 0.16, pl.x) * (1.0 - 0.3 * crack) * (0.95 + 0.05 * rough);
      let dpx: vec3f = dpdx(at);
      let dpy: vec3f = dpdy(at);
      let r1: vec3f = cross(dpy, (*n));
      let r2: vec3f = cross((*n), dpx);
      let det: f32 = dot(dpx, r1);
      *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * 0.0015);
      let deep: vec3f = tr.u_bark * 0.84;
      let top: vec3f = mix(tr.u_bark * 1.04, vec3f(0.42, 0.39, 0.35), 0.06 + 0.08 * vn3_bake(q * vec3f(3.0, 3.0, 0.8)));
      col = mix(deep, top * (0.97 + 0.05 * rough), H) * (0.97 + 0.06 * id);
      let moss: f32 = smoothstep(1.4, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3_bake(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
      col = mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.6);
    }
    if (mat == 29) {
      // Beech: smooth, cool silver-grey; soft round patches a little lighter or darker, laid where they are on the wood, never streaked along it
      // (streaks swirled at the forks: no marbling, the owner's); a few dark eyes where branches were; faint green algae on the shaded side; moss
      // low down.
      col *= 0.82 + 0.3 * fbm3_bake(at * 1.4);
      col = mix(col, col * 1.15 + vec3f(0.02, 0.025, 0.03), smoothstep(0.56, 0.7, fbm3_bake(at * 2.9 + 4.0)) * 0.6);
      col = mix(col, col * vec3f(0.74, 0.74, 0.74), smoothstep(0.6, 0.72, fbm3_bake(at * 2.2 + 9.0)) * 0.55);
      col *= 0.97 + 0.05 * vn3_bake(at * 16.0);
      let e: vec3f = q * vec3f(2.6, 2.6, 0.9);
      let f: vec3f = fract(e) - 0.5;
      let eye: f32 = step(0.84, h3_bake(floor(e))) * smoothstep(1.05, 0.75, length(f / vec3f(0.3, 0.3, 0.06)));
      col = mix(col, col * 0.5, eye * 0.75);
      let green: f32 = smoothstep(0.58, 0.76, fbm3_bake(at * 1.8 + 2.0)) * smoothstep(0.3, -0.4, dot(n0, sun));
      col = mix(col, col * vec3f(0.88, 0.96, 0.86), green * 0.5);
      col = mix(col, vec3f(0.32, 0.44, 0.18), smoothstep(1.2, 0.0, at.y) * smoothstep(0.5, 0.72, fbm3_bake(at * 4.0)) * 0.7);
    }
    if (mat == 23) {
      // Birch: white, its dashes across, dark marks, black at the foot.
      let dash: f32 = step(0.74, vn3_bake(q * vec3f(9.0, 9.0, 32.0)));
      let mark: f32 = smoothstep(0.66, 0.72, fbm3_bake(q * vec3f(4.0, 4.0, 1.3)));
      let foot: f32 = smoothstep(1.8, 0.2, at.y) * smoothstep(0.35, 0.6, fbm3_bake(q * vec3f(6.0, 6.0, 4.0)));
      col = vec3f(0.9, 0.88, 0.82) * (0.94 + 0.08 * vn3_bake(q * vec3f(14.0, 14.0, 3.0)));
      col = mix(col, vec3f(0.12, 0.11, 0.1), max(max(dash * 0.85, mark), foot));
    }
  }
  if (mat == 15 || mat == 17 || mat == 12) {
    let v: f32 = abs(uv.y);
    col *= 1.0 + 0.1 * smoothstep(0.06, 0.0, v) * step(0.08, uv.x);
    col *= 0.94 + 0.12 * uv.x;
    *foliage = 1.0;
  }
  if (mat == 13) {
    let v: f32 = abs(uv.y);
    col *= 0.9 + 0.2 * uv.x;
    col *= 1.0 + 0.08 * smoothstep(0.05, 0.0, v);
    *foliage = 1.0;
  }
  return col;
}

// A bare twig's cover: its stem and four side twigs (as cutFlora_bake's), thinner while its leaves are on.
fn twigCover_bake(uv: vec2f) -> f32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.34);
  let x: vec2f = dpdx(p);
  let y: vec2f = dpdy(p);
  // (Its card's own number: how thick its wood is against its length.)
  let thick: f32 = select(1.0, v_k_bake, v_k_bake > 0.0);
  var c: f32 = lineCover(p, vec2f(0.0), vec2f(0.97, 0.0), vec2f(0.014, 0.004) * thick, x, y);
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let u0: f32 = 0.16 + 0.19 * f32(i);
    c = max(c, lineCover(p, vec2f(u0, 0.0), vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_bake(vec2f(f32(i), 2.0)))), vec2f(0.008, 0.0025) * thick, x, y));
  }
  // (None in full leaf: they stood round the crown as hairs.)
  return c * (1.0 - smoothstep(0.35, 0.95, bk.u_leaves));
}

fn dithered_bake(c: f32) -> f32 {
  return select(clamp(c + 0.25 * (fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715)))) - 0.5), 0.0, 1.0), 1.0, c > 0.99);
}

// A tuft's leaves (fronds.ts, its numbers frondNumbers in u_leafA: which, how many leaflets along it, how broad each in its own room, how far they slant forwards): whether a point is off them.
// uv: along the frond and from its rib out; a fan's, round it and out; a sword is whole.
fn offPlume_bake(uv: vec2f) -> bool {
  if (tr.u_leafA.x > 3.5 || uv.y < 0.03) {
    return false;
  }
  let px: vec2f = fwidth(uv);
  // (From further each leaflet stands for two, then four: never a shimmer, nor one flat blade.)
  let lod: f32 = clamp(ceil(log2(max((px.x + px.y * tr.u_leafA.w / max(tr.u_leafA.y, 1.0)) * tr.u_leafA.y * 2.6, 1e-3))), 0.0, 2.0);
  let n: f32 = tr.u_leafA.y * exp2(-lod);
  let v: f32 = uv.y;
  if (tr.u_leafA.x > 2.5) {
    return v > 0.5 && abs(fract(uv.x * n) - 0.5) * 2.0 > 1.02 - 1.0 * pow((v - 0.5) / 0.5, 1.4);
  }
  let at: f32 = abs(fract(uv.x * n - v * tr.u_leafA.w * exp2(-lod)) - 0.5) * 2.0;
  if (tr.u_leafA.x > 1.5) {
    // (Lace: each leaflet a small frond, cut_bake again along its own length.)
    let broad: f32 = tr.u_leafA.z * pow(max(0.0, 1.0 - v), 0.45);
    return at > broad || (at > 0.2 && lod < 1.5 && abs(fract(v * 13.0 - at * 0.5) - 0.5) * 2.0 > 0.7);
  }
  return at > tr.u_leafA.z * min(1.0, 4.0 * v + 0.4) * pow(max(0.0, 1.0 - v * v * v), 0.8);
}

fn needlesOf_bake(uv: vec2f, q: ptr<function, vec2f>) -> i32 {
  let p: vec2f = vec2f(uv.x, abs(uv.y) * tr.u_leafA.w);
  let px: vec2f = fwidth(uv);
  let side: f32 = select(1.0, 0.0, uv.y < 0.0);
  let w: f32 = tr.u_leafA.z;
  let fit: f32 = max(px.x, px.y * tr.u_leafA.w) * tr.u_leafB.z * select(1.0, 1.5, tr.u_leafC.w > 1.5 && tr.u_leafC.w < 2.5);
  let lod: f32 = clamp(ceil(log2(max(fit * 3.0, 1e-3))), 0.0, 2.0);
  let dens: f32 = tr.u_leafB.z * exp2(-lod);
  let fine: f32 = smoothstep(0.3, 0.6, fit * exp2(-lod));
  *q = vec2f(p.x, p.y / w);
  if (tr.u_leafC.w > 1.5 && tr.u_leafC.w < 2.5) {
    // (Brushes at the ends of its twig and of two side shoots: needles bursting forwards from the last of each, every one its own length; from afar their thick of it alone.)
    for (var k: i32 = -1; k < 2 + fr.u_zero; k++) {
      let i: f32 = f32(k);
      var t1_: f32;
      if (k < 0) {
        t1_ = 0.0;
      } else {
        t1_ = tr.u_leafB.x * (0.8 + 0.5 * h_bake(vec2f(i, side + 2.0)));
      }
      let a: f32 = t1_;
      var t2_: f32;
      if (k < 0) {
        t2_ = 1.0;
      } else {
        t2_ = 0.46 + 0.2 * h_bake(vec2f(i, side + 5.0));
      }
      let l: f32 = t2_;
      let way: vec2f = vec2f(cos(a), sin(a));
      let o: vec2f = p - vec2f(select(0.1 + 0.2 * i + 0.12 * side, 0.0, k < 0), 0.0);
      let x: f32 = dot(o, way);
      let e: f32 = abs(dot(o, vec2f(-way.y, way.x)));
      let end: f32 = l - w * 0.92;
      let start: f32 = end - min(0.42 * l, 1.9 * w);
      if (x > 0.0 && x < end && e < 0.0065 * (1.4 - x / l)) {
        *q = vec2f(0.0);
        return 20;
      }
      let foot: f32 = x - 0.8 * e;
      var n: f32 = foot * dens * 1.5;
      var r: f32 = e * 1.28;
      // (Past its end they fan round it.)
      if (foot > end) {
        let turn: f32 = atan2(e, x - end);
        r = length(vec2f(x - end, e));
        n = (end + turn * 0.16) * dens * 1.5 + 40.0;
      }
      if (foot < start || r > w * (0.72 + 0.4 * h_bake(vec2f(floor(n), side + i * 7.0)))) {
        continue;
      }
      if (abs(fract(n) - 0.5) * 2.0 > (0.18 + 0.62 * r / w) * (1.1 - 0.35 * tr.u_leafB.y) * (1.0 - fine) && (fine < 0.5 || r < 0.8 * w)) {
        *q = vec2f(clamp(r / w, 0.0, 1.0), 0.6);
        return select(k * 2 + i32(side), 18, k < 0);
      }
    }
    return -1;
  }
  if (amongNeedles(p.x, p.y, 1.0, w, fine, dens)) {
    return select(18, 20, p.y < 0.006);
  }
  let gap: f32 = 0.82 / tr.u_leafA.x;
  let last: f32 = floor((p.x - 0.08 - 0.5 * gap * side) / gap);
  for (var d: i32 = 0; d < 5 + fr.u_zero; d++) {
    let j: f32 = last - f32(d);
    if (j < 0.0) {
      break;
    }
    if (j >= tr.u_leafA.x) {
      continue;
    }
    let i: f32 = j * 2.0 + side;
    let foot: f32 = 0.08 + gap * (j + 0.5 * side + 0.5 * (h_bake(vec2f(i, 6.7)) - 0.5));
    let a: f32 = tr.u_leafB.x * (0.8 + 0.4 * h_bake(vec2f(i, 4.1)));
    // (Long and short as they come, not a fern's even taper; a cypress's fans even.)
    var t3_: f32;
    if (tr.u_leafC.w > 3.5) {
      t3_ = (0.82 + 0.36 * h_bake(vec2f(i, 9.3))) * (1.0 - 0.78 * foot);
    } else {
      t3_ = (0.55 + 0.85 * h_bake(vec2f(i, 9.3))) * (1.0 - 0.5 * foot);
    }
    let l: f32 = tr.u_leafA.y * t3_;
    let way: vec2f = vec2f(cos(a), sin(a));
    let o: vec2f = p - vec2f(foot, 0.0);
    let s: f32 = dot(o, way) / l;
    let e: f32 = abs(dot(o, vec2f(-way.y, way.x)));
    if (amongNeedles(s, e, l, w * (0.95 - 0.25 * foot), fine, dens)) {
      *q = vec2f(s, e / w);
      return i32(i);
    }
    // (Cords fork again: two or three small ones along each.)
    if (tr.u_leafC.w > 3.5) {
      for (var b: i32 = 0; b < 3; b++) {
        let f: f32 = 0.28 + 0.2 * f32(b);
        let s2: f32 = select(-1.0, 1.0, b % 2 == 0);
        let w2: vec2f = vec2f(cos(a + 0.6 * s2), sin(a + 0.6 * s2));
        let o2: vec2f = o - way * f * l;
        if (amongNeedles(dot(o2, w2) / (0.42 * l), abs(dot(o2, vec2f(-w2.y, w2.x))), 0.42 * l, 0.85 * w, 1.0, dens)) {
          *q = vec2f(s, 0.5);
          return i32(i);
        }
      }
    }
  }
  return -1;
}

// Which leaf of the card a point is in (20: its twig), or -1; q: where on it, along and across.
fn sprayOf_bake(uv: vec2f, q: ptr<function, vec2f>) -> i32 {
  if (tr.u_leafC.w > 0.5) {
    return needlesOf_bake(uv, q);
  }
  let p: vec2f = vec2f(uv.x, abs(uv.y) * tr.u_leafA.w);
  let each: f32 = tr.u_leafA.y;
  let side: f32 = select(1.0, 0.0, uv.y < 0.0);
  *q = vec2f(0.0);
  // (The one at its end; then, of the pairs, only those on this side whose feet are near: a leaf stays on its own side of its twig.)
  *q = vec2f((p.x - 1.0 + each) / each, p.y / each);
  if (inBlade((*q).x, (*q).y)) {
    return 18;
  }
  let gap: f32 = (0.9 - each) / tr.u_leafA.x;
  let last: f32 = floor((p.x - 0.1 - 0.4 * gap * side) / gap);
  for (var d: i32 = 0; d < 4 + fr.u_zero; d++) {
    let j: f32 = last - f32(d);
    if (j < 0.0) {
      break;
    }
    if (j >= tr.u_leafA.x) {
      continue;
    }
    let i: f32 = j * 2.0 + side;
    let h1: f32 = h_bake(vec2f(i, 4.1));
    let h2: f32 = h_bake(vec2f(i, 9.3));
    let a: f32 = 0.94 + 0.24 * (h1 - 0.5);
    let reach: f32 = each * (0.84 + 0.3 * h2) * select(1.0, 0.85, j < 0.5);
    let way: vec2f = vec2f(cos(a), sin(a));
    let o: vec2f = p - vec2f(0.1 + gap * (j + 0.4 * side), 0.0);
    let along: f32 = dot(o, way) / reach;
    let across: f32 = abs(dot(o, vec2f(-way.y, way.x))) / reach;
    if (inBlade(along, across)) {
      *q = vec2f(along, across);
      return i32(i);
    }
  }
  if (p.y < 0.0075 * (1.3 - p.x) && p.x < 1.0 - 0.8 * each) {
    return 20;
  }
  return -1;
}

// Wood torn open (breaks.ts): pale, streaked along its grain, darker in its depth.
fn tornWood_bake(at: vec3f, runs: vec3f) -> vec3f {
  let A: vec3f = normalize(runs);
  let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
  let s2: vec3f = cross(A, s1);
  let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
  return mix(tr.u_bark, vec3f(0.5, 0.42, 0.32), 0.6) * (0.66 + 0.34 * vn3_bake(q * vec3f(38.0, 38.0, 2.5)) + 0.16 * vn3_bake(q * vec3f(9.0, 9.0, 1.2)));
}

fn grownBark_bake(at: vec3f, runs: vec3f, sun: vec3f, n: ptr<function, vec3f>) -> vec3f {
  let A: vec3f = normalize(runs);
  let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
  let s2: vec3f = cross(A, s1);
  let n0: vec3f = (*n);
  let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
  var col: vec3f = tr.u_bark * (0.84 + 0.3 * fbm3_bake(at * 1.5)) * (0.96 + 0.08 * vn3_bake(at * 17.0));
  // (Finer than a pixel, its detail goes: it would only tremble.)
  let step_: f32 = length(fwidth(at));
  let near: f32 = smoothstep(0.9, 0.3, step_ / tr.u_barkA.y);
  // (Where the way its wood runs turns fast, at a root's or a fork's shoulder, its ridges would swirl round it: there they run straight up, whatever the wood does. Faded there, as they were at first,
  // an old trunk's shoulders were blots.)
  let turns: f32 = smoothstep(1.15, 1.9, length(fwidth(q)) / max(step_, 1e-6));
  var H: f32 = 1.0;
  var shed: f32 = 0.0;
  // (Rings where leaves have stood, all the way up: a palm's.)
  if (tr.u_barkC.z > 0.0) {
    let ring: f32 = abs(fract(q.z / tr.u_barkC.z + 0.22 * vn3_bake(at * 2.2)) - 0.5) * 2.0;
    let line: f32 = smoothstep(0.72, 0.97, ring) * tr.u_barkC.w * smoothstep(0.9, 0.25, step_ / (0.4 * tr.u_barkC.z));
    col *= 1.0 - 0.5 * line;
    H -= 0.6 * line;
  }
  if (tr.u_barkA.w > 0.01) {
    let p: f32 = fbm3_bake(at * vec3f(3.1, 2.2, 3.1) + 4.0);
    let t: f32 = mix(0.74, 0.3, tr.u_barkA.w);
    shed = smoothstep(t, t + 0.025, p);
    col = mix(col, tr.u_barkB.xyz * (0.9 + 0.18 * vn3_bake(at * 6.0)), shed);
    col *= 1.0 - 0.3 * near * smoothstep(0.03, 0.0, abs(p - t - 0.012));
    H -= 0.5 * shed;
  }
  if (tr.u_barkA.x > 0.01) {
    var qq: vec3f = q / vec3f(tr.u_barkA.yy, tr.u_barkA.y * tr.u_barkA.z);
    let t1_: vec2f = 0.3 * vec2f(vn3_bake(q * vec3f(2.0, 2.0, 0.4)), vn3_bake(q * vec3f(2.0, 2.0, 0.4) + 5.0));
    qq.x += t1_.x;
    qq.y += t1_.y;
    var cell: vec2f = vor3_bake(qq);
    var ridge: f32 = smoothstep(0.0, 0.1 + 0.16 * tr.u_barkA.x, cell.x);
    if (turns > 0.01) {
      let up: vec2f = vor3_bake(at.xzy / vec3f(tr.u_barkA.yy, tr.u_barkA.y * min(tr.u_barkA.z, 3.0)) + 7.3);
      ridge = mix(ridge, smoothstep(0.0, 0.1 + 0.16 * tr.u_barkA.x, up.x), turns);
      cell.y = mix(cell.y, up.y, turns);
    }
    let deep: f32 = tr.u_barkA.x * (1.0 - 0.8 * shed);
    ridge = mix(0.8, ridge, near);
    col = mix(mix(col, tr.u_barkB.xyz * 0.9, 0.85 * deep), col * (0.95 + 0.1 * cell.y * near), ridge);
    H += deep * (ridge - 1.0);
  }
  if (tr.u_barkB.w > 0.01) {
    col = mix(col, tr.u_barkB.xyz * 0.6, 0.8 * near * (1.0 - turns) * smoothstep(1.0 - 0.3 * tr.u_barkB.w, 1.06 - 0.3 * tr.u_barkB.w, vn3_bake(q * vec3f(9.0, 9.0, 34.0))));
  }
  let dpx: vec3f = dpdx(at);
  let dpy: vec3f = dpdy(at);
  let r1: vec3f = cross(dpy, (*n));
  let r2: vec3f = cross((*n), dpx);
  let det: f32 = dot(dpx, r1);
  *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * 0.05 * tr.u_barkA.y * near);
  col = mix(col, vec3f(0.5, 0.53, 0.44), 0.55 * smoothstep(0.82 - 0.3 * tr.u_barkC.y, 0.88 - 0.3 * tr.u_barkC.y, fbm3_bake(at * 5.0 + 11.0)));
  let shade: f32 = smoothstep(0.25, -0.4, dot(n0, sun));
  let low: f32 = smoothstep(0.6 + 3.0 * tr.u_barkC.x, 0.05, at.y);
  return mix(col, vec3f(0.28, 0.38, 0.15) * (0.8 + 0.4 * vn3_bake(at * 24.0)), 0.75 * tr.u_barkC.x * max(low, 0.5 * shade) * smoothstep(0.4, 0.62, fbm3_bake(at * 3.6)));
}

// What its year_bake makes of a card, by its own number: 2 a fruit, 1 a flower, 0 as it is, -1 fallen. Bark and twigs stay.
fn yearOf_bake(m: i32, k: f32) -> i32 {
  if (!leafy(m)) {
    return 0;
  }
  // (A bud is a flower or a fruit, else nothing; so is a flower's head. Grass blades, an agave's swords, a mushroom never flower themselves, nor
  // any leaf of a look whose flowers are its buds, u_buds: their flowers are their buds.)
  let bud: bool = m == 34 || head(m);
  // (Beards of moss stay all year_bake, on a bare tree too.)
  if (m == 51) {
    return 0;
  }
  if (!bud && (m == 38 || m == 39 || m == 46 || m == 48 || m == 51 || bk.u_buds > 0.5)) {
    return select(-1, 0, k < bk.u_leaves);
  }
  if (k < bk.u_fruit.w) {
    return 2;
  }
  if (k < bk.u_fruit.w + bk.u_bloom.w) {
    return 1;
  }
  return select(-1, 0, !bud && k < bk.u_leaves);
}

// Round heads_bake of flowers, or of berries, in cells along the card.
fn heads_bake(uv: vec2f, cells: vec2f, r: f32) -> bool {
  let g: vec2f = vec2f(uv.x, uv.y * 0.5 + 0.5) * cells;
  let i: vec2f = floor(g);
  let f: vec2f = fract(g) - 0.5;
  let c: vec2f = (vec2f(h_bake(i + 1.3), h_bake(i + 7.9)) - 0.5) * 0.35;
  return length(f - c) > r * (0.8 + 0.4 * h_bake(i + 3.1));
}

fn leafOf_bake(m: i32, uv: vec2f) -> i32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.42);
  if (abs(p.y) < 0.012 * (1.3 - uv.x) && uv.x > 0.02 && uv.x < 0.8) {
    return 9;
  }
  let oak: bool = m == 15;
  // (The pairs' feet along the twig at 0.06, 0.22, 0.38, 0.54; a leaf reaches some 0.22 further along: this pair and the one before.)
  let last: f32 = clamp(floor((uv.x - 0.06) / 0.16), 0.0, 3.0);
  for (var dj: i32 = 0; dj < 2; dj++) {
    let j: f32 = last - f32(dj);
    if (j < 0.0) {
      break;
    }
    for (var s: i32 = 0; s < 2; s++) {
      let i: i32 = i32(j) * 2 + s;
      let h1: f32 = h_bake(vec2f(f32(i), 4.1));
      let h2: f32 = h_bake(vec2f(f32(i), 9.3));
      let d: vec2f = normalize(vec2f(0.62 + 0.3 * (h1 - 0.5), select(-1.0, 1.0, s == 0) * (0.72 + 0.2 * (h2 - 0.5))));
      let l: f32 = 0.36 * (0.88 + 0.24 * h2) * select(1.0 - 0.15 * j / 3.0, 0.9 + 0.2 * j / 3.0, oak);
      if (inLeaf(m, p, vec2f(0.06 + 0.16 * j + 0.05 * f32(s), 0.0), d, l)) {
        return i;
      }
    }
  }
  return select(-1, 8, inLeaf(m, p, vec2f(0.62, 0.0), vec2f(1.0, 0.0), 0.38));
}

// The jungle's big leaves, one a card (the flora's): a feather palm's frond, its leaflets combed forwards from a bare stalk; a fan palm's fan, pleated,
// cut_bake into points to half way; a tree fern's frond, cut_bake three times over into lace; cecropia's hand of deep lobes. Whether a point is off it.
fn offBigLeaf_bake(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 22) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.5);
    return u < 0.08 || v > w || fract(u * 34.0 - v * 2.2) > 0.5;
  }
  if (m == 25) {
    if (v < 0.035) {
      return false;
    }
    let w: f32 = 0.9 * pow(sin(3.1416 * clamp((u - 0.05) / 0.95, 0.0, 1.0)), 0.7) * (1.0 - 0.3 * u);
    return u < 0.05 || v > w || fract(u * 26.0 - v * 0.8) > 0.46 || fract(v * 17.0 + u * 9.0) > 0.68;
  }
  let p: vec2f = vec2f(u, uv.y * 0.8);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x);
  if (m == 24) {
    return r > 0.95 || abs(a) > 1.4 || (r > 0.5 && fract(a * 5.2 + 0.5) < 0.12);
  }
  // (Cecropia's hand round the card's middle, its stalk under it: nine lobes cut_bake nearly to the centre.)
  let c: vec2f = vec2f((u - 0.5) * 2.0, uv.y);
  let rc: f32 = length(c);
  let ac: f32 = atan2(c.y, c.x);
  if (m == 27) {
    return rc > 0.95 * (0.3 + 0.7 * pow(abs(cos(ac * 4.5)), 0.5));
  }
  if (m == 49) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.03) / 0.97, 0.0, 1.0)), 0.35);
    let tear: f32 = floor(u * 11.0);
    return v > w || (v > 0.2 + 0.5 * h_bake(vec2f(tear, 5.0)) && abs(fract(u * 11.0) - 0.5) < 0.04);
  }
  if (m == 50) {
    return v > 0.95 * pow(sin(3.1416 * (0.1 + 0.9 * u)), 0.65) * (1.0 - 0.3 * u) || (u < 0.16 && v < 0.3 * (1.0 - u / 0.16));
  }
  return false;
}

// A banana's paddle, rounded at both ends, torn from its edge towards its midrib in strips; an elephant ear's heart, its two lobes either side of
// the stalk; a beard of moss, strands hanging, ragged at their ends; cast-up weed, forked straps with bladders.
fn offStrips_bake(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 51) {
    return fract(uv.y * 4.0 + 0.3 * sin(u * 9.0)) > 0.55 || u > 0.55 + 0.45 * h_bake(vec2f(floor(uv.y * 4.0 + 0.3 * sin(u * 9.0)), 2.0));
  }
  let x: f32 = clamp(u * 5.0, 0.0, 5.0);
  let cell: f32 = floor(x);
  let strap: f32 = abs(uv.y - (h_bake(vec2f(cell, 1.0)) - 0.5) * 1.2) * 4.0;
  return (strap > 0.5 && length(vec2f(fract(x) - 0.5, strap - 0.9)) > 0.3) || u > 0.98;
}

fn cutFlora_bake(m: i32, uv: vec2f, is: i32) -> bool {
  if (is < 0) {
    return true;
  }
  if (m >= 64) {
    return climbCutFar_(m, uv, v_k_bake, tr.u_shares[v_h].x);
  }
  if (head(m)) {
    return offHead(m, uv, is);
  }
  // (A bud card's flowers or fruit fewer and bigger: three along it, a cactus's flower, an agave's plate, a grass head's tuft.)
  if (m == 34 && is > 0) {
    return heads_bake(uv, vec2f(3.0, 1.0), select(0.32, 0.44, is == 1));
  }
  if (is == 1) {
    return uv.x < 0.05 || heads_bake(uv, vec2f(5.0, 2.0), 0.4);
  }
  if (is == 2) {
    return uv.x < 0.12 || heads_bake(uv, vec2f(7.0, 2.5), 0.22);
  }
  if (m == 55) {
    var q: vec2f;
    return sprayOf_bake(uv, &q) < 0;
  }
  if (m == 58) {
    return offPlume_bake(uv);
  }
  if (smallLeaves(m)) {
    return leafOf_bake(m, uv) < 0;
  }
  if (m == 51 || m == 52) {
    return offStrips_bake(m, uv);
  }
  // (A lily's pad: round, a notch cut_bake into it from its edge to its middle.)
  if (m == 53) {
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return length(p) > 0.96 || (p.x > 0.0 && abs(p.y) < 0.12 * p.x + 0.01);
  }
  if (bigLeaf(m)) {
    return offBigLeaf_bake(m, uv);
  }
  if (m == 38 || m == 39) {
    return offBlade(m, uv);
  }
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  // Pine needles: a brush, long needles fanning forward from the twig, densest at its end.
  // (Three brushes along a twig, to one side and the other: each a pine's shoot, its needles a few centimetres, not one brush the card's size.)
  if (m == 18) {
    if (abs(uv.y) < 0.035 * (1.0 - 0.5 * u) && u < 0.95) {
      return false;
    }
    let tile: f32 = floor(u * 3.0);
    let uu: f32 = fract(u * 3.0);
    let side: f32 = select(-1.0, 1.0, (tile - 2.0 * floor(tile / 2.0)) < 0.5);
    let vv: f32 = abs((uv.y - side * 0.38) * 1.9);
    let w: f32 = 0.96 * smoothstep(0.0, 0.42, uu) * (1.0 - 0.28 * uu);
    let s: f32 = fract(uu * 6.5 - vv * 1.3);
    return vv > w || (vv > 0.06 && s > 0.42) || uu > 0.985;
  }
  // Larch: soft tufts of needles in a row along a thin twig.
  // (Twelve small tufts on short spurs either side of a thin twig: a larch's, a few centimetres across, not five the card's width.)
  if (m == 19) {
    if (v < 0.03 && u < 0.97) {
      return false;
    }
    let n: f32 = 10.0;
    var i: f32 = floor(u * n);
    let c: f32 = (i + 0.5) / n;
    let side: f32 = select(-1.0, 1.0, (i - 2.0 * floor(i / 2.0)) < 0.5);
    let p: vec2f = vec2f((u - c) * n * 0.8, (uv.y - side * 0.24) * 1.05);
    return length(p) > 0.5 + 0.12 * sin(atan2(p.y, p.x) * 13.0);
  }
  // A bare twig: its stem, and four side twigs forking off it, fine, never thinner than half a pixel: far off, a haze. (Their shadow as fine as they
  // are: laid flat on the ground, a card's pixels are no measure.)
  if (m == 20) {
    let p: vec2f = vec2f(u, uv.y * 0.34);
    let aa: f32 = select(0.45 * fwidth(p.y), 0.0, bk.u_pass == 1);
    // (Thinner while its leaves are on, far off too: under them, twigs are hardly seen; bare, they are a haze.)
    let bare: f32 = 1.0 - 0.6 * bk.u_leaves;
    if (abs(p.y) < max(mix(0.014, 0.004, u), aa) * bare && u < 0.97) {
      return false;
    }
    for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
      let u0: f32 = 0.16 + 0.19 * f32(i);
      let a: vec2f = vec2f(u0, 0.0);
      let b: vec2f = vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_bake(vec2f(f32(i), 2.0))));
      if (toSegment(p, a, b) < max(mix(0.008, 0.0025, (u - u0) / 0.32), aa) * bare) {
        return false;
      }
    }
    return true;
  }
  return cut_bake(m, uv);
}

// A leaf's colour at this moment of its year_bake: a flower's, a fruit's, or its own times the season's tone.
fn year_bake(col: vec3f, uv: vec2f, k: f32, is: i32) -> vec3f {
  if (is == 1) {
    return bk.u_bloom.xyz * (0.86 + 0.2 * uv.x);
  }
  if (is == 2) {
    return bk.u_fruit.xyz * (0.82 + 0.36 * h_bake(floor(uv * vec2f(7.0, 2.5))));
  }
  return col * mix(bk.u_toneA, bk.u_toneB, k);
}

// As painted_bake(), with the flora's barks (small scales; a pine's grey plates below, thin orange flakes above), twigs and needles, and the year_bake.
fn paintedFlora_bake(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {
  *foliage = 0.0;
  if (mat == 59) {
    return culmPaint(uv, at, colour, tr.u_bark, tr.u_barkA, tr.u_barkB, tr.u_barkC, n);
  }
  if (mat == 56 && tr.u_barkC.w < 0.0) {
    return culmTwig(at, tr.u_bark);
  }
  if (mat == 30 || mat == 31) {
    let n0: vec3f = (*n);
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    var q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    let upper: f32 = select(0.0, smoothstep(0.3, 0.55, at.y / max(1.0, tr.u_crown.y + tr.u_crownSize.y)), mat == 31);
    let pl: vec2f = vor3_bake(q * mix(select(vec3f(11.0, 11.0, 6.0), vec3f(5.0, 5.0, 1.7), mat == 31), vec3f(13.0, 13.0, 5.0), upper));
    let H: f32 = smoothstep(0.0, select(0.18, 0.12, mat == 31), pl.x);
    let dpx: vec3f = dpdx(at);
    let dpy: vec3f = dpdy(at);
    let r1: vec3f = cross(dpy, (*n));
    let r2: vec3f = cross((*n), dpx);
    let det: f32 = dot(dpx, r1);
    *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * mix(select(0.0012, 0.003, mat == 31), 0.0005, upper));
    let grey: vec3f = select(tr.u_bark, vec3f(0.37, 0.32, 0.28), mat == 31);
    var col: vec3f = mix(grey * 0.72, grey * (0.96 + 0.14 * pl.y), H);
    col = mix(col, tr.u_bark * (0.9 + 0.2 * pl.y) * (0.9 + 0.15 * vn3_bake(q * vec3f(22.0, 22.0, 5.0))), upper);
    let moss: f32 = smoothstep(1.3, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3_bake(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
    return mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.55);
  }
  if (mat == 20) {
    return colour * (0.82 + 0.3 * uv.x);
  }
  // A palm's or bamboo's ringed trunk (v, metres along it): a darker ring every 22 cm. A mossy bark: moss over most of it, all round.
  if (mat == 32) {
    let d: f32 = abs(fract(uv.y / 0.22) - 0.5);
    return tr.u_bark * (0.92 + 0.14 * fbm_bake(vec2f(uv.x * 3.0, uv.y * 0.6))) * (1.0 - 0.35 * smoothstep(0.43, 0.5, d));
  }
  if (mat == 33) {
    var q: vec3f = at * 4.0;
    let f: f32 = fbm3_bake(q);
    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3_bake(q * 3.0)), smoothstep(0.3, 0.55, f) * 0.8 + 0.12);
  }
  // A cactus's skin: ribs (u: a crest at each whole number), pale stars of spines along their crests every few centimetres; a pad's, dotted
  // all over with them (uv: metres on the pad). Red earth: crumbly, streaked by the rain running down, damp at its foot.
  if (mat == 35 || mat == 36) {
    var skin: vec3f = tr.u_bark * (0.88 + 0.2 * fbm_bake(uv * vec2f(3.0, 1.2)));
    var spine: f32;
    if (mat == 35) {
      let crest: f32 = 1.0 - smoothstep(0.03, 0.12, abs(fract(uv.x + 0.5) - 0.5));
      spine = crest * smoothstep(0.22, 0.08, abs(fract(uv.y / 0.04) - 0.5));
      skin *= 0.86 + 0.14 * crest;
    } else {
      let g: vec2f = fract(uv / 0.035) - 0.5;
      spine = smoothstep(0.16, 0.06, length(g));
    }
    return mix(skin, vec3f(0.86, 0.82, 0.66), spine * 0.6);
  }
  if (mat == 37) {
    let streak: f32 = fbm_bake(vec2f(atan2(at.z, at.x) * 4.0, at.y * 0.4));
    return tr.u_bark * (0.78 + 0.3 * fbm3_bake(at * 3.0)) * (0.9 + 0.18 * streak) * (0.82 + 0.18 * smoothstep(0.0, 0.5, at.y));
  }
  // A flower's head as the year_bake says, a cup's heart yellow. A cushion: tiny rosettes, pink stars over it while the year_bake has flowers. Pale lichen:
  // a grey-white sponge. A mushroom: its cap's colour, white spots on a red one, its gills darker. A fallen trunk's bark, moss on what faces the sky.
  if (head(mat)) {
    *foliage = 1.0;
    var c: vec3f = year_bake(colour, uv, k, is);
    return select(c, mix(c, vec3f(0.95, 0.78, 0.2), smoothstep(0.3, 0.14, length(vec2f((uv.x - 0.5) * 2.0, uv.y)))), mat == 40 && is == 1);
  }
  if (mat == 44) {
    var c: vec3f = tr.u_bark * (0.78 + 0.32 * vn3_bake(at * 70.0)) * (0.9 + 0.15 * fbm3_bake(at * 12.0));
    var t1_: vec3f;
    if (bk.u_bloom.w > 0.0) {
      t1_ = mix(c, bk.u_bloom.xyz, smoothstep(0.6, 0.68, vn3_bake(at * 55.0 + 3.1)) * min(1.0, bk.u_bloom.w * 2.0));
    } else {
      t1_ = c;
    }
    return t1_;
  }
  if (mat == 45) {
    return tr.u_bark * (0.72 + 0.36 * fbm3_bake(at * 30.0)) * (0.85 + 0.2 * vn3_bake(at * 95.0));
  }
  // (A glasswort's beads, fleshy, the season's colour: green, then red to purple.)
  if (mat == 48) {
    return year_bake(colour * (0.9 + 0.15 * vn3_bake(at * 40.0)), uv, k, is);
  }
  if (mat == 46) {
    var c: vec3f = colour * (0.9 + 0.15 * fbm_bake(uv * vec2f(6.0, 30.0)));
    if (colour.x > 0.55 && colour.y < 0.3 && (*n).y > 0.3) {
      c = mix(c, vec3f(0.95, 0.93, 0.88), smoothstep(0.62, 0.68, vn3_bake(at * 80.0)));
    }
    return select(c, c * 0.7, (*n).y < -0.3);
  }
  if (mat == 47) {
    let bark: vec3f = tr.u_bark * (0.8 + 0.3 * fbm3_bake(at * vec3f(6.0, 2.0, 6.0)));
    return mix(bark, vec3f(0.24, 0.36, 0.12) * (0.8 + 0.4 * vn3_bake(at * 9.0)), smoothstep(0.25, 0.75, (*n).y + 0.3 * (fbm3_bake(at * 3.0) - 0.5)));
  }
  // Its buds: as the year_bake says, flowers or fruit. An agave's swords paler down their middle, dark at their points; grass green at its foot, straw
  // at its tips.
  if (mat == 34) {
    *foliage = 1.0;
    return year_bake(colour, uv, k, is);
  }
  if (mat == 38) {
    *foliage = 1.0;
    return year_bake(mix(colour * (0.9 + 0.16 * (1.0 - abs(uv.y))), colour * 0.45, smoothstep(0.88, 0.99, uv.x)), uv, k, is);
  }
  // (A blade redder than green is a dead one: the season does not turn it.)
  if (mat == 39) {
    *foliage = 1.0;
    var c: vec3f = mix(colour, colour * vec3f(1.35, 1.25, 0.75), 0.6 * uv.x * uv.x);
    var t2_: vec3f;
    if (colour.x > colour.y) {
      t2_ = c;
    } else {
      t2_ = year_bake(c, uv, k, is);
    }
    return t2_;
  }
  // Beards of moss grey-green, paler at their ends; cast-up weed dark and wet-shining, its card's own colour.
  if (mat == 51) {
    *foliage = 1.0;
    return year_bake(colour * (0.85 + 0.3 * uv.x), uv, k, is);
  }
  // The mats' own stone, banded like an onion (its bands straight and faint, uneven: never a marbled swirl, the owner's rule); the living mat on
  // what faces the sky, its share the season's (u_leaves): thick and bright in the warm season, grey and cracked in the dry; its colour the
  // corner's times the season's tone.
  if (mat == 54) {
    let band: f32 = 0.5 + 0.3 * sin(at.y * 170.0) + 0.2 * sin(at.y * 61.0 + 1.3);
    let stone: vec3f = tr.u_bark * (0.9 + 0.1 * band) * (0.9 + 0.12 * fbm3_bake(at * 4.0));
    let top: f32 = smoothstep(0.25, 0.75, (*n).y) * smoothstep(1.0 - bk.u_leaves, 1.25 - bk.u_leaves, 0.55 + 0.45 * fbm3_bake(at * 5.0));
    var t3_: f32;
    if (bk.u_leaves < 0.6) {
      t3_ = smoothstep(0.05, 0.0, abs(fract(fbm3_bake(at * 9.0) * 4.0) - 0.5));
    } else {
      t3_ = 0.0;
    }
    let crack: f32 = t3_;
    return mix(stone, colour * mix(bk.u_toneA, bk.u_toneB, 0.5) * (0.8 + 0.3 * vn3_bake(at * 30.0)), top * (1.0 - 0.7 * crack));
  }
  if (mat == 53) {
    *foliage = 1.0;
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return year_bake(colour * (0.85 + 0.15 * length(p) + 0.08 * sin(atan2(p.y, p.x) * 14.0)), uv, k, is);
  }
  if (mat == 52) {
    return colour * (0.8 + 0.3 * vn3_bake(at * 20.0));
  }
  // A banana's midrib pale; an elephant ear's veins.
  if (mat == 49 || mat == 50) {
    *foliage = 1.0;
    let rib: f32 = select(smoothstep(0.05, 0.0, abs(abs(uv.y) - 0.5 * uv.x) * (1.0 - uv.x)) * 0.5, smoothstep(0.07, 0.03, abs(uv.y)), mat == 49);
    return year_bake(mix(colour * (0.88 + 0.2 * uv.x), colour * 1.45 + 0.08, rib), uv, k, is);
  }
  // The big leaves: paler towards their tips, a fan's pleats in light and shade.
  if (bigLeaf(mat)) {
    *foliage = 1.0;
    let pleat: f32 = select(1.0, 0.9 + 0.2 * abs(sin(atan2(uv.y * 0.8, uv.x) * 26.0)), mat == 24);
    return year_bake(colour * (0.86 + 0.22 * uv.x) * pleat, uv, k, is);
  }
  if (mat >= 64) {
    return climbPaint_(mat, uv, colour, k, year_bake(vec3f(1.0), uv, k, is), foliage);
  }
  if (mat == 18 || mat == 19) {
    *foliage = 1.0;
    return year_bake(colour * (0.88 + 0.22 * uv.x) * (1.0 + 0.08 * smoothstep(0.05, 0.0, abs(uv.y))), uv, k, is);
  }
  // (Its leaves each a little lighter or darker, its twig darker.)
  if (mat == 56) {
    *foliage = 0.0;
    return grownBark_bake(at, colour, sun, n);
  }
  if (mat == 57) {
    *foliage = 0.0;
    return tornWood_bake(at, colour);
  }
  if (mat == 58) {
    *foliage = 1.0;
    // (Each leaflet, each fold of a fan, a little lighter or darker; a sword's edges paler.)
    var n: f32 = select(tr.u_leafA.y, 1.0, tr.u_leafA.x > 3.5);
    let strip: f32 = floor(uv.x * n - uv.y * select(0.0, tr.u_leafA.w, tr.u_leafA.x < 2.5));
    let fold: f32 = select(0.0, 0.16 * (fract(uv.x * n) - 0.5), tr.u_leafA.x > 2.5 && tr.u_leafA.x < 3.5);
    var t4_: f32;
    if (tr.u_leafA.x > 3.5) {
      t4_ = 0.14 * smoothstep(0.55, 1.0, abs(uv.y)) - 0.06;
    } else {
      t4_ = 0.18 * (h_bake(vec2f(strip, 3.3)) - 0.5) + fold;
    }
    let own: f32 = t4_;
    return year_bake(colour * (0.98 + own - 0.1 * uv.x * f32(tr.u_leafA.x > 3.5)), uv, k, is);
  }
  if (mat == 55) {
    *foliage = 1.0;
    var q: vec2f;
    let i: i32 = sprayOf_bake(uv, &q);
    if (i == 20) {
      return colour * 0.55;
    }
    // (Each leaf a little lighter or darker, paler along its midrib and towards its tip.)
    let rib: f32 = select(smoothstep(0.03, 0.0, q.y) * 0.14, 0.0, tr.u_leafC.x > 0.5 || tr.u_leafC.w > 0.5);
    // (Needles: each shoot's end, this year_bake's, paler; its heart dark.)
    if (tr.u_leafC.w > 0.5) {
      return year_bake(colour * (0.74 + 0.16 * h_bake(vec2f(f32(i), 1.7)) + 0.34 * smoothstep(0.55, 1.0, q.x) + 0.14 * q.y), uv, k, is);
    }
    return year_bake(colour * (0.84 + 0.24 * h_bake(vec2f(f32(i), 1.7)) + 0.1 * q.x + rib), uv, k, is);
  }
  if (smallLeaves(mat)) {
    *foliage = 1.0;
    let i: i32 = leafOf_bake(mat, uv);
    var t5_: vec3f;
    if (i == 9) {
      t5_ = colour * 0.62;
    } else {
      t5_ = colour * (0.86 + 0.26 * h_bake(vec2f(f32(i), 1.7)));
    }
    return year_bake(t5_, uv, k, is);
  }
  var col: vec3f = painted_bake(mat, uv, at, colour, sun, n, foliage);
  var t6_: vec3f;
  if ((*foliage) > 0.5) {
    t6_ = year_bake(col, uv, k, is);
  } else {
    t6_ = col;
  }
  return t6_;
}

// Its kind's place by its half of the planet (YEAR_PIXEL_GLSL).
var<private> v_year: i32;

var<private> v_squash: vec3f;

var<private> v_p: vec3f;

var<private> v_centre: vec3f;

var<private> v_radius: f32;

var<private> v_toward: vec3f;

var<private> v_gone: f32;

// How much higher its ground is there, under one that lies, m.
var<private> v_low: f32;

fn seenBig(radius: f32) -> f32 {
  return clamp(radius / 10.0, 0.4, 1.1);
}

// A tree: how far under its top its neighbours' shade begins, m (n: its ground's way up; thick: how thick its wood is, 0 to 1; chance: its own, 0 to 1).
fn shadeUnder(n: vec3f, thick: f32, chance: f32) -> f32 {
  return steepOn(n, fr.u_sunTo) * (4.0 - (7.7 / max(thick, 0.02) - 4.0) * log(1.0 - 0.999 * chance));
}

// How much light is left on a far tree's stem and its boughs, under its own crown (near, the sun's maps shade them).
const STEM_AO: f32 = 0.55;

var<private> o_clip: vec4f;

fn yearPixel(at: i32, k: f32, leaves: f32) -> i32 {
  let bloom: vec4f = fa.u_kindYears[at * 2];
  let fruit: vec4f = fa.u_kindYears[at * 2 + 1];
  if (k < fruit.w) {
    return 2;
  }
  if (k < fruit.w + bloom.w) {
    return 1;
  }
  return select(-1, 0, k < leaves);
}

// Its leaves' colour with its flowers and its fruit among them, on the whole, as it is seen from where none is told from the next: each a pixel alone, they were
// white specks over the far crowns (the owner's video, 2026-12-15).
fn yearMean(at: i32, leaf: vec3f, leaves: f32) -> vec3f {
  let bloom: vec4f = fa.u_kindYears[at * 2];
  let fruit: vec4f = fa.u_kindYears[at * 2 + 1];
  let on: f32 = fruit.w + bloom.w;
  let all_: f32 = max(max(leaves, on), 1e-3);
  return (leaf * (all_ - on) + bloom.xyz * bloom.w * 0.96 + fruit.xyz * fruit.w) / all_;
}

fn wayOf(uv: vec2f) -> vec3f {
  let x: f32 = 0.5 * (uv.x + uv.y);
  let z: f32 = 0.5 * (uv.x - uv.y);
  return normalize(vec3f(x, 1.0 - abs(x) - abs(z), z));
}

fn frameOf(d: vec3f, right: ptr<function, vec3f>, up: ptr<function, vec3f>) {
  let r: vec3f = cross(vec3f(0.0, 1.0, 0.0), d);
  *right = select(normalize(r), vec3f(1.0, 0.0, 0.0), length(r) < 1e-4);
  *up = cross(d, (*right));
}

var<private> v_px: f32;

var<private> v_on: vec2f;

// Each leaf's own number (make.ts treeOf, loose: when it falls, whether it flowers or fruits: its year, treeYear.ts), its half of the planet.
var<private> v_k_shady: f32;

fn h_shady(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

// Each leaf card cut_shady to its leaf: u along it, v across (-1 to 1).
fn cut_shady(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 12) {
    var w: f32 = pow(max(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.0), 0.75) * (1.0 - 0.35 * u);
    w *= 0.86 + 0.14 * abs(sin(u * 21.0));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 15) {
    let x: f32 = clamp((u - 0.08) / 0.92, 0.0, 1.0);
    var w: f32 = pow(max(sin(3.1416 * x), 0.0), 0.6) * (1.0 - 0.25 * x) * (0.62 + 0.38 * pow(abs(sin(x * 3.1416 * 3.5)), 0.6));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 17) {
    let x: f32 = clamp((u - 0.1) / 0.9, 0.0, 1.0);
    var w: f32 = min(x * 2.2, (1.0 - x) * 1.35) * 0.95;
    w *= 0.88 + 0.12 * abs(sin(x * 30.0));
    return select(v > w, v > 0.06, u < 0.1);
  }
  if (m == 13) {
    var w: f32 = (1.0 - pow(u, 1.4)) * 0.95 + 0.05;
    let s: f32 = fract(u * 6.5 - v * 1.1);
    return v > w || (v > 0.22 && s > 0.58) || u > 0.98;
  }
  return false;
}

// A bare twig's cover: its stem and four side twigs (as cutFlora_shady's), thinner while its leaves are on.
fn twigCover_shady(uv: vec2f) -> f32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.34);
  let x: vec2f = dpdx(p);
  let y: vec2f = dpdy(p);
  // (Its card's own number: how thick its wood is against its length.)
  let thick: f32 = select(1.0, v_k_shady, v_k_shady > 0.0);
  var c: f32 = lineCover(p, vec2f(0.0), vec2f(0.97, 0.0), vec2f(0.014, 0.004) * thick, x, y);
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let u0: f32 = 0.16 + 0.19 * f32(i);
    c = max(c, lineCover(p, vec2f(u0, 0.0), vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_shady(vec2f(f32(i), 2.0)))), vec2f(0.008, 0.0025) * thick, x, y));
  }
  // (None in full leaf: they stood round the crown as hairs.)
  return c * (1.0 - smoothstep(0.35, 0.95, tr.u_shares[v_h].x));
}

// A tuft's leaves (fronds.ts, its numbers frondNumbers in u_leafA: which, how many leaflets along it, how broad each in its own room, how far they slant forwards): whether a point is off them.
// uv: along the frond and from its rib out; a fan's, round it and out; a sword is whole.
fn offPlume_shady(uv: vec2f) -> bool {
  if (tr.u_leafA.x > 3.5 || uv.y < 0.03) {
    return false;
  }
  let px: vec2f = fwidth(uv);
  // (From further each leaflet stands for two, then four: never a shimmer, nor one flat blade.)
  let lod: f32 = clamp(ceil(log2(max((px.x + px.y * tr.u_leafA.w / max(tr.u_leafA.y, 1.0)) * tr.u_leafA.y * 2.6, 1e-3))), 0.0, 2.0);
  let n: f32 = tr.u_leafA.y * exp2(-lod);
  let v: f32 = uv.y;
  if (tr.u_leafA.x > 2.5) {
    return v > 0.5 && abs(fract(uv.x * n) - 0.5) * 2.0 > 1.02 - 1.0 * pow((v - 0.5) / 0.5, 1.4);
  }
  let at: f32 = abs(fract(uv.x * n - v * tr.u_leafA.w * exp2(-lod)) - 0.5) * 2.0;
  if (tr.u_leafA.x > 1.5) {
    // (Lace: each leaflet a small frond, cut_shady again along its own length.)
    let broad: f32 = tr.u_leafA.z * pow(max(0.0, 1.0 - v), 0.45);
    return at > broad || (at > 0.2 && lod < 1.5 && abs(fract(v * 13.0 - at * 0.5) - 0.5) * 2.0 > 0.7);
  }
  return at > tr.u_leafA.z * min(1.0, 4.0 * v + 0.4) * pow(max(0.0, 1.0 - v * v * v), 0.8);
}

fn needlesOf_shady(uv: vec2f, q: ptr<function, vec2f>) -> i32 {
  let p: vec2f = vec2f(uv.x, abs(uv.y) * tr.u_leafA.w);
  let px: vec2f = fwidth(uv);
  let side: f32 = select(1.0, 0.0, uv.y < 0.0);
  let w: f32 = tr.u_leafA.z;
  let fit: f32 = max(px.x, px.y * tr.u_leafA.w) * tr.u_leafB.z * select(1.0, 1.5, tr.u_leafC.w > 1.5 && tr.u_leafC.w < 2.5);
  let lod: f32 = clamp(ceil(log2(max(fit * 3.0, 1e-3))), 0.0, 2.0);
  let dens: f32 = tr.u_leafB.z * exp2(-lod);
  let fine: f32 = smoothstep(0.3, 0.6, fit * exp2(-lod));
  *q = vec2f(p.x, p.y / w);
  if (tr.u_leafC.w > 1.5 && tr.u_leafC.w < 2.5) {
    // (Brushes at the ends of its twig and of two side shoots: needles bursting forwards from the last of each, every one its own length; from afar their thick of it alone.)
    for (var k: i32 = -1; k < 2 + fr.u_zero; k++) {
      let i: f32 = f32(k);
      var t1_: f32;
      if (k < 0) {
        t1_ = 0.0;
      } else {
        t1_ = tr.u_leafB.x * (0.8 + 0.5 * h_shady(vec2f(i, side + 2.0)));
      }
      let a: f32 = t1_;
      var t2_: f32;
      if (k < 0) {
        t2_ = 1.0;
      } else {
        t2_ = 0.46 + 0.2 * h_shady(vec2f(i, side + 5.0));
      }
      let l: f32 = t2_;
      let way: vec2f = vec2f(cos(a), sin(a));
      let o: vec2f = p - vec2f(select(0.1 + 0.2 * i + 0.12 * side, 0.0, k < 0), 0.0);
      let x: f32 = dot(o, way);
      let e: f32 = abs(dot(o, vec2f(-way.y, way.x)));
      let end: f32 = l - w * 0.92;
      let start: f32 = end - min(0.42 * l, 1.9 * w);
      if (x > 0.0 && x < end && e < 0.0065 * (1.4 - x / l)) {
        *q = vec2f(0.0);
        return 20;
      }
      let foot: f32 = x - 0.8 * e;
      var n: f32 = foot * dens * 1.5;
      var r: f32 = e * 1.28;
      // (Past its end they fan round it.)
      if (foot > end) {
        let turn: f32 = atan2(e, x - end);
        r = length(vec2f(x - end, e));
        n = (end + turn * 0.16) * dens * 1.5 + 40.0;
      }
      if (foot < start || r > w * (0.72 + 0.4 * h_shady(vec2f(floor(n), side + i * 7.0)))) {
        continue;
      }
      if (abs(fract(n) - 0.5) * 2.0 > (0.18 + 0.62 * r / w) * (1.1 - 0.35 * tr.u_leafB.y) * (1.0 - fine) && (fine < 0.5 || r < 0.8 * w)) {
        *q = vec2f(clamp(r / w, 0.0, 1.0), 0.6);
        return select(k * 2 + i32(side), 18, k < 0);
      }
    }
    return -1;
  }
  if (amongNeedles(p.x, p.y, 1.0, w, fine, dens)) {
    return select(18, 20, p.y < 0.006);
  }
  let gap: f32 = 0.82 / tr.u_leafA.x;
  let last: f32 = floor((p.x - 0.08 - 0.5 * gap * side) / gap);
  for (var d: i32 = 0; d < 5 + fr.u_zero; d++) {
    let j: f32 = last - f32(d);
    if (j < 0.0) {
      break;
    }
    if (j >= tr.u_leafA.x) {
      continue;
    }
    let i: f32 = j * 2.0 + side;
    let foot: f32 = 0.08 + gap * (j + 0.5 * side + 0.5 * (h_shady(vec2f(i, 6.7)) - 0.5));
    let a: f32 = tr.u_leafB.x * (0.8 + 0.4 * h_shady(vec2f(i, 4.1)));
    // (Long and short as they come, not a fern's even taper; a cypress's fans even.)
    var t3_: f32;
    if (tr.u_leafC.w > 3.5) {
      t3_ = (0.82 + 0.36 * h_shady(vec2f(i, 9.3))) * (1.0 - 0.78 * foot);
    } else {
      t3_ = (0.55 + 0.85 * h_shady(vec2f(i, 9.3))) * (1.0 - 0.5 * foot);
    }
    let l: f32 = tr.u_leafA.y * t3_;
    let way: vec2f = vec2f(cos(a), sin(a));
    let o: vec2f = p - vec2f(foot, 0.0);
    let s: f32 = dot(o, way) / l;
    let e: f32 = abs(dot(o, vec2f(-way.y, way.x)));
    if (amongNeedles(s, e, l, w * (0.95 - 0.25 * foot), fine, dens)) {
      *q = vec2f(s, e / w);
      return i32(i);
    }
    // (Cords fork again: two or three small ones along each.)
    if (tr.u_leafC.w > 3.5) {
      for (var b: i32 = 0; b < 3; b++) {
        let f: f32 = 0.28 + 0.2 * f32(b);
        let s2: f32 = select(-1.0, 1.0, b % 2 == 0);
        let w2: vec2f = vec2f(cos(a + 0.6 * s2), sin(a + 0.6 * s2));
        let o2: vec2f = o - way * f * l;
        if (amongNeedles(dot(o2, w2) / (0.42 * l), abs(dot(o2, vec2f(-w2.y, w2.x))), 0.42 * l, 0.85 * w, 1.0, dens)) {
          *q = vec2f(s, 0.5);
          return i32(i);
        }
      }
    }
  }
  return -1;
}

// Which leaf of the card a point is in (20: its twig), or -1; q: where on it, along and across.
fn sprayOf_shady(uv: vec2f, q: ptr<function, vec2f>) -> i32 {
  if (tr.u_leafC.w > 0.5) {
    return needlesOf_shady(uv, q);
  }
  let p: vec2f = vec2f(uv.x, abs(uv.y) * tr.u_leafA.w);
  let each: f32 = tr.u_leafA.y;
  let side: f32 = select(1.0, 0.0, uv.y < 0.0);
  *q = vec2f(0.0);
  // (The one at its end; then, of the pairs, only those on this side whose feet are near: a leaf stays on its own side of its twig.)
  *q = vec2f((p.x - 1.0 + each) / each, p.y / each);
  if (inBlade((*q).x, (*q).y)) {
    return 18;
  }
  let gap: f32 = (0.9 - each) / tr.u_leafA.x;
  let last: f32 = floor((p.x - 0.1 - 0.4 * gap * side) / gap);
  for (var d: i32 = 0; d < 4 + fr.u_zero; d++) {
    let j: f32 = last - f32(d);
    if (j < 0.0) {
      break;
    }
    if (j >= tr.u_leafA.x) {
      continue;
    }
    let i: f32 = j * 2.0 + side;
    let h1: f32 = h_shady(vec2f(i, 4.1));
    let h2: f32 = h_shady(vec2f(i, 9.3));
    let a: f32 = 0.94 + 0.24 * (h1 - 0.5);
    let reach: f32 = each * (0.84 + 0.3 * h2) * select(1.0, 0.85, j < 0.5);
    let way: vec2f = vec2f(cos(a), sin(a));
    let o: vec2f = p - vec2f(0.1 + gap * (j + 0.4 * side), 0.0);
    let along: f32 = dot(o, way) / reach;
    let across: f32 = abs(dot(o, vec2f(-way.y, way.x))) / reach;
    if (inBlade(along, across)) {
      *q = vec2f(along, across);
      return i32(i);
    }
  }
  if (p.y < 0.0075 * (1.3 - p.x) && p.x < 1.0 - 0.8 * each) {
    return 20;
  }
  return -1;
}

// What its year makes of a card, by its own number: 2 a fruit, 1 a flower, 0 as it is, -1 fallen. Bark and twigs stay.
fn yearOf_shady(m: i32, k: f32) -> i32 {
  if (!leafy(m)) {
    return 0;
  }
  // (A bud is a flower or a fruit, else nothing; so is a flower's head. Grass blades, an agave's swords, a mushroom never flower themselves, nor
  // any leaf of a look whose flowers are its buds, u_buds: their flowers are their buds.)
  let bud: bool = m == 34 || head(m);
  // (Beards of moss stay all year, on a bare tree too.)
  if (m == 51) {
    return 0;
  }
  if (!bud && (m == 38 || m == 39 || m == 46 || m == 48 || m == 51 || tr.u_budsOf[v_h].x > 0.5)) {
    return select(-1, 0, k < tr.u_shares[v_h].x);
  }
  if (k < tr.u_fruits[v_h].w) {
    return 2;
  }
  if (k < tr.u_fruits[v_h].w + tr.u_blooms[v_h].w) {
    return 1;
  }
  return select(-1, 0, !bud && k < tr.u_shares[v_h].x);
}

// Round heads_shady of flowers, or of berries, in cells along the card.
fn heads_shady(uv: vec2f, cells: vec2f, r: f32) -> bool {
  let g: vec2f = vec2f(uv.x, uv.y * 0.5 + 0.5) * cells;
  let i: vec2f = floor(g);
  let f: vec2f = fract(g) - 0.5;
  let c: vec2f = (vec2f(h_shady(i + 1.3), h_shady(i + 7.9)) - 0.5) * 0.35;
  return length(f - c) > r * (0.8 + 0.4 * h_shady(i + 3.1));
}

fn leafOf_shady(m: i32, uv: vec2f) -> i32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.42);
  if (abs(p.y) < 0.012 * (1.3 - uv.x) && uv.x > 0.02 && uv.x < 0.8) {
    return 9;
  }
  let oak: bool = m == 15;
  // (The pairs' feet along the twig at 0.06, 0.22, 0.38, 0.54; a leaf reaches some 0.22 further along: this pair and the one before.)
  let last: f32 = clamp(floor((uv.x - 0.06) / 0.16), 0.0, 3.0);
  for (var dj: i32 = 0; dj < 2; dj++) {
    let j: f32 = last - f32(dj);
    if (j < 0.0) {
      break;
    }
    for (var s: i32 = 0; s < 2; s++) {
      let i: i32 = i32(j) * 2 + s;
      let h1: f32 = h_shady(vec2f(f32(i), 4.1));
      let h2: f32 = h_shady(vec2f(f32(i), 9.3));
      let d: vec2f = normalize(vec2f(0.62 + 0.3 * (h1 - 0.5), select(-1.0, 1.0, s == 0) * (0.72 + 0.2 * (h2 - 0.5))));
      let l: f32 = 0.36 * (0.88 + 0.24 * h2) * select(1.0 - 0.15 * j / 3.0, 0.9 + 0.2 * j / 3.0, oak);
      if (inLeaf(m, p, vec2f(0.06 + 0.16 * j + 0.05 * f32(s), 0.0), d, l)) {
        return i;
      }
    }
  }
  return select(-1, 8, inLeaf(m, p, vec2f(0.62, 0.0), vec2f(1.0, 0.0), 0.38));
}

// The jungle's big leaves, one a card (the flora's): a feather palm's frond, its leaflets combed forwards from a bare stalk; a fan palm's fan, pleated,
// cut_shady into points to half way; a tree fern's frond, cut_shady three times over into lace; cecropia's hand of deep lobes. Whether a point is off it.
fn offBigLeaf_shady(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 22) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.5);
    return u < 0.08 || v > w || fract(u * 34.0 - v * 2.2) > 0.5;
  }
  if (m == 25) {
    if (v < 0.035) {
      return false;
    }
    let w: f32 = 0.9 * pow(sin(3.1416 * clamp((u - 0.05) / 0.95, 0.0, 1.0)), 0.7) * (1.0 - 0.3 * u);
    return u < 0.05 || v > w || fract(u * 26.0 - v * 0.8) > 0.46 || fract(v * 17.0 + u * 9.0) > 0.68;
  }
  let p: vec2f = vec2f(u, uv.y * 0.8);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x);
  if (m == 24) {
    return r > 0.95 || abs(a) > 1.4 || (r > 0.5 && fract(a * 5.2 + 0.5) < 0.12);
  }
  // (Cecropia's hand round the card's middle, its stalk under it: nine lobes cut_shady nearly to the centre.)
  let c: vec2f = vec2f((u - 0.5) * 2.0, uv.y);
  let rc: f32 = length(c);
  let ac: f32 = atan2(c.y, c.x);
  if (m == 27) {
    return rc > 0.95 * (0.3 + 0.7 * pow(abs(cos(ac * 4.5)), 0.5));
  }
  if (m == 49) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.03) / 0.97, 0.0, 1.0)), 0.35);
    let tear: f32 = floor(u * 11.0);
    return v > w || (v > 0.2 + 0.5 * h_shady(vec2f(tear, 5.0)) && abs(fract(u * 11.0) - 0.5) < 0.04);
  }
  if (m == 50) {
    return v > 0.95 * pow(sin(3.1416 * (0.1 + 0.9 * u)), 0.65) * (1.0 - 0.3 * u) || (u < 0.16 && v < 0.3 * (1.0 - u / 0.16));
  }
  return false;
}

// A banana's paddle, rounded at both ends, torn from its edge towards its midrib in strips; an elephant ear's heart, its two lobes either side of
// the stalk; a beard of moss, strands hanging, ragged at their ends; cast-up weed, forked straps with bladders.
fn offStrips_shady(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 51) {
    return fract(uv.y * 4.0 + 0.3 * sin(u * 9.0)) > 0.55 || u > 0.55 + 0.45 * h_shady(vec2f(floor(uv.y * 4.0 + 0.3 * sin(u * 9.0)), 2.0));
  }
  let x: f32 = clamp(u * 5.0, 0.0, 5.0);
  let cell: f32 = floor(x);
  let strap: f32 = abs(uv.y - (h_shady(vec2f(cell, 1.0)) - 0.5) * 1.2) * 4.0;
  return (strap > 0.5 && length(vec2f(fract(x) - 0.5, strap - 0.9)) > 0.3) || u > 0.98;
}

fn cutFlora_shady(m: i32, uv: vec2f, is: i32) -> bool {
  if (is < 0) {
    return true;
  }
  if (m >= 64) {
    return climbCut_(m, uv, v_k_shady, tr.u_shares[v_h].x);
  }
  if (head(m)) {
    return offHead(m, uv, is);
  }
  // (A bud card's flowers or fruit fewer and bigger: three along it, a cactus's flower, an agave's plate, a grass head's tuft.)
  if (m == 34 && is > 0) {
    return heads_shady(uv, vec2f(3.0, 1.0), select(0.32, 0.44, is == 1));
  }
  if (is == 1) {
    return uv.x < 0.05 || heads_shady(uv, vec2f(5.0, 2.0), 0.4);
  }
  if (is == 2) {
    return uv.x < 0.12 || heads_shady(uv, vec2f(7.0, 2.5), 0.22);
  }
  if (m == 55) {
    var q: vec2f;
    return sprayOf_shady(uv, &q) < 0;
  }
  if (m == 58) {
    return offPlume_shady(uv);
  }
  if (smallLeaves(m)) {
    return leafOf_shady(m, uv) < 0;
  }
  if (m == 51 || m == 52) {
    return offStrips_shady(m, uv);
  }
  // (A lily's pad: round, a notch cut_shady into it from its edge to its middle.)
  if (m == 53) {
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return length(p) > 0.96 || (p.x > 0.0 && abs(p.y) < 0.12 * p.x + 0.01);
  }
  if (bigLeaf(m)) {
    return offBigLeaf_shady(m, uv);
  }
  if (m == 38 || m == 39) {
    return offBlade(m, uv);
  }
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  // Pine needles: a brush, long needles fanning forward from the twig, densest at its end.
  // (Three brushes along a twig, to one side and the other: each a pine's shoot, its needles a few centimetres, not one brush the card's size.)
  if (m == 18) {
    if (abs(uv.y) < 0.035 * (1.0 - 0.5 * u) && u < 0.95) {
      return false;
    }
    let tile: f32 = floor(u * 3.0);
    let uu: f32 = fract(u * 3.0);
    let side: f32 = select(-1.0, 1.0, (tile - 2.0 * floor(tile / 2.0)) < 0.5);
    let vv: f32 = abs((uv.y - side * 0.38) * 1.9);
    let w: f32 = 0.96 * smoothstep(0.0, 0.42, uu) * (1.0 - 0.28 * uu);
    let s: f32 = fract(uu * 6.5 - vv * 1.3);
    return vv > w || (vv > 0.06 && s > 0.42) || uu > 0.985;
  }
  // Larch: soft tufts of needles in a row along a thin twig.
  // (Twelve small tufts on short spurs either side of a thin twig: a larch's, a few centimetres across, not five the card's width.)
  if (m == 19) {
    if (v < 0.03 && u < 0.97) {
      return false;
    }
    let n: f32 = 10.0;
    var i: f32 = floor(u * n);
    let c: f32 = (i + 0.5) / n;
    let side: f32 = select(-1.0, 1.0, (i - 2.0 * floor(i / 2.0)) < 0.5);
    let p: vec2f = vec2f((u - c) * n * 0.8, (uv.y - side * 0.24) * 1.05);
    return length(p) > 0.5 + 0.12 * sin(atan2(p.y, p.x) * 13.0);
  }
  // A bare twig: its stem, and four side twigs forking off it, fine, never thinner than half a pixel: far off, a haze. (Their shadow as fine as they
  // are: laid flat on the ground, a card's pixels are no measure.)
  if (m == 20) {
    let p: vec2f = vec2f(u, uv.y * 0.34);
    let aa: f32 = select(0.45 * fwidth(p.y), 0.0, 1 == 1);
    // (Thinner while its leaves are on, far off too: under them, twigs are hardly seen; bare, they are a haze.)
    let bare: f32 = 1.0 - 0.6 * tr.u_shares[v_h].x;
    if (abs(p.y) < max(mix(0.014, 0.004, u), aa) * bare && u < 0.97) {
      return false;
    }
    for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
      let u0: f32 = 0.16 + 0.19 * f32(i);
      let a: vec2f = vec2f(u0, 0.0);
      let b: vec2f = vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_shady(vec2f(f32(i), 2.0))));
      if (toSegment(p, a, b) < max(mix(0.008, 0.0025, (u - u0) / 0.32), aa) * bare) {
        return false;
      }
    }
    return true;
  }
  return cut_shady(m, uv);
}

var<private> v_blue: vec3f;

var<private> v_orange: vec3f;

const BALLS: array<vec4f, 43> = array<vec4f, 43>(vec4f(0.030664, 0.437576, 0.071421, 0.611582), vec4f(0.0, 0.27, 0.0, 0.62), vec4f(0.0, 0.4, 0.0, 0.6), vec4f(0.0, 0.17, 0.0, 0.72), vec4f(0.0, 0.25, 0.0, 0.7), vec4f(0.0, 0.27, 0.0, 0.6), vec4f(0.0, 0.2, 0.0, 0.68), vec4f(0.0, 0.26, 0.0, 0.72), vec4f(0.0, 0.34, 0.0, 0.74), vec4f(0.027663, 0.287589, 0.044644, 0.700514), vec4f(0.064022, 0.233411, -0.012813, 0.805835), vec4f(0.0, 0.1, 0.0, 0.62), vec4f(0.0, 0.1, 0.0, 0.62), vec4f(-0.004062, 0.5238, -0.026678, 0.769088), vec4f(0.105257, 0.439388, 0.269558, 1.150684), vec4f(0.371808, 0.442561, 0.044799, 1.025886), vec4f(-0.020974, 0.442325, -0.040349, 0.486771), vec4f(-0.246159, 0.548773, 0.331381, 1.339631), vec4f(-0.074154, 0.422694, 0.082357, 2.495841), vec4f(-1.132136, 0.476617, -0.278239, 4.073049), vec4f(-0.008057, 0.474084, -0.028521, 1.924942), vec4f(0.053336, 0.469324, 0.046401, 0.555518), vec4f(0.022832, 0.482223, 0.01466, 0.740808), vec4f(-0.012078, 0.516923, -0.079633, 0.852994), vec4f(0.009658, 0.46743, 0.026029, 0.710292), vec4f(-0.005884, 0.467494, -0.014427, 0.740593), vec4f(0.045817, 0.506086, -0.017553, 0.739803), vec4f(-0.000713, 0.516861, 0.029378, 1.139897), vec4f(0.346948, 0.523854, -0.282525, 2.962489), vec4f(-0.121424, 0.43668, 0.029296, 0.732781), vec4f(0.068429, 0.482194, 0.080875, 0.826701), vec4f(0.039441, 0.479803, 0.000413, 1.772295), vec4f(-0.070913, 0.446782, 0.1399, 1.502577), vec4f(-0.080133, 0.462815, 0.02691, 1.175528), vec4f(0.041201, 0.453242, 0.027451, 1.640084), vec4f(-0.081988, 0.461213, 0.252305, 0.857934), vec4f(0.005798, 0.482495, 0.114614, 1.439221), vec4f(-0.526005, 0.5, -0.275012, 13.496393), vec4f(-0.002194, 0.534072, -0.010499, 0.562448), vec4f(-0.055012, 0.549222, -0.058394, 0.618434), vec4f(-0.028753, 0.492364, -0.004295, 0.505447), vec4f(0.098562, 0.47295, 0.010381, 0.503279), vec4f(0.007771, 0.483219, 0.079884, 10.535892));

fn qAt(p: vec2f) -> vec3f {
  let d: vec2f = p - fr.u_lookEye;
  return fr.u_eyeAxes * vec3f(d.x, -dot(d, d) / 15000000.0, d.y);
}

fn grassyOf(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.35, i == 31), 1.0, i == 29), 1.0, i == 28), 0.5, i == 26), 1.0, i == 24), 0.3, i == 23), 0.5, i == 22), 1.0, i == 21), 0.5, i == 20), 1.0, i == 7), 1.0, i == 6), 1.0, i == 5), 1.0, i == 4), 1.0, i == 2);
}

// How warm it is there now, °C, from its year's mean and half its swing; how much snow lies on it, 0 to 1, as on the ground round it: where that is under freezing
// (glTrial.ts coversHere), all year on ice; but never or always where its ground has it so (thingPlaces.ts LIES).
fn warmNow(mean: f32, half_: f32, south: f32) -> f32 {
  return mean + half_ * select(fr.u_season, -fr.u_season, south > 0.5);
}

fn snowOn(cover: i32, now: f32, lies: i32) -> f32 {
  return select(select(smoothstep(-0.3, 0.3, -1.0 - now), 1.0, cover == 0), f32(lies - 1), lies > 0);
}

// Whether one is there at this season (chance: its own, 0 to 1).
fn thereNow(kind: i32, snow: f32, now: f32, chance: f32) -> bool {
  if (kind == 10 || kind == 11 || kind == 12 || kind == 13 || kind == 14 || kind == 15 || kind == 16 || kind == 17 || kind == 18 || kind == 19 || kind == 20 || kind == 21 || kind == 25 || kind == 29 || kind == 30) {
    if (chance < snow) {
      return false;
    }
    if (kind == 14 || kind == 15 || kind == 16 || kind == 21) {
      return chance < smoothstep(4.0, 9.0, now);
    }
  }
  return true;
}

// How far its model has given way to its picture, so many pixels across: 0 to 1.
fn givenWay(kind: i32, px: f32) -> f32 {
  let at: vec2f = select(select(vec2f(28.0, 22.0), vec2f(60.0, 48.0), kind == 18 || kind == 19), vec2f(13.0, 10.0), kind == 13 || kind == 16 || kind == 21);
  return clamp((at.x - px) / (at.x - at.y), 0.0, 1.0);
}

fn gateLight_1(at: vec3f, blue: vec3f, orange: vec3f) -> vec3f {
  var t1_: vec3f;
  if (gate_.gateOn_.x > 0.5 && length(at) < 100.0) {
    t1_ = blue * shimmer(at) + orange;
  } else {
    t1_ = vec3f(0.0);
  }
  return t1_;
}

var<private> v_k_plant: f32;

var<private> v_leaf: vec3f;

var<private> v_air_plant: vec4f;

var<private> v_shine_plant: vec4f;

const SCALES: array<f32, 43> = array<f32, 43>(0.411353, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0, 0.857143, 0.729061, 0.0, 0.0, 0.0, 2.920312, 2.374875, 0.851588, 7.285714, 3.333333, 10.0, 11.111111, 0.833333, 0.384615, 0.384615, 0.714286, 1.538462, 0.263158, 0.714286, 1.0, 2.222222, 2.0, 3.333333, 1.25, 0.833333, 2.857143, 0.689655, 5.263158, 13.333333, 0.384615, 0.5, 0.25, 0.909091, 5.263158);

fn landOpen_plant(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__plant(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_plant = airAt(at, way, off, 1.0, &through);
  v_shine_plant = vec4f(through, landOpen_plant(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

// From its own frame to the world's: turned, then laid_plant as its ground lies (g: its way up), if it lies (laidOf: the same for whoever walks; A CHANGE TO ONE IS A
// CHANGE TO THE OTHER). A rock came to rest a little aslant, each its own way; where
// the bedrock itself shows, its beds lie the same way all round there, and lean with the slope by half.
fn laid_plant(kind: i32, turn_in: f32, g_in: vec3f) -> mat3x3f {
  var turn = turn_in;
  var g = g_in;
  if (kind == 8) {
    g = normalize(g + vec3f(0.0, 1.0, 0.0));
    turn *= 0.05;
  } else if ((kind >= 1 && kind <= 8)) {
    g = normalize(g + 0.16 * vec3f(sin(7.0 * turn), 0.0, cos(7.0 * turn)));
  }
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  let spin: mat3x3f = mat3x3f(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
  if (!(kind == 1 || kind == 2 || kind == 3 || kind == 4 || kind == 5 || kind == 6 || kind == 7 || kind == 8 || kind == 11 || kind == 12)) {
    return spin;
  }
  let x: vec3f = normalize(vec3f(g.y, -g.x, 0.0));
  return mat3x3f(x, g, cross(x, g)) * spin;
}

fn h_plant(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn vn2_plant(p: vec2f) -> f32 {
  let i: vec2f = floor(p);
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h_plant(i), h_plant(i + vec2f(f32(1), f32(0))), f.x), mix(h_plant(i + vec2f(f32(0), f32(1))), h_plant(i + vec2f(f32(1), f32(1))), f.x), f.y);
}

fn fbm_plant(p: vec2f) -> f32 {
  return 0.55 * vn2_plant(p) + 0.3 * vn2_plant(p * 2.03 + 7.1) + 0.15 * vn2_plant(p * 4.1 + 3.3);
}

fn h3_plant(p: vec3f) -> f32 {
  return fract(sin(dot(p, vec3f(127.1, 311.7, 74.7))) * 43758.5453);
}

fn vn3_plant(p: vec3f) -> f32 {
  let i: vec3f = floor(p);
  var f: vec3f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3_plant(i), h3_plant(i + vec3f(f32(1), f32(0), f32(0))), f.x), mix(h3_plant(i + vec3f(f32(0), f32(1), f32(0))), h3_plant(i + vec3f(f32(1), f32(1), f32(0))), f.x), f.y), mix(mix(h3_plant(i + vec3f(f32(0), f32(0), f32(1))), h3_plant(i + vec3f(f32(1), f32(0), f32(1))), f.x), mix(h3_plant(i + vec3f(f32(0), f32(1), f32(1))), h3_plant(i + vec3f(f32(1), f32(1), f32(1))), f.x), f.y), f.z);
}

fn fbm3_plant(p: vec3f) -> f32 {
  return 0.55 * vn3_plant(p) + 0.3 * vn3_plant(p * 2.03 + 7.1) + 0.15 * vn3_plant(p * 4.1 + 3.3);
}

// Cells in 3D: the gap to the nearest edge, and the cell's own number.
fn vor3_plant(p: vec3f) -> vec2f {
  let i: vec3f = floor(p);
  var d1: f32 = 9.0;
  var d2: f32 = 9.0;
  var id: f32 = 0.0;
  for (var z: i32 = -1; z <= 1 + fr.u_zero; z++) {
    for (var y: i32 = -1; y <= 1 + fr.u_zero; y++) {
      for (var x: i32 = -1; x <= 1 + fr.u_zero; x++) {
        let g: vec3f = vec3f(f32(x), f32(y), f32(z));
        let c: vec3f = g + vec3f(h3_plant(i + g), h3_plant(i + g + 19.7), h3_plant(i + g + 41.3)) * 0.85;
        let d: f32 = length(c - fract(p));
        if (d < d1) {
          d2 = d1;
          d1 = d;
          id = h3_plant(i + g + 5.3);
        } else if (d < d2) {
          d2 = d;
        }
      }
    }
  }
  return vec2f(d2 - d1, id);
}

// Each leaf card cut_plant to its leaf: u along it, v across (-1 to 1).
fn cut_plant(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 12) {
    var w: f32 = pow(max(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.0), 0.75) * (1.0 - 0.35 * u);
    w *= 0.86 + 0.14 * abs(sin(u * 21.0));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 15) {
    let x: f32 = clamp((u - 0.08) / 0.92, 0.0, 1.0);
    var w: f32 = pow(max(sin(3.1416 * x), 0.0), 0.6) * (1.0 - 0.25 * x) * (0.62 + 0.38 * pow(abs(sin(x * 3.1416 * 3.5)), 0.6));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 17) {
    let x: f32 = clamp((u - 0.1) / 0.9, 0.0, 1.0);
    var w: f32 = min(x * 2.2, (1.0 - x) * 1.35) * 0.95;
    w *= 0.88 + 0.12 * abs(sin(x * 30.0));
    return select(v > w, v > 0.06, u < 0.1);
  }
  if (m == 13) {
    var w: f32 = (1.0 - pow(u, 1.4)) * 0.95 + 0.05;
    let s: f32 = fract(u * 6.5 - v * 1.1);
    return v > w || (v > 0.22 && s > 0.58) || u > 0.98;
  }
  return false;
}

// A tree's colour before the light, from its material: at its place in the tree's own frame, m; colour the corner's (the wood's: the way it
// runs); sun the way to the sun in the same frame; n its surface's way (the bark's relief bends it); whether it is a leaf.
fn painted_plant(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>) -> vec3f {
  let n0: vec3f = (*n);
  var col: vec3f = colour;
  *foliage = 0.0;
  if (mat == 7) {
    col = tr.u_bark * (0.9 + 0.18 * fbm_plant(uv * vec2f(8.0, 3.0)));
  }
  if (mat == 28 || mat == 29 || mat == 23) {
    // The wood: the way it runs in the colour; the bark painted_plant in 3D along it.
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    col = tr.u_bark;
    if (mat == 28) {
      // Oak, after the owner's photograph, kept quiet: long narrow ridges up the wood, splitting and joining, soft fissures between, now and then
      // a faint crack across a ridge; the tops a little greyer; hardly any relief.
      var qq: vec3f = q * vec3f(15.0, 15.0, 0.9);
      let t1_: vec2f = 0.35 * vec2f(vn3_plant(q * vec3f(2.0, 2.0, 0.4)), vn3_plant(q * vec3f(2.0, 2.0, 0.4) + 5.0));
      qq.x += t1_.x;
      qq.y += t1_.y;
      let pl: vec2f = vor3_plant(qq);
      let id: f32 = pl.y;
      let along: f32 = q.z * (2.0 + 1.2 * fract(id * 13.7)) + id * 9.0;
      let crack: f32 = smoothstep(0.06, 0.0, abs(fract(along) - 0.5) * 2.0 - 0.9) * step(0.8, fract(id * 7.3 + floor(along) * 0.37));
      let rough: f32 = vn3_plant(q * vec3f(30.0, 30.0, 6.0));
      let H: f32 = smoothstep(0.0, 0.16, pl.x) * (1.0 - 0.3 * crack) * (0.95 + 0.05 * rough);
      let dpx: vec3f = dpdx(at);
      let dpy: vec3f = dpdy(at);
      let r1: vec3f = cross(dpy, (*n));
      let r2: vec3f = cross((*n), dpx);
      let det: f32 = dot(dpx, r1);
      *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * 0.0015);
      let deep: vec3f = tr.u_bark * 0.84;
      let top: vec3f = mix(tr.u_bark * 1.04, vec3f(0.42, 0.39, 0.35), 0.06 + 0.08 * vn3_plant(q * vec3f(3.0, 3.0, 0.8)));
      col = mix(deep, top * (0.97 + 0.05 * rough), H) * (0.97 + 0.06 * id);
      let moss: f32 = smoothstep(1.4, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3_plant(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
      col = mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.6);
    }
    if (mat == 29) {
      // Beech: smooth, cool silver-grey; soft round patches a little lighter or darker, laid_plant where they are on the wood, never streaked along it
      // (streaks swirled at the forks: no marbling, the owner's); a few dark eyes where branches were; faint green algae on the shaded side; moss
      // low down.
      col *= 0.82 + 0.3 * fbm3_plant(at * 1.4);
      col = mix(col, col * 1.15 + vec3f(0.02, 0.025, 0.03), smoothstep(0.56, 0.7, fbm3_plant(at * 2.9 + 4.0)) * 0.6);
      col = mix(col, col * vec3f(0.74, 0.74, 0.74), smoothstep(0.6, 0.72, fbm3_plant(at * 2.2 + 9.0)) * 0.55);
      col *= 0.97 + 0.05 * vn3_plant(at * 16.0);
      let e: vec3f = q * vec3f(2.6, 2.6, 0.9);
      let f: vec3f = fract(e) - 0.5;
      let eye: f32 = step(0.84, h3_plant(floor(e))) * smoothstep(1.05, 0.75, length(f / vec3f(0.3, 0.3, 0.06)));
      col = mix(col, col * 0.5, eye * 0.75);
      let green: f32 = smoothstep(0.58, 0.76, fbm3_plant(at * 1.8 + 2.0)) * smoothstep(0.3, -0.4, dot(n0, sun));
      col = mix(col, col * vec3f(0.88, 0.96, 0.86), green * 0.5);
      col = mix(col, vec3f(0.32, 0.44, 0.18), smoothstep(1.2, 0.0, at.y) * smoothstep(0.5, 0.72, fbm3_plant(at * 4.0)) * 0.7);
    }
    if (mat == 23) {
      // Birch: white, its dashes across, dark marks, black at the foot.
      let dash: f32 = step(0.74, vn3_plant(q * vec3f(9.0, 9.0, 32.0)));
      let mark: f32 = smoothstep(0.66, 0.72, fbm3_plant(q * vec3f(4.0, 4.0, 1.3)));
      let foot: f32 = smoothstep(1.8, 0.2, at.y) * smoothstep(0.35, 0.6, fbm3_plant(q * vec3f(6.0, 6.0, 4.0)));
      col = vec3f(0.9, 0.88, 0.82) * (0.94 + 0.08 * vn3_plant(q * vec3f(14.0, 14.0, 3.0)));
      col = mix(col, vec3f(0.12, 0.11, 0.1), max(max(dash * 0.85, mark), foot));
    }
  }
  if (mat == 15 || mat == 17 || mat == 12) {
    let v: f32 = abs(uv.y);
    col *= 1.0 + 0.1 * smoothstep(0.06, 0.0, v) * step(0.08, uv.x);
    col *= 0.94 + 0.12 * uv.x;
    *foliage = 1.0;
  }
  if (mat == 13) {
    let v: f32 = abs(uv.y);
    col *= 0.9 + 0.2 * uv.x;
    col *= 1.0 + 0.08 * smoothstep(0.05, 0.0, v);
    *foliage = 1.0;
  }
  return col;
}

fn leafy_plant(m: i32) -> bool {
  return m == 60 || m == 62 || m == 63 || m == 55 || m == 12 || m == 15 || m == 17 || m == 13 || m == 18 || m == 19 || m == 21 || m == 22 || m == 24 || m == 25 || m == 26 || m == 27 || m == 34 || m == 38 || m == 39 || head(m) || m == 46 || m == 48 || m == 49 || m == 50 || m == 51 || m == 53;
}

// What its year_plant makes of a card, by its own number: 2 a fruit, 1 a flower, 0 as it is, -1 fallen. Bark and twigs stay.
fn yearOf_plant(m: i32, k: f32) -> i32 {
  if (!leafy_plant(m)) {
    return 0;
  }
  // (A bud is a flower or a fruit, else nothing; so is a flower's head. Grass blades, an agave's swords, a mushroom never flower themselves, nor
  // any leaf of a look whose flowers are its buds, u_buds: their flowers are their buds.)
  let bud: bool = m == 34 || head(m);
  // (Beards of moss stay all year_plant, on a bare tree too.)
  if (m == 51) {
    return 0;
  }
  if (!bud && (m == 38 || m == 39 || m == 46 || m == 48 || m == 51 || tr.u_budsOf[v_h].x > 0.5)) {
    return select(-1, 0, k < tr.u_shares[v_h].x);
  }
  if (k < tr.u_fruits[v_h].w) {
    return 2;
  }
  if (k < tr.u_fruits[v_h].w + tr.u_blooms[v_h].w) {
    return 1;
  }
  return select(-1, 0, !bud && k < tr.u_shares[v_h].x);
}

// Round heads_plant of flowers, or of berries, in cells along the card.
fn heads_plant(uv: vec2f, cells: vec2f, r: f32) -> bool {
  let g: vec2f = vec2f(uv.x, uv.y * 0.5 + 0.5) * cells;
  let i: vec2f = floor(g);
  let f: vec2f = fract(g) - 0.5;
  let c: vec2f = (vec2f(h_plant(i + 1.3), h_plant(i + 7.9)) - 0.5) * 0.35;
  return length(f - c) > r * (0.8 + 0.4 * h_plant(i + 3.1));
}

fn leafOf_plant(m: i32, uv: vec2f) -> i32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.42);
  if (abs(p.y) < 0.012 * (1.3 - uv.x) && uv.x > 0.02 && uv.x < 0.8) {
    return 9;
  }
  let oak: bool = m == 15;
  // (The pairs' feet along the twig at 0.06, 0.22, 0.38, 0.54; a leaf reaches some 0.22 further along: this pair and the one before.)
  let last: f32 = clamp(floor((uv.x - 0.06) / 0.16), 0.0, 3.0);
  for (var dj: i32 = 0; dj < 2; dj++) {
    let j: f32 = last - f32(dj);
    if (j < 0.0) {
      break;
    }
    for (var s: i32 = 0; s < 2; s++) {
      let i: i32 = i32(j) * 2 + s;
      let h1: f32 = h_plant(vec2f(f32(i), 4.1));
      let h2: f32 = h_plant(vec2f(f32(i), 9.3));
      let d: vec2f = normalize(vec2f(0.62 + 0.3 * (h1 - 0.5), select(-1.0, 1.0, s == 0) * (0.72 + 0.2 * (h2 - 0.5))));
      let l: f32 = 0.36 * (0.88 + 0.24 * h2) * select(1.0 - 0.15 * j / 3.0, 0.9 + 0.2 * j / 3.0, oak);
      if (inLeaf(m, p, vec2f(0.06 + 0.16 * j + 0.05 * f32(s), 0.0), d, l)) {
        return i;
      }
    }
  }
  return select(-1, 8, inLeaf(m, p, vec2f(0.62, 0.0), vec2f(1.0, 0.0), 0.38));
}

// The jungle's big leaves, one a card (the flora's): a feather palm's frond, its leaflets combed forwards from a bare stalk; a fan palm's fan, pleated,
// cut_plant into points to half way; a tree fern's frond, cut_plant three times over into lace; cecropia's hand of deep lobes. Whether a point is off it.
fn offBigLeaf_plant(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 22) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.5);
    return u < 0.08 || v > w || fract(u * 34.0 - v * 2.2) > 0.5;
  }
  if (m == 25) {
    if (v < 0.035) {
      return false;
    }
    let w: f32 = 0.9 * pow(sin(3.1416 * clamp((u - 0.05) / 0.95, 0.0, 1.0)), 0.7) * (1.0 - 0.3 * u);
    return u < 0.05 || v > w || fract(u * 26.0 - v * 0.8) > 0.46 || fract(v * 17.0 + u * 9.0) > 0.68;
  }
  let p: vec2f = vec2f(u, uv.y * 0.8);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x);
  if (m == 24) {
    return r > 0.95 || abs(a) > 1.4 || (r > 0.5 && fract(a * 5.2 + 0.5) < 0.12);
  }
  // (Cecropia's hand round the card's middle, its stalk under it: nine lobes cut_plant nearly to the centre.)
  let c: vec2f = vec2f((u - 0.5) * 2.0, uv.y);
  let rc: f32 = length(c);
  let ac: f32 = atan2(c.y, c.x);
  if (m == 27) {
    return rc > 0.95 * (0.3 + 0.7 * pow(abs(cos(ac * 4.5)), 0.5));
  }
  if (m == 49) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.03) / 0.97, 0.0, 1.0)), 0.35);
    let tear: f32 = floor(u * 11.0);
    return v > w || (v > 0.2 + 0.5 * h_plant(vec2f(tear, 5.0)) && abs(fract(u * 11.0) - 0.5) < 0.04);
  }
  if (m == 50) {
    return v > 0.95 * pow(sin(3.1416 * (0.1 + 0.9 * u)), 0.65) * (1.0 - 0.3 * u) || (u < 0.16 && v < 0.3 * (1.0 - u / 0.16));
  }
  return false;
}

// A banana's paddle, rounded at both ends, torn from its edge towards its midrib in strips; an elephant ear's heart, its two lobes either side of
// the stalk; a beard of moss, strands hanging, ragged at their ends; cast-up weed, forked straps with bladders.
fn offStrips_plant(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 51) {
    return fract(uv.y * 4.0 + 0.3 * sin(u * 9.0)) > 0.55 || u > 0.55 + 0.45 * h_plant(vec2f(floor(uv.y * 4.0 + 0.3 * sin(u * 9.0)), 2.0));
  }
  let x: f32 = clamp(u * 5.0, 0.0, 5.0);
  let cell: f32 = floor(x);
  let strap: f32 = abs(uv.y - (h_plant(vec2f(cell, 1.0)) - 0.5) * 1.2) * 4.0;
  return (strap > 0.5 && length(vec2f(fract(x) - 0.5, strap - 0.9)) > 0.3) || u > 0.98;
}

fn cutFlora_plant(m: i32, uv: vec2f, is: i32) -> bool {
  if (is < 0) {
    return true;
  }
  if (m >= 69) {
    return offCholla_(m, uv, v_k_plant);
  }
  if (m >= 60) {
    return offHerb_(m, uv, is);
  }
  if (head(m)) {
    return offHead(m, uv, is);
  }
  // (A bud card's flowers or fruit fewer and bigger: three along it, a cactus's flower, an agave's plate, a grass head's tuft.)
  if (m == 34 && is > 0) {
    return heads_plant(uv, vec2f(3.0, 1.0), select(0.32, 0.44, is == 1));
  }
  if (is == 1) {
    return uv.x < 0.05 || heads_plant(uv, vec2f(5.0, 2.0), 0.4);
  }
  if (is == 2) {
    return uv.x < 0.12 || heads_plant(uv, vec2f(7.0, 2.5), 0.22);
  }
  if (m == 55) {
    return offSpray_(uv);
  }
  if (smallLeaves(m)) {
    return leafOf_plant(m, uv) < 0;
  }
  if (m == 51 || m == 52) {
    return offStrips_plant(m, uv);
  }
  // (A lily's pad: round, a notch cut_plant into it from its edge to its middle.)
  if (m == 53) {
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return length(p) > 0.96 || (p.x > 0.0 && abs(p.y) < 0.12 * p.x + 0.01);
  }
  if (bigLeaf(m)) {
    return offBigLeaf_plant(m, uv);
  }
  if (m == 38 || m == 39) {
    return offBlade(m, uv);
  }
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  // Pine needles: a brush, long needles fanning forward from the twig, densest at its end.
  // (Three brushes along a twig, to one side and the other: each a pine's shoot, its needles a few centimetres, not one brush the card's size.)
  if (m == 18) {
    if (abs(uv.y) < 0.035 * (1.0 - 0.5 * u) && u < 0.95) {
      return false;
    }
    let tile: f32 = floor(u * 3.0);
    let uu: f32 = fract(u * 3.0);
    let side: f32 = select(-1.0, 1.0, (tile - 2.0 * floor(tile / 2.0)) < 0.5);
    let vv: f32 = abs((uv.y - side * 0.38) * 1.9);
    let w: f32 = 0.96 * smoothstep(0.0, 0.42, uu) * (1.0 - 0.28 * uu);
    let s: f32 = fract(uu * 6.5 - vv * 1.3);
    return vv > w || (vv > 0.06 && s > 0.42) || uu > 0.985;
  }
  // Larch: soft tufts of needles in a row along a thin twig.
  // (Twelve small tufts on short spurs either side of a thin twig: a larch's, a few centimetres across, not five the card's width.)
  if (m == 19) {
    if (v < 0.03 && u < 0.97) {
      return false;
    }
    let n: f32 = 10.0;
    var i: f32 = floor(u * n);
    let c: f32 = (i + 0.5) / n;
    let side: f32 = select(-1.0, 1.0, (i - 2.0 * floor(i / 2.0)) < 0.5);
    let p: vec2f = vec2f((u - c) * n * 0.8, (uv.y - side * 0.24) * 1.05);
    return length(p) > 0.5 + 0.12 * sin(atan2(p.y, p.x) * 13.0);
  }
  // A bare twig: its stem, and four side twigs forking off it, fine, never thinner than half a pixel: far off, a haze. (Their shadow as fine as they
  // are: laid_plant flat on the ground, a card's pixels are no measure.)
  if (m == 20) {
    let p: vec2f = vec2f(u, uv.y * 0.34);
    let aa: f32 = select(0.45 * fwidth(p.y), 0.0, 0 == 1);
    // (Thinner while its leaves are on, far off too: under them, twigs are hardly seen; bare, they are a haze.)
    let bare: f32 = 1.0 - 0.6 * tr.u_shares[v_h].x;
    if (abs(p.y) < max(mix(0.014, 0.004, u), aa) * bare && u < 0.97) {
      return false;
    }
    for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
      let u0: f32 = 0.16 + 0.19 * f32(i);
      let a: vec2f = vec2f(u0, 0.0);
      let b: vec2f = vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_plant(vec2f(f32(i), 2.0))));
      if (toSegment(p, a, b) < max(mix(0.008, 0.0025, (u - u0) / 0.32), aa) * bare) {
        return false;
      }
    }
    return true;
  }
  return cut_plant(m, uv);
}

// A leaf's colour at this moment of its year_plant: a flower's, a fruit's, or its own times the season's tone.
fn year_plant(col: vec3f, uv: vec2f, k: f32, is: i32) -> vec3f {
  if (is == 1) {
    return tr.u_blooms[v_h].xyz * (0.86 + 0.2 * uv.x);
  }
  if (is == 2) {
    return tr.u_fruits[v_h].xyz * (0.82 + 0.36 * h_plant(floor(uv * vec2f(7.0, 2.5))));
  }
  return col * mix(tr.u_toneAs[v_h], tr.u_toneBs[v_h], k);
}

// As painted_plant(), with the flora's barks (small scales; a pine's grey plates below, thin orange flakes above), twigs and needles, and the year_plant.
fn paintedFlora_plant(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {
  *foliage = 0.0;
  if (mat == 46) {
    return fungusPaint(uv, colour, k);
  }
  if (mat == 56) {
    return grownBark(at, colour, sun, n);
  }
  if (mat == 55) {
    *foliage = 1.0;
    let tone: f32 = sprayTone_(uv);
    if (tone < 0.0) {
      return colour * -tone;
    }
    return year_plant(colour * tone, uv, k, is);
  }
  if (mat >= 72) {
    return leftPaint_(mat, uv, at, colour, *n, foliage);
  }
  if (mat >= 69) {
    return chollaPaint_(mat, uv, colour, k, foliage);
  }
  if (mat >= 60) {
    *foliage = 1.0;
    return herbHead_(mat, uv, year_plant(herbTone_(mat, uv, colour), uv, k, is), is);
  }
  if (mat == 30 || mat == 31) {
    let n0: vec3f = (*n);
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    let upper: f32 = select(0.0, smoothstep(0.3, 0.55, at.y / max(1.0, tr.u_crown.y + tr.u_crownSize.y)), mat == 31);
    let pl: vec2f = vor3_plant(q * mix(select(vec3f(11.0, 11.0, 6.0), vec3f(5.0, 5.0, 1.7), mat == 31), vec3f(13.0, 13.0, 5.0), upper));
    let H: f32 = smoothstep(0.0, select(0.18, 0.12, mat == 31), pl.x);
    let dpx: vec3f = dpdx(at);
    let dpy: vec3f = dpdy(at);
    let r1: vec3f = cross(dpy, (*n));
    let r2: vec3f = cross((*n), dpx);
    let det: f32 = dot(dpx, r1);
    *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * mix(select(0.0012, 0.003, mat == 31), 0.0005, upper));
    let grey: vec3f = select(tr.u_bark, vec3f(0.37, 0.32, 0.28), mat == 31);
    var col: vec3f = mix(grey * 0.72, grey * (0.96 + 0.14 * pl.y), H);
    col = mix(col, tr.u_bark * (0.9 + 0.2 * pl.y) * (0.9 + 0.15 * vn3_plant(q * vec3f(22.0, 22.0, 5.0))), upper);
    let moss: f32 = smoothstep(1.3, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3_plant(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
    return mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.55);
  }
  if (mat == 20) {
    return colour * (0.82 + 0.3 * uv.x);
  }
  // A palm's or bamboo's ringed trunk (v, metres along it): a darker ring every 22 cm. A mossy bark: moss over most of it, all round.
  if (mat == 32) {
    let d: f32 = abs(fract(uv.y / 0.22) - 0.5);
    return tr.u_bark * (0.92 + 0.14 * fbm_plant(vec2f(uv.x * 3.0, uv.y * 0.6))) * (1.0 - 0.35 * smoothstep(0.43, 0.5, d));
  }
  if (mat == 33) {
    let q: vec3f = at * 9.0;
    let f: f32 = fbm3_plant(q);
    *foliage = 1.0;
    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3_plant(q * 3.0)), smoothstep(0.3, 0.55, f) * 0.8 + 0.12);
  }
  // A cactus's skin: ribs (u: a crest at each whole number), pale stars of spines along their crests every few centimetres; a pad's, dotted
  // all over with them (uv: metres on the pad). Red earth: crumbly, streaked by the rain running down, damp at its foot.
  if (mat == 35 || mat == 36) {
    var skin: vec3f = tr.u_bark * (0.88 + 0.2 * fbm_plant(uv * vec2f(3.0, 1.2)));
    var spine: f32;
    if (mat == 35) {
      let crest: f32 = 1.0 - smoothstep(0.03, 0.12, abs(fract(uv.x + 0.5) - 0.5));
      spine = crest * smoothstep(0.22, 0.08, abs(fract(uv.y / 0.04) - 0.5));
      skin *= 0.86 + 0.14 * crest;
    } else {
      let g: vec2f = fract(uv / 0.035) - 0.5;
      spine = smoothstep(0.16, 0.06, length(g));
    }
    return mix(skin, vec3f(0.86, 0.82, 0.66), spine * 0.6);
  }
  if (mat == 37) {
    let streak: f32 = fbm_plant(vec2f(atan2(at.z, at.x) * 4.0, at.y * 0.4));
    return tr.u_bark * (0.78 + 0.3 * fbm3_plant(at * 3.0)) * (0.9 + 0.18 * streak) * (0.82 + 0.18 * smoothstep(0.0, 0.5, at.y));
  }
  // A flower's head as the year_plant says, a cup's heart yellow. A cushion: tiny rosettes, pink stars over it while the year_plant has flowers. Pale lichen:
  // a grey-white sponge. A mushroom: its cap's colour, white spots on a red one, its gills darker. A fallen trunk's bark, moss on what faces the sky.
  if (head(mat)) {
    *foliage = 1.0;
    var c: vec3f = year_plant(colour, uv, k, is);
    return select(c, mix(c, vec3f(0.95, 0.78, 0.2), smoothstep(0.3, 0.14, length(vec2f((uv.x - 0.5) * 2.0, uv.y)))), mat == 40 && is == 1);
  }
  if (mat == 44) {
    var c: vec3f = tr.u_bark * (0.78 + 0.32 * vn3_plant(at * 70.0)) * (0.9 + 0.15 * fbm3_plant(at * 12.0));
    var t1_: vec3f;
    if (tr.u_blooms[v_h].w > 0.0) {
      t1_ = mix(c, tr.u_blooms[v_h].xyz, herbDots_(at) * min(1.0, tr.u_blooms[v_h].w * 2.0));
    } else {
      t1_ = c;
    }
    return t1_;
  }
  if (mat == 45) {
    return tr.u_bark * (0.72 + 0.36 * fbm3_plant(at * 30.0)) * (0.85 + 0.2 * vn3_plant(at * 95.0));
  }
  // (A glasswort's beads, fleshy, the season's colour: green, then red to purple.)
  if (mat == 48) {
    return year_plant(colour * (0.9 + 0.15 * vn3_plant(at * 40.0)), uv, k, is);
  }
  if (mat == 46) {
    var c: vec3f = colour * (0.9 + 0.15 * fbm_plant(uv * vec2f(6.0, 30.0)));
    if (colour.x > 0.55 && colour.y < 0.3 && (*n).y > 0.3) {
      c = mix(c, vec3f(0.95, 0.93, 0.88), smoothstep(0.62, 0.68, vn3_plant(at * 80.0)));
    }
    return select(c, c * 0.7, (*n).y < -0.3);
  }
  if (mat == 47) {
    let bark: vec3f = tr.u_bark * (0.8 + 0.3 * fbm3_plant(at * vec3f(6.0, 2.0, 6.0)));
    return mix(bark, vec3f(0.24, 0.36, 0.12) * (0.8 + 0.4 * vn3_plant(at * 9.0)), smoothstep(0.25, 0.75, (*n).y + 0.3 * (fbm3_plant(at * 3.0) - 0.5)));
  }
  // Its buds: as the year_plant says, flowers or fruit. An agave's swords paler down their middle, dark at their points; grass green at its foot, straw
  // at its tips.
  if (mat == 34) {
    *foliage = 1.0;
    return year_plant(colour, uv, k, is);
  }
  if (mat == 38) {
    *foliage = 1.0;
    return year_plant(mix(colour * (0.9 + 0.16 * (1.0 - abs(uv.y))), colour * 0.45, smoothstep(0.88, 0.99, uv.x)), uv, k, is);
  }
  // (A blade redder than green is a dead one: the season does not turn it.)
  if (mat == 39) {
    *foliage = 1.0;
    var c: vec3f = mix(colour, colour * vec3f(1.35, 1.25, 0.75), 0.6 * uv.x * uv.x);
    var t2_: vec3f;
    if (colour.x > colour.y) {
      t2_ = c;
    } else {
      t2_ = year_plant(c, uv, k, is);
    }
    return t2_;
  }
  // Beards of moss grey-green, paler at their ends; cast-up weed dark and wet-shining, its card's own colour.
  if (mat == 51) {
    *foliage = 1.0;
    return year_plant(colour * (0.85 + 0.3 * uv.x), uv, k, is);
  }
  // The mats' own stone, banded like an onion (its bands straight and faint, uneven: never a marbled swirl, the owner's rule); the living mat on
  // what faces the sky, its share the season's (u_leaves): thick and bright in the warm season, grey and cracked in the dry; its colour the
  // corner's times the season's tone.
  if (mat == 54) {
    let band: f32 = 0.5 + 0.3 * sin(at.y * 170.0) + 0.2 * sin(at.y * 61.0 + 1.3);
    let stone: vec3f = tr.u_bark * (0.9 + 0.1 * band) * (0.9 + 0.12 * fbm3_plant(at * 4.0));
    let top: f32 = smoothstep(0.25, 0.75, (*n).y) * smoothstep(1.0 - tr.u_shares[v_h].x, 1.25 - tr.u_shares[v_h].x, 0.55 + 0.45 * fbm3_plant(at * 5.0));
    var t3_: f32;
    if (tr.u_shares[v_h].x < 0.6) {
      t3_ = smoothstep(0.05, 0.0, abs(fract(fbm3_plant(at * 9.0) * 4.0) - 0.5));
    } else {
      t3_ = 0.0;
    }
    let crack: f32 = t3_;
    return mix(stone, colour * mix(tr.u_toneAs[v_h], tr.u_toneBs[v_h], 0.5) * (0.8 + 0.3 * vn3_plant(at * 30.0)), top * (1.0 - 0.7 * crack));
  }
  if (mat == 53) {
    *foliage = 1.0;
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return year_plant(colour * (0.85 + 0.15 * length(p) + 0.08 * sin(atan2(p.y, p.x) * 14.0)), uv, k, is);
  }
  if (mat == 52) {
    return colour * (0.8 + 0.3 * vn3_plant(at * 20.0));
  }
  // A banana's midrib pale; an elephant ear's veins.
  if (mat == 49 || mat == 50) {
    *foliage = 1.0;
    let rib: f32 = select(smoothstep(0.05, 0.0, abs(abs(uv.y) - 0.5 * uv.x) * (1.0 - uv.x)) * 0.5, smoothstep(0.07, 0.03, abs(uv.y)), mat == 49);
    return year_plant(mix(colour * (0.88 + 0.2 * uv.x), colour * 1.45 + 0.08, rib), uv, k, is);
  }
  // The big leaves: paler towards their tips, a fan's pleats in light and shade.
  if (bigLeaf(mat)) {
    *foliage = 1.0;
    let pleat: f32 = select(1.0, 0.9 + 0.2 * abs(sin(atan2(uv.y * 0.8, uv.x) * 26.0)), mat == 24);
    return year_plant(colour * (0.86 + 0.22 * uv.x) * pleat, uv, k, is);
  }
  if (mat == 18 || mat == 19) {
    *foliage = 1.0;
    return year_plant(colour * (0.88 + 0.22 * uv.x) * (1.0 + 0.08 * smoothstep(0.05, 0.0, abs(uv.y))), uv, k, is);
  }
  // (Its leaves each a little lighter or darker, its twig darker.)
  if (smallLeaves(mat)) {
    *foliage = 1.0;
    let i: i32 = leafOf_plant(mat, uv);
    var t4_: vec3f;
    if (i == 9) {
      t4_ = colour * 0.62;
    } else {
      t4_ = colour * (0.86 + 0.26 * h_plant(vec2f(f32(i), 1.7)));
    }
    return year_plant(t4_, uv, k, is);
  }
  var col: vec3f = painted_plant(mat, uv, at, colour, sun, n, foliage);
  var t5_: vec3f;
  if ((*foliage) > 0.5) {
    t5_ = year_plant(col, uv, k, is);
  } else {
    t5_ = col;
  }
  return t5_;
}

fn litLight_plant(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = fr.u_ambient * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + fr.u_direct * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * fr.u_direct * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * fr.u_direct * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * fr.u_groundLight * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

fn litBy_plant(col: vec3f, facing: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  return richer(litLight_plant(col, litFacing(facing, foliage), up, foliage, ao, through, open_));
}

fn litTree_plant(col: vec3f, n: vec3f, foliage: f32, ao: f32, way: vec3f, open_: f32) -> vec3f {
  return litBy_plant(col, dot(n, fr.u_sunTo), n.y, foliage, ao, max(dot(way, fr.u_sunTo), 0.0), open_);
}

fn lampsOn_1_plant(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn lampsOn_2_plant(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_plant(rel, n, wrap, gateLight_2(at, n));
}

// How many pixels a metre is, a metre from the eye (0: all of it drawn, however far).
var<private> v_k_plantshade: f32;

// From its own frame to the world's: turned, then laid_plantshade as its ground lies (g: its way up), if it lies (laidOf: the same for whoever walks; A CHANGE TO ONE IS A
// CHANGE TO THE OTHER). A rock came to rest a little aslant, each its own way; where
// the bedrock itself shows, its beds lie the same way all round there, and lean with the slope by half.
fn laid_plantshade(kind: i32, turn_in: f32, g_in: vec3f) -> mat3x3f {
  var turn = turn_in;
  var g = g_in;
  if (kind == 8) {
    g = normalize(g + vec3f(0.0, 1.0, 0.0));
    turn *= 0.05;
  } else if ((kind >= 1 && kind <= 8)) {
    g = normalize(g + 0.16 * vec3f(sin(7.0 * turn), 0.0, cos(7.0 * turn)));
  }
  let c: f32 = cos(turn);
  let s: f32 = sin(turn);
  let spin: mat3x3f = mat3x3f(c, 0.0, s, 0.0, 1.0, 0.0, -s, 0.0, c);
  if (!(kind == 1 || kind == 2 || kind == 3 || kind == 4 || kind == 5 || kind == 6 || kind == 7 || kind == 8 || kind == 11 || kind == 12)) {
    return spin;
  }
  let x: vec3f = normalize(vec3f(g.y, -g.x, 0.0));
  return mat3x3f(x, g, cross(x, g)) * spin;
}

fn h_plantshade(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

// Each leaf card cut_plantshade to its leaf: u along it, v across (-1 to 1).
fn cut_plantshade(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 12) {
    var w: f32 = pow(max(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.0), 0.75) * (1.0 - 0.35 * u);
    w *= 0.86 + 0.14 * abs(sin(u * 21.0));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 15) {
    let x: f32 = clamp((u - 0.08) / 0.92, 0.0, 1.0);
    var w: f32 = pow(max(sin(3.1416 * x), 0.0), 0.6) * (1.0 - 0.25 * x) * (0.62 + 0.38 * pow(abs(sin(x * 3.1416 * 3.5)), 0.6));
    return select(v > w, v > 0.07, u < 0.08);
  }
  if (m == 17) {
    let x: f32 = clamp((u - 0.1) / 0.9, 0.0, 1.0);
    var w: f32 = min(x * 2.2, (1.0 - x) * 1.35) * 0.95;
    w *= 0.88 + 0.12 * abs(sin(x * 30.0));
    return select(v > w, v > 0.06, u < 0.1);
  }
  if (m == 13) {
    var w: f32 = (1.0 - pow(u, 1.4)) * 0.95 + 0.05;
    let s: f32 = fract(u * 6.5 - v * 1.1);
    return v > w || (v > 0.22 && s > 0.58) || u > 0.98;
  }
  return false;
}

fn leafy_plantshade(m: i32) -> bool {
  return m == 60 || m == 62 || m == 63 || m == 55 || m == 12 || m == 15 || m == 17 || m == 13 || m == 18 || m == 19 || m == 21 || m == 22 || m == 24 || m == 25 || m == 26 || m == 27 || m == 34 || m == 38 || m == 39 || head(m) || m == 46 || m == 48 || m == 49 || m == 50 || m == 51 || m == 53;
}

// What its year makes of a card, by its own number: 2 a fruit, 1 a flower, 0 as it is, -1 fallen. Bark and twigs stay.
fn yearOf_plantshade(m: i32, k: f32) -> i32 {
  if (!leafy_plantshade(m)) {
    return 0;
  }
  // (A bud is a flower or a fruit, else nothing; so is a flower's head. Grass blades, an agave's swords, a mushroom never flower themselves, nor
  // any leaf of a look whose flowers are its buds, u_buds: their flowers are their buds.)
  let bud: bool = m == 34 || head(m);
  // (Beards of moss stay all year, on a bare tree too.)
  if (m == 51) {
    return 0;
  }
  if (!bud && (m == 38 || m == 39 || m == 46 || m == 48 || m == 51 || tr.u_budsOf[v_h].x > 0.5)) {
    return select(-1, 0, k < tr.u_shares[v_h].x);
  }
  if (k < tr.u_fruits[v_h].w) {
    return 2;
  }
  if (k < tr.u_fruits[v_h].w + tr.u_blooms[v_h].w) {
    return 1;
  }
  return select(-1, 0, !bud && k < tr.u_shares[v_h].x);
}

// Round heads_plantshade of flowers, or of berries, in cells along the card.
fn heads_plantshade(uv: vec2f, cells: vec2f, r: f32) -> bool {
  let g: vec2f = vec2f(uv.x, uv.y * 0.5 + 0.5) * cells;
  let i: vec2f = floor(g);
  let f: vec2f = fract(g) - 0.5;
  let c: vec2f = (vec2f(h_plantshade(i + 1.3), h_plantshade(i + 7.9)) - 0.5) * 0.35;
  return length(f - c) > r * (0.8 + 0.4 * h_plantshade(i + 3.1));
}

fn leafOf_plantshade(m: i32, uv: vec2f) -> i32 {
  let p: vec2f = vec2f(uv.x, uv.y * 0.42);
  if (abs(p.y) < 0.012 * (1.3 - uv.x) && uv.x > 0.02 && uv.x < 0.8) {
    return 9;
  }
  let oak: bool = m == 15;
  // (The pairs' feet along the twig at 0.06, 0.22, 0.38, 0.54; a leaf reaches some 0.22 further along: this pair and the one before.)
  let last: f32 = clamp(floor((uv.x - 0.06) / 0.16), 0.0, 3.0);
  for (var dj: i32 = 0; dj < 2; dj++) {
    let j: f32 = last - f32(dj);
    if (j < 0.0) {
      break;
    }
    for (var s: i32 = 0; s < 2; s++) {
      let i: i32 = i32(j) * 2 + s;
      let h1: f32 = h_plantshade(vec2f(f32(i), 4.1));
      let h2: f32 = h_plantshade(vec2f(f32(i), 9.3));
      let d: vec2f = normalize(vec2f(0.62 + 0.3 * (h1 - 0.5), select(-1.0, 1.0, s == 0) * (0.72 + 0.2 * (h2 - 0.5))));
      let l: f32 = 0.36 * (0.88 + 0.24 * h2) * select(1.0 - 0.15 * j / 3.0, 0.9 + 0.2 * j / 3.0, oak);
      if (inLeaf(m, p, vec2f(0.06 + 0.16 * j + 0.05 * f32(s), 0.0), d, l)) {
        return i;
      }
    }
  }
  return select(-1, 8, inLeaf(m, p, vec2f(0.62, 0.0), vec2f(1.0, 0.0), 0.38));
}

// The jungle's big leaves, one a card (the flora's): a feather palm's frond, its leaflets combed forwards from a bare stalk; a fan palm's fan, pleated,
// cut_plantshade into points to half way; a tree fern's frond, cut_plantshade three times over into lace; cecropia's hand of deep lobes. Whether a point is off it.
fn offBigLeaf_plantshade(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 22) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.08) / 0.92, 0.0, 1.0)), 0.5);
    return u < 0.08 || v > w || fract(u * 34.0 - v * 2.2) > 0.5;
  }
  if (m == 25) {
    if (v < 0.035) {
      return false;
    }
    let w: f32 = 0.9 * pow(sin(3.1416 * clamp((u - 0.05) / 0.95, 0.0, 1.0)), 0.7) * (1.0 - 0.3 * u);
    return u < 0.05 || v > w || fract(u * 26.0 - v * 0.8) > 0.46 || fract(v * 17.0 + u * 9.0) > 0.68;
  }
  let p: vec2f = vec2f(u, uv.y * 0.8);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x);
  if (m == 24) {
    return r > 0.95 || abs(a) > 1.4 || (r > 0.5 && fract(a * 5.2 + 0.5) < 0.12);
  }
  // (Cecropia's hand round the card's middle, its stalk under it: nine lobes cut_plantshade nearly to the centre.)
  let c: vec2f = vec2f((u - 0.5) * 2.0, uv.y);
  let rc: f32 = length(c);
  let ac: f32 = atan2(c.y, c.x);
  if (m == 27) {
    return rc > 0.95 * (0.3 + 0.7 * pow(abs(cos(ac * 4.5)), 0.5));
  }
  if (m == 49) {
    if (v < 0.05) {
      return false;
    }
    let w: f32 = 0.95 * pow(sin(3.1416 * clamp((u - 0.03) / 0.97, 0.0, 1.0)), 0.35);
    let tear: f32 = floor(u * 11.0);
    return v > w || (v > 0.2 + 0.5 * h_plantshade(vec2f(tear, 5.0)) && abs(fract(u * 11.0) - 0.5) < 0.04);
  }
  if (m == 50) {
    return v > 0.95 * pow(sin(3.1416 * (0.1 + 0.9 * u)), 0.65) * (1.0 - 0.3 * u) || (u < 0.16 && v < 0.3 * (1.0 - u / 0.16));
  }
  return false;
}

// A banana's paddle, rounded at both ends, torn from its edge towards its midrib in strips; an elephant ear's heart, its two lobes either side of
// the stalk; a beard of moss, strands hanging, ragged at their ends; cast-up weed, forked straps with bladders.
fn offStrips_plantshade(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 51) {
    return fract(uv.y * 4.0 + 0.3 * sin(u * 9.0)) > 0.55 || u > 0.55 + 0.45 * h_plantshade(vec2f(floor(uv.y * 4.0 + 0.3 * sin(u * 9.0)), 2.0));
  }
  let x: f32 = clamp(u * 5.0, 0.0, 5.0);
  let cell: f32 = floor(x);
  let strap: f32 = abs(uv.y - (h_plantshade(vec2f(cell, 1.0)) - 0.5) * 1.2) * 4.0;
  return (strap > 0.5 && length(vec2f(fract(x) - 0.5, strap - 0.9)) > 0.3) || u > 0.98;
}

fn cutFlora_plantshade(m: i32, uv: vec2f, is: i32) -> bool {
  if (is < 0) {
    return true;
  }
  if (m >= 69) {
    return offChollaShade_(m, uv, v_k_plantshade);
  }
  if (m >= 60) {
    return offHerb_(m, uv, is);
  }
  if (head(m)) {
    return offHead(m, uv, is);
  }
  // (A bud card's flowers or fruit fewer and bigger: three along it, a cactus's flower, an agave's plate, a grass head's tuft.)
  if (m == 34 && is > 0) {
    return heads_plantshade(uv, vec2f(3.0, 1.0), select(0.32, 0.44, is == 1));
  }
  if (is == 1) {
    return uv.x < 0.05 || heads_plantshade(uv, vec2f(5.0, 2.0), 0.4);
  }
  if (is == 2) {
    return uv.x < 0.12 || heads_plantshade(uv, vec2f(7.0, 2.5), 0.22);
  }
  if (m == 55) {
    return offSprayShade_(uv);
  }
  if (smallLeaves(m)) {
    return leafOf_plantshade(m, uv) < 0;
  }
  if (m == 51 || m == 52) {
    return offStrips_plantshade(m, uv);
  }
  // (A lily's pad: round, a notch cut_plantshade into it from its edge to its middle.)
  if (m == 53) {
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return length(p) > 0.96 || (p.x > 0.0 && abs(p.y) < 0.12 * p.x + 0.01);
  }
  if (bigLeaf(m)) {
    return offBigLeaf_plantshade(m, uv);
  }
  if (m == 38 || m == 39) {
    return offBlade(m, uv);
  }
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  // Pine needles: a brush, long needles fanning forward from the twig, densest at its end.
  // (Three brushes along a twig, to one side and the other: each a pine's shoot, its needles a few centimetres, not one brush the card's size.)
  if (m == 18) {
    if (abs(uv.y) < 0.035 * (1.0 - 0.5 * u) && u < 0.95) {
      return false;
    }
    let tile: f32 = floor(u * 3.0);
    let uu: f32 = fract(u * 3.0);
    let side: f32 = select(-1.0, 1.0, (tile - 2.0 * floor(tile / 2.0)) < 0.5);
    let vv: f32 = abs((uv.y - side * 0.38) * 1.9);
    let w: f32 = 0.96 * smoothstep(0.0, 0.42, uu) * (1.0 - 0.28 * uu);
    let s: f32 = fract(uu * 6.5 - vv * 1.3);
    return vv > w || (vv > 0.06 && s > 0.42) || uu > 0.985;
  }
  // Larch: soft tufts of needles in a row along a thin twig.
  // (Twelve small tufts on short spurs either side of a thin twig: a larch's, a few centimetres across, not five the card's width.)
  if (m == 19) {
    if (v < 0.03 && u < 0.97) {
      return false;
    }
    let n: f32 = 10.0;
    var i: f32 = floor(u * n);
    let c: f32 = (i + 0.5) / n;
    let side: f32 = select(-1.0, 1.0, (i - 2.0 * floor(i / 2.0)) < 0.5);
    let p: vec2f = vec2f((u - c) * n * 0.8, (uv.y - side * 0.24) * 1.05);
    return length(p) > 0.5 + 0.12 * sin(atan2(p.y, p.x) * 13.0);
  }
  // A bare twig: its stem, and four side twigs forking off it, fine, never thinner than half a pixel: far off, a haze. (Their shadow as fine as they
  // are: laid_plantshade flat on the ground, a card's pixels are no measure.)
  if (m == 20) {
    let p: vec2f = vec2f(u, uv.y * 0.34);
    let aa: f32 = select(0.45 * fwidth(p.y), 0.0, 1 == 1);
    // (Thinner while its leaves are on, far off too: under them, twigs are hardly seen; bare, they are a haze.)
    let bare: f32 = 1.0 - 0.6 * tr.u_shares[v_h].x;
    if (abs(p.y) < max(mix(0.014, 0.004, u), aa) * bare && u < 0.97) {
      return false;
    }
    for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
      let u0: f32 = 0.16 + 0.19 * f32(i);
      let a: vec2f = vec2f(u0, 0.0);
      let b: vec2f = vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_plantshade(vec2f(f32(i), 2.0))));
      if (toSegment(p, a, b) < max(mix(0.008, 0.0025, (u - u0) / 0.32), aa) * bare) {
        return false;
      }
    }
    return true;
  }
  return cut_plantshade(m, uv);
}

var<private> v_own_gate: vec2f;

// Where it is on the face it is on.
var<private> v_grain_gate: vec2f;

var<private> v_part: vec2i;

var<private> v_world: vec3f;

var<private> v_air_gate: vec4f;

var<private> v_shine_gate: vec4f;

fn seen_gate(at: vec3f) -> vec4f {
  return dr.u_see * vec4f(at - fr.u_eyeAt, 1.0);
}

fn slid(p: vec2f, moves: i32) -> vec2f {
  return p + vec2f(0.0, select(select(0.0, gt.u_slid.y, moves == 2), gt.u_slid.x, moves == 1));
}

fn turned_gate(p: vec2f) -> vec2f {
  return vec2f(p.x * gt.u_turn.x + p.y * gt.u_turn.y, p.y * gt.u_turn.x - p.x * gt.u_turn.y);
}

fn placed_gate(p: vec3f) -> vec4f {
  return seen_gate((gt.u_place * vec4f(p * 3.300, 1.0)).xyz);
}

fn swung(p: vec2f) -> vec2f {
  return vec2f(p.x * gt.u_swung.x + p.y * gt.u_swung.y, p.y * gt.u_swung.x - p.x * gt.u_swung.y);
}

// (As lib/gateSpill.ts discOn.)
fn discOn(p: vec3f, n: vec3f) -> f32 {
  var e: f32 = 0.0;
  for (var i: i32 = 0; i < 7; i++) {
    let r: f32 = sqrt((f32(i) + 0.5) / 7.0) * 2.600;
    let a: f32 = f32(i) * 2.39996;
    var v: vec3f = vec3f(cos(a) * r, gt.u_disc.w + sin(a) * r, 0.0);
    let shows: f32 = step(gt.u_low, v.y);
    v -= p;
    let d2: f32 = dot(v, v) + 0.5;
    e += shows * max(0.0, dot(n, v)) * (abs(v.z) + 0.35) / (d2 * d2);
  }
  return min(1.0, e * 0.9661);
}

// The event horizon's and the kawoosh's light (times shimmer there), then the chevrons'.
fn spillAt(p: vec3f, n: vec3f, blue: ptr<function, vec3f>, orange: ptr<function, vec3f>) {
  *blue = gt.u_disc.xyz * discOn(p, n);
  if (gt.u_plume.y > 0.0) {
    let v: vec3f = vec3f(0.0, gt.u_disc.w, gt.u_plume.x) - p;
    let d2: f32 = dot(v, v);
    // (A big soft lamp: it reaches a little round what faces away. The ring and its disc hide half of it from behind them.)
    let faces: f32 = max(0.0, (dot(n, v) / sqrt(d2 + 0.01) + 0.25) / 1.25);
    *blue += gt.u_plumeLight * faces * gt.u_plume.y * gt.u_plume.y / (gt.u_plume.y * gt.u_plume.y + d2) * select(1.0, 0.5, p.z < 0.0);
  }
  *blue *= 12.0;
  *orange = vec3f(0.0);
  for (var i: i32 = 0; i < gt.u_lampCount; i++) {
    let v: vec3f = gt.u_lamps[i] - p;
    let d2: f32 = dot(v, v);
    *orange += gt.u_orange * max(0.0, 0.3 + 0.7 * dot(n, v) / sqrt(d2 + 0.01)) / (1.0 + d2 / (0.35 * gt.u_shares.x));
  }
}

fn landOpen_gate(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__gate(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_gate = airAt(at, way, off, 1.0, &through);
  v_shine_gate = vec4f(through, landOpen_gate(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

fn hash_gate(n: f32) -> f32 {
  return fract(sin(n * 127.1) * 43758.5453);
}

fn past_gate(v: f32, edge: f32) -> f32 {
  let w: f32 = max(fwidth(v), 1e-5);
  return smoothstep(edge - 0.5 * w, edge + 0.5 * w, v);
}

// How much of the light a place has: none under the frame's lip, or where a chevron stands before it.
fn open__gate(p: vec3f, from_: vec3f) -> f32 {
  let way: vec2f = from_.xy / from_.z;
  // (The lip's is short: the sky's light is broad.)
  let under: f32 = past_gate(length(p.xy + way * 0.6 * (0.04550 - p.z)), 0.91100) * step(p.z, 0.04450) * step(length(p.xy), 0.91100);
  // (The V leans: how high its edge is, so far out.)
  let high: f32 = 0.03950 + (length(p.xy) - 0.87260) * 0.24300;
  let q: vec2f = p.xy + way * max(0.0, high - p.z);
  let ninth: f32 = 0.69813;
  var a: f32 = atan2(q.x, q.y);
  let which: f32 = floor(a / ninth + 0.5);
  a -= ninth * which;
  let c: vec2f = length(q) * vec2f(abs(sin(a)), cos(a)) + vec2f(0.0, select(0.0, gt.u_down, which == 0.0));
  let edge: f32 = 0.02000 + (c.y - 0.87260) * 0.60461;
  let behind: f32 = past_gate(edge - c.x, 0.0) * past_gate(c.y, 0.87260) * step(c.y, 1.03) * step(length(p.xy), 1.0) * step(p.z, high - 0.003) * step(0.82660, length(p.xy));
  return 1.0 - max(under, behind);
}

// Up to three straight-cut patches, as on the DHD's keys, fainter.
fn patina(c_in: vec3f, q: vec2f, seed: f32, size: f32, much: f32) -> vec3f {
  var c = c_in;
  let w: f32 = 0.5 * (fwidth(q.x) + fwidth(q.y));
  for (var i: i32 = 0; i < 3; i++) {
    let h: f32 = seed + f32(i) * 11.3;
    let a: f32 = hash_gate(h + 0.1) * 6.2832;
    let which: f32 = hash_gate(h + 0.3);
    c *= mix(vec3f(1.0), gt.u_patch[select(select(2, 1, which < 0.7), 0, which < 0.45)], much * smoothstep(-w, w, dot(q, vec2f(cos(a), sin(a))) - size * (0.1 + hash_gate(h + 0.5))));
  }
  return c;
}

// Little patches cut straight, each its own tone, as on galvanised steel: 0 to 1; w: how much of one a pixel is.
fn spangle(p: vec2f, w: f32) -> f32 {
  let c: vec2f = floor(p);
  var near: vec2f = vec2f(9.0);
  var tone: vec2f = vec2f(0.5);
  for (var i: i32 = 0; i < 9; i++) {
    let g: vec2f = c + vec2f(f32(i % 3), f32(i / 3)) - 1.0;
    let h: f32 = hash_gate(g.x * 1.31 + g.y * 17.17);
    let d: f32 = length(g + vec2f(h, hash_gate(h * 61.7 + 0.3)) - p);
    if (d < near.x) {
      near = vec2f(d, near.x);
      tone = vec2f(h, tone.x);
    } else if (d < near.y) {
      near.y = d;
      tone.y = h;
    }
  }
  return mix(0.5 * (tone.x + tone.y), tone.x, smoothstep(0.0, 1.4 * w, near.y - near.x));
}

fn openAt_gate(at: vec3f, n: vec3f) -> f32 {
  var open__gate: f32 = 1.0;
  mapped_ = 0.0;
  if (fr.u_shaded < 0.5) {
    return open__gate;
  }
  let q: vec3f = (fr.u_sunsee * vec4f(at + n * 0.03, 1.0)).xyz * 0.5 + 0.5;
  let in1: f32 = smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0);
  if (in1 < 1.0) {
    let q2: vec3f = (fr.u_sunsee2 * vec4f(at + n * 0.15, 1.0)).xyz * 0.5 + 0.5;
    let in2: f32 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
    if (in2 > 0.0) {
      open__gate = mix(1.0, shadowAt_sunMap2(q2, 1.0 / 2048.0, 0.0012), in2);
    }
    mapped_ = in2;
  }
  mapped_ = max(mapped_, in1);
  if (in1 > 0.0) {
    open__gate = mix(open__gate, shadowAt_sunMap(q, 1.0 / 4096.0, 0.00012), in1);
  }
  let q3: vec3f = (fr.u_sunsee3 * vec4f(at + n * 0.02, 1.0)).xyz * 0.5 + 0.5;
  if (all((q3 > vec3f(0.01))) && all((q3 < vec3f(0.99)))) {
    open__gate = min(open__gate, shadowAt_sunMap3(q3, 1.0 / 1024.0, 0.0003));
  }
  return open__gate;
}

fn stone_gate(at: vec3f, eye: vec3f, c: vec3f, n: vec3f, open__gate: f32, sky_: f32) -> vec3f {
  let to: vec3f = normalize(vec3f(eye.x - at.x, 0.0, eye.z - at.z));
  let sky: vec3f = normalize(to * 0.6 + vec3f(-0.2 * to.z, 0.8, 0.2 * to.x));
  let shade: f32 = clamp(1.04 + 0.95 * (dot(n, sky) - 0.6), 0.45, 1.35);
  let sun: f32 = clamp(1.0 + 1.0 * (dot(n, fr.u_sunTo) - 0.62), 0.55, 1.4);
  // (Its shade the sky's light alone, blue as the air makes it; the sun's added where it falls, as much as faces it straight at most: docs/real-sky-plan/05
  // phase 2. Before, the 2D's: the shade lit by all of the light, sun too, tinted blue by hand.)
  // (And the sunlit ground's, as much as it faces the ground: on an airless world all the shade has.)
  let shaded: vec3f = fr.u_ambient * shade * sky_ + fr.u_groundLight * (0.5 - 0.5 * n.y);
  return c * (shaded + fr.u_direct * 0.725 * sun * open__gate * edge(dot(n, fr.u_sunTo) - 0.04, 0.02));
}

fn lampsOn_1_gate(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn footHash(p: vec2f) -> f32 {
  var q: vec3f = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

fn footNoise(p: vec2f) -> f32 {
  let i: vec2f = floor(p);
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(footHash(i), footHash(i + vec2f(1.0, 0.0)), f.x), mix(footHash(i + vec2f(0.0, 1.0)), footHash(i + vec2f(1.0, 1.0)), f.x), f.y);
}

// (Read across its faces whichever way they stand: the sideways and the height together, never in streaks down a wall.)
fn footAt(at: vec3f, size: f32) -> f32 {
  return 0.5 * footNoise(vec2f(at.x + 0.6 * at.z, at.y + 0.3 * at.z) * size) + 0.5 * footNoise(vec2f(at.z - 0.6 * at.x, at.y - 0.3 * at.x) * size + 17.0);
}

// (hollow: how shut in a place of it is, 0 open to the sky, 1 deep in a groove, a glyph, a corner: what the wind and rain leave there stays.)
fn footed_gate(c: vec3f, at: vec3f, up: f32, high: f32, hollow: f32) -> vec3f {
  let over: f32 = at.y - gt.u_foot.w;
  // (Wholly its ground at the very base; up from it less and less, ragged at every size, higher in its hollows; a few flecks higher, splashed.)
  let e: f32 = over / high + 0.35 * (footAt(at, 3.0) - 0.5) + 0.175 * (footAt(at, 11.0) - 0.5) - 0.6 * hollow;
  var k: f32 = pow(1.0 - clamp(e, 0.0, 1.0), 1.6);
  k = max(k, (1.0 - smoothstep(0.0, 0.25 * high, over)));
  k = max(k, 0.6 * smoothstep(0.78, 0.86, footAt(at, 31.0)) * (1.0 - smoothstep(0.0, 1.3 * high, over)));
  // (Darker where it is thickest, as packed soil is; uneven as the ground.)
  let ground: vec3f = gt.u_foot.xyz * (0.66 + 0.3 * footAt(at, 5.0)) * mix(1.0, 0.8, k * k) * mix(1.0, 0.75, hollow);
  // (Darker still where it meets the ground, shut in there: CONTACT_STONE; the ground's own, bulges.ts contactAt.)
  return mix(c, ground, 0.97 * k) * (1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.06, over)));
}

fn aged(c_in: vec3f, at: vec3f, up: f32, high: f32, hollow: f32) -> vec3f {
  var c = c_in;
  let low: f32 = 1.0 - smoothstep(0.0, 3.0 * high, at.y - gt.u_foot.w);
  let patches: f32 = footAt(at, 1.7);
  let facing: f32 = max(up, 0.0);
  // Grime in its corners, at the feet of its walls: anywhere, thick low down, faint and broken higher.
  let grime: f32 = hollow * mix(0.35 * smoothstep(0.35, 0.65, footAt(at, 4.0)), 1.0, low);
  c = mix(c, gt.u_foot.xyz * (0.5 + 0.2 * footAt(at, 7.0)), 0.6 * grime);
  // A desert's dark skin, on what faces the sky.
  c *= 1.0 - 0.2 * gt.u_aged.z * smoothstep(-0.2, 0.6, up) * (0.5 + 0.5 * patches);
  // Dust and soil settled on what faces up, more low down.
  c = mix(c, gt.u_foot.xyz * (0.85 + 0.3 * footAt(at, 8.0)), 0.3 * smoothstep(0.5, 0.95, up) * (0.4 + 0.6 * hollow) * (0.2 + 0.8 * low));
  // Moss: only low down, from its foot and up its corners, in patches.
  let moss: f32 = gt.u_aged.x * low * smoothstep(0.55, 0.65, 0.35 * patches + 0.15 * footAt(at, 6.0) + 0.4 * low + 0.35 * hollow + 0.1 * facing);
  c = mix(c, gt.u_moss * (0.7 + 0.35 * footAt(at, 9.0)), 0.9 * moss);
  // Lichens: round crusts, pale, a few rust yellow, sparse, a few more low down.
  // (On its open faces, where the light is: not down in its hollows.)
  let crust: f32 = gt.u_aged.y * (1.0 - hollow) * smoothstep(0.9, 0.94, footNoise(vec2f(at.x + 0.6 * at.z, at.y + 0.3 * at.z) * 14.0) + 0.06 * low + 0.06 * (patches - 0.5));
  c = mix(c, mix(vec3f(0.63, 0.66, 0.56), vec3f(0.66, 0.5, 0.24), step(0.7, footAt(at, 3.3))) * (0.6 + 0.3 * patches), 0.6 * crust);
  return c;
}

fn gateFace(r: f32) -> f32 {
  if (r < 0.779) {
    return -1.0;
  }
  if (r < 0.8200) {
    return mix(0.0140, 0.0340, (r - 0.7790) / 0.0410);
  }
  if (r < 0.8266) {
    return mix(0.0340, 0.0290, (r - 0.8200) / 0.0066);
  }
  if (r < 0.9110) {
    return mix(0.0240, 0.0373, (r - 0.8266) / 0.0844);
  }
  if (r < 0.9255) {
    return mix(0.0455, 0.0552, (r - 0.9110) / 0.0145);
  }
  if (r < 1.0000) {
    return mix(0.0553, 0.0715, (r - 0.9255) / 0.0745);
  }
  return -1.0;
}

fn gateHollow(p: vec3f, n: vec3f) -> f32 {
  let r: f32 = length(p.xy);
  // (Along its two steps up, on the face below them.)
  var k: f32 = (1.0 - smoothstep(0.0, 0.006, abs(r - 0.8266))) * (1.0 - smoothstep(0.0, 0.002, abs(p.z - 0.0240)));
  k = max(k, (1.0 - smoothstep(0.0, 0.006, abs(r - 0.911))) * (1.0 - smoothstep(0.0, 0.002, abs(p.z - 0.0373))));
  // (A wall's foot: the face it looks onto, a little way out, as high as it is there.)
  if (abs(n.z) < 0.6) {
    let out_: f32 = r + dot(p.xy / max(r, 1e-4), n.xy) * 0.004;
    let face: f32 = gateFace(out_);
    if (face > 0.0) {
      k = max(k, 1.0 - smoothstep(0.0, 0.004, abs(p.z - face)));
    }
  }
  return k;
}

var<private> v_air_gateLines: vec4f;

var<private> v_shine_gateLines: vec4f;

var<private> v_how_gateLines: vec2f;

var<private> v_off: f32;

var<private> v_half: f32;

fn seen_gateLines(at: vec3f) -> vec4f {
  return dr.u_see * vec4f(at - fr.u_eyeAt, 1.0);
}

fn turned_gateLines(p: vec2f) -> vec2f {
  return vec2f(p.x * gt.u_turn.x + p.y * gt.u_turn.y, p.y * gt.u_turn.x - p.x * gt.u_turn.y);
}

fn placed_gateLines(p: vec3f) -> vec4f {
  return seen_gateLines((gt.u_place * vec4f(p * 3.300, 1.0)).xyz);
}

fn landOpen_gateLines(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__gateLines(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_gateLines = airAt(at, way, off, 1.0, &through);
  v_shine_gateLines = vec4f(through, landOpen_gateLines(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

fn lined(world: vec3f) {
  v_world = world;
  round__gateLines(world);
}

fn airSeen(air: vec4f, through: vec3f) -> vec3f {
  return sqrt(1.0 - exp(-air.xyz / max(vec3f(1e-3), 1.0 - through)));
}

fn lampsOn_1_gateLines(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn lampsOn_2_gateLines(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_gateLines(rel, n, wrap, gateLight_2(at, n));
}

var<private> v_part_dhd: i32;

var<private> v_key: i32;

var<private> v_air_dhd: vec4f;

var<private> v_shine_dhd: vec4f;

fn landOpen_dhd(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__dhd(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_dhd = airAt(at, way, off, 1.0, &through);
  v_shine_dhd = vec4f(through, landOpen_dhd(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

const UP: vec3f = vec3f(0.0, 0.85771, -0.51414);

const ORANGE: vec3f = vec3f(1.0, 0.44, 0.12);

const BLUE: vec3f = vec3f(0.35, 0.74, 1.0);

// What a lit line_dhd or symbol is itself, and its edge seen from the side: ORANGE and BLUE are the light round it.
const PEACH: vec3f = vec3f(1.0, 0.82, 0.57);

const COPPER: vec3f = vec3f(0.74, 0.39, 0.22);

const ICE: vec3f = vec3f(0.68, 0.9, 1.0);

// The lamp in the dome: where, m.
const LAMP: vec3f = vec3f(0.0, 0.163, 0.0);

fn hash_dhd(n: f32) -> f32 {
  return fract(sin(n * 127.1) * 43758.5453);
}

// A line_dhd's cover: so far from its middle, half as wide.
fn line_dhd(far: f32, half_: f32) -> f32 {
  let f: f32 = max(fwidth(far), 1e-5);
  return 1.0 - smoothstep(half_ - 0.5 * f, half_ + 0.5 * f, abs(far));
}

fn past_dhd(v: f32, edge: f32) -> f32 {
  let f: f32 = max(fwidth(v), 1e-5);
  return smoothstep(edge - 0.5 * f, edge + 0.5 * f, v);
}

// Little patches cut straight, each its own tone, as on galvanised steel: 0 to 1; w: how much of one a pixel is.
fn spangle_dhd(p: vec2f, w: f32) -> f32 {
  let c: vec2f = floor(p);
  var near: vec2f = vec2f(9.0);
  var tone: vec2f = vec2f(0.5);
  for (var i: i32 = 0; i < 9; i++) {
    let g: vec2f = c + vec2f(f32(i % 3), f32(i / 3)) - 1.0;
    let h: f32 = hash_dhd(g.x * 1.31 + g.y * 17.17);
    let d: f32 = length(g + vec2f(h, hash_dhd(h * 61.7 + 0.3)) - p);
    if (d < near.x) {
      near = vec2f(d, near.x);
      tone = vec2f(h, tone.x);
    } else if (d < near.y) {
      near.y = d;
      tone.y = h;
    }
  }
  return mix(0.5 * (tone.x + tone.y), tone.x, smoothstep(0.0, 1.4 * w, near.y - near.x));
}

// The stone's grain_dhd, the gate's: patches of 2 cm, laid on what looks this way from above, from the side or from in front.
fn grain_dhd(n: vec3f) -> f32 {
  let a: vec3f = abs(n);
  let q: vec2f = select(select(v_at.xy, v_at.zy, a.x > a.z), v_at.xz, a.y > max(a.x, a.z)) * 50.0;
  let w: f32 = length(fwidth(q));
  return 1.0 + 0.08 * (spangle_dhd(q, w) - 0.5) * (1.0 - smoothstep(0.3, 0.9, w));
}

fn ring_dhd(p: vec3f, s: vec4f, gate: vec2f) -> f32 {
  let way: f32 = select(s.z, 0.001, abs(s.z) < 0.001);
  let a0: f32 = (-0.2000 - p.z) / way;
  let b0: f32 = (0.2000 - p.z) / way;
  let t0: f32 = max(0.0, min(a0, b0));
  let t1: f32 = max(a0, b0);
  if (t1 <= 0.0) {
    return 0.0;
  }
  let a: vec2f = p.xy + s.xy * t0 - vec2f(0.0, gate.x);
  let b: vec2f = p.xy + s.xy * t1 - vec2f(0.0, gate.x);
  let d: vec2f = b - a;
  let near: f32 = length(a + clamp(-dot(a, d) / max(dot(d, d), 1e-6), 0.0, 1.0) * d);
  let far: f32 = max(length(a), length(b));
  // (Softer the farther it falls; never finer than a pixel.)
  let soft: f32 = 0.012 + t0 * s.w;
  let outer: f32 = 1.0 - smoothstep(-1.0, 1.0, (near - 3.3396) / (soft + fwidth(near)));
  let inner: f32 = max(gate.y, smoothstep(-1.0, 1.0, (far - 2.5707) / (soft + fwidth(far))));
  return outer * inner * (1.0 - smoothstep(14.0, 30.0, t0));
}

// The engraved arcs: circles that cross the dish.
fn arc(p: vec2f, c: vec2f, r: f32) -> f32 {
  return line_dhd(length(p - c) - r, 0.0017);
}

fn gateOn_dhd(at: vec3f, n: vec3f, blue: ptr<function, vec3f>, orange: ptr<function, vec3f>) {
  *blue = vec3f(0.0);
  *orange = vec3f(0.0);
  let off: f32 = length(at);
  if (gate_.gateOn_.x < 0.5 || off > 100.0) {
    return;
  }
  // (The disc: what of it is over what it stands on, each point of it as bright, both its faces; on a face as square as it is to it, as square as the disc
  // is to the way between them, over the square of their distance. At most as much as a sky of it would give.)
  var e: f32 = 0.0;
  for (var i: i32 = 0; i < 12; i++) {
    let r: f32 = sqrt((f32(i) + 0.5) / 12.0) * gate_.gateDisc_.w;
    let a: f32 = f32(i) * 2.39996;
    var v: vec3f = vec3f(cos(a) * r, gate_.gateOn_.w + sin(a) * r, 0.0);
    let shows: f32 = step(gate_.gateOn_.z, v.y);
    v -= at;
    let d2: f32 = dot(v, v) + 0.5;
    e += shows * max(0.0, dot(n, v)) * abs(v.z) / (d2 * d2);
  }
  *blue = gate_.gateDisc_.xyz * min(3.1415927, e * 3.1415927 * gate_.gateDisc_.w * gate_.gateDisc_.w / 12.0);
  // (The kawoosh: a big soft ball of the same light, a little round what faces away; the ring_dhd and its disc hide half of it from behind them.)
  if (gate_.gatePlume_.y > 0.0) {
    var v: vec3f = vec3f(0.0, gate_.gateOn_.w, gate_.gatePlume_.x) - at;
    let d2: f32 = dot(v, v);
    let faces: f32 = max(0.0, (dot(n, v) / sqrt(d2 + 0.01) + 0.25) / 1.25);
    *blue += gate_.gatePlumeLight_.xyz * faces * 3.1415927 * gate_.gatePlume_.y * gate_.gatePlume_.y / (gate_.gatePlume_.y * gate_.gatePlume_.y + d2) * select(1.0, 0.5, at.z < 0.0);
  }
  *blue *= (1.0 - hidden(at)) * (1.0 - smoothstep(60.0, 100.0, off));
  // (Each lit chevron: a small lamp, its candela over the square of the distance.)
  for (var i: i32 = 0; i < 9; i++) {
    if (f32(i) >= gate_.gateChevrons_.w) {
      break;
    }
    var v: vec3f = gate_.gateLamps_[i].xyz - at;
    let d2: f32 = dot(v, v);
    *orange += gate_.gateChevrons_.xyz * max(0.0, dot(n, v) / sqrt(d2 + 0.01)) / (d2 + 0.05);
  }
}

fn lampsOn_1_dhd(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn gateLight_2_dhd(at: vec3f, n: vec3f) -> vec3f {
  if (gate_.gateOn_.x < 0.5 || length(at) > 100.0) {
    return vec3f(0.0);
  }
  var blue: vec3f;
  var orange: vec3f;
  gateOn_dhd(at, n, &blue, &orange);
  return blue * shimmer(at) + orange;
}

fn lampsOn_2_dhd(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_dhd(rel, n, wrap, gateLight_2_dhd(at, n));
}

// (hollow: how shut in a place of it is, 0 open to the sky, 1 deep in a groove, a glyph, a corner: what the wind and rain leave there stays.)
fn footed_dhd(c: vec3f, at: vec3f, up: f32, high: f32, hollow: f32) -> vec3f {
  let over: f32 = at.y - dh.u_foot.w;
  // (Wholly its ground at the very base; up from it less and less, ragged at every size, higher in its hollows; a few flecks higher, splashed.)
  let e: f32 = over / high + 0.35 * (footAt(at, 3.0) - 0.5) + 0.175 * (footAt(at, 11.0) - 0.5) - 0.6 * hollow;
  var k: f32 = pow(1.0 - clamp(e, 0.0, 1.0), 1.6);
  k = max(k, (1.0 - smoothstep(0.0, 0.25 * high, over)));
  k = max(k, 0.6 * smoothstep(0.78, 0.86, footAt(at, 31.0)) * (1.0 - smoothstep(0.0, 1.3 * high, over)));
  // (Darker where it is thickest, as packed soil is; uneven as the ground.)
  let ground: vec3f = dh.u_foot.xyz * (0.66 + 0.3 * footAt(at, 5.0)) * mix(1.0, 0.8, k * k) * mix(1.0, 0.75, hollow);
  // (Darker still where it meets the ground, shut in there: CONTACT_STONE; the ground's own, bulges.ts contactAt.)
  return mix(c, ground, 0.97 * k) * (1.0 - 0.4 * (1.0 - smoothstep(0.0, 0.06, over)));
}

fn aged_dhd(c_in: vec3f, at: vec3f, up: f32, high: f32, hollow: f32) -> vec3f {
  var c = c_in;
  let low: f32 = 1.0 - smoothstep(0.0, 3.0 * high, at.y - dh.u_foot.w);
  let patches: f32 = footAt(at, 1.7);
  let facing: f32 = max(up, 0.0);
  // Grime in its corners, at the feet of its walls: anywhere, thick low down, faint and broken higher.
  let grime: f32 = hollow * mix(0.35 * smoothstep(0.35, 0.65, footAt(at, 4.0)), 1.0, low);
  c = mix(c, dh.u_foot.xyz * (0.5 + 0.2 * footAt(at, 7.0)), 0.6 * grime);
  // A desert's dark skin, on what faces the sky.
  c *= 1.0 - 0.2 * dh.u_aged.z * smoothstep(-0.2, 0.6, up) * (0.5 + 0.5 * patches);
  // Dust and soil settled on what faces up, more low down.
  c = mix(c, dh.u_foot.xyz * (0.85 + 0.3 * footAt(at, 8.0)), 0.3 * smoothstep(0.5, 0.95, up) * (0.4 + 0.6 * hollow) * (0.2 + 0.8 * low));
  // Moss: only low down, from its foot and up its corners, in patches.
  let moss: f32 = dh.u_aged.x * low * smoothstep(0.55, 0.65, 0.35 * patches + 0.15 * footAt(at, 6.0) + 0.4 * low + 0.35 * hollow + 0.1 * facing);
  c = mix(c, dh.u_moss * (0.7 + 0.35 * footAt(at, 9.0)), 0.9 * moss);
  // Lichens: round crusts, pale, a few rust yellow, sparse, a few more low down.
  // (On its open faces, where the light is: not down in its hollows.)
  let crust: f32 = dh.u_aged.y * (1.0 - hollow) * smoothstep(0.9, 0.94, footNoise(vec2f(at.x + 0.6 * at.z, at.y + 0.3 * at.z) * 14.0) + 0.06 * low + 0.06 * (patches - 0.5));
  c = mix(c, mix(vec3f(0.63, 0.66, 0.56), vec3f(0.66, 0.5, 0.24), step(0.7, footAt(at, 3.3))) * (0.6 + 0.3 * patches), 0.6 * crust);
  return c;
}

var<private> v_p_horizon: vec2f;

// A random gradient for each corner of the noise_horizon's lattice.
fn hash3(p_in: vec3f) -> vec3f {
  var p = p_in;
  p = fract(p * vec3f(0.1031, 0.1030, 0.0973));
  p += dot(p, p.yxz + 33.33);
  return -1.0 + 2.0 * fract((p.xxy + p.yxx) * p.zyx);
}

// Gradient noise_horizon in 3D (as Perlin's): smooth round hills and hollows with no flat cells, so shapes cut out of it
// are wobbly and round, not square (value noise_horizon, used first, left blocky glints along its grid). Around 0.5,
// spread as the value noise_horizon was (its thresholds keep their meaning).
fn noise_horizon(x: vec3f) -> f32 {
  let i: vec3f = floor(x);
  let f: vec3f = fract(x);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let a: f32 = dot(hash3(i), f);
  let b: f32 = dot(hash3(i + vec3f(1.0, 0.0, 0.0)), f - vec3f(1.0, 0.0, 0.0));
  let c: f32 = dot(hash3(i + vec3f(0.0, 1.0, 0.0)), f - vec3f(0.0, 1.0, 0.0));
  let d: f32 = dot(hash3(i + vec3f(1.0, 1.0, 0.0)), f - vec3f(1.0, 1.0, 0.0));
  let e: f32 = dot(hash3(i + vec3f(0.0, 0.0, 1.0)), f - vec3f(0.0, 0.0, 1.0));
  let g: f32 = dot(hash3(i + vec3f(1.0, 0.0, 1.0)), f - vec3f(1.0, 0.0, 1.0));
  let k: f32 = dot(hash3(i + vec3f(0.0, 1.0, 1.0)), f - vec3f(0.0, 1.0, 1.0));
  let l: f32 = dot(hash3(i + vec3f(1.0, 1.0, 1.0)), f - vec3f(1.0, 1.0, 1.0));
  let n: f32 = mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(k, l, u.x), u.y), u.z);
  return 0.5 + 1.05 * n;
}

// The same noise_horizon and how it slopes (xyz; the noise_horizon itself, about -0.9 to 0.9, in w).
fn sloped(x: vec3f) -> vec4f {
  let i: vec3f = floor(x);
  let f: vec3f = fract(x);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let du: vec3f = 30.0 * f * f * (f * (f - 2.0) + 1.0);
  var sum: vec4f = vec4f(0.0);
  for (var c: i32 = 0; c < 8 + fr.u_zero; c++) {
    let at: vec3f = vec3f(f32(c & 1), f32((c >> 1u) & 1), f32(c >> 2u));
    let g: vec3f = hash3(i + at);
    let v: f32 = dot(g, f - at);
    let w: vec3f = mix(1.0 - u, u, at);
    let dw: vec3f = du * (2.0 * at - 1.0);
    sum += vec4f(g * w.x * w.y * w.z + v * dw * w.yxx * w.zzy, v * w.x * w.y * w.z);
  }
  return sum;
}

// at: from the disc's middle, in its radius, z out of it; px: how much of that a pixel is; base, mist, spread: as u_behind's.
// over: how far the white it begins under has broken up, from the ring (0: all white) to the middle (1: none left); how white its middle is as the vortex goes back in. bright: that white.
fn deepWater(at: vec3f, px: f32, clock: f32, seed: f32, base: f32, mist: f32, spread: f32, over: vec2f, bright: vec3f) -> vec3f {
  let r: f32 = length(at.xy);
  let white: f32 = max(1.0 - smoothstep(0.0, 1.0, 2.0 * over.x - max(0.0, 1.0 - r)), over.y * (1.0 - smoothstep(0.0, 1.15, r)));
  // (All white there: nothing more to work out.)
  if (white >= 1.0) {
    return bright;
  }
  var q: vec3f = at * 2.7 + vec3f(0.0, 0.0, 0.55 * clock) + seed * 33.0;
  // (Its small water never goes through that turmoil: it was drawn out into hairs.)
  var s: vec3f = q * 3.3 + vec3f(0.0, 0.0, 0.5 * clock);
  q += 0.22 * (vec3f(noise_horizon(q * 1.9 + 3.1), noise_horizon(q * 1.9 + 11.7), noise_horizon(q * 1.9 + 23.3)) - 0.5);
  let big: f32 = 0.6 * noise_horizon(q) + 0.4 * noise_horizon(q * 2.2 + 5.3);
  var slope: vec3f = vec3f(0.0);
  var small: f32 = 0.0;
  var a: f32 = 0.5;
  var cell: f32 = px * 2.7 * 3.3;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    // (Smaller than a pixel: none.)
    let shown: f32 = 1.0 - smoothstep(0.35, 0.8, cell);
    if (shown <= 0.0) {
      break;
    }
    let w: vec4f = sloped(s);
    slope += a * shown * w.xyz;
    small += a * shown * w.w;
    s = vec3f(0.8 * s.x + 0.6 * s.y, 0.8 * s.y - 0.6 * s.x, s.z + 0.25 * clock) * 2.05 + 7.1;
    cell *= 2.05;
    a *= 0.72;
  }
  let near: f32 = 1.0 - smoothstep(base - 0.06, base + max(0.04, spread), r - 0.25 * (big - 0.5));
  // How much foam there is: patches of it, more by the vortex, torn by the small water.
  let foam: f32 = big + 0.5 * small + 0.16 * mist * near + 0.05 * smoothstep(0.6, 1.0, r);
  let lit: f32 = dot(slope, vec3f(-0.3, 0.8, 0.25));
  var c: vec3f = mix(vec3f(0.09, 0.14, 0.31), vec3f(0.18, 0.27, 0.49), smoothstep(0.2, 0.46, foam));
  c = mix(c, vec3f(0.34, 0.46, 0.7), smoothstep(0.42, 0.62, foam));
  c = mix(c, vec3f(0.58, 0.69, 0.86), smoothstep(0.57, 0.78, foam));
  c = mix(c, vec3f(0.85, 0.91, 0.975), smoothstep(0.76, 0.98, foam));
  c *= 1.0 + clamp(0.34 * lit, -0.35, 0.4);
  // Fine specks of foam over it, small dark pits in it.
  let speck: f32 = small + 0.22 * lit;
  c = mix(c, vec3f(0.86, 0.92, 1.0), 0.75 * smoothstep(0.5, 0.66, speck) * smoothstep(0.3, 0.55, foam));
  c = mix(c, vec3f(0.1, 0.17, 0.38), 0.5 * smoothstep(0.42, 0.62, -small) * smoothstep(0.35, 0.6, big));
  c = mix(c, c * 0.55 + vec3f(0.3, 0.38, 0.45), 0.55 * mist * near);
  // (The white goes as foam does: torn by the same water, its thickest patches last.)
  return mix(c, bright, smoothstep(0.0, 0.5, 2.0 * white - 1.0 + 1.7 * (foam - 0.45) * (1.0 - white * white)));
}

fn bentAt(r: f32, bent: vec3f) -> f32 {
  return bent.x * pow(max(0.0, 1.0 - r * r) / (1.0 - bent.y * bent.y), bent.z);
}

// Ripples from clicks: a ring of small waves runs out from each click, longer behind its front than ahead, and
// dies away in about two seconds. It is not drawn on its own: it moves the surface's own waves. It lifts and
// lowers them where it passes (so glints flare up where it meets a crest and go out in its troughs, and the
// ripples on the blue swell with it), and bends them a little, as light through moving water.
fn touchedAt(p: vec2f, high: ptr<function, f32>) -> vec4f {
  *high = 0.0;
  var bend: vec2f = vec2f(0.0);
  var crest: f32 = 0.0;
  var swell: f32 = 0.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let w: vec4f = hzn.u_waves[i];
    if (w.w <= 0.0) {
      continue;
    }
    let d: vec2f = p - w.xy;
    let dist: f32 = length(d);
    let dir: vec2f = select(vec2f(1.0, 0.0), d / dist, dist > 0.0001);
    // Its own turbulence (each click another, from where it landed), growing as it spreads: the front wobbles
    // round the ring, small eddies wrinkle it, and some arcs run stronger than others.
    let seed: f32 = w.x * 13.1 + w.y * 7.7;
    // (One noise_horizon written out, not four: each takes the compiler 30 to 60 ms.)
    var stirred: vec4f = vec4f(0.0);
    for (var j: i32 = 0; j < 4 + fr.u_zero; j++) {
      let at: vec3f = select(select(select(vec3f(dir * 2.2 + seed + 9.0, w.z * 0.6), vec3f(p * 9.0 + seed, w.z * 1.5), j == 2), vec3f(dir * 2.6 + seed + 4.0, w.z * 1.2), j == 1), vec3f(dir * 1.2 + seed, w.z * 0.8), j == 0);
      stirred += noise_horizon(at) * vec4f(f32(j == 0), f32(j == 1), f32(j == 2), f32(j == 3));
    }
    let wobble: f32 = stirred.x - 0.5 + (stirred.y - 0.5) * 0.25;
    let eddy: f32 = stirred.z - 0.5;
    let x: f32 = dist - w.z * hzn.u_waveSpeed + (wobble * (0.06 + 0.75 * dist) + eddy * 0.09) * hzn.u_waveTurb;
    let band: f32 = exp(-x * x / select(0.004, 0.03, x < 0.0));
    let arcs: f32 = mix(1.0, clamp(0.2 + 1.6 * stirred.w, 0.0, 1.6), min(hzn.u_waveTurb, 1.0));
    let fade: f32 = w.w * hzn.u_waveStrength * exp(-w.z * 1.4) * smoothstep(0.0, 0.08, w.z) * arcs;
    let wave: f32 = sin(x * 6.2832 / hzn.u_waveLength) * band * fade;
    // Bent outward, and a little sideways where it wobbles.
    bend += (dir + vec2f(-dir.y, dir.x) * wobble * hzn.u_waveTurb) * wave * 0.05;
    crest += wave;
    swell += band * fade;
    *high -= 3.5 * cos(x * 6.2832 / hzn.u_waveLength) * hzn.u_waveLength / 6.2832 * band * fade;
  }
  return vec4f(bend, crest, swell);
}

fn calmWater(ps: vec2f, r: f32, outward: vec2f, t: f32, phase: f32) -> vec4f {
  // (Near the ring it curves away: its waves closer and closer there, seen from the side.)
  let by: f32 = min(length(ps), 0.985);
  let bent: vec2f = ps * mix(1.0, asin(by) / max(by, 0.001) + 0.35 * max(0.0, hzn.u_curve - 1.0) * by * by * by * by, min(1.0, hzn.u_curve));
  var g: vec2f = vec2f(0.0);
  var broad: f32 = 0.0;
  var high: f32 = 0.0;
  for (var i: i32 = 0; i < 3 + fr.u_zero; i++) {
    let n: f32 = f32(i);
    let a: f32 = 0.6 + 2.2 * n;
    let m: mat2x2f = mat2x2f(cos(a), sin(a), -sin(a), cos(a));
    let size: f32 = hzn.u_water * select(select(5.1, 2.3, i == 1), 1.0, i == 0);
    let much: f32 = select(select(0.6 * hzn.u_small, 0.6, i == 1), 0.55, i == 0);
    let s: vec4f = sloped(vec3f(m * bent * size + 9.0 * n, t * (0.07 + 0.05 * n) + 0.35 * phase + 3.0 * n));
    g += (s.xy * m) * much;
    // (The noise_horizon's slope is size times its own: its height, that much smaller.)
    high += much * s.w / size;
    if (i == 0) {
      broad = s.w;
    }
  }
  // Rings round the middle, uneven, drifting.
  let ringed: f32 = hzn.u_rings * (0.75 + 0.5 * broad) * smoothstep(0.02, 0.22, r);
  let wave: f32 = r * 6.2832 * hzn.u_ringCount + 5.0 * broad - t * hzn.u_drift;
  g += outward * ringed * cos(wave);
  high += ringed * sin(wave) / (6.2832 * hzn.u_ringCount);
  return vec4f(g, broad, high);
}

// The wave s behind its front: a few broad crests, each lower than the one before it.
fn rings_horizon(s: f32) -> f32 {
  return sin(s * 17.0 * hzn.u_ring.x) * exp(-2.6 * s * hzn.u_ring.y) * smoothstep(0.0, 0.16, s * hzn.u_ring.x);
}

var<private> v_p_horizonPhase: vec2f;

// Gradient noise_horizonPhase in 3D (as Perlin's): smooth round hills and hollows with no flat cells, so shapes cut out of it
// are wobbly and round, not square (value noise_horizonPhase, used first, left blocky glints along its grid). Around 0.5,
// spread as the value noise_horizonPhase was (its thresholds keep their meaning).
fn noise_horizonPhase(x: vec3f) -> f32 {
  let i: vec3f = floor(x);
  let f: vec3f = fract(x);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let a: f32 = dot(hash3(i), f);
  let b: f32 = dot(hash3(i + vec3f(1.0, 0.0, 0.0)), f - vec3f(1.0, 0.0, 0.0));
  let c: f32 = dot(hash3(i + vec3f(0.0, 1.0, 0.0)), f - vec3f(0.0, 1.0, 0.0));
  let d: f32 = dot(hash3(i + vec3f(1.0, 1.0, 0.0)), f - vec3f(1.0, 1.0, 0.0));
  let e: f32 = dot(hash3(i + vec3f(0.0, 0.0, 1.0)), f - vec3f(0.0, 0.0, 1.0));
  let g: f32 = dot(hash3(i + vec3f(1.0, 0.0, 1.0)), f - vec3f(1.0, 0.0, 1.0));
  let k: f32 = dot(hash3(i + vec3f(0.0, 1.0, 1.0)), f - vec3f(0.0, 1.0, 1.0));
  let l: f32 = dot(hash3(i + vec3f(1.0, 1.0, 1.0)), f - vec3f(1.0, 1.0, 1.0));
  let n: f32 = mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(k, l, u.x), u.y), u.z);
  return 0.5 + 1.05 * n;
}

fn phaseAt(p: vec2f) -> f32 {
  return noise_horizonPhase(vec3f(p * 1.9 + 20.0, 0.0)) * 7.0 + noise_horizonPhase(vec3f(p * 4.3 + 31.0, 2.0)) * 3.0;
}

var<private> v_unit: vec2f;

var<private> v_st: vec2f;

var<private> v_lit: f32;

var<private> v_air_sheet: vec4f;

var<private> v_shine_sheet: vec4f;

fn seen_sheet(at: vec3f) -> vec4f {
  return dr.u_see * vec4f(at - fr.u_eyeAt, 1.0);
}

fn landOpen_sheet(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__sheet(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_sheet = airAt(at, way, off, 1.0, &through);
  v_shine_sheet = vec4f(through, landOpen_sheet(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

// Gradient noise_sheet in 3D (as Perlin's): smooth round hills and hollows with no flat cells, so shapes cut out of it
// are wobbly and round, not square (value noise_sheet, used first, left blocky glints along its grid). Around 0.5,
// spread as the value noise_sheet was (its thresholds keep their meaning).
fn noise_sheet(x: vec3f) -> f32 {
  let i: vec3f = floor(x);
  let f: vec3f = fract(x);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let a: f32 = dot(hash3(i), f);
  let b: f32 = dot(hash3(i + vec3f(1.0, 0.0, 0.0)), f - vec3f(1.0, 0.0, 0.0));
  let c: f32 = dot(hash3(i + vec3f(0.0, 1.0, 0.0)), f - vec3f(0.0, 1.0, 0.0));
  let d: f32 = dot(hash3(i + vec3f(1.0, 1.0, 0.0)), f - vec3f(1.0, 1.0, 0.0));
  let e: f32 = dot(hash3(i + vec3f(0.0, 0.0, 1.0)), f - vec3f(0.0, 0.0, 1.0));
  let g: f32 = dot(hash3(i + vec3f(1.0, 0.0, 1.0)), f - vec3f(1.0, 0.0, 1.0));
  let k: f32 = dot(hash3(i + vec3f(0.0, 1.0, 1.0)), f - vec3f(0.0, 1.0, 1.0));
  let l: f32 = dot(hash3(i + vec3f(1.0, 1.0, 1.0)), f - vec3f(1.0, 1.0, 1.0));
  let n: f32 = mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(k, l, u.x), u.y), u.z);
  return 0.5 + 1.05 * n;
}

// Ripples from clicks: a ring of small waves runs out from each click, longer behind its front than ahead, and
// dies away in about two seconds. It is not drawn on its own: it moves the surface's own waves. It lifts and
// lowers them where it passes (so glints flare up where it meets a crest and go out in its troughs, and the
// ripples on the blue swell with it), and bends them a little, as light through moving water.
fn touchedAt_sheet(p: vec2f, high: ptr<function, f32>) -> vec4f {
  *high = 0.0;
  var bend: vec2f = vec2f(0.0);
  var crest: f32 = 0.0;
  var swell: f32 = 0.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let w: vec4f = sht.u_waves[i];
    if (w.w <= 0.0) {
      continue;
    }
    let d: vec2f = p - w.xy;
    let dist: f32 = length(d);
    let dir: vec2f = select(vec2f(1.0, 0.0), d / dist, dist > 0.0001);
    // Its own turbulence (each click another, from where it landed), growing as it spreads: the front wobbles
    // round the ring, small eddies wrinkle it, and some arcs run stronger than others.
    let seed: f32 = w.x * 13.1 + w.y * 7.7;
    // (One noise_sheet written out, not four: each takes the compiler 30 to 60 ms.)
    var stirred: vec4f = vec4f(0.0);
    for (var j: i32 = 0; j < 4 + fr.u_zero; j++) {
      let at: vec3f = select(select(select(vec3f(dir * 2.2 + seed + 9.0, w.z * 0.6), vec3f(p * 9.0 + seed, w.z * 1.5), j == 2), vec3f(dir * 2.6 + seed + 4.0, w.z * 1.2), j == 1), vec3f(dir * 1.2 + seed, w.z * 0.8), j == 0);
      stirred += noise_sheet(at) * vec4f(f32(j == 0), f32(j == 1), f32(j == 2), f32(j == 3));
    }
    let wobble: f32 = stirred.x - 0.5 + (stirred.y - 0.5) * 0.25;
    let eddy: f32 = stirred.z - 0.5;
    let x: f32 = dist - w.z * sht.u_waveSpeed + (wobble * (0.06 + 0.75 * dist) + eddy * 0.09) * sht.u_waveTurb;
    let band: f32 = exp(-x * x / select(0.004, 0.03, x < 0.0));
    let arcs: f32 = mix(1.0, clamp(0.2 + 1.6 * stirred.w, 0.0, 1.6), min(sht.u_waveTurb, 1.0));
    let fade: f32 = w.w * sht.u_waveStrength * exp(-w.z * 1.4) * smoothstep(0.0, 0.08, w.z) * arcs;
    let wave: f32 = sin(x * 6.2832 / sht.u_waveLength) * band * fade;
    // Bent outward, and a little sideways where it wobbles.
    bend += (dir + vec2f(-dir.y, dir.x) * wobble * sht.u_waveTurb) * wave * 0.05;
    crest += wave;
    swell += band * fade;
    *high -= 3.5 * cos(x * 6.2832 / sht.u_waveLength) * sht.u_waveLength / 6.2832 * band * fade;
  }
  return vec4f(bend, crest, swell);
}

fn calmWater_sheet(ps: vec2f, r: f32, outward: vec2f, t: f32, phase: f32) -> vec4f {
  // (Near the ring it curves away: its waves closer and closer there, seen_sheet from the side.)
  let by: f32 = min(length(ps), 0.985);
  let bent: vec2f = ps * mix(1.0, asin(by) / max(by, 0.001) + 0.35 * max(0.0, sht.u_curve - 1.0) * by * by * by * by, min(1.0, sht.u_curve));
  var g: vec2f = vec2f(0.0);
  var broad: f32 = 0.0;
  var high: f32 = 0.0;
  for (var i: i32 = 0; i < 3 + fr.u_zero; i++) {
    let n: f32 = f32(i);
    let a: f32 = 0.6 + 2.2 * n;
    let m: mat2x2f = mat2x2f(cos(a), sin(a), -sin(a), cos(a));
    let size: f32 = sht.u_water * select(select(5.1, 2.3, i == 1), 1.0, i == 0);
    let much: f32 = select(select(0.6 * sht.u_small, 0.6, i == 1), 0.55, i == 0);
    let s: vec4f = sloped(vec3f(m * bent * size + 9.0 * n, t * (0.07 + 0.05 * n) + 0.35 * phase + 3.0 * n));
    g += (s.xy * m) * much;
    // (The noise_sheet's slope is size times its own: its height, that much smaller.)
    high += much * s.w / size;
    if (i == 0) {
      broad = s.w;
    }
  }
  // Rings round the middle, uneven, drifting.
  let ringed: f32 = sht.u_rings * (0.75 + 0.5 * broad) * smoothstep(0.02, 0.22, r);
  let wave: f32 = r * 6.2832 * sht.u_ringCount + 5.0 * broad - t * sht.u_drift;
  g += outward * ringed * cos(wave);
  high += ringed * sin(wave) / (6.2832 * sht.u_ringCount);
  return vec4f(g, broad, high);
}

fn phaseAt_sheet(p: vec2f) -> f32 {
  return noise_sheet(vec3f(p * 1.9 + 20.0, 0.0)) * 7.0 + noise_sheet(vec3f(p * 4.3 + 31.0, 2.0)) * 3.0;
}

fn rings_sheet(s: f32) -> f32 {
  return sin(s * 17.0 * sht.u_swell.z) * exp(-2.6 * s * sht.u_swell.w) * smoothstep(0.0, 0.16, s * sht.u_swell.z);
}

// How high its wave and its ripples stand there, in its radius, and how the ripples move its water (bend); none at the ring, which holds it.
fn waved(p: vec2f, bend: ptr<function, vec2f>) -> f32 {
  let r: f32 = length(p);
  var t1_: f32;
  if (sht.u_swell.y > 0.0) {
    t1_ = 0.045 * sht.u_swell.y * (rings_sheet(sht.u_swell.x - r) + sht.u_backwash * rings_sheet(sht.u_swell.x - 2.0 + r));
  } else {
    t1_ = 0.0;
  }
  let high: f32 = t1_;
  // (The very ripples its picture shows, where they show: the same function.)
  var touched: f32;
  *bend = touchedAt_sheet(p, &touched).xy;
  return sht.u_ripple.x * (high + touched) * (1.0 - smoothstep(0.86, 1.0, r));
}

// The whirlpool's water, after the owner's picture of the movie and their clip of the show: white flecks drawn out along its twist, in clusters, over a very deep
// blue; or (u_whirled.w) fine wisps curving round it, a deep indigo, darker at its neck, its tail lost in a pale mist.
fn whirled(st: vec2f) -> vec4f {
  let soft: f32 = sht.u_whirled.w;
  let f: f32 = 1.0 - st.x;
  let wide: f32 = max(0.06, st.x);
  let spun: f32 = 6.2831853 * st.y - 2.4 * sht.u_whirled.z * sht.u_whirl.w;
  let round__sheet: vec2f = vec2f(cos(spun), sin(spun));
  // Where it is on it, in space, so that they are as big everywhere; the way its water goes there.
  let at: vec3f = vec3f(round__sheet * wide, sht.u_whirl.x * f - 0.7 * sht.u_whirl.w) * 20.0;
  let along: vec3f = normalize(vec3f(vec2f(round__sheet.y, -round__sheet.x) * wide * 2.6 * sht.u_whirled.x, max(0.3, sht.u_whirl.x)));
  var flecks: f32 = 0.0;
  if (soft < 1.0) {
    for (var i: i32 = 0; i < 4; i++) {
      flecks += 0.25 * noise_sheet(at + along * (1.1 * f32(i) - 1.65));
    }
  }
  flecks += 0.3 * (noise_sheet(at * 2.3 + 7.0) - 0.5);
  // Their clusters, winding with it.
  let turn: f32 = spun + 6.2831853 * sht.u_whirled.x * f;
  let broad: f32 = 0.65 * noise_sheet(vec3f(vec2f(cos(turn), sin(turn)) * 1.3, 1.6 * f + 0.5 * sht.u_whirl.w)) + 0.35 * noise_sheet(at * 0.16 + 3.0);
  let cover: f32 = 0.72 - 0.21 * sht.u_whirled.y * smoothstep(0.32, 0.72, broad + 0.1 * st.x);
  var c: vec3f = vec3f(0.0);
  if (soft < 1.0) {
    c = mix(vec3f(0.07, 0.1, 0.21), vec3f(0.18, 0.26, 0.45), smoothstep(0.35, 0.65, flecks));
    c = mix(c, vec3f(0.42, 0.53, 0.8), smoothstep(cover - 0.07, cover, flecks));
    c = mix(c, vec3f(0.95, 0.97, 1.0), smoothstep(cover - 0.005, cover + 0.03, flecks));
  }
  var tail: f32 = 0.0;
  var wisp: f32 = 0.5;
  if (soft > 0.0) {
    // (Long strands round it, slanting as they wind, hardly bent: more, and they were marbled.)
    let lean: f32 = 2.2 * sht.u_whirled.x * f;
    let z: f32 = sht.u_whirl.x * f - 0.35 * sht.u_whirl.w + 0.16 * wide * dot(round__sheet, vec2f(cos(lean), sin(lean))) + 0.03 * (noise_sheet(at * 0.14 + 11.0) - 0.5);
    wisp = 0.55 * noise_sheet(vec3f(round__sheet * 3.0 * wide, 24.0 * z)) + 0.45 * noise_sheet(vec3f(round__sheet * 7.5 * wide + 4.0, 66.0 * z));
    wisp = 0.5 + 1.5 * (wisp - 0.5);
    tail = smoothstep(0.68, 0.95, f + 0.35 * (broad - 0.5) + 0.25 * (wisp - 0.5));
    var s: vec3f = mix(vec3f(0.09, 0.12, 0.33), vec3f(0.2, 0.27, 0.55), smoothstep(0.2, 0.75, 0.55 * wisp + 0.45 * broad));
    s *= 1.0 - 0.4 * smoothstep(0.3, 0.7, f);
    let lit: f32 = sht.u_whirled.y * smoothstep(0.46, 0.72, broad + 0.1 * st.x);
    s = mix(s, vec3f(0.5, 0.6, 0.88), 0.75 * smoothstep(0.52, 0.85, wisp) * min(1.0, 0.3 + lit));
    s = mix(s, vec3f(0.9, 0.94, 1.0), smoothstep(0.72, 0.98, wisp) * min(1.0, lit));
    s = mix(s, mix(vec3f(0.45, 0.52, 0.8), vec3f(0.68, 0.75, 0.94), smoothstep(0.1, 0.9, wisp)), tail);
    c = mix(c, s, soft);
  }
  return vec4f(c, 1.0 - soft * smoothstep(0.84, 1.0, f + 0.06 * (wisp - 0.5)));
}

var<private> v_p_foam: vec2f;

// Gradient noise_foam in 3D (as Perlin's): smooth round hills and hollows with no flat cells, so shapes cut out of it
// are wobbly and round, not square (value noise_foam, used first, left blocky glints along its grid). Around 0.5,
// spread as the value noise_foam was (its thresholds keep their meaning).
fn noise_foam(x: vec3f) -> f32 {
  let i: vec3f = floor(x);
  let f: vec3f = fract(x);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let a: f32 = dot(hash3(i), f);
  let b: f32 = dot(hash3(i + vec3f(1.0, 0.0, 0.0)), f - vec3f(1.0, 0.0, 0.0));
  let c: f32 = dot(hash3(i + vec3f(0.0, 1.0, 0.0)), f - vec3f(0.0, 1.0, 0.0));
  let d: f32 = dot(hash3(i + vec3f(1.0, 1.0, 0.0)), f - vec3f(1.0, 1.0, 0.0));
  let e: f32 = dot(hash3(i + vec3f(0.0, 0.0, 1.0)), f - vec3f(0.0, 0.0, 1.0));
  let g: f32 = dot(hash3(i + vec3f(1.0, 0.0, 1.0)), f - vec3f(1.0, 0.0, 1.0));
  let k: f32 = dot(hash3(i + vec3f(0.0, 1.0, 1.0)), f - vec3f(0.0, 1.0, 1.0));
  let l: f32 = dot(hash3(i + vec3f(1.0, 1.0, 1.0)), f - vec3f(1.0, 1.0, 1.0));
  let n: f32 = mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(k, l, u.x), u.y), u.z);
  return 0.5 + 1.05 * n;
}

// Broken at every size, its small pieces as strong as its big ones: about -0.7 to 0.7.
fn torn(p_in: vec3f, gain: f32) -> f32 {
  var p = p_in;
  var s: f32 = 0.0;
  var a: f32 = 0.62;
  for (var i: i32 = 0; i < 5 + fr.u_zero; i++) {
    s += a * (noise_foam(p) - 0.5);
    p = vec3f(mat2x2f(1.48, 1.35, -1.35, 1.48) * p.xy, p.z * 1.4) + 7.3;
    a *= gain;
  }
  return s;
}

// Whether there_smear is any of it there_smear (its clear water too).
fn there_smear(c: vec4f) -> f32 {
  return min(1.0, c.w * 4.0);
}

// The way it faces: as the smooth dome, and as it is.
var<private> v_dome: vec3f;

// Where its foam is taken from: one mass, running along it. A tuft of its spray: where on it, how far through its life, its number.
var<private> v_foam: vec3f;

var<private> v_tuft: vec4f;

// How far up a tongue it is.
var<private> v_spike: f32;

// How far up a crest.
var<private> v_side: f32;

// Where its streaks and its clumps are taken from; how far it stands out, and how much is streaks.
var<private> v_streaks: vec3f;

var<private> v_clumps: vec3f;

var<private> v_in_puffs: vec2f;

var<private> v_air_puffs: vec4f;

var<private> v_shine_puffs: vec4f;

fn seen_puffs(at: vec3f) -> vec4f {
  return dr.u_see * vec4f(at - fr.u_eyeAt, 1.0);
}

// Gradient noise_puffs in 3D (as Perlin's): smooth round hills and hollows with no flat cells, so shapes cut out of it
// are wobbly and round, not square (value noise_puffs, used first, left blocky glints along its grid). Around 0.5,
// spread as the value noise_puffs was (its thresholds keep their meaning).
fn noise_puffs(x: vec3f) -> f32 {
  let i: vec3f = floor(x);
  let f: vec3f = fract(x);
  let u: vec3f = f * f * f * (f * (f * 6.0 - 15.0) + 10.0);
  let a: f32 = dot(hash3(i), f);
  let b: f32 = dot(hash3(i + vec3f(1.0, 0.0, 0.0)), f - vec3f(1.0, 0.0, 0.0));
  let c: f32 = dot(hash3(i + vec3f(0.0, 1.0, 0.0)), f - vec3f(0.0, 1.0, 0.0));
  let d: f32 = dot(hash3(i + vec3f(1.0, 1.0, 0.0)), f - vec3f(1.0, 1.0, 0.0));
  let e: f32 = dot(hash3(i + vec3f(0.0, 0.0, 1.0)), f - vec3f(0.0, 0.0, 1.0));
  let g: f32 = dot(hash3(i + vec3f(1.0, 0.0, 1.0)), f - vec3f(1.0, 0.0, 1.0));
  let k: f32 = dot(hash3(i + vec3f(0.0, 1.0, 1.0)), f - vec3f(0.0, 1.0, 1.0));
  let l: f32 = dot(hash3(i + vec3f(1.0, 1.0, 1.0)), f - vec3f(1.0, 1.0, 1.0));
  let n: f32 = mix(mix(mix(a, b, u.x), mix(c, d, u.x), u.y), mix(mix(e, g, u.x), mix(k, l, u.x), u.y), u.z);
  return 0.5 + 1.05 * n;
}

// Rounded lumps_puffs with soft creases between them, of two sizes.
fn swollen(q: vec3f) -> f32 {
  let d: f32 = noise_puffs(q) - 0.5;
  return min(1.0, 2.6 * sqrt(d * d + 0.004));
}

fn lumps_puffs(p: vec3f) -> f32 {
  var q: vec3f = p * vec3f(1.1, 1.7, 1.5) + a_way.z * 60.0 + pff.u_tufts.y * vec3f(0.5, -0.4, 1.0);
  var sum: f32 = 0.0;
  var a: f32 = 0.75;
  for (var i: i32 = 0; i < 3 + fr.u_zero; i++) {
    sum += a * swollen(q);
    q = q * 2.3 + 4.7;
    a = select(0.14, 0.25, i == 0);
  }
  return sum;
}

// What all of it shares, at a place of it (from its axis, the way out from there, how far behind its tip): its streaks, its clumps,
// how much is streaks. One pattern over it all, running out with its flux.
fn streaksAt(round__puffs: vec2f, far: f32) -> vec3f {
  return vec3f(round__puffs * 5.5, 1.15 * (far - pff.u_flux)) + pff.u_lean.w * 31.0;
}

fn clumpsAt(across: vec2f, back: f32) -> vec3f {
  // (Over its front no streaks, which all ran to its tip, only clumps, without a middle: the owner's note. Sucked back, they change
  // as they go: not the same ones coming back.)
  return pff.u_merge.y * vec3f(across * 1.5 + pff.u_tufts.y * vec2f(0.9, -0.7), 1.5 * back - pff.u_flux) + pff.u_lean.w * 13.0;
}

fn streaked(far: f32) -> f32 {
  return smoothstep(2.2, 3.4, far);
}

// A smooth round head and what follows it (st: as a_st).
fn body_puffs(st: vec2f) {
  let turn: f32 = st.y * 6.2831853;
  let round__puffs: vec2f = vec2f(cos(turn), sin(turn));
  var back: f32;
  var r: f32;
  var n: vec3f;
  if (st.x < 0.5) {
    let phi: f32 = st.x * 3.14159265;
    back = pff.u_cap * (1.0 - cos(phi));
    r = pff.u_shape.x * sin(phi);
    n = normalize(vec3f(round__puffs * sin(phi) / pff.u_shape.x, cos(phi) / pff.u_cap));
  } else {
    // (Closer rings towards its foot.)
    let down: f32 = 2.0 - 2.0 * st.x;
    back = pff.u_cap + (1.0 - down * down) * max(0.0, pff.u_reach - pff.u_cap);
    r = mix(pff.u_shape.x, pff.u_shape.y, smoothstep(0.0, 2.80, back - pff.u_cap));
    n = vec3f(round__puffs, 0.0);
  }
  // What is not out of the gate yet stays flat on it.
  var z: f32 = pff.u_reach - back;
  if (z < 0.0) {
    back = pff.u_reach;
    z = 0.0;
    r = select(r, pff.u_shape.x * sqrt(max(0.0, 1.0 - pow(1.0 - pff.u_reach / pff.u_cap, 2.0))), pff.u_reach < pff.u_cap);
  }
  // It is the event horizon's own water drawn out: it widens into it.
  let flat_: f32 = 1.0 - min(1.0, z / pff.u_base.y);
  if (flat_ > 0.0 && pff.u_base.x > r) {
    // (Rounded over until it lies flat on it: no edge where they meet.)
    let e: f32 = min(0.9999, pow(flat_, pff.u_base.z));
    let more: f32 = (pff.u_base.x - r) * (1.0 - sqrt(1.0 - e));
    n = normalize(n + vec3f(0.0, 0.0, 0.5 * (pff.u_base.x - r) * pff.u_base.z * e / max(flat_, 0.05) / sqrt(1.0 - e) / pff.u_base.y));
    r += more;
  }
  v_dome = n;
  v_out = n;
  let far: f32 = length(vec2f(r, back));
  v_streaks = streaksAt(round__puffs, far);
  v_clumps = clumpsAt(round__puffs * r, back);
  v_in_puffs = vec2f(0.62, streaked(far));
  v_at = vec3f(round__puffs * r + pff.u_lean.xy * pow(max(0.0, z) / pff.u_lean.z, 1.4) + vec2f(0.0, pff.u_centre), z);
}

// Each a swollen cap facing out of the head, drawn out the way it goes.
fn puff() {
  let turn: f32 = a_st.y * 6.2831853;
  let tilt: f32 = a_st.x * 1.95;
  // The way it goes, across it, out of the head.
  let l: vec3f = vec3f(sin(tilt) * cos(turn), sin(tilt) * sin(turn), cos(tilt));
  let round__puffs: vec2f = vec2f(cos(a_way.x), sin(a_way.x));
  let n: vec3f = vec3f(round__puffs * sin(a_way.y), cos(a_way.y));
  let t: vec3f = vec3f(round__puffs * cos(a_way.y), -sin(a_way.y));
  let frame: mat3x3f = mat3x3f(t, cross(n, t), n);
  // (Here, then a little along each way: how it slopes.)
  var h: f32 = 0.0;
  var g: vec3f = vec3f(0.0);
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let way: vec3f = vec3f(f32(i == 1), f32(i == 2), f32(i == 3));
    let there: f32 = lumps_puffs(l + 0.06 * way);
    if (i == 0) {
      h = there;
    } else {
      g += (there - h) * way;
    }
  }
  g *= 0.24 / 0.06;
  // Tufts round its edge, longer behind it.
  let edge: f32 = smoothstep(0.35, 0.95, sin(tilt));
  let tuft: f32 = noise_puffs(vec3f(l.xy * 7.0, 2.0) + a_way.z * 23.0) - 0.5 + 0.7 * (noise_puffs(vec3f(l.xy * 15.0, 7.0) + a_way.z * 41.0) - 0.5);
  let p: vec3f = l * (1.0 + 0.24 * (h - 0.4) + pff.u_tufts.x * tuft * edge) * vec3f(1.15, 1.0, 1.0);
  v_dome = n;
  v_out = frame * normalize(l - (g - dot(g, l) * l));
  v_streaks = vec3f(p.x * 0.75, p.y * 4.2, p.z * 1.2) * a_ball.w + a_way.z * 31.0 + pff.u_tufts.y * vec3f(0.4, 0.3, 1.1);
  v_clumps = p * a_ball.w * 1.5 + a_way.z * 13.0 + pff.u_tufts.y * vec3f(-0.6, 0.5, 0.9);
  v_in_puffs = vec2f(l.z * (0.85 + 0.35 * h) + 0.16 * a_way.w, smoothstep(0.75, 1.4, a_way.y));
  v_at = a_ball.xyz + frame * p * a_ball.w;
  v_at.z = max(v_at.z, 0.0);
  if (pff.u_merge.x > 0.0) {
    // One mass: the shades of the whole run on from one puff to the next (less merged, each a little apart), lit as the dome is there.
    let across: vec2f = v_at.xy - pff.u_lean.xy * pow(v_at.z / pff.u_lean.z, 1.4);
    let back: f32 = pff.u_reach - v_at.z;
    let far: f32 = length(vec2f(length(across), back));
    let loose: f32 = 1.0 - pff.u_merge.x;
    let apart: vec3f = 2.4 * loose * loose * (fract(a_way.z * vec3f(7.1, 13.7, 29.3)) - 0.5);
    v_streaks = streaksAt(across / max(length(across), 0.05), far) + apart;
    v_clumps = clumpsAt(across, back) + apart;
    let whole: vec3f = normalize(vec3f(across / (pff.u_shape.x * pff.u_shape.x), max(0.0, 1.0 - max(0.0, back) / pff.u_cap) / pff.u_cap) + vec3f(0.0, 0.0, 0.001));
    v_dome = normalize(mix(v_dome, whole, pff.u_merge.x));
    v_out = normalize(mix(v_out, whole, pff.u_merge.x));
    v_in_puffs = mix(v_in_puffs, vec2f(0.62, streaked(far)), pff.u_merge.x);
  }
  v_at.y += pff.u_centre;
}

fn landOpen_puffs(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__puffs(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_puffs = airAt(at, way, off, 1.0, &through);
  v_shine_puffs = vec4f(through, landOpen_puffs(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

// Swollen here, narrower there, all of it alike; not its base, held by the ring.
fn shaped() {
  var off: vec2f = v_at.xy - vec2f(0.0, pff.u_centre);
  if (pff.u_uneven.x > 0.0) {
    let there: f32 = smoothstep(0.3, 2.2, v_at.z);
    let q: vec3f = vec3f(off * 0.42, 0.55 * (v_at.z - 0.6 * pff.u_uneven.y)) + pff.u_lean.w * 47.0;
    off *= 1.0 + pff.u_uneven.x * there * (0.75 * (noise_puffs(q) - 0.5) + 0.35 * (noise_puffs(q * 2.3 + 5.0) - 0.5));
    off += pff.u_uneven.x * there * 0.5 * (vec2f(noise_puffs(vec3f(0.0, 3.0, q.z)), noise_puffs(vec3f(7.0, 0.0, q.z))) - 0.5);
  }
  v_foam = vec3f(off, v_at.z - pff.u_uneven.y) + pff.u_lean.w * 19.0;
  v_side = 0.0;
  if (pff.u_sides.x > 0.0) {
    // Foam thrown up in crests along it, after the owner's picture of the show: in groups, small ones on the big ones, running with the rest of it.
    let there: f32 = smoothstep(0.1, 0.8, (pff.u_reach - v_at.z) / pff.u_cap) * smoothstep(0.9, 2.4, v_at.z) * (1.0 - smoothstep(pff.u_sidesEnd - 0.5, pff.u_sidesEnd, v_at.z));
    if (there > 0.0) {
      let q: vec3f = v_foam * vec3f(1.0, 1.0, 0.8) * 1.3 * pff.u_sides.y;
      let group: f32 = smoothstep(0.34, 0.66, noise_puffs(q * 0.55 + 3.0));
      let crest: f32 = smoothstep(0.42, 0.78, noise_puffs(q * 1.25 + 9.0));
      let small: f32 = smoothstep(0.4, 0.8, noise_puffs(q * 2.9 + 17.0));
      v_side = there * (0.2 + 0.8 * group) * (0.6 * crest + (0.2 + 0.3 * crest) * small);
      let up: vec3f = vec3f(normalize(off + 1e-4), pff.u_sides.z) * v_side * pff.u_sides.x;
      off += up.xy;
      v_at.z += up.z;
      // (Foam up there too, not what is below stretched over it.)
      v_foam += up;
    }
  }
  v_spike = 0.0;
  if (pff.u_spikes.x > 0.0) {
    let far: f32 = pff.u_reach - v_at.z;
    let there: f32 = 1.0 - smoothstep(0.35 * pff.u_cap + pff.u_spikes.w, pff.u_cap + 1.6 * pff.u_spikes.w, far);
    if (there > 0.0) {
      // Its front torn into tongues of water thrown forward, after the owner's clip: broad ones, smaller ones out of them, each as long as what is behind it on the way it goes.
      let q: vec3f = vec3f(off * 0.62 * pff.u_spikes.y, pff.u_spiked) + pff.u_lean.w * 71.0;
      let broad: f32 = smoothstep(0.4, 0.82, noise_puffs(q));
      let small: f32 = smoothstep(0.38, 0.85, noise_puffs(q * vec3f(2.3, 2.3, 1.6) + 5.0));
      let fine: f32 = smoothstep(0.35, 0.85, noise_puffs(q * vec3f(5.2, 5.2, 2.4) + 11.0));
      v_spike = there * (0.5 * broad + (0.12 + 0.5 * broad) * small + (0.05 + 0.3 * small) * fine);
      var way: vec3f = normalize(vec3f(pff.u_spikes.z * off / max(0.4, pff.u_shape.x), 1.0));
      if (pff.u_sharp > 0.0) {
        // Cones scattered over it, each its own height, as sharp seen_puffs from any side.
        let n: vec3f = normalize(v_dome);
        let p: vec3f = v_foam * 1.5 * pff.u_spikes.y;
        var high: f32 = 0.0;
        for (var i: i32 = 0; i < 27 + fr.u_zero; i++) {
          let c: vec3f = floor(p) + vec3f(f32(i % 3), f32((i / 3) % 3), f32(i / 9)) - 1.0;
          let r: vec3f = 0.5 + 0.5 * hash3(c + 0.5);
          let d: vec3f = c + r - p;
          let along: f32 = dot(d, n);
          let cone: f32 = max(0.0, 1.0 - length(d - n * along) / (0.38 + 0.3 * r.y)) * (1.0 - smoothstep(0.35, 0.75, abs(along)));
          high = max(high, pow(cone, 1.25) * (0.35 + 0.65 * r.x));
        }
        v_spike = mix(v_spike, 0.6 * there * high, pff.u_sharp);
        way = normalize(mix(way, normalize(n + vec3f(0.0, 0.0, 0.3)), pff.u_sharp));
      }
      off += way.xy * v_spike * pff.u_spikes.x;
      v_at.z += way.z * v_spike * pff.u_spikes.x;
      v_foam += way * v_spike * pff.u_spikes.x * (1.0 - 0.6 * pff.u_sharp);
    }
  }
  let t1_: vec2f = off + vec2f(0.0, pff.u_centre);
  v_at.x = t1_.x;
  v_at.y = t1_.y;
  v_at.z = max(v_at.z, 0.0);
  // (Its foot lies on the event horizon as that is bent.)
  let low: f32 = 1.0 - min(1.0, v_at.z / max(0.05, pff.u_base.y));
  v_at.z += bentAt(min(1.0, length(off) / 2.6005), pff.u_bent) * 2.6005 * low * low;
}

fn chance_puffs(p: vec2f) -> f32 {
  var q: vec3f = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

// A tuft of its spray: thrown off somewhere on it, swelling as it is left behind, gone; then another elsewhere. It turns to the eye.
fn tufted() {
  let i: f32 = a_st.x;
  let t: f32 = pff.u_shell.x * (1.1 + 0.9 * chance_puffs(vec2f(i, 3.0))) + chance_puffs(vec2f(i, 7.0));
  let life: f32 = fract(t);
  let which: f32 = floor(t) + pff.u_lean.w * 91.0;
  let from_: f32 = chance_puffs(vec2f(i, which + 11.0));
  let big: f32 = chance_puffs(vec2f(i + 0.5, which + 23.0));
  body_puffs(vec2f(select(0.5 + 0.48 * sqrt((from_ - 0.3) / 0.7), 0.15 + from_ * 1.16, from_ < 0.3), chance_puffs(vec2f(i, which + 37.0))));
  shaped();
  let n: vec3f = normalize(v_out);
  let far: f32 = pff.u_shell.y * (0.3 + 0.9 * big) * (0.25 + 0.75 * life) * smoothstep(0.2, 1.4, v_at.z);
  let wide: f32 = (0.14 + 0.95 * pff.u_shell.y * (0.35 + 0.65 * big)) * (0.7 + 0.4 * life) * smoothstep(0.9, 2.2, v_at.z);
  // (Never off it: it has no splash, only frayed edges.)
  v_at += n * 0.35 * far - vec3f(0.0, 0.0, 0.4 * far);
  let to: vec3f = normalize(fr.u_eyeAt - v_at);
  let right: vec3f = normalize(cross(vec3f(0.0, 1.0, 0.0), to) + vec3f(1e-4, 0.0, 0.0));
  v_tuft = vec4f(f32(gl_VertexID & 1) * 2.0 - 1.0, f32((gl_VertexID >> 1u) & 1) * 2.0 - 1.0, life, chance_puffs(vec2f(i, which + 53.0)));
  v_at += (right * v_tuft.x + cross(to, right) * v_tuft.y) * wide;
  v_at.z = max(v_at.z, 0.01);
}

var<private> cover_puffs: vec4f;

fn discAt(at: vec2f) -> vec3f {
  let c: vec4f = look_u_disc_(0.5 + 0.5 * at * min(1.0, 2.5225 / max(0.01, length(at))) / 2.6005, 1.0);
  return c.xyz / max(0.05, c.w);
}

// at: from the disc's middle, in its radius, z out of it; px: how much of that a pixel is; base, mist, spread: as u_behind's.
// over: how far the white it begins under has broken up, from the ring (0: all white) to the middle (1: none left); how white its middle is as the vortex goes back in. bright: that white.
fn deepWater_puffs(at: vec3f, px: f32, clock: f32, seed: f32, base: f32, mist: f32, spread: f32, over: vec2f, bright: vec3f) -> vec3f {
  let r: f32 = length(at.xy);
  let white: f32 = max(1.0 - smoothstep(0.0, 1.0, 2.0 * over.x - max(0.0, 1.0 - r)), over.y * (1.0 - smoothstep(0.0, 1.15, r)));
  // (All white there: nothing more to work out.)
  if (white >= 1.0) {
    return bright;
  }
  var q: vec3f = at * 2.7 + vec3f(0.0, 0.0, 0.55 * clock) + seed * 33.0;
  // (Its small water never goes through that turmoil: it was drawn out into hairs.)
  var s: vec3f = q * 3.3 + vec3f(0.0, 0.0, 0.5 * clock);
  q += 0.22 * (vec3f(noise_puffs(q * 1.9 + 3.1), noise_puffs(q * 1.9 + 11.7), noise_puffs(q * 1.9 + 23.3)) - 0.5);
  let big: f32 = 0.6 * noise_puffs(q) + 0.4 * noise_puffs(q * 2.2 + 5.3);
  var slope: vec3f = vec3f(0.0);
  var small: f32 = 0.0;
  var a: f32 = 0.5;
  var cell: f32 = px * 2.7 * 3.3;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    // (Smaller than a pixel: none.)
    let shown: f32 = 1.0 - smoothstep(0.35, 0.8, cell);
    if (shown <= 0.0) {
      break;
    }
    let w: vec4f = sloped(s);
    slope += a * shown * w.xyz;
    small += a * shown * w.w;
    s = vec3f(0.8 * s.x + 0.6 * s.y, 0.8 * s.y - 0.6 * s.x, s.z + 0.25 * clock) * 2.05 + 7.1;
    cell *= 2.05;
    a *= 0.72;
  }
  let near: f32 = 1.0 - smoothstep(base - 0.06, base + max(0.04, spread), r - 0.25 * (big - 0.5));
  // How much foam there is: patches of it, more by the vortex, torn by the small water.
  let foam: f32 = big + 0.5 * small + 0.16 * mist * near + 0.05 * smoothstep(0.6, 1.0, r);
  let lit: f32 = dot(slope, vec3f(-0.3, 0.8, 0.25));
  var c: vec3f = mix(vec3f(0.09, 0.14, 0.31), vec3f(0.18, 0.27, 0.49), smoothstep(0.2, 0.46, foam));
  c = mix(c, vec3f(0.34, 0.46, 0.7), smoothstep(0.42, 0.62, foam));
  c = mix(c, vec3f(0.58, 0.69, 0.86), smoothstep(0.57, 0.78, foam));
  c = mix(c, vec3f(0.85, 0.91, 0.975), smoothstep(0.76, 0.98, foam));
  c *= 1.0 + clamp(0.34 * lit, -0.35, 0.4);
  // Fine specks of foam over it, small dark pits in it.
  let speck: f32 = small + 0.22 * lit;
  c = mix(c, vec3f(0.86, 0.92, 1.0), 0.75 * smoothstep(0.5, 0.66, speck) * smoothstep(0.3, 0.55, foam));
  c = mix(c, vec3f(0.1, 0.17, 0.38), 0.5 * smoothstep(0.42, 0.62, -small) * smoothstep(0.35, 0.6, big));
  c = mix(c, c * 0.55 + vec3f(0.3, 0.38, 0.45), 0.55 * mist * near);
  // (The white goes as foam does: torn by the same water, its thickest patches last.)
  return mix(c, bright, smoothstep(0.0, 0.5, 2.0 * white - 1.0 + 1.7 * (foam - 0.45) * (1.0 - white * white)));
}

// Heaped billows, creased between them, of four sizes: 0 in a crease, about 1 on top.
fn billow(q_in: vec3f) -> f32 {
  var q = q_in;
  // (Curled a little, never in rows.)
  q += 0.2 * vec3f(noise_puffs(q * 0.7 + 1.7), noise_puffs(q * 0.7 + 8.3), noise_puffs(q * 0.7 + 4.9));
  var sum: f32 = 0.0;
  var a: f32 = 0.43;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    sum += a * min(1.0, 3.4 * abs(noise_puffs(q) - 0.5));
    q = vec3f(0.8 * q.x + 0.6 * q.z, q.y, 0.8 * q.z - 0.6 * q.x) * 2.13 + 3.7;
    a *= 0.64;
  }
  return sum;
}

// Its foam there: billows, or on its way back streaks, the one fading into the other (stretched into it, all of it shot outwards).
fn foamAt(q: vec3f) -> f32 {
  var t1_: f32;
  if (pff.u_back < 1.0) {
    t1_ = billow(q);
  } else {
    t1_ = 0.0;
  }
  let a: f32 = t1_;
  if (pff.u_back <= 0.0) {
    return a;
  }
  let b: f32 = billow(q * vec3f(1.0, 1.0, 0.36) + 23.0);
  // (As strong half way.)
  return 0.5 + (mix(a, b, pff.u_back) - 0.5) * (1.0 + 0.4 * 4.0 * pff.u_back * (1.0 - pff.u_back));
}

var<private> v_round: vec2f;

var<private> v_far: f32;

// How much this is the light closing its end, not its wall.
var<private> v_end: f32;

fn numberAt(far: f32) -> f32 {
  return clamp(log(max((far - -3.0) / 26.7 + 1.0, 1e-4)) / 0.0075, 0.0, 298.999);
}

fn ringAt_tripTube(i: f32, row: i32) -> vec3f {
  let a: i32 = i32(i);
  return mix(fetch_u_ways(vec2i(a, row), 0).xyz, fetch_u_ways(vec2i(a + 1, row), 0).xyz, fract(i));
}

// (As the eye has it: right, up, ahead.)
fn seenAt(p: vec3f) -> vec3f {
  return vec3f(dot(p, trp.u_eye[0]), dot(p, trp.u_eye[1]), dot(p, trp.u_eye[2]));
}

fn laid_tripTube(q: vec3f) -> vec4f {
  return vec4f(q.xy / trp.u_wide, 0.0, q.z);
}

const TAPS: i32 = 5;

const SLANT_X: vec3f = vec3f(0.7290, 0.5560, -0.3993);

const SLANT_Y: vec3f = vec3f(-0.6845, 0.5922, -0.4252);

const SLANT_Z: vec3f = vec3f(0.0000, 0.5833, 0.8123);

var<private> v_light_tripStreak: f32;

fn ringAt_tripStreak(i: f32, row: i32) -> vec3f {
  let a: i32 = i32(i);
  return mix(fetch_u_ways(vec2i(a, row), 0).xyz, fetch_u_ways(vec2i(a + 1, row), 0).xyz, fract(i));
}

fn laid_tripStreak(q: vec3f) -> vec4f {
  return vec4f(q.xy / trp.u_wide, 0.0, q.z);
}

fn hash_tripStreak(n: f32) -> f32 {
  return fract(sin(n * 12.9898) * 43758.5453);
}

fn on_tripStreak(far: f32, r: f32, turn: f32) -> vec3f {
  let i: f32 = numberAt(far);
  return seenAt(ringAt_tripStreak(i, 0) + r * (ringAt_tripStreak(i, 1) * cos(turn) + ringAt_tripStreak(i, 2) * sin(turn)));
}

var<private> v_long: f32;

var<private> v_light_tripSlit: vec3f;

fn ringAt_tripSlit(i: f32, row: i32) -> vec3f {
  let a: i32 = i32(i);
  return mix(fetch_u_ways(vec2i(a, row), 0).xyz, fetch_u_ways(vec2i(a + 1, row), 0).xyz, fract(i));
}

// (Three numbers of a star's own_tripSlit, 0 to 1, none near another's: a hash of whole numbers, "pcg3d" of Jarzynski and Olano, 2020. One made of sines left gaps in the ring.)
fn own_tripSlit(n: u32, which: u32) -> vec3f {
  var v: vec3u = vec3u(n, n ^ 0x9e3779b9u, which) * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return vec3f(v >> vec3u(8u)) / 16777216.0;
}

fn holeAt(t: f32) -> vec2f {
  let d: f32 = t - 1.85;
  return vec2f(exp(-0.11 + select(0.58, 0.39, d < 0.0) * d * d), exp(0.62 - 0.5 * t - 0.115 * t * t + 0.5 * exp(-t / 0.35)));
}

fn litAt(share: f32) -> f32 {
  return select(2.2 + 1.2999999999999998 * (1.0 - sqrt(max(0.0, 1.0 - (share - 0.7719298245614036) / 0.22807017543859642))), share * 2.85, share < 0.7719298245614036);
}

fn deepAt(age: f32) -> f32 {
  return 1.0 + 0.5 * age - 0.75 * age * age;
}

// (Where the tube's middle is, so far ahead, as the view has it: half heights from its middle. Nearer than the tube is wide, as good as where the eye is; past
// so many radii, as there: farther, a sharp bend would throw them across the view and back from one picture to the next.)
fn middleAt(far: f32) -> vec2f {
  let q: vec3f = seenAt(ringAt_tripSlit(numberAt(min(far, 24.0)), 0));
  let m: vec2f = q.xy / max(q.z, 1.0) / trp.u_wide.y * smoothstep(0.3, 1.5, far);
  return m * min(1.0, 0.7 / max(length(m), 1e-4));
}

fn untilt(v: vec2f) -> vec2f {
  return vec2f(v.x * trp.u_tilt.x - v.y * trp.u_tilt.y, v.x * trp.u_tilt.y + v.y * trp.u_tilt.x);
}

var<private> v_light_tripStar: vec3f;

var<private> v_kind_tripStar: f32;

fn hash3_tripStar(n: f32) -> vec3f {
  return fract(sin(vec3f(n, n + 57.31, n + 113.7) * vec3f(12.9898, 78.233, 37.719)) * 43758.5453);
}

fn hash_tripShown(p: vec2f) -> f32 {
  var q: vec3f = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

fn hash_tripPicture(p: vec2f) -> f32 {
  var q: vec3f = fract(vec3f(p.xyx) * 0.1031);
  q += dot(q, q.yzx + 33.33);
  return fract((q.x + q.y) * q.z);
}

// (Its rows from the top, as a picture's are; coming up at one.)
fn wasAt(at: vec2f, lod: f32) -> vec3f {
  let p: vec2f = 0.5 + (at - 0.5) / trp.u_closer;
  return mix(vec3f(0.16, 0.36, 0.52), look_u_was(vec2f(p.x, 1.0 - p.y), lod).xyz, trp.u_has);
}

// Dashes of light, in so many lines over the view: how long (of its width), how fast they run; how bright it is here, and where this one comes from.
fn dashIn(x: f32, row: f32, lines: f32, long_: f32, fast: f32) -> vec2f {
  let own: f32 = hash_tripPicture(vec2f(row, lines));
  let run: f32 = x / (long_ * (0.55 + 0.9 * own)) - trp.u_time * fast * (0.6 + 0.8 * own) + 17.0 * own;
  let cell: f32 = floor(run);
  let in_: f32 = run - cell;
  let v: f32 = hash_tripPicture(vec2f(cell, row + lines));
  return vec2f(v * v * v * smoothstep(0.0, 0.2, in_) * smoothstep(1.0, 0.45, in_), own);
}

fn dashAt(at: vec2f, lines: f32, long_: f32, fast: f32) -> vec2f {
  let y: f32 = at.y * lines;
  let row: f32 = floor(y);
  // (One line into the next: aslant, each would break into steps.)
  return mix(dashIn(at.x, row, lines, long_, fast), dashIn(at.x, row + 1.0, lines, long_, fast), smoothstep(0.25, 0.75, y - row));
}

var<private> v_paint_person: vec4f;

var<private> v_look_person: vec2f;

var<private> v_air_person: vec4f;

var<private> v_shine_person: vec4f;

fn carry(b: u32, p: vec4f) -> vec3f {
  let i: i32 = i32(b) * 3;
  return vec3f(dot(prs.u_bones[i], p), dot(prs.u_bones[i + 1], p), dot(prs.u_bones[i + 2], p));
}

fn skinned(p: vec4f) -> vec3f {
  var at: vec3f = carry(a_joints.x, p) * a_shares.x;
  if (a_shares.y > 0.0) {
    at += carry(a_joints.y, p) * a_shares.y;
  }
  if (a_shares.z > 0.0) {
    at += carry(a_joints.z, p) * a_shares.z;
  }
  if (a_shares.w > 0.0) {
    at += carry(a_joints.w, p) * a_shares.w;
  }
  return at;
}

fn landOpen_person(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__person(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through: vec3f;
  v_air_person = airAt(at, way, off, 1.0, &through);
  v_shine_person = vec4f(through, landOpen_person(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

const v_kind_person: i32 = 2;

fn stone_person(at: vec3f, eye: vec3f, c: vec3f, n: vec3f, open_: f32, sky_: f32) -> vec3f {
  let to: vec3f = normalize(vec3f(eye.x - at.x, 0.0, eye.z - at.z));
  let sky: vec3f = normalize(to * 0.6 + vec3f(-0.2 * to.z, 0.8, 0.2 * to.x));
  let shade: f32 = clamp(1.04 + 0.95 * (dot(n, sky) - 0.6), 0.45, 1.35);
  let sun: f32 = clamp(1.0 + 1.0 * (dot(n, fr.u_sunTo) - 0.62), 0.55, 1.4);
  // (Its shade the sky's light alone, blue as the air makes it; the sun's added where it falls, as much as faces it straight at most: docs/real-sky-plan/05
  // phase 2. Before, the 2D's: the shade lit by all of the light, sun too, tinted blue by hand.)
  // (And the sunlit ground's, as much as it faces the ground: on an airless world all the shade has.)
  let shaded: vec3f = fr.u_ambient * shade * sky_ + fr.u_groundLight * (0.5 - 0.5 * n.y);
  return c * (shaded + fr.u_direct * 0.725 * sun * open_ * edge(dot(n, fr.u_sunTo) - 0.04, 0.02));
}

fn lampsOn_1_person(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn lampsOn_2_person(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_person(rel, n, wrap, gateLight_2(at, n));
}

// Whoever walks, as the game lights the characters (lib/character/glPerson.ts): four even tones, creases, the sky's edge of light, glints.
fn person_person(n: vec3f, eye: vec3f, all_: vec3f, open_: f32) -> vec3f {
  let own: vec3f = reflects(mix(v_paint_person.xyz, v_color, tone(v_paint_person.w - 0.5, 0.002)));
  let strong: f32 = clamp(dot(fr.u_direct, vec3f(1.0)) / max(dot(all_, vec3f(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  let from_: vec3f = normalize(mix(vec3f(0.0, 1.0, 0.0) + 0.25 * vec3f(eye.x, 0.0, eye.z), fr.u_sunTo * 1.6, strong));
  let dark: f32 = v_look_person.x;
  let facing: f32 = dot(n, from_);
  let seen_: f32 = facing - 0.7 * dark;
  let lit: f32 = (0.5 * tone(seen_ + 0.02, 0.002) + 0.5 * tone(seen_ - 0.3, 0.002)) * mix(1.0, open_, strong);
  let high: f32 = tone(seen_ - 0.8, 0.002) * lit;
  let deep: f32 = tone(dark - 0.62 - 0.2 * facing, 0.002);
  let gloss: f32 = v_look_person.y;
  let low: f32 = 0.76 - 0.14 * strong;
  // (Its shade the sky's light, as blue as the air makes it: docs/real-sky-plan/05 phase 2; the 2D's was a share of all the light, tinted by hand.)
  // (In the shade the sky's light, and the sunlit ground's as much as he faces it: light.ts groundLight.)
  let dim: vec3f = mix(all_ * vec3f(low, low + 0.015, low + 0.06), fr.u_ambient + fr.u_groundLight * (0.5 - 0.5 * n.y), strong);
  let shade: vec3f = dim * select(vec3f(1.0), vec3f(1.14, 0.98, 0.9), abs(gloss - 0.15) < 0.05);
  var light: vec3f = mix(shade * (1.0 - 0.3 * deep), all_ * (1.0 + 0.07 * high), lit * (1.0 - 0.45 * deep));
  let rim: f32 = 1.0 - dot(n, eye);
  light += (all_ - dim) * 0.55 * (1.0 - lit) * tone(rim - 0.62 - 0.35 * dark + min(0.0, n.y * 0.5 + 0.1), 0.002) * (1.0 - deep);
  let glint: f32 = tone(dot(n, normalize(from_ + eye)) - mix(0.93, 0.972, gloss), 0.002) * smoothstep(0.1, 0.9, gloss) * (1.0 - dark) * step(0.0, facing + 0.15) * mix(1.0, open_, strong);
  // (The gate's light on him as on all else: the place's lamps, after this.)
  return own * light + (own * 0.9 + 0.12 + 0.5 * step(0.9, gloss)) * all_ * glint * 0.6;
}

var<private> v_paint_personShade: vec4f;

var<private> v_look_personShade: vec2f;

var<private> v_hull: vec3f;

var<private> v_local_ship: vec4f;

var<private> v_how_ship: vec3f;

var<private> v_chart: vec3f;

var<private> v_air_ship: vec4f;

var<private> v_shine_ship: vec4f;

// The air between the eye and a place (docs/real-sky_ship-plan/05 phase 6): what it leaves of the light from it, by colour (Beer's law, all the air along
// the way, as thick as it is at each height, the way straight from the eye's height to the place's over the planet's round: its fall over so far
// undone; the mist low in the valleys with it, mist: as much as there is of it, none without air), in through_ship; what it adds of its own, before the eye's curve: the
// light the air scatters towards the eye along the way, as much as it takes from behind (Koschmieder's law by colour: the air's own light along a
// way to the horizon, the sky_ship's there, as the land far enough fades into it; the weather's fog and dust with it, each its own light, by how much each
// takes: MIST_GLSL), and the sun's glare in the eye; in its fourth how much it takes on
// the whole (what glows, drawn as it is seen_ship, reads it). Before, the land seen_ship was mixed towards the sky_ship's colour as the eye sees it, by one share for
// every colour, the glare laid over as a screen.
fn airAt_ship(at: vec3f, way: vec3f, off: f32, mist: f32, through_ship: ptr<function, vec3f>) -> vec4f {
  let behind: vec3f = skyLight_(normalize(vec3f(way.x, max(0.015, way.y * 0.5), -way.z)));
  let h0: f32 = max(-2000.0, fr.u_hazeEye);
  let h1: f32 = max(-2000.0, at.y + off * off / world_.twiceR_);
  let e0: vec3f = exp(-h0 / fr.u_hazeHigh);
  let thick: vec3f = select(fr.u_hazeHigh * (e0 - exp(-h1 / fr.u_hazeHigh)) / (h1 - h0), e0, abs(h1 - h0) < 1.0);
  let low: f32 = select(0.0, mist * exp(-max(0.0, at.y + 110.0) / 120.0), fr.u_hazeGas.z > 0.0);
  let clear: vec3f = (fr.u_hazeGas * thick.x + fr.u_hazeDust * thick.y + fr.u_hazeHaze * thick.z) * off + max(0.0, off - 220.0) * low / 4200.0;
  let weather: vec2f = mistAlong(off, h1 - h0);
  let all_: vec3f = clear + weather.x + weather.y;
  *through_ship = exp(-all_);
  let own: vec3f = (behind * clear + fr.u_mistFog * weather.x + fr.u_mistDust * weather.y) / max(all_, vec3f(1e-7));
  return vec4f(own * (1.0 - (*through_ship)) + glareAt(vec3f(way.x, way.y, -way.z)), 1.0 - dot((*through_ship), vec3f(0.2126, 0.7152, 0.0722)));
}

fn landOpen_ship(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * step(q.z - 0.0002, look_u_landDepth(q.xy + (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0, 0.0).x);
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn round__ship(at: vec3f) {
  var way: vec3f = at - fr.u_eyeAt;
  let off: f32 = length(way);
  way /= max(off, 0.001);
  var through_ship: vec3f;
  v_air_ship = airAt_ship(at, way, off, 1.0, &through_ship);
  v_shine_ship = vec4f(through_ship, landOpen_ship(at - fr.u_eyeAt, vec3f(0.0, 1.0, 0.0)));
}

fn turned_ship(d: vec3f) -> vec3f {
  return vec3f(d.x, d.y * shp.u_turn.z + d.z * shp.u_turn.w, d.z * shp.u_turn.z - d.y * shp.u_turn.w);
}

const WAY: array<vec3f, 6> = array<vec3f, 6>(vec3f(-0.78, 0.1689, -2.6228), vec3f(0.78, 0.1689, -2.6228), vec3f(0.78, 1.9763, -3.635), vec3f(0.5606, 2.1626, -3.7393), vec3f(-0.5606, 2.1626, -3.7393), vec3f(-0.78, 1.9763, -3.635));

const GLASS: array<vec3f, 6> = array<vec3f, 6>(vec3f(-1.08, 1.1227, 2.8958), vec3f(1.08, 1.1227, 2.8958), vec3f(1.08, 1.669, 2.1806), vec3f(0.6, 2.0333, 1.7038), vec3f(-0.6, 2.0333, 1.7038), vec3f(-1.08, 1.669, 2.1806));

const BACK: array<vec3f, 9> = array<vec3f, 9>(vec3f(1.55, 0.0, -2.597), vec3f(1.8, 0.63, -3.2498), vec3f(1.72, 1.4, -3.481), vec3f(0.98, 2.46, -4.555), vec3f(0.0, 2.75, -4.555), vec3f(-0.98, 2.46, -4.555), vec3f(-1.72, 1.4, -3.481), vec3f(-1.8, 0.63, -3.2498), vec3f(-1.55, 0.0, -2.597));

const SPOT: array<vec3f, 4> = array<vec3f, 4>(vec3f(0.318, 2.1159, 0.1342), vec3f(-0.318, 2.1159, 0.1342), vec3f(0.36, 2.1189, -3.3228), vec3f(-0.36, 2.1189, -3.3228));

// The side_ship lamps' light: a warm white, warmer than the lamps overhead (the owner: "make the side_ship lights a tad warmer").
const SIDE_WARM: vec3f = vec3f(1.0, 0.8, 0.57);

fn asSeen_ship(x_in: vec3f) -> vec3f {
  var x = x_in;
  x = max(x, vec3f(0.0));
  let cd: f32 = select(1e9, dot(x, vec3f(0.2126, 0.7152, 0.0722)) * fr.u_adapted.y + lampSeen_, fr.u_adapted.y > 0.0);
  // (None at all from 10^0.5 cd/m² up, where the cones see alone: no logarithm worked out a pixel by day.)
  if (cd < 3.1623) {
    let rods: f32 = 0.85 * (1.0 - smoothstep(-2.5, 0.5, log(max(cd, 1e-9)) * 0.4342945));
    // (What the rods see of it, blue-green the most, as a blue-grey.)
    x = mix(x, dot(x, vec3f(0.02, 0.55, 0.43)) * vec3f(0.75, 1.02, 1.55), rods);
  }
  let m: f32 = max(x.x, max(x.y, x.z));
  let kept: vec3f = x * ((1.0 - exp(-m)) / max(m, 1e-6));
  // (What is very bright, the sun and the moon, its aureole, goes white as it does in the eye.)
  let t: vec3f = clamp(mix(kept, 1.0 - exp(-x), 0.25 + 0.6 * smoothstep(2.0, 14.0, m)), vec3f(0.0), vec3f(1.0));
  // (Made for the screen as it takes it, sRGB (IEC 61966-2-1), by its usual fit of three roots, within_ship 0.007 of it: the light itself is linear, the
  // screen's numbers are not; shown as they were, every colour came out darker and more saturated than it is (docs/real-sky_ship-plan/05 phase 2).)
  let s1: vec3f = sqrt(t);
  let s2: vec3f = sqrt(s1);
  return clamp(0.662002687 * s1 + 0.68412206 * s2 - 0.323583601 * sqrt(s2) - 0.022541147 * t, vec3f(0.0), vec3f(1.0));
}

fn gateOn_ship(at: vec3f, n: vec3f, blue: ptr<function, vec3f>, orange: ptr<function, vec3f>) {
  *blue = vec3f(0.0);
  *orange = vec3f(0.0);
  let off: f32 = length(at);
  if (gate_.gateOn_.x < 0.5 || off > 100.0) {
    return;
  }
  // (The disc: what of it is over what it stands on, each point of it as bright, both its faces; on a face as square as it is to it, as square as the disc
  // is to the way between them, over the square of their distance. At most as much as a sky_ship of it would give.)
  var e: f32 = 0.0;
  for (var i: i32 = 0; i < 12; i++) {
    let r: f32 = sqrt((f32(i) + 0.5) / 12.0) * gate_.gateDisc_.w;
    let a: f32 = f32(i) * 2.39996;
    var v: vec3f = vec3f(cos(a) * r, gate_.gateOn_.w + sin(a) * r, 0.0);
    let shows: f32 = step(gate_.gateOn_.z, v.y);
    v -= at;
    let d2: f32 = dot(v, v) + 0.5;
    e += shows * max(0.0, dot(n, v)) * abs(v.z) / (d2 * d2);
  }
  *blue = gate_.gateDisc_.xyz * min(3.1415927, e * 3.1415927 * gate_.gateDisc_.w * gate_.gateDisc_.w / 12.0);
  // (The kawoosh: a big soft ball of the same light, a little round what faces away; the ring and its disc hide half of it from behind them.)
  if (gate_.gatePlume_.y > 0.0) {
    var v: vec3f = vec3f(0.0, gate_.gateOn_.w, gate_.gatePlume_.x) - at;
    let d2: f32 = dot(v, v);
    let faces: f32 = max(0.0, (dot(n, v) / sqrt(d2 + 0.01) + 0.25) / 1.25);
    *blue += gate_.gatePlumeLight_.xyz * faces * 3.1415927 * gate_.gatePlume_.y * gate_.gatePlume_.y / (gate_.gatePlume_.y * gate_.gatePlume_.y + d2) * select(1.0, 0.5, at.z < 0.0);
  }
  *blue *= (1.0 - hidden(at)) * (1.0 - smoothstep(60.0, 100.0, off));
  // (Each lit chevron: a small lamp, its candela over the square of the distance.)
  for (var i: i32 = 0; i < 9; i++) {
    if (f32(i) >= gate_.gateChevrons_.w) {
      break;
    }
    var v: vec3f = gate_.gateLamps_[i].xyz - at;
    let d2: f32 = dot(v, v);
    *orange += gate_.gateChevrons_.xyz * max(0.0, dot(n, v) / sqrt(d2 + 0.01)) / (d2 + 0.05);
  }
}

fn lampsOn_1_ship(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  if (gate_.lavaOn_.x > 0.0) {
    return lampsSeen(torchOn(rel, n, wrap), gate) + lavaLit(rel, n, wrap);
  }
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

fn gateLight_2_ship(at: vec3f, n: vec3f) -> vec3f {
  if (gate_.gateOn_.x < 0.5 || length(at) > 100.0) {
    return vec3f(0.0);
  }
  var blue: vec3f;
  var orange: vec3f;
  gateOn_ship(at, n, &blue, &orange);
  return blue * shimmer(at) + orange;
}

fn lampsOn_2_ship(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1_ship(rel, n, wrap, gateLight_2_ship(at, n));
}

// The place's lamps on a face of it, as on all else (lamps.ts: his flashlight, the gate's light), the way it faces turned_ship into the chart's; the gate's light
// where it truly is on the chart, far out too.
fn lamps_(n: vec3f) -> vec3f {
  return lampsOn_2_ship(v_chart + shp.u_away, v_chart - fr.u_eyeAt, mat3x3f(shp.u_park[0].xyz, shp.u_park[1].xyz, shp.u_park[2].xyz) * n, 0.0);
}

fn seen__ship(x: vec3f, shows: f32) -> vec3f {
  return dithered(asSeen_ship(x * v_shine_ship.xyz + v_air_ship.xyz * shows));
}

fn h_ship(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn vn2_ship(p: vec2f) -> f32 {
  let i: vec2f = floor(p);
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h_ship(i), h_ship(i + vec2f(f32(1), f32(0))), f.x), mix(h_ship(i + vec2f(f32(0), f32(1))), h_ship(i + vec2f(f32(1), f32(1))), f.x), f.y);
}

fn fbm_ship(p: vec2f) -> f32 {
  return 0.55 * vn2_ship(p) + 0.3 * vn2_ship(p * 2.03 + 7.1) + 0.15 * vn2_ship(p * 4.1 + 3.3);
}

fn h3_ship(p: vec3f) -> f32 {
  return fract(sin(dot(p, vec3f(127.1, 311.7, 74.7))) * 43758.5453);
}

fn vn3_ship(p: vec3f) -> f32 {
  let i: vec3f = floor(p);
  var f: vec3f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3_ship(i), h3_ship(i + vec3f(f32(1), f32(0), f32(0))), f.x), mix(h3_ship(i + vec3f(f32(0), f32(1), f32(0))), h3_ship(i + vec3f(f32(1), f32(1), f32(0))), f.x), f.y), mix(mix(h3_ship(i + vec3f(f32(0), f32(0), f32(1))), h3_ship(i + vec3f(f32(1), f32(0), f32(1))), f.x), mix(h3_ship(i + vec3f(f32(0), f32(1), f32(1))), h3_ship(i + vec3f(f32(1), f32(1), f32(1))), f.x), f.y), f.z);
}

fn fbm3_ship(p: vec3f) -> f32 {
  return 0.55 * vn3_ship(p) + 0.3 * vn3_ship(p * 2.03 + 7.1) + 0.15 * vn3_ship(p * 4.1 + 3.3);
}

// The sky_ship a way looks at, and the ground under the skyline, as bright as each lights level ground (a white ground's radiance: the sky_ship's as even).
fn sky_ship(d: vec3f) -> vec3f {
  return mix(shp.u_groundLight, shp.u_ambient, smoothstep(-0.04, 0.04, d.y));
}

// The light a face open all round takes: the sky_ship's as much as it looks up, the sunlit ground's as much as it looks down.
fn open__ship(n: vec3f) -> vec3f {
  return shp.u_ambient * (0.5 + 0.5 * n.y) + shp.u_groundLight * (0.5 - 0.5 * n.y);
}

// Its paint_ship in the world's light: what it reflects of the sky_ship's, the ground's and the star's where it falls, a dull gloss of the star and of the sky_ship.
fn paint_ship(col: vec3f, n: vec3f, sheen: f32) -> vec3f {
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let nl: f32 = dot(n, shp.u_sun);
  var lit: vec3f = reflects(col) * (open__ship(n) + shp.u_direct * max(nl, 0.0) * v_shine_ship.w + lamps_(n));
  lit += sheen * (shp.u_direct * 0.07 * pow(max(dot(n, normalize(v + shp.u_sun)), 0.0), 36.0) * step(0.0, nl) * v_shine_ship.w + sky_ship(reflect(-v, n)) * 0.25 * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0));
  return seen__ship(lit, 1.0);
}

// Its cell's edges: a wall darker to its foot; on a face, shade at the foot of a wall, a plate's rim worn_ship pale, a seam a thin line.
fn marked(col: vec3f, kind: f32, gap: f32, fine: f32) -> vec3f {
  // (A carved line: dark at its bottom, a pale lip just beside it.)
  if (kind > 2.5) {
    return col * (1.0 - 0.8 * fine * smoothstep(0.024, 0.01, gap)) * (1.0 + 0.14 * fine * smoothstep(0.024, 0.034, gap) * smoothstep(0.058, 0.034, gap));
  }
  if (kind > 1.5) {
    return col * (1.0 + 0.2 * mix(0.4, 1.0, fine) * smoothstep(0.028, 0.004, gap));
  }
  if (kind > 0.5) {
    return col * (1.0 - 0.46 * smoothstep(0.055, 0.0, gap));
  }
  return col;
}

fn edged(col_in: vec3f) -> vec3f {
  var col = col_in;
  var f: f32 = v_how_ship.y;
  if (f < -0.5) {
    return col * mix(0.6, 0.95, clamp(v_local_ship.y / max(v_local_ship.w, 1e-4), 0.0, 1.0));
  }
  var corners: f32 = floor(f / 4096.0);
  f -= corners * 4096.0;
  let way: f32 = floor(f / 1024.0);
  f -= way * 1024.0;
  let at: vec2f = v_local_ship.xy;
  let to: vec2f = v_local_ship.zw - v_local_ship.xy;
  let across_ship: f32 = select(abs(at.x * v_local_ship.w + at.y * v_local_ship.z - v_local_ship.z * v_local_ship.w), abs(at.x * v_local_ship.w - at.y * v_local_ship.z), way < 1.5);
  let span: f32 = length(v_local_ship.zw);
  var gap: array<f32, 5> = array<f32, 5>(at.x, to.x, at.y, to.y, across_ship / span);
  // (Thin lines fade where a pixel is wider than they are.)
  let fine: f32 = clamp(0.03 / max(fwidth(v_local_ship.x) + fwidth(v_local_ship.y), 1e-5), 0.0, 1.0);
  for (var k: i32 = 0; k < 5; k++) {
    col = marked(col, f - 4.0 * floor(f / 4.0), gap[k], fine);
    f = floor(f / 4.0);
  }
  // A slanted wall through_ship a corner of the cell: bottom left, bottom right, top right, top left.
  var slant: array<f32, 4> = array<f32, 4>(at.x * v_local_ship.w + at.y * v_local_ship.z, to.x * v_local_ship.w + at.y * v_local_ship.z, to.x * v_local_ship.w + to.y * v_local_ship.z, at.x * v_local_ship.w + to.y * v_local_ship.z);
  for (var k: i32 = 0; k < 4; k++) {
    col = marked(col, corners - 4.0 * floor(corners / 4.0), slant[k] / span, fine);
    corners = floor(corners / 4.0);
  }
  return col;
}

// How big a pixel is on the ship here, m.
fn pixel() -> f32 {
  return max(length(dpdx(v_at)), length(dpdy(v_at)));
}

// A grain, so much of it: a fine one close by, a coarser one that still shows from a few metres; each fading where a pixel is wider than it.
fn grained_ship(col_in: vec3f, much: f32) -> vec3f {
  var col = col_in;
  let px: f32 = pixel();
  col *= 1.0 + 0.16 * much * (vn3_ship(v_at * 60.0) - 0.5) * smoothstep(0.012, 0.004, px);
  return col * (1.0 + 0.07 * much * (vn3_ship(v_at * 17.0 + 4.0) - 0.5) * smoothstep(0.04, 0.014, px));
}

// The hull's paint_ship, as the show's films of the set piece have it, kept clean (`PAINT`): an olive brown gone a little verdigris in places and rusty in
// others, in broad soft patches, brushed on in smaller ones, grained_ship; a little grimier low down.
fn worn_ship(col_in: vec3f) -> vec3f {
  var col = col_in;
  let green: f32 = fbm3_ship(v_at * 1.3 + 3.1);
  let rust: f32 = fbm3_ship(v_at * 1.7 + 17.3);
  let brush: f32 = fbm3_ship(v_at * vec3f(6.0, 11.0, 7.0) + 5.0);
  col *= mix(vec3f(1.0), vec3f(0.87, 0.97, 0.95), 0.25 * smoothstep(0.44, 0.72, green + 0.4 * (brush - 0.5)));
  col *= mix(vec3f(1.0), vec3f(1.09, 1.0, 0.9), 0.25 * smoothstep(0.46, 0.72, rust + 0.5 * (brush - 0.5)));
  col *= 1.0 + 0.08 * (brush - 0.5);
  col = grained_ship(col, 0.7);
  return col * mix(0.972, 1.0, smoothstep(0.0, 1.1, v_at.y));
}

// The inside's metal, as the films of the set have it, kept clean (`METAL`): a dull bronze gone a little green in soft patches and golden in others,
// brushed on, grained_ship.
fn patina_ship(col_in: vec3f) -> vec3f {
  var col = col_in;
  let brush: f32 = fbm3_ship(v_at * vec3f(9.0, 15.0, 9.0) + 5.0);
  let green: f32 = fbm3_ship(v_at * 2.3 + 11.0) + 0.35 * (brush - 0.5);
  let gold: f32 = fbm3_ship(v_at * 2.9 + 23.0) + 0.4 * (brush - 0.5);
  col *= mix(vec3f(1.0), vec3f(0.89, 0.97, 0.94), 0.2 * smoothstep(0.42, 0.7, green));
  col *= mix(vec3f(1.0), vec3f(1.08, 1.0, 0.87), 0.2 * smoothstep(0.45, 0.72, gold));
  return grained_ship(col * (1.0 + 0.096 * (brush - 0.5)), 0.6);
}

// A plate's edge so far in from it (m): its paint_ship rubbed off in a thin pale line, here more, there hardly, and thinner a little way in.
fn rubbed(paint_ship: vec3f, in_: f32) -> vec3f {
  let px: f32 = pixel();
  let much: f32 = mix(0.5, vn3_ship(v_at * 5.0), 0.4);
  let fine: f32 = mix(0.5, vn3_ship(v_at * 45.0), 0.4);
  let wide: f32 = mix(0.0015, 0.006, much * much) * (0.6 + 0.8 * fine);
  let line: f32 = smoothstep(wide + 0.5 * px, wide - 0.5 * px - 0.0005, in_) * min(1.0, 1.6 * wide / px);
  let bare: vec3f = vec3f(0.6, 0.53, 0.39);
  return mix(paint_ship, bare, 0.6 * clamp(line * (0.45 + 0.5 * much) + 0.16 * smoothstep(0.014, 0.0, in_) * (0.3 + much), 0.0, 1.0));
}

// The ground of what is sunk in the hull: hammered, bumps of a centimetre or two (`fine` 1), or a paint_ship's own, so many times smaller; so much. How high
// it is, then the way out of it.
fn beaten(p: vec3f) -> f32 {
  return 0.65 * vn3_ship(p * 62.0) + 0.35 * vn3_ship(p * 125.0 + 9.0);
}

fn hammered(n: vec3f, fine: f32, much: f32) -> vec3f {
  let there: f32 = smoothstep(0.011 / fine, 0.003 / fine, pixel());
  if (there <= 0.0) {
    return n;
  }
  let p: vec3f = v_at * fine;
  let e: f32 = 0.004;
  let at: f32 = beaten(p);
  var slope: vec3f = vec3f(beaten(p + vec3f(e, 0.0, 0.0)), beaten(p + vec3f(0.0, e, 0.0)), beaten(p + vec3f(0.0, 0.0, e))) - at;
  slope -= n * dot(slope, n);
  return normalize(n - slope * there * much);
}

// The light of an even sky_ship over an outline seen_ship from a place: one edge's part of it, then how much of all that a surface faces that is, 0 to 1
// (where the outline dips under what it faces, as a ball as big would, cut by its horizon).
fn edgeLight(a_in: vec3f, b_in: vec3f) -> vec3f {
  var a = a_in;
  var b = b_in;
  a = normalize(a);
  b = normalize(b);
  let c: f32 = clamp(dot(a, b), -0.9999, 0.9999);
  return cross(a, b) * (acos(c) / (6.2832 * sqrt(1.0 - c * c)));
}

fn faced(light: vec3f, n: vec3f) -> f32 {
  let l: f32 = length(light);
  return max((l * l + dot(light, n)) / (l + 1.0), 0.0);
}

fn through_ship(which: i32, p: vec3f) -> vec3f {
  var sum: vec3f = vec3f(0.0);
  var mid: vec3f = vec3f(0.0);
  let n: i32 = select(6, 9, which == 2);
  for (var k: i32 = 0; k < n + fr.u_zero; k++) {
    let j: i32 = (k + 1) % n;
    let a: vec3f = select(select(select(shp.u_lid[k], BACK[k], which == 2), GLASS[k], which == 1), WAY[k], which == 0);
    let b: vec3f = select(select(select(shp.u_lid[j], BACK[j], which == 2), GLASS[j], which == 1), WAY[j], which == 0);
    sum += edgeLight(a - p, b - p);
    mid += a - p;
  }
  return select(sum, -sum, dot(sum, mid) < 0.0);
}

fn dialTop(col: vec3f, p: vec3f) -> vec3f {
  var at_: array<vec3f, 3> = array<vec3f, 3>(vec3f(0.95632, 1.0213575856276882, 2.0356464860310104), vec3f(0.95632, 1.0046052351338686, 2.0015213276176747), vec3f(0.95632, 1.092065558491212, 2.1796812455678185));
  var out_: array<vec3f, 3> = array<vec3f, 3>(vec3f(0.0, 0.8976676105617704, -0.4406731906394147), vec3f(0.0, 0.8976676105617704, -0.4406731906394147), vec3f(0.0, 0.8976676105617704, -0.4406731906394147));
  var across_: array<vec3f, 3> = array<vec3f, 3>(vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0), vec3f(1.0, 0.0, 0.0));
  for (var k: i32 = 0; k < 3; k++) {
    let d: vec3f = p - at_[k];
    if (dot(d, d) > 0.00009125999999999999) {
      continue;
    }
    let x: f32 = dot(d, across_[k]);
    let y: f32 = dot(d, cross(out_[k], across_[k]));
    let t1_: f32 = atan2(y, x) - shp.u_dials[k] + 3.14159265;
    let off: f32 = abs((t1_ - 6.2831853 * floor(t1_ / 6.2831853)) - 3.14159265);
    let pointer: f32 = (1.0 - smoothstep(0.16, 0.3, off)) * smoothstep(0.00156, 0.00273, length(vec2f(x, y)));
    return mix(col, vec3f(0.95, 0.92, 0.8), pointer);
  }
  return col;
}

fn sunny_ship(p: vec3f, n: vec3f) -> f32 {
  let graze: f32 = sqrt(max(0.0, 1.0 - dot(n, shp.u_sun) * dot(n, shp.u_sun)));
  let q: vec3f = (shp.u_light * vec4f(p + n * (0.004 + 0.012 * graze), 1.0)).xyz * 0.5 + 0.5;
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 9; k++) {
    sum += shade_u_sunDeep(vec3f(q.xy + vec2f(f32(k % 3 - 1), f32(k / 3 - 1)) * 0.00078125, q.z + 0.0002));
  }
  return clamp(sum / 3.6 - 1.5, 0.0, 1.0);
}

// Its place in the rear's own numbers: across_ship, up it, out of it.
fn onRear(p: vec3f) -> vec3f {
  let d: vec3f = p - vec3f(0.0, 0.0, -2.5969999999999995);
  return vec3f(p.x, dot(d, vec3f(0.0, 0.87250601594972, -0.4886033689318432)), dot(d, vec3f(0.0, -0.4886033689318432, -0.87250601594972)));
}

// How far fore of the middle of the wall between its two rooms a place is.
fn fore(p: vec3f) -> f32 {
  return (p.z + 0.325 * (p.y - 0.1689171646878658) - 0.2976) * 0.951;
}

// How much a place facing `n` sees of what is on the other side_ship of that wall: all on its own side_ship, else only through_ship its doorway, as far as its door is open
// (its leaves slide apart from the middle). In the wall (its lining, its leaves) the side_ship it faces is the side_ship it is on. Each room keeps its own light.
fn side_ship(p: vec3f, n: vec3f) -> f32 {
  let a: f32 = fore(p);
  return select(a, dot(n, vec3f(0.0, 0.3091, 0.951)), abs(a) < 0.0625);
}

// How far its side_ship lamps (the lamps of its bays and their grooves, in both rooms; the cockpit's white panels) and its dashboard (its desks, its console,
// the dash) are lit, apart from its lamps overhead (ShipLook panels; the owner: "Side lamps from the aft should be part of the same group as cockpit side_ship
// lights"); the aft cabin has no dashboard: its pale light, as its own lamps overhead.
fn panels(p: vec3f, n: vec3f) -> vec2f {
  return select(vec2f(shp.u_panels.x, shp.u_power.y), shp.u_panels, side_ship(p, n) >= 0.0);
}

// The second channel of the light near the walls: in the cockpit its desks' pale blue; in the aft cabin its grooves', warm, with its lamps overhead.
fn paleOf(p: vec3f, n: vec3f) -> vec3f {
  return select(vec3f(1.0, 0.9, 0.74), vec3f(0.72, 0.95, 1.1), side_ship(p, n) >= 0.0);
}

// How far what glows there is lit: up in its roof with the lamps overhead of its room; in the cockpit low and forward with its dashboard; else with its
// side_ship lamps.
fn glowing(p: vec3f, n: vec3f) -> f32 {
  let fore: bool = side_ship(p, n) >= 0.0;
  if (p.y > 1.9189) {
    return select(shp.u_power.y, shp.u_power.x, fore);
  }
  return select(shp.u_panels.x, shp.u_panels.y, fore && p.z > 1.6372 && p.y < 1.2689);
}

// What glows there tinted: the side_ship lamps' warmer, the rest as they are.
fn glowTint(p: vec3f, n: vec3f) -> vec3f {
  let fore: bool = side_ship(p, n) >= 0.0;
  let roof: bool = p.y > 1.9189;
  let dash: bool = fore && p.z > 1.6372 && p.y < 1.2689;
  return select(vec3f(1.0, 0.94, 0.84), vec3f(1.0), roof || dash);
}

fn across_ship(p: vec3f, n: vec3f, to: vec3f) -> f32 {
  let a: f32 = fore(p);
  let b: f32 = fore(to);
  if (side_ship(p, n) * b >= 0.0) {
    return 1.0;
  }
  let by: vec3f = mix(p, to, clamp(a / (a - b), 0.0, 1.0));
  let gap: f32 = clamp(0.396 * shp.u_door - 0.012, 0.0, 0.362);
  return smoothstep(0.02, -0.02, abs(by.x) - gap) * smoothstep(0.02, -0.02, by.y - 2.0549);
}

// How much of a lamp in its aft cabin a place sees: all inside, outside only through_ship the doorway.
fn seen_ship(lamp: vec3f) -> f32 {
  let at: vec3f = onRear(v_hull);
  let to: vec3f = onRear(lamp);
  let by: vec3f = mix(at, to, clamp(at.z / (at.z - to.z), 0.0, 1.0));
  let way: f32 = smoothstep(0.08, -0.08, abs(by.x) - 0.78) * smoothstep(-0.08, 0.08, by.y - 0.16) * smoothstep(0.08, -0.08, by.y - 2.445);
  return mix(way, 1.0, smoothstep(0.03, -0.049999999999999996, at.z));
}

// Its lamps overhead, fore and aft, as far as a place inside sees them, the other room's through_ship the door between them, or one outside through_ship the doorway.
fn lamps(n: vec3f, inside: f32) -> f32 {
  var l: f32 = 0.0;
  for (var k: i32 = 0; k < 2; k++) {
    let lamp: vec3f = select(vec3f(0.0, 2.068917164687866, -1.4168261780721112), vec3f(0.0, 2.068917164687866, 0.6941738219278887), k == 0);
    let d: vec3f = lamp - v_hull;
    l += select(shp.u_power.y, shp.u_power.x, k == 0) * seen_ship(lamp) * across_ship(v_hull, n, lamp) * (0.25 * inside + 0.75 * max(dot(n, normalize(d)), 0.0)) / (0.7 + 0.3 * dot(d, d));
  }
  return l;
}

// The small lamps hung overhead, each a beam straight down: the cockpit's two, the two by the ramp; each room's in the other only through_ship the door between them.
fn beams(n: vec3f) -> f32 {
  var l: f32 = 0.0;
  for (var k: i32 = 0; k < 4; k++) {
    let d: vec3f = SPOT[k] - v_hull;
    let far: f32 = dot(d, d);
    let down: f32 = d.y / sqrt(far);
    if (down < 0.866) {
      continue;
    }
    var t1_: f32;
    if (k > 1) {
      t1_ = shp.u_power.y * seen_ship(SPOT[k]);
    } else {
      t1_ = shp.u_power.x;
    }
    let see: f32 = t1_ * across_ship(v_hull, n, SPOT[k]);
    l += select(0.6, 1.3, k > 1) * see * smoothstep(0.866, 0.8988, down) * max(dot(n, d), 0.0) / sqrt(far) / (0.1 + far);
  }
  return l;
}

// How much of the headlight's beam falls on the ground so far from under its middle: within_ship its cone, as square to it as it falls, the less the further.
fn pool_ship(g: vec3f) -> f32 {
  let d: vec3f = g - (vec3f(0.0, 0.265, 3.838) + vec3f(0.0, shp.u_lift, 0.0));
  let far: f32 = length(d);
  return shp.u_head * smoothstep(0.866, 0.9703, dot(d / far, vec3f(0.0, -0.2149, 0.9766))) * max(-d.y / far, 0.0) * 4.5 / (1.0 + 0.25 * far * far);
}

// What can be shut in, the cabin and the ramp's inner side_ship: the day as far as it reaches, and the lamps, those overhead and those near by. On the ramp, the
// open sky_ship but for what the hull's back hides of it, and none once it is shut.
fn within_ship(col: vec3f, n: vec3f, ramp: bool, sheen: f32, near: vec2f) -> vec3f {
  var t1_: f32;
  if (ramp) {
    t1_ = smoothstep(-0.06, 0.12, onRear(v_hull).z);
  } else {
    t1_ = 0.0;
  }
  let outside: f32 = t1_;
  var day: f32 = 0.8 * faced(through_ship(1, v_hull), n) * across_ship(v_hull, n, vec3f(0.0, 1.578, 2.3));
  if (ramp) {
    day += outside * (1.0 - faced(through_ship(2, v_hull), n));
  } else {
    day += max(faced(through_ship(0, v_hull), n) - faced(through_ship(3, v_hull), n), 0.0) * across_ship(v_hull, n, vec3f(0.0, 1.436, -3.332));
  }
  // (The sky_ship's and the ground's light as much as it sees of them through_ship the openings; the star's where it falls through_ship them, as square as it falls;
  // its lamps', lux.)
  let nl: f32 = dot(n, shp.u_sun);
  var t2_: f32;
  if (nl > 0.0) {
    t2_ = nl * sunny_ship(v_hull, n) * v_shine_ship.w;
  } else {
    t2_ = 0.0;
  }
  let sun: f32 = t2_;
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  let lamp: vec3f = vec3f(1.0, 0.9, 0.74) * (0.68 * lamps(n, 1.0 - outside) + beams(n)) + SIDE_WARM * (1.5 * near.x) * panels(v_hull, n).x + paleOf(v_hull, n) * near.y * panels(v_hull, n).y;
  var lit: vec3f = reflects(col) * (open__ship(n) * min(day, 1.0) + shp.u_direct * sun + (lamp * 318.3098861837907 * shp.u_cd) + lamps_(n));
  lit += sheen * (shp.u_direct * 0.07 * pow(max(dot(n, normalize(v + shp.u_sun)), 0.0), 36.0) * sun + sky_ship(reflect(-v, n)) * 0.25 * min(day, 1.0) * pow(1.0 - clamp(dot(n, v), 0.0, 1.0), 5.0));
  return seen__ship(lit, 1.0);
}

// How much of a pixel so wide lies on the bars of a grid, one unit apart, so wide themselves.
fn bars(x: f32, wide: f32, px: f32) -> f32 {
  let w: f32 = max(px, 1e-4);
  let e: vec2f = vec2f(x - 0.5 * w, x + 0.5 * w);
  let on: vec2f = floor(e) * wide + min(fract(e), vec2f(wide));
  return (on.y - on.x) / w;
}

// A lamp behind a sheet full of holes, row over row; at: along it from its post and round it, m; how long it is. White hot in its middle, dying out aft.
fn grille(col: vec3f, at: vec2f, span: f32) -> vec3f {
  let q: vec2f = at / vec2f(0.0037, 0.0043);
  let px: vec2f = fwidth(q);
  let u: f32 = clamp(at.x / span, 0.0, 1.0);
  let glow: f32 = mix(0.34, 1.0, smoothstep(1.0, 0.6, u)) * mix(0.8, 1.0, smoothstep(0.0, 0.3, u));
  let light: vec3f = mix(col * 0.75, vec3f(1.0, 0.92, 0.74), glow * glow) * (0.3 + 0.82 * glow);
  return light * (1.0 - vec3f(0.5, 0.58, 0.68) * bars(q.y, 0.17, px.y)) * (1.0 - vec3f(0.16, 0.22, 0.3) * bars(q.x, 0.3, px.x));
}

// A rubber mat in tiles, full of holes set in fives; at: across_ship it and along it, m. (Its holes run into one grey where they are too small to see.)
fn holed(col: vec3f, at: vec2f) -> vec3f {
  let tile: vec2f = at - 0.305 * floor(at / 0.305);
  let q: vec2f = (tile - 0.0125) / 0.035;
  let px: f32 = max(length(dpdx(at)), length(dpdy(at))) / 0.035;
  var a: vec2f = abs(fract(q) - 0.25);
  var b: vec2f = abs(fract(q) - 0.75);
  a = min(a, 1.0 - a);
  b = min(b, 1.0 - b);
  var hole: f32 = smoothstep(0.31 + 0.5 * px, 0.31 - 0.5 * px, min(length(a), length(b))) * step(0.0, min(q.x, q.y)) * step(max(q.x, q.y), 8.0);
  hole = mix(hole, 0.5, smoothstep(0.45, 1.1, px));
  let side_ship: vec2f = min(tile, 0.305 - tile);
  let seam: f32 = smoothstep(0.004 + px * 0.02, 0.002, min(side_ship.x, side_ship.y)) * (1.0 - smoothstep(0.45, 1.1, px));
  return col * (1.0 - 0.88 * hole) * (1.0 - 0.45 * seam);
}
