// Made from the game's shaders by tools/today/modules.mjs.
//! uses: fungi, made/blocks, made/flora, made/globe, made/groundPaint, made/strewn, painted, shrubs, herbs, chollas, climbers, remains

fn rockPaint_painter(at: vec3f, n: ptr<function, vec3f>, bed: f32, stone: vec3f, moss: vec3f, grows: vec4f, light: f32, own: f32, px: f32, up: f32, shade: f32, foot: f32, cut: f32) -> vec3f {
  rockPx_ = px;
  // (Each rock elsewhere in the blocks; they lie aslant: on a flat side their cells would stand in rows.)
  let q: vec3f = mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64) * at + 23.0 * vec3f(own, fract(own * 7.31), fract(own * 23.17));
  let wide: vec4f = rockRelief(q, 1.5);
  let patches: vec4f = rockMarks(q, 1.3);
  let middle: vec4f = rockRelief(q, 4.1);
  let close: vec4f = rockRelief(q, 15.0);
  let broad: f32 = wide.x;
  let mid: f32 = middle.x;
  let fine: f32 = close.x;
  // Its stone: broad patches, warmer and cooler, here and there rusty.
  var c: vec3f = stone * (0.82 + fr.u_grain.z * (0.26 * broad + 0.1 * mid) + 0.04 * fine);
  c *= mix(vec3f(1.05, 1.0, 0.93), vec3f(0.95, 1.0, 1.06), smoothstep(0.3, 0.7, patches.z));
  c = mix(c, c * vec3f(1.14, 0.93, 0.72), fr.u_grain.w * 0.6 * smoothstep(0.55, 0.8, 0.6 * patches.w + 0.4 * mid));
  // Its beds: each its own tone; between two, here and there, the crack it splits along.
  let across: f32 = (bed + min(0.3, 0.6 * fr.u_beds.x) * (broad - 0.5) + min(0.06, 0.3 * fr.u_beds.x) * (mid - 0.5) + min(0.012, 0.16 * fr.u_beds.x) * (fine - 0.5)) / fr.u_beds.x;
  let one_: f32 = floor(across);
  let in_: f32 = across - one_;
  c *= 1.0 + fr.u_beds.y * cut * (1.0 - smoothstep(0.12, 0.4, px / fr.u_beds.x)) * (rockNumber(vec2f(one_, floor(own * 97.0))) - 0.5);
  let runs: f32 = rockMarks(q + 1.9 * floor(across + 0.5), 2.3).z;
  let thin: f32 = 0.001 + 0.0075 * smoothstep(0.56, 0.85, runs) * (0.3 + 1.2 * fine);
  let crack: f32 = (1.0 - smoothstep(thin, thin + 0.003 + px, min(in_, 1.0 - in_) * fr.u_beds.x)) * smoothstep(0.54, 0.68, runs) * (1.0 - smoothstep(0.012, 0.05, px)) * cut;
  c *= 1.0 - fr.u_beds.z * crack;
  // Its crystals; its pits, where its fine relief is lowest.
  if (fr.u_grain.x > 0.0) {
    let fleck: f32 = rockMarks(q, 46.0).y;
    c *= 1.0 + fr.u_grain.x * (0.15 * smoothstep(0.7, 0.8, fleck) - 0.22 * (1.0 - smoothstep(0.2, 0.3, fleck)));
  }
  let pit: f32 = fr.u_grain.y * (1.0 - smoothstep(0.2, 0.3, fine));
  c *= 1.0 - 0.14 * pit;
  // Where it broke, paler, rubbed here and there.
  c = mix(c, c * 1.15 + 0.025, 0.9 * grows.w * smoothstep(0.3, 0.62, 0.6 * mid + 0.4 * fine));
  // Its relief: uneven, as the light shows it.
  let n0: vec3f = (*n);
  // (Smooth here, rough there: where it broke clean, where it crumbled.)
  let crumbled: f32 = 0.3 + 0.7 * smoothstep(0.42, 0.68, patches.w);
  var climb: vec3f = (0.34 * (wide.yzw - 0.5) + crumbled * (0.36 * (middle.yzw - 0.5) + (0.5 + 0.5 * pit) * (close.yzw - 0.5))) * 0.9600;
  climb = climb * mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  *n = normalize((*n) - climb + (*n) * dot((*n), climb));
  // A desert's dark skin, on what sees the sky.
  c = mix(c, c * vec3f(0.62, 0.52, 0.45), grows.z * smoothstep(-0.2, 0.5, up + 0.9 * (broad - 0.5)));
  // Its foot, stained by its soil.
  c = mix(c, c * vec3f(0.74, 0.68, 0.57), 0.65 * (1.0 - smoothstep(0.0, 0.15, foot + 0.12 * (mid - 0.5))));
  // Lichens: round crusts in companies, pale, a few of them rust yellow, most where the light is.
  if (grows.y > 0.01) {
    let often: f32 = grows.y * smoothstep(0.34, 0.66, patches.w) * (0.85 + 0.15 * up);
    let spot: f32 = max(rockMarks(q, 15.0).x, rockMarks(q + 3.7, 34.0).x) + 0.55 * (fine - 0.5) + 0.25 * (mid - 0.5);
    let crust: f32 = smoothstep(0.0, 0.12, spot - 1.02 + 0.62 * often);
    c = mix(c, mix(vec3f(0.63, 0.66, 0.56), vec3f(0.66, 0.5, 0.24), smoothstep(0.68, 0.71, patches.z)) * (0.45 + 0.6 * dot(stone, vec3f(0.34))), 0.55 * crust);
  }
  // Moss: on its tops, in its hollows, on its shaded side; its edge ragged.
  let tufts: f32 = 0.6 * mid + 0.4 * fine;
  rockMoss_ = 0.82 * up + 0.26 * shade + 0.6 * (1.0 - light) + 0.55 * (tufts - 0.5) + 0.75 * (broad - 0.5);
  let grown: f32 = mossOn(rockMoss_, grows.x);
  if (grown > 0.0) {
    c = mix(c, moss * (0.68 + 0.24 * tufts + 0.18 * smoothstep(0.05, 0.5, rockMoss_ - 1.1 + 0.95 * grows.x)), 0.95 * grown);
    *n = normalize(mix((*n), n0, 0.4 * grown));
  }
  return c;
}

var<private> v_k_sprigged: f32;

var<private> v_high: f32;

fn h_sprigged(p: vec2f) -> f32 {
  return fract(sin(dot(p, vec2f(127.1, 311.7))) * 43758.5453);
}

fn vn2_sprigged(p: vec2f) -> f32 {
  let i: vec2f = floor(p);
  var f: vec2f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(h_sprigged(i), h_sprigged(i + vec2f(f32(1), f32(0))), f.x), mix(h_sprigged(i + vec2f(f32(0), f32(1))), h_sprigged(i + vec2f(f32(1), f32(1))), f.x), f.y);
}

fn fbm_sprigged(p: vec2f) -> f32 {
  return 0.55 * vn2_sprigged(p) + 0.3 * vn2_sprigged(p * 2.03 + 7.1) + 0.15 * vn2_sprigged(p * 4.1 + 3.3);
}

fn h3_sprigged(p: vec3f) -> f32 {
  return fract(sin(dot(p, vec3f(127.1, 311.7, 74.7))) * 43758.5453);
}

fn vn3_sprigged(p: vec3f) -> f32 {
  let i: vec3f = floor(p);
  var f: vec3f = fract(p);
  f = f * f * (3.0 - 2.0 * f);
  return mix(mix(mix(h3_sprigged(i), h3_sprigged(i + vec3f(f32(1), f32(0), f32(0))), f.x), mix(h3_sprigged(i + vec3f(f32(0), f32(1), f32(0))), h3_sprigged(i + vec3f(f32(1), f32(1), f32(0))), f.x), f.y), mix(mix(h3_sprigged(i + vec3f(f32(0), f32(0), f32(1))), h3_sprigged(i + vec3f(f32(1), f32(0), f32(1))), f.x), mix(h3_sprigged(i + vec3f(f32(0), f32(1), f32(1))), h3_sprigged(i + vec3f(f32(1), f32(1), f32(1))), f.x), f.y), f.z);
}

fn fbm3_sprigged(p: vec3f) -> f32 {
  return 0.55 * vn3_sprigged(p) + 0.3 * vn3_sprigged(p * 2.03 + 7.1) + 0.15 * vn3_sprigged(p * 4.1 + 3.3);
}

// Cells in 3D: the gap to the nearest edge, and the cell's own number.
fn vor3_sprigged(p: vec3f) -> vec2f {
  let i: vec3f = floor(p);
  var d1: f32 = 9.0;
  var d2: f32 = 9.0;
  var id: f32 = 0.0;
  for (var z: i32 = -1; z <= 1 + fr.u_zero; z++) {
    for (var y: i32 = -1; y <= 1 + fr.u_zero; y++) {
      for (var x: i32 = -1; x <= 1 + fr.u_zero; x++) {
        let g: vec3f = vec3f(f32(x), f32(y), f32(z));
        let c: vec3f = g + vec3f(h3_sprigged(i + g), h3_sprigged(i + g + 19.7), h3_sprigged(i + g + 41.3)) * 0.85;
        let d: f32 = length(c - fract(p));
        if (d < d1) {
          d2 = d1;
          d1 = d;
          id = h3_sprigged(i + g + 5.3);
        } else if (d < d2) {
          d2 = d;
        }
      }
    }
  }
  return vec2f(d2 - d1, id);
}

// Each leaf card cut_sprigged to its leaf: u along it, v across (-1 to 1).
fn cut_sprigged(m: i32, uv: vec2f) -> bool {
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
fn painted_sprigged(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>) -> vec3f {
  let n0: vec3f = (*n);
  var col: vec3f = colour;
  *foliage = 0.0;
  if (mat == 7) {
    col = tr.u_bark * (0.9 + 0.18 * fbm_sprigged(uv * vec2f(8.0, 3.0)));
  }
  if (mat == 28 || mat == 29 || mat == 23) {
    // The wood: the way it runs in the colour; the bark painted_sprigged in 3D along it.
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    col = tr.u_bark;
    if (mat == 28) {
      // Oak, after the owner's photograph, kept quiet: long narrow ridges up the wood, splitting and joining, soft fissures between, now and then
      // a faint crack across a ridge; the tops a little greyer; hardly any relief.
      var qq: vec3f = q * vec3f(15.0, 15.0, 0.9);
      let t1_: vec2f = 0.35 * vec2f(vn3_sprigged(q * vec3f(2.0, 2.0, 0.4)), vn3_sprigged(q * vec3f(2.0, 2.0, 0.4) + 5.0));
      qq.x += t1_.x;
      qq.y += t1_.y;
      let pl: vec2f = vor3_sprigged(qq);
      let id: f32 = pl.y;
      let along: f32 = q.z * (2.0 + 1.2 * fract(id * 13.7)) + id * 9.0;
      let crack: f32 = smoothstep(0.06, 0.0, abs(fract(along) - 0.5) * 2.0 - 0.9) * step(0.8, fract(id * 7.3 + floor(along) * 0.37));
      let rough: f32 = vn3_sprigged(q * vec3f(30.0, 30.0, 6.0));
      let H: f32 = smoothstep(0.0, 0.16, pl.x) * (1.0 - 0.3 * crack) * (0.95 + 0.05 * rough);
      let dpx: vec3f = dpdx(at);
      let dpy: vec3f = dpdy(at);
      let r1: vec3f = cross(dpy, (*n));
      let r2: vec3f = cross((*n), dpx);
      let det: f32 = dot(dpx, r1);
      *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * 0.0015);
      let deep: vec3f = tr.u_bark * 0.84;
      let top: vec3f = mix(tr.u_bark * 1.04, vec3f(0.42, 0.39, 0.35), 0.06 + 0.08 * vn3_sprigged(q * vec3f(3.0, 3.0, 0.8)));
      col = mix(deep, top * (0.97 + 0.05 * rough), H) * (0.97 + 0.06 * id);
      let moss: f32 = smoothstep(1.4, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3_sprigged(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
      col = mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.6);
    }
    if (mat == 29) {
      // Beech: smooth, cool silver-grey; soft round patches a little lighter or darker, laid where they are on the wood, never streaked along it
      // (streaks swirled at the forks: no marbling, the owner's); a few dark eyes where branches were; faint green algae on the shaded side; moss
      // low down.
      col *= 0.82 + 0.3 * fbm3_sprigged(at * 1.4);
      col = mix(col, col * 1.15 + vec3f(0.02, 0.025, 0.03), smoothstep(0.56, 0.7, fbm3_sprigged(at * 2.9 + 4.0)) * 0.6);
      col = mix(col, col * vec3f(0.74, 0.74, 0.74), smoothstep(0.6, 0.72, fbm3_sprigged(at * 2.2 + 9.0)) * 0.55);
      col *= 0.97 + 0.05 * vn3_sprigged(at * 16.0);
      let e: vec3f = q * vec3f(2.6, 2.6, 0.9);
      let f: vec3f = fract(e) - 0.5;
      let eye: f32 = step(0.84, h3_sprigged(floor(e))) * smoothstep(1.05, 0.75, length(f / vec3f(0.3, 0.3, 0.06)));
      col = mix(col, col * 0.5, eye * 0.75);
      let green: f32 = smoothstep(0.58, 0.76, fbm3_sprigged(at * 1.8 + 2.0)) * smoothstep(0.3, -0.4, dot(n0, sun));
      col = mix(col, col * vec3f(0.88, 0.96, 0.86), green * 0.5);
      col = mix(col, vec3f(0.32, 0.44, 0.18), smoothstep(1.2, 0.0, at.y) * smoothstep(0.5, 0.72, fbm3_sprigged(at * 4.0)) * 0.7);
    }
    if (mat == 23) {
      // Birch: white, its dashes across, dark marks, black at the foot.
      let dash: f32 = step(0.74, vn3_sprigged(q * vec3f(9.0, 9.0, 32.0)));
      let mark: f32 = smoothstep(0.66, 0.72, fbm3_sprigged(q * vec3f(4.0, 4.0, 1.3)));
      let foot: f32 = smoothstep(1.8, 0.2, at.y) * smoothstep(0.35, 0.6, fbm3_sprigged(q * vec3f(6.0, 6.0, 4.0)));
      col = vec3f(0.9, 0.88, 0.82) * (0.94 + 0.08 * vn3_sprigged(q * vec3f(14.0, 14.0, 3.0)));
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

fn leafy_sprigged(m: i32) -> bool {
  return m == 60 || m == 62 || m == 63 || m == 55 || m == 12 || m == 15 || m == 17 || m == 13 || m == 18 || m == 19 || m == 21 || m == 22 || m == 24 || m == 25 || m == 26 || m == 27 || m == 34 || m == 38 || m == 39 || head(m) || m == 46 || m == 48 || m == 49 || m == 50 || m == 51 || m == 53;
}

// What its year_sprigged makes of a card, by its own number: 2 a fruit, 1 a flower, 0 as it is, -1 fallen. Bark and twigs stay.
fn yearOf_sprigged(m: i32, k: f32) -> i32 {
  if (!leafy_sprigged(m)) {
    return 0;
  }
  // (A bud is a flower or a fruit, else nothing; so is a flower's head. Grass blades, an agave's swords, a mushroom never flower themselves, nor
  // any leaf of a look whose flowers are its buds, u_buds: their flowers are their buds.)
  let bud: bool = m == 34 || head(m);
  // (Beards of moss stay all year_sprigged, on a bare tree too.)
  if (m == 51) {
    return 0;
  }
  if (!bud && (m == 38 || m == 39 || m == 46 || m == 48 || m == 51 || pn.u_buds > 0.5)) {
    return select(-1, 0, k < pn.u_leaves);
  }
  if (k < pn.u_fruit.w) {
    return 2;
  }
  if (k < pn.u_fruit.w + pn.u_bloom.w) {
    return 1;
  }
  return select(-1, 0, !bud && k < pn.u_leaves);
}

// Round heads_sprigged of flowers, or of berries, in cells along the card.
fn heads_sprigged(uv: vec2f, cells: vec2f, r: f32) -> bool {
  let g: vec2f = vec2f(uv.x, uv.y * 0.5 + 0.5) * cells;
  let i: vec2f = floor(g);
  let f: vec2f = fract(g) - 0.5;
  let c: vec2f = (vec2f(h_sprigged(i + 1.3), h_sprigged(i + 7.9)) - 0.5) * 0.35;
  return length(f - c) > r * (0.8 + 0.4 * h_sprigged(i + 3.1));
}

fn leafOf_sprigged(m: i32, uv: vec2f) -> i32 {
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
      let h1: f32 = h_sprigged(vec2f(f32(i), 4.1));
      let h2: f32 = h_sprigged(vec2f(f32(i), 9.3));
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
// cut_sprigged into points to half way; a tree fern's frond, cut_sprigged three times over into lace; cecropia's hand of deep lobes. Whether a point is off it.
fn offBigLeaf_sprigged(m: i32, uv: vec2f) -> bool {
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
  // (Cecropia's hand round the card's middle, its stalk under it: nine lobes cut_sprigged nearly to the centre.)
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
    return v > w || (v > 0.2 + 0.5 * h_sprigged(vec2f(tear, 5.0)) && abs(fract(u * 11.0) - 0.5) < 0.04);
  }
  if (m == 50) {
    return v > 0.95 * pow(sin(3.1416 * (0.1 + 0.9 * u)), 0.65) * (1.0 - 0.3 * u) || (u < 0.16 && v < 0.3 * (1.0 - u / 0.16));
  }
  return false;
}

// A banana's paddle, rounded at both ends, torn from its edge towards its midrib in strips; an elephant ear's heart, its two lobes either side of
// the stalk; a beard of moss, strands hanging, ragged at their ends; cast-up weed, forked straps with bladders.
fn offStrips_sprigged(m: i32, uv: vec2f) -> bool {
  let u: f32 = uv.x;
  let v: f32 = abs(uv.y);
  if (m == 51) {
    return fract(uv.y * 4.0 + 0.3 * sin(u * 9.0)) > 0.55 || u > 0.55 + 0.45 * h_sprigged(vec2f(floor(uv.y * 4.0 + 0.3 * sin(u * 9.0)), 2.0));
  }
  let x: f32 = clamp(u * 5.0, 0.0, 5.0);
  let cell: f32 = floor(x);
  let strap: f32 = abs(uv.y - (h_sprigged(vec2f(cell, 1.0)) - 0.5) * 1.2) * 4.0;
  return (strap > 0.5 && length(vec2f(fract(x) - 0.5, strap - 0.9)) > 0.3) || u > 0.98;
}

fn cutFlora_sprigged(m: i32, uv: vec2f, is: i32) -> bool {
  if (is < 0) {
    return true;
  }
  if (m >= 69) {
    return offCholla_(m, uv, v_k_sprigged);
  }
  if (m == 64) {
    return false;
  }
  if (m == 65) {
    return climbCut_(m, uv, v_k_sprigged, 1.0);
  }
  if (m >= 60) {
    return offHerb_(m, uv, is);
  }
  if (head(m)) {
    return offHead(m, uv, is);
  }
  // (A bud card's flowers or fruit fewer and bigger: three along it, a cactus's flower, an agave's plate, a grass head's tuft.)
  if (m == 34 && is > 0) {
    return heads_sprigged(uv, vec2f(3.0, 1.0), select(0.32, 0.44, is == 1));
  }
  if (is == 1) {
    return uv.x < 0.05 || heads_sprigged(uv, vec2f(5.0, 2.0), 0.4);
  }
  if (is == 2) {
    return uv.x < 0.12 || heads_sprigged(uv, vec2f(7.0, 2.5), 0.22);
  }
  if (m == 55) {
    return offSpray_(uv);
  }
  if (smallLeaves(m)) {
    return leafOf_sprigged(m, uv) < 0;
  }
  if (m == 51 || m == 52) {
    return offStrips_sprigged(m, uv);
  }
  // (A lily's pad: round, a notch cut_sprigged into it from its edge to its middle.)
  if (m == 53) {
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return length(p) > 0.96 || (p.x > 0.0 && abs(p.y) < 0.12 * p.x + 0.01);
  }
  if (bigLeaf(m)) {
    return offBigLeaf_sprigged(m, uv);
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
    let bare: f32 = 1.0 - 0.6 * pn.u_leaves;
    if (abs(p.y) < max(mix(0.014, 0.004, u), aa) * bare && u < 0.97) {
      return false;
    }
    for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
      let u0: f32 = 0.16 + 0.19 * f32(i);
      let a: vec2f = vec2f(u0, 0.0);
      let b: vec2f = vec2f(min(u0 + 0.32, 0.98), select(-0.26, 0.26, i % 2 == 0) * (0.8 + 0.4 * h_sprigged(vec2f(f32(i), 2.0))));
      if (toSegment(p, a, b) < max(mix(0.008, 0.0025, (u - u0) / 0.32), aa) * bare) {
        return false;
      }
    }
    return true;
  }
  return cut_sprigged(m, uv);
}

// A leaf's colour at this moment of its year_sprigged: a flower's, a fruit's, or its own times the season's tone.
fn year_sprigged(col: vec3f, uv: vec2f, k: f32, is: i32) -> vec3f {
  if (is == 1) {
    return pn.u_bloom.xyz * (0.86 + 0.2 * uv.x);
  }
  if (is == 2) {
    return pn.u_fruit.xyz * (0.82 + 0.36 * h_sprigged(floor(uv * vec2f(7.0, 2.5))));
  }
  return col * mix(pn.u_toneA, pn.u_toneB, k);
}

// As painted_sprigged(), with the flora's barks (small scales; a pine's grey plates below, thin orange flakes above), twigs and needles, and the year_sprigged.
fn paintedFlora_sprigged(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {
  *foliage = 0.0;
  if (mat == 46) {
    return fungusPaint(uv, colour, k);
  }
  if (mat == 56) {
    return grownBark_bake(at, colour, sun, n);
  }
  if (mat == 55) {
    *foliage = 1.0;
    let leaf_: Leaf_ = sprayLeaf_(uv, k);
    if (leaf_.tone < 0.0) {
      return colour * -leaf_.tone;
    }
    return worn_(year_sprigged(colour * leaf_.tone, uv, k, is), leaf_.worn);
  }
  if (mat >= 72) {
    return leftPaint_(mat, uv, at, colour, n, foliage);
  }
  if (mat >= 69) {
    return chollaPaint_(mat, uv, colour, k, foliage);
  }
  if (mat == 64 || mat == 65) {
    return climbPaint_(mat, uv, colour, k, vec3f(1.0), foliage);
  }
  if (mat >= 60) {
    *foliage = 1.0;
    return herbHead_(mat, uv, year_sprigged(herbTone_(mat, uv, colour), uv, k, is), is);
  }
  if (mat == 30 || mat == 31) {
    let n0: vec3f = (*n);
    let A: vec3f = normalize(colour);
    let s1: vec3f = normalize(cross(A, normalize(vec3f(0.31, 0.52, 0.79))));
    let s2: vec3f = cross(A, s1);
    let q: vec3f = vec3f(dot(at, s1), dot(at, s2), dot(at, A));
    let upper: f32 = select(0.0, smoothstep(0.3, 0.55, at.y / max(1.0, tr.u_crown.y + tr.u_crownSize.y)), mat == 31);
    let pl: vec2f = vor3_sprigged(q * mix(select(vec3f(11.0, 11.0, 6.0), vec3f(5.0, 5.0, 1.7), mat == 31), vec3f(13.0, 13.0, 5.0), upper));
    let H: f32 = smoothstep(0.0, select(0.18, 0.12, mat == 31), pl.x);
    let dpx: vec3f = dpdx(at);
    let dpy: vec3f = dpdy(at);
    let r1: vec3f = cross(dpy, (*n));
    let r2: vec3f = cross((*n), dpx);
    let det: f32 = dot(dpx, r1);
    *n = normalize(abs(det) * (*n) - sign(det) * (dpdx(H) * r1 + dpdy(H) * r2) * mix(select(0.0012, 0.003, mat == 31), 0.0005, upper));
    let grey: vec3f = select(tr.u_bark, vec3f(0.37, 0.32, 0.28), mat == 31);
    var col: vec3f = mix(grey * 0.72, grey * (0.96 + 0.14 * pl.y), H);
    col = mix(col, tr.u_bark * (0.9 + 0.2 * pl.y) * (0.9 + 0.15 * vn3_sprigged(q * vec3f(22.0, 22.0, 5.0))), upper);
    let moss: f32 = smoothstep(1.3, 0.1, at.y) * smoothstep(0.5, 0.72, fbm3_sprigged(q * vec3f(5.0, 5.0, 2.0))) * smoothstep(0.2, -0.4, dot(n0, sun));
    return mix(col, vec3f(0.3, 0.42, 0.16), moss * 0.55);
  }
  if (mat == 20) {
    return colour * (0.82 + 0.3 * uv.x);
  }
  // A palm's or bamboo's ringed trunk (v, metres along it): a darker ring every 22 cm. A mossy bark: moss over most of it, all round.
  if (mat == 32) {
    let d: f32 = abs(fract(uv.y / 0.22) - 0.5);
    return tr.u_bark * (0.92 + 0.14 * fbm_sprigged(vec2f(uv.x * 3.0, uv.y * 0.6))) * (1.0 - 0.35 * smoothstep(0.43, 0.5, d));
  }
  if (mat == 33) {
    let q: vec3f = at * 9.0;
    let f: f32 = fbm3_sprigged(q);
    *foliage = 1.0;
    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3_sprigged(q * 3.0)), smoothstep(0.3, 0.55, f) * 0.8 + 0.12);
  }
  // A cactus's skin: ribs (u: a crest at each whole number), pale stars of spines along their crests every few centimetres; a pad's, dotted
  // all over with them (uv: metres on the pad). Red earth: crumbly, streaked by the rain running down, damp at its foot.
  if (mat == 35 || mat == 36) {
    var skin: vec3f = tr.u_bark * (0.88 + 0.2 * fbm_sprigged(uv * vec2f(3.0, 1.2)));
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
    let streak: f32 = fbm_sprigged(vec2f(atan2(at.z, at.x) * 4.0, at.y * 0.4));
    return tr.u_bark * (0.78 + 0.3 * fbm3_sprigged(at * 3.0)) * (0.9 + 0.18 * streak) * (0.82 + 0.18 * smoothstep(0.0, 0.5, at.y));
  }
  // A flower's head as the year_sprigged says, a cup's heart yellow. A cushion: tiny rosettes, pink stars over it while the year_sprigged has flowers. Pale lichen:
  // a grey-white sponge. A mushroom: its cap's colour, white spots on a red one, its gills darker. A fallen trunk's bark, moss on what faces the sky.
  if (head(mat)) {
    *foliage = 1.0;
    var c: vec3f = year_sprigged(colour, uv, k, is);
    return select(c, mix(c, vec3f(0.95, 0.78, 0.2), smoothstep(0.3, 0.14, length(vec2f((uv.x - 0.5) * 2.0, uv.y)))), mat == 40 && is == 1);
  }
  if (mat == 44) {
    var c: vec3f = tr.u_bark * (0.78 + 0.32 * vn3_sprigged(at * 70.0)) * (0.9 + 0.15 * fbm3_sprigged(at * 12.0));
    var t1_: vec3f;
    if (pn.u_bloom.w > 0.0) {
      t1_ = mix(c, pn.u_bloom.xyz, herbDots_(at) * min(1.0, pn.u_bloom.w * 2.0));
    } else {
      t1_ = c;
    }
    return t1_;
  }
  if (mat == 45) {
    return tr.u_bark * (0.72 + 0.36 * fbm3_sprigged(at * 30.0)) * (0.85 + 0.2 * vn3_sprigged(at * 95.0));
  }
  // (A glasswort's beads, fleshy, the season's colour: green, then red to purple.)
  if (mat == 48) {
    return year_sprigged(colour * (0.9 + 0.15 * vn3_sprigged(at * 40.0)), uv, k, is);
  }
  if (mat == 46) {
    var c: vec3f = colour * (0.9 + 0.15 * fbm_sprigged(uv * vec2f(6.0, 30.0)));
    if (colour.x > 0.55 && colour.y < 0.3 && (*n).y > 0.3) {
      c = mix(c, vec3f(0.95, 0.93, 0.88), smoothstep(0.62, 0.68, vn3_sprigged(at * 80.0)));
    }
    return select(c, c * 0.7, (*n).y < -0.3);
  }
  if (mat == 47) {
    let bark: vec3f = tr.u_bark * (0.8 + 0.3 * fbm3_sprigged(at * vec3f(6.0, 2.0, 6.0)));
    return mix(bark, vec3f(0.24, 0.36, 0.12) * (0.8 + 0.4 * vn3_sprigged(at * 9.0)), smoothstep(0.25, 0.75, (*n).y + 0.3 * (fbm3_sprigged(at * 3.0) - 0.5)));
  }
  // Its buds: as the year_sprigged says, flowers or fruit. An agave's swords paler down their middle, dark at their points; grass green at its foot, straw
  // at its tips.
  if (mat == 34) {
    *foliage = 1.0;
    return year_sprigged(colour, uv, k, is);
  }
  if (mat == 38) {
    *foliage = 1.0;
    return year_sprigged(mix(colour * (0.9 + 0.16 * (1.0 - abs(uv.y))), colour * 0.45, smoothstep(0.88, 0.99, uv.x)), uv, k, is);
  }
  // (A blade redder than green is a dead one: the season does not turn it.)
  if (mat == 39) {
    *foliage = 1.0;
    var c: vec3f = mix(colour, colour * vec3f(1.35, 1.25, 0.75), 0.6 * uv.x * uv.x);
    var t2_: vec3f;
    if (colour.x > colour.y) {
      t2_ = c;
    } else {
      t2_ = year_sprigged(c, uv, k, is);
    }
    return t2_;
  }
  // Beards of moss grey-green, paler at their ends; cast-up weed dark and wet-shining, its card's own colour.
  if (mat == 51) {
    *foliage = 1.0;
    return year_sprigged(colour * (0.85 + 0.3 * uv.x), uv, k, is);
  }
  // The mats' own stone, banded like an onion (its bands straight and faint, uneven: never a marbled swirl, the owner's rule); the living mat on
  // what faces the sky, its share the season's (u_leaves): thick and bright in the warm season, grey and cracked in the dry; its colour the
  // corner's times the season's tone.
  if (mat == 54) {
    let band: f32 = 0.5 + 0.3 * sin(at.y * 170.0) + 0.2 * sin(at.y * 61.0 + 1.3);
    let stone: vec3f = tr.u_bark * (0.9 + 0.1 * band) * (0.9 + 0.12 * fbm3_sprigged(at * 4.0));
    let top: f32 = smoothstep(0.25, 0.75, (*n).y) * smoothstep(1.0 - pn.u_leaves, 1.25 - pn.u_leaves, 0.55 + 0.45 * fbm3_sprigged(at * 5.0));
    var t3_: f32;
    if (pn.u_leaves < 0.6) {
      t3_ = smoothstep(0.05, 0.0, abs(fract(fbm3_sprigged(at * 9.0) * 4.0) - 0.5));
    } else {
      t3_ = 0.0;
    }
    let crack: f32 = t3_;
    return mix(stone, colour * mix(pn.u_toneA, pn.u_toneB, 0.5) * (0.8 + 0.3 * vn3_sprigged(at * 30.0)), top * (1.0 - 0.7 * crack));
  }
  if (mat == 53) {
    *foliage = 1.0;
    let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
    return year_sprigged(colour * (0.85 + 0.15 * length(p) + 0.08 * sin(atan2(p.y, p.x) * 14.0)), uv, k, is);
  }
  if (mat == 52) {
    return colour * (0.8 + 0.3 * vn3_sprigged(at * 20.0));
  }
  // A banana's midrib pale; an elephant ear's veins.
  if (mat == 49 || mat == 50) {
    *foliage = 1.0;
    let rib: f32 = select(smoothstep(0.05, 0.0, abs(abs(uv.y) - 0.5 * uv.x) * (1.0 - uv.x)) * 0.5, smoothstep(0.07, 0.03, abs(uv.y)), mat == 49);
    return year_sprigged(mix(colour * (0.88 + 0.2 * uv.x), colour * 1.45 + 0.08, rib), uv, k, is);
  }
  // The big leaves: paler towards their tips, a fan's pleats in light and shade.
  if (bigLeaf(mat)) {
    *foliage = 1.0;
    let pleat: f32 = select(1.0, 0.9 + 0.2 * abs(sin(atan2(uv.y * 0.8, uv.x) * 26.0)), mat == 24);
    return year_sprigged(colour * (0.86 + 0.22 * uv.x) * pleat, uv, k, is);
  }
  if (mat == 18 || mat == 19) {
    *foliage = 1.0;
    return year_sprigged(colour * (0.88 + 0.22 * uv.x) * (1.0 + 0.08 * smoothstep(0.05, 0.0, abs(uv.y))), uv, k, is);
  }
  // (Its leaves each a little lighter or darker, its twig darker.)
  if (smallLeaves(mat)) {
    *foliage = 1.0;
    let i: i32 = leafOf_sprigged(mat, uv);
    var t4_: vec3f;
    if (i == 9) {
      t4_ = colour * 0.62;
    } else {
      t4_ = colour * (0.86 + 0.26 * h_sprigged(vec2f(f32(i), 1.7)));
    }
    return year_sprigged(t4_, uv, k, is);
  }
  var col: vec3f = painted_sprigged(mat, uv, at, colour, sun, n, foliage);
  var t5_: vec3f;
  if ((*foliage) > 0.5) {
    t5_ = year_sprigged(col, uv, k, is);
  } else {
    t5_ = col;
  }
  return t5_;
}
