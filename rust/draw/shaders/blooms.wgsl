// The sorts one kind of small plant's flowers come in (docs/plant-maker-plan/27-many-more-flowers.md), and the petals they are cut and painted by: each sort
// three numbers (forms/src/flora/herbs/blooms.rs `Sort::told`): its cut (how many petals, five bits; how they end, three; how wide, three; its marking,
// three; its rows, two; a bit that it is there), its colour, its second colour, eight bits each. The first's cut u_leafB w, its second colour u_leafC w, its
// colour its year's; then the others' in a row, from u_barkA w to u_barkC w.
//! uses: made/blocks, made/flora

// How light the plant is that is drawn now, among its kind (0.82 to 1.16): its sort goes by it. Told by whoever draws one (made/pass_plant).
var<private> herbOne_: f32 = 0.82;
// How far its flower is open, and how much of a bud it is (sown/opens); whole in its pictures and in its shadow.
var<private> herbOpen_: vec2f = vec2f(1.0, 0.0);

// Which of a kind's sorts a plant is, of four (`SHARES`).
fn sortOf_(light: f32) -> i32 {
  let c: f32 = fract((light - 0.82) / 0.34 * 11.13);
  return select(select(select(3, 2, c < 0.91), 1, c < 0.76), 0, c < 0.5);
}
fn sortHue_(told: f32) -> vec3f {
  let c: u32 = u32(told + 0.5);
  return vec3f(vec3u(c, c >> 8u, c >> 16u) & vec3u(255u)) / 255.0;
}
// This plant's: its cut; its colour, under 0 its year's; its second colour. The first's where its kind has no more.
fn sort_() -> vec3f {
  let n: i32 = sortOf_(herbOne_);
  let first: vec3f = vec3f(tr.u_leafB.w, -1.0, tr.u_leafC.w);
  let other: vec3f = select(select(tr.u_barkC.yzw, vec3f(tr.u_barkB.zw, tr.u_barkC.x), n == 2), vec3f(tr.u_barkA.w, tr.u_barkB.xy), n == 1);
  return select(first, other, n > 0 && other.x > 0.5);
}
fn sortBits_(cut: u32, from_: u32, bits: u32) -> f32 { return f32((cut >> from_) & ((1u << bits) - 1u)); }

// How wide a petal is at `t` of its length, 1 at its widest, and how much of its length it has there at `x` across it (-1 to 1): by how it ends (0 round, 1
// pointed, 2 notched, 3 fringed, 4 squared).
fn petalWide_(tip: i32, t: f32) -> f32 {
  if (tip == 1) {
    return pow(max(sin(3.1416 * pow(clamp(t, 0.0, 1.0), 0.86)), 0.0), 0.9);
  }
  if (tip == 0) {
    return pow(max(sin(3.1416 * pow(clamp(t, 0.0, 1.0), 1.7)), 0.0), 0.6);
  }
  return 0.3 + 0.7 * smoothstep(0.0, 0.62, t);
}
fn petalLong_(tip: i32, x: f32, own: f32) -> f32 {
  if (tip == 2) {
    return (0.8 + 0.2 * smoothstep(0.0, 0.42, abs(x))) * sqrt(max(1.0 - 0.72 * x * x * x * x, 0.0));
  }
  if (tip == 3) {
    return 1.0 - 0.1 * x * x - 0.16 * petalHash_(floor(x * 6.0 + 9.0) + 7.0 * own);
  }
  if (tip == 4) {
    return 1.0 - 0.09 * abs(sin(x * 7.8)) - 0.12 * pow(abs(x), 6.0);
  }
  return 1.0;
}
fn petalHash_(a: f32) -> f32 { return fract(sin(a * 127.1 + 3.7) * 43758.5453); }

// On a flat head, from its middle: the petal a point is on. How far along it, 0 to 1 (under 0: on none), how far across, -1 to 1, its row, its own number.
fn rayAt_(p: vec2f) -> vec4f {
  let cut: u32 = u32(sort_().x + 0.5);
  let n: f32 = max(sortBits_(cut, 0u, 5u), 3.0);
  let tip: i32 = i32(sortBits_(cut, 5u, 3u));
  let wide: f32 = mix(0.62, 1.3, sortBits_(cut, 8u, 3u) / 7.0);
  let rows: i32 = max(i32(sortBits_(cut, 14u, 2u)), 1);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x) / 6.2831853 * n;
  // (Its inner rows over its outer ones: the shortest first.)
  for (var k: i32 = rows - 1; k >= 0; k--) {
    let at: f32 = a + 0.5 * f32(k);
    let own: f32 = petalHash_(((floor(at) % n) + n) % n + 31.0 * f32(k));
    let long: f32 = (0.97 - 0.09 * own) * (1.0 - 0.27 * f32(k));
    let t: f32 = r / long;
    let x: f32 = (fract(at) - 0.5) * 2.0 * r / max(wide * petalWide_(tip, t) * 0.8, 0.001);
    if (abs(x) < 1.0 && t < petalLong_(tip, x, own)) {
      return vec4f(t, x, f32(k), own);
    }
  }
  return vec4f(-1.0, 0.0, 0.0, 0.0);
}

// What a flower's colour is, by its sort: its year's own is the first's. `c`: as its year has it, along its card.
fn flowered_(c: vec3f, is: i32) -> vec3f {
  let s: vec3f = sort_();
  return select(c, sortHue_(s.y) * 0.96, is == 1 && s.y >= 0.0);
}
// The same on a petal, `q` its place on it (`rayAt_`): lighter to its end, faint veins along it, its second colour where its marking has it.
fn petalled_(c: vec3f, q: vec4f) -> vec3f {
  let s: vec3f = sort_();
  let mark: i32 = i32(sortBits_(u32(s.x + 0.5), 11u, 3u));
  let x: f32 = abs(q.y);
  var much: f32 = 0.0;
  if (mark == 1) {
    much = smoothstep(0.62, 0.36, q.x + 0.12 * x);
  }
  if (mark == 2) {
    much = smoothstep(0.62, 0.86, max(x, q.x));
  }
  if (mark == 3) {
    much = smoothstep(0.34, 0.16, x + 0.2 * q.x);
  }
  if (mark == 4) {
    let g: vec2f = vec2f(q.x * 9.0, q.y * 2.6);
    much = step(length(fract(g + vec2f(0.0, 0.5 * floor(g.x % 2.0))) - 0.5), 0.3) * smoothstep(0.86, 0.6, q.x);
  }
  let vein: f32 = 1.0 - 0.09 * smoothstep(0.35, 0.5, abs(fract(q.y * 2.5) - 0.5)) * (1.0 - q.x);
  return mix(c, sortHue_(s.z), 0.92 * much) * (vein * (0.76 + 0.26 * smoothstep(0.0, 0.8, q.x) - 0.1 * q.z + 0.1 * q.w));
}
// A spike's or a bell's in two colours, `t` up it.
fn inTwo_(c: vec3f, t: f32, is: i32) -> vec3f {
  let s: vec3f = sort_();
  return mix(c, sortHue_(s.z), select(0.0, 0.85 * smoothstep(0.62, 0.18, t), is == 1 && sortBits_(u32(s.x + 0.5), 11u, 3u) > 0.5));
}

// A face: two petals up, two aside, its lip under them. Which of its petals a point is on (0 to 3, 4 its lip; under 0 none), and where on it, as `rayAt_`.
fn faceAt_(uv: vec2f) -> vec4f {
  let cut: u32 = u32(sort_().x + 0.5);
  let pointed: bool = sortBits_(cut, 5u, 3u) == 1.0;
  let wide: f32 = mix(0.26, 0.44, sortBits_(cut, 8u, 3u) / 7.0);
  let p: vec2f = vec2f(uv.y, 2.0 * uv.x - 1.0);
  for (var i: i32 = 4; i >= 0; i--) {
    let lip: bool = i == 4;
    let side: f32 = select(-1.0, 1.0, (i & 1) == 0);
    let a: f32 = select(select(0.38, 1.6, i > 1) * side, 3.1416, lip);
    let way: vec2f = vec2f(sin(a), cos(a));
    let t: f32 = dot(p, way) / select(0.9, 0.98, lip);
    let x: f32 = dot(p, vec2f(way.y, -way.x)) / (select(1.0, 1.55, lip) * wide * max(petalWide_(select(0, 1, pointed && !lip), t), 0.001));
    if (t > 0.0 && t < select(1.0, petalLong_(2, x, 0.0), lip) && abs(x) < 1.0) {
      return vec4f(t, x, f32(i), 0.5);
    }
  }
  return vec4f(-1.0, 0.0, 0.0, 0.0);
}
// A plume of tiny flowers: how far a point is from its nearest one's middle, 1 at its edge; over 9 where it is off its plume.
fn frothAt_(uv: vec2f) -> f32 {
  let w: f32 = 0.96 * pow(max(1.0 - uv.x, 0.0), 0.75) * smoothstep(-0.03, 0.14, uv.x) * (0.78 + 0.22 * sin(uv.x * 34.0));
  if (abs(uv.y) > w) {
    return 10.0;
  }
  let g: vec2f = vec2f(uv.x * 19.0, uv.y * 7.0 + 3.0 * petalHash_(floor(uv.x * 19.0)));
  let i: vec2f = floor(g);
  let own: vec2f = vec2f(h_trees(i + 3.0), h_trees(i + 17.0));
  return length(fract(g) - 0.3 - 0.4 * own) / (0.3 + 0.2 * own.x + 0.16 * smoothstep(0.7, 0.0, abs(uv.y) / w));
}

// A torch's flowers: long tubes hung round it, each over the feet of those under it. How far down its tube a point is (under 0: on none), how far across it.
fn torchAt_(uv: vec2f) -> vec2f {
  let w: f32 = max(0.86 * pow(max(1.0 - uv.x, 0.0), 0.42) * smoothstep(-0.1, 0.2, uv.x), 0.04);
  for (var k: i32 = 2; k >= 0; k--) {
    let row: f32 = floor(uv.x * 11.0) + f32(k);
    let along: f32 = (row + 1.0 - uv.x * 11.0) / 3.0;
    let a: f32 = uv.y / w * 2.6 + 0.5 * (row % 2.0);
    let x: f32 = (fract(a) - 0.5) / (0.3 + 0.16 * along);
    if (abs(x) < 1.0 && row < 12.0 && abs(floor(a) + 0.5 - 0.5 * (row % 2.0)) < 2.4 && along < 1.0 - 0.12 * x * x) {
      return vec2f(along, x);
    }
  }
  return vec2f(-1.0, 0.0);
}

// Whether a point is off one of these heads, open or in seed: a petal of a card of its own (7) or its raised heart, a face (8), a plume (9), a torch (11).
fn offBloom_(form: i32, uv: vec2f, is: i32) -> bool {
  if (form == 9) {
    return frothAt_(uv) > select(1.0, 0.8, is == 2);
  }
  if (form == 11) {
    return torchAt_(vec2f(uv.x, uv.y * select(1.0, 1.5, is == 2))).x < 0.0;
  }
  if (form == 8) {
    return select((faceAt_(uv).x < 0.0), (length(vec2f(uv.x - 0.5, uv.y)) > 0.3), is == 2);
  }
  if (uv.x > 1.5) {
    let y: f32 = uv.x - 2.0;
    return abs(uv.y) > sqrt(max(1.0 - y * y, 0.0)) || (y > 0.8 && h_trees(floor(uv * 9.0)) > 0.6);
  }
  if (is == 2) {
    return uv.x > 0.5 || abs(uv.y) > 0.3;
  }
  let tip: i32 = i32(sortBits_(u32(sort_().x + 0.5), 5u, 3u));
  let x: f32 = uv.y / max(petalWide_(tip, uv.x), 0.001);
  return abs(x) > 1.0 || uv.x > petalLong_(tip, x, 0.3);
}
// And its colour there.
fn bloomed_(form: i32, uv: vec2f, c_in: vec3f, is: i32) -> vec3f {
  let c: vec3f = flowered_(c_in, is);
  if (form == 9) {
    return c * mix(1.08, 0.62, smoothstep(0.3, 1.0, frothAt_(uv)));
  }
  if (form == 11) {
    let q: vec2f = torchAt_(vec2f(uv.x, uv.y * select(1.0, 1.5, is == 2)));
    return inTwo_(c, uv.x, is) * ((0.58 + 0.5 * q.x) * (1.0 - 0.3 * q.y * q.y));
  }
  if (form == 8) {
    if (is == 2) {
      return c;
    }
    let q: vec4f = faceAt_(uv);
    // (Its marking on its lip alone; its throat always a little of its second colour.)
    let throat: f32 = smoothstep(0.26, 0.1, length(vec2f(uv.y, 2.0 * uv.x - 1.0)));
    return mix(select(c * (0.8 + 0.24 * q.x), petalled_(c, q) * 1.06, q.z > 3.5), sortHue_(sort_().z), 0.7 * throat);
  }
  if (uv.x > 1.5) {
    return tr.u_barkA.xyz * (0.55 + 0.6 * (uv.x - 2.0)) * (0.8 + 0.5 * h_trees(floor(uv * vec2f(9.0, 7.0))));
  }
  if (is == 2) {
    return c;
  }
  let tip: i32 = i32(sortBits_(u32(sort_().x + 0.5), 5u, 3u));
  return petalled_(c, vec4f(uv.x, uv.y / max(petalWide_(tip, uv.x), 0.001), 0.0, 0.5));
}
