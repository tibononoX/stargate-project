//! uses: bound, ground/broad_faces, ground/leaf, ground/painting, ground/sward, made/blocks

// What grows and what it sheds, painted (rust-plan/20, part 16): grass thick and thin, its litter of leaves and of needles, its humus of mould and of peat, two faces
// each. Their colours: the grass's in three bands of its tone (ground/sward_tones.wgsl), the others' by the scale (ground/scale.wgsl).

// Grass lying down: long flat blades drawn out to a point, three out of one root, ten deep over one another, those of a hand's width more or less one way and
// every other layer another; soil and dead needles where they leave a gap, straw among them.
fn grassThick_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadTufts_(uv, 801, 0.8);
  }
  let low: f32 = swells_(uv, 4, 811, 3);
  let at: vec2f = bent_(uv, 0.006, 8, 813);
  var n: array<i32, 10> = array<i32, 10>(11, 13, 12, 14, 11, 12, 13, 12, 14, 11);
  var gap: array<f32, 10> = array<f32, 10>(0.016, 0.0135, 0.015, 0.012, 0.0165, 0.01, 0.0135, 0.015, 0.0125, 0.01);
  var wide: array<f32, 10> = array<f32, 10>(0.0043, 0.0035, 0.004, 0.0032, 0.0043, 0.0036, 0.0036, 0.0039, 0.0033, 0.0035);
  var on: vec2f = thatch_(uv, 1200, low, 0.42);
  for (var k: i32 = 0; k < 10; k++) {
    // (Two layers of blades alone, lying more as they fell.)
    var o: Lying_ = Lying_(1.0, 1.0, gap[k], 1.85, wide[k], 0.42, 0.72, 1390 + k % 2, 0.003);
    let alone: bool = k == 5 || k == 9;
    if (alone) {
      o = Lying_(0.8, 0.0, gap[k], 1.95, wide[k], 0.42, 0.3, 1391, 0.003);
    }
    let b: Blade_ = blades_(at, n[k], 1310 + 10 * k, o);
    on = laidDown_(on, b, bladed_(b, f32(k) / 9.0, 0.42), 0.27 + 0.13 * low + 0.014 * f32(k), select(0.5, 0.3, alone), 0.42);
  }
  return on;
}

// Thin turf: small tufts of three to five blades, bent every way, as much soil and dead needles seen as grass.
fn grassThin_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadTufts_(uv, 831, 0.5);
  }
  let low: f32 = swells_(uv, 4, 841, 3);
  var n: array<i32, 6> = array<i32, 6>(15, 17, 14, 16, 18, 15);
  var many: array<f32, 6> = array<f32, 6>(1.0, 2.0, 0.0, 1.0, 1.0, 0.0);
  var gap: array<f32, 6> = array<f32, 6>(0.013, 0.0105, 0.01, 0.0155, 0.012, 0.01);
  var wide: array<f32, 6> = array<f32, 6>(0.0037, 0.003, 0.0035, 0.0036, 0.0031, 0.0032);
  var on: vec2f = thatch_(uv, 1500, low, 0.43);
  for (var k: i32 = 0; k < 6; k++) {
    let alone: bool = many[k] < 0.5;
    let b: Blade_ = blades_(uv, n[k], 1610 + 10 * k, Lying_(select(0.62, 0.55, alone), many[k], gap[k], select(1.8, 1.9, alone), wide[k], 0.55, 0.4, 1699, 0.003));
    on = laidDown_(on, b, bladed_(b, 0.25 + f32(k) / 8.0, 0.43), 0.26 + 0.13 * low + 0.014 * f32(k), select(0.5, 0.3, alone), 0.43);
  }
  return on;
}

// Fallen leaves lying thick: three deep, of the kinds its world's woods shed, ribbed and curled, each its own brown, dark between them where older ones rot;
// its second face, broad: heaped here, thin there.
fn litterLeaves_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 861, vec3f(0.0, 0.5, 0.8), vec3f(0.25, -0.15, 0.15), 0.8, 0.0, 1.0);
  }
  let low: f32 = swells_(uv, 3, 871, 3);
  let l: Pile_ = piled_(uv, 15, 873, 3, 0.8, 0.6);
  let is: f32 = step(1e-4, l.h);
  let fine: f32 = swells_(uv, 56, 879, 3);
  let spot: f32 = smoothstep(0.12, 0.3, swells_(uv + 0.31 * vec2f(l.id, fract(7.0 * l.id)), 30, 881, 2));
  return vec2f(0.28 + 0.06 * low + 0.1 * fine + is * (0.18 + 0.34 * (l.id - 0.45) + 0.1 * l.vein + 0.12 * (l.curl - 0.5) - 0.12 * spot) - 0.16 * l.under,
    clamp(0.06 + 0.12 * low + 0.05 * fine + 0.78 * l.h, 0.0, 1.0));
}

// Needles lying thick, every way over one another, on their own dark mould, heaped a little here and there; its second face, broad.
fn litterNeedles_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadLying_(uv, 891, vec3f(0.0, 0.15, 0.7), vec3f(0.2, -0.1, 0.15), 0.8, 0.0, 1.0);
  }
  let low: f32 = swells_(uv, 4, 901, 4);
  // (Some 5 mm wide, a point and a half of the picture: as thin as it can hold.)
  let a: Strand_ = strands_(uv, 42, 903, Strands_(1.0, 2.6, 0.062, 0.14, 0.0, 0.0));
  let b: Strand_ = strands_(uv, 38, 905, Strands_(1.0, 2.6, 0.058, 0.14, 0.0, 0.0));
  let c: Strand_ = strands_(uv, 46, 907, Strands_(1.0, 2.6, 0.068, 0.1, 0.0, 0.0));
  let hs: vec3f = vec3f(select(0.0, 0.32 + 0.6 * a.h, a.h > 0.0), select(0.0, 0.2 + 0.6 * b.h, b.h > 0.0), select(0.0, 0.05 + 0.6 * c.h, c.h > 0.0));
  let on: f32 = max(hs.x, max(hs.y, hs.z));
  var l: Strand_ = c;
  if (hs.y >= on) { l = b; }
  if (hs.x >= on) { l = a; }
  let is: f32 = step(1e-4, on);
  let fine: f32 = swells_(uv, 50, 909, 3);
  let deep: f32 = 1.0 - smoothstep(0.1, 0.55, on);
  return vec2f(0.32 + 0.09 * low + 0.08 * fine + is * (0.14 + 0.3 * (l.id - 0.5)) - 0.14 * deep, clamp(0.16 + 0.36 * low + 0.06 * fine + 0.42 * on, 0.0, 1.0));
}

// Forest mould: dark soft crumbs, what is left of rotted leaves flat among them, a fine root here and there; its second face, broad.
fn humusMould_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadWet_(uv, 1181, 0.32, 0.3, 0.06);
  }
  let low: f32 = swells_(uv, 3, 1191, 3);
  let at: vec2f = bent_(uv, 0.005, 24, 1193);
  let a: Laid_ = things_(at, 19, 1195, Things_(0.8, 0.35, 1.25, 1.9, 1.4, 7, 0.8, 0.75, 0.2, 0.3, 2.0, 0.16, vec3f(0.35, -0.3, 0.2), 4, 0.35));
  let b: Laid_ = things_(at, 46, 1197, Things_(0.95, 0.5, 1.3, 1.5, 1.3, 6, 0.8, 0.85, 0.15, 0.3, 2.0, 0.2, vec3f(0.6, -0.4, 0.1), 4, 0.35));
  let crumbs: f32 = max(rests_(a, 19, 0.4), rests_(b, 46, 0.26));
  let id: f32 = select(b.id, a.id, rests_(a, 19, 0.4) >= crumbs);
  let l: Pile_ = piled_(uv, 13, 1201, 1, 0.4, 1.0);
  let root: Strand_ = strands_(bent_(uv, 0.02, 8, 1205), 6, 1207, Strands_(0.4, 3.0, 0.045, 0.7, 0.0, 0.6));
  let fine: f32 = swells_(uv, 60, 1209, 3);
  // (Leaves half sunk in it: gone where the crumbs stand higher.)
  let leaf: f32 = step(1e-4, l.h) * smoothstep(-0.02, 0.05, 0.16 + 0.12 * l.curl - 0.6 * crumbs);
  let is: f32 = step(1e-4, root.h);
  let bare: f32 = 0.36 + 0.1 * low + 0.12 * fine + 0.14 * (id - 0.5) * smoothstep(0.0, 0.05, crumbs) - 0.14 * max(a.foot, 0.5 * b.foot) + 0.1 * crumbs;
  return vec2f(mix(mix(bare, 0.47 + 0.16 * (l.id - 0.5) + 0.07 * l.vein - 0.1 * l.under + 0.08 * fine, 0.85 * leaf), 0.58 + 0.1 * (root.id - 0.5), 0.8 * is),
    clamp(0.2 + 0.18 * low + 0.07 * fine + max(crumbs, max(leaf * (0.12 + 0.1 * l.curl), is * (0.1 + 0.2 * root.h))), 0.0, 1.0));
}

// Peat: black and spongy, matted fibres in soft lumps, wet and smooth between them; its second face, broad.
fn humusPeat_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadWet_(uv, 1221, 0.38, 0.75, 0.09);
  }
  let low: f32 = swells_(bent_(uv, 0.02, 6, 1231), 4, 1233, 4);
  let lump: f32 = swells_(uv, 13, 1235, 3);
  let a: Strand_ = strands_(uv, 28, 1237, Strands_(0.9, 2.6, 0.07, 0.5, 0.45, 0.3));
  let b: Strand_ = strands_(uv, 36, 1239, Strands_(1.0, 2.4, 0.09, 0.5, 0.45, 0.3));
  let on: f32 = max(select(0.0, 0.2 + 0.6 * a.h, a.h > 0.0), 0.5 * b.h);
  let id: f32 = select(b.id, a.id, a.h > 0.0);
  let wet: f32 = smoothstep(0.02, 0.25, -low - 0.4 * lump);
  let fine: f32 = swells_(uv, 60, 1241, 3);
  return vec2f(0.4 + 0.14 * low + 0.1 * lump + 0.1 * fine + (1.0 - wet) * (0.18 * (id - 0.45) + 0.16 * (on - 0.3)) - 0.1 * wet, clamp(0.34 + 0.4 * low + 0.24 * lump + 0.06 * fine + 0.24 * on * (1.0 - 0.8 * wet), 0.0, 1.0));
}

fn grownFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 0: { return grassThick_(uv); }
    case 25: { return grassThin_(uv); }
    case 2: { return litterLeaves_(uv); }
    case 26: { return litterNeedles_(uv); }
    case 27: { return humusPeat_(uv); }
    default: { return humusMould_(uv); }
  }
}
