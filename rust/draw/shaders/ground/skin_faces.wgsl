//! uses: bound, ground/broad_faces, ground/painting, ground/stone, made/blocks

// What makes a skin over the ground, as it is painted: crust, mud, snow (rust-plan/20, parts 9 and 16; the owner, 2026-12-24: "Yes, all of them"), once for a world: two
// looks of each, each of two faces, one 1.7 m wide and a broad one. Their colours are by the scale (ground/scale.wgsl).
// A dry crust broken in plates a hand or two wide, their edges lifted and curled, fine cracks across them, dust in the gaps; its second face, broad.
fn crustPlates_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadPlates_(uv, 1041, 9, 0.9, 0.035, 0.0);
  }
  let low: f32 = swells_(uv, 3, 1051, 3);
  let at: vec2f = bent_(bent_(uv, 0.014, 7, 1053), 0.004, 30, 1055);
  let p: Plate_ = plates_(at, 9, 1057);
  // (Some lie flat and whole, others curl; the gap wider round those.)
  let curl: f32 = fract(p.id * 9.3) * smoothstep(-0.3, 0.2, swell_(uv, 4, 1059));
  let wide: f32 = 0.012 + 0.04 * curl;
  let up: f32 = smoothstep(wide, wide + 0.03, p.edge);
  let lift: f32 = curl * (1.0 - smoothstep(wide, 0.3, p.edge));
  // (A finer net of them, broken: only here and there.)
  let net: Plate_ = plates_(at, 24, 1061);
  let j: f32 = (1.0 - smoothstep(0.0, 0.055, net.edge)) * smoothstep(0.0, 0.16, swell_(uv, 6, 1063));
  let fine: f32 = swells_(uv, 46, 1065, 4);
  let pit: f32 = pits_(uv, 70, 1067, 0.18);
  return vec2f(0.5 + 0.08 * low + 0.1 * (p.id - 0.5) + 0.13 * fine + 0.12 * lift - 0.26 * (1.0 - up) - up * (0.13 * j + 0.08 * pit),
    clamp(0.16 + 0.12 * low + up * (0.3 + 0.32 * lift + 0.06 * leaning_(p) + 0.05 * fine - 0.07 * j - 0.05 * pit), 0.0, 1.0));
}
// Salt or lime: a pan of wide plates, most of them six-sided, whose edges grew into raised ragged rims, crumbling, split along their tops, the plates blistered
// and pitted; its second face, broad.
fn crustSalt_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadPlates_(uv, 1071, 8, 1.0, 0.03, 1.0);
  }
  let low: f32 = swells_(uv, 3, 1081, 3);
  let p: Plate_ = columns_(bent_(bent_(uv, 0.03, 5, 1083), 0.008, 24, 1085), vec2i(5, 6), 1087);
  let rough: f32 = swells_(uv, 34, 1089, 5);
  // (The rim: high along the joint, wide here and nearly gone there, its outer side steep and ragged; a hollow of shade at its foot.)
  let grew: f32 = smoothstep(-0.45, 0.35, swells_(uv, 7, 1091, 2));
  let wide: f32 = max(0.012, 0.035 + 0.075 * grew + 0.1 * rough);
  let rim: f32 = (1.0 - smoothstep(0.35 * wide, wide, p.edge)) * mix(0.35, 1.0, grew) * (0.8 + 0.6 * rough);
  let foot: f32 = (1.0 - smoothstep(wide, wide + 0.09, p.edge)) * smoothstep(0.7 * wide, wide, p.edge) * grew;
  let split: f32 = (1.0 - smoothstep(0.004, 0.02, p.edge)) * grew;
  let blister: Laid_ = things_(uv, 24, 1093, Things_(0.6, 0.3, 1.1, 1.8, 1.3, 9, 0.95, 0.5, 0.0, 0.0, 2.0, 0.1, vec3f(0.05, -0.1, 0.35), 4, 0.0));
  let pit: f32 = pits_(uv, 60, 1097, 0.1);
  let grain: f32 = grain_(uv, 1099);
  return vec2f(0.46 + 0.06 * low + 0.1 * rough + 0.1 * rim - 0.07 * foot - 0.2 * split + 0.05 * smoothstep(0.0, 0.2, blister.h) - 0.1 * pit + 0.05 * grain,
    clamp(0.26 + 0.12 * low + 0.07 * rough + 0.34 * rim - 0.14 * split + rests_(blister, 24, 0.12) - 0.05 * pit, 0.0, 1.0));
}
// Wet mud: soft rounded swells settled by their own weight, flat and dark where water stood in the low places, a few bubbles, small slumps at their edges; its
// second face, broad.
fn mudWet_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadWet_(uv, 1111, 0.39, 0.0, 0.06);
  }
  let at: vec2f = bent_(uv, 0.02, 7, 1121);
  let low: f32 = swells_(at, 3, 1123, 3);
  let lump: f32 = swells_(at, 9, 1125, 3);
  let fine: f32 = swells_(uv, 36, 1127, 3);
  let own: f32 = 0.5 + 0.55 * low + 0.3 * lump + 0.05 * fine;
  // (A level that soft ground flows down to: flat under it, a small bank round it.)
  let level_: f32 = 0.42;
  let wet: f32 = 1.0 - smoothstep(-0.03, 0.05, own - level_);
  let bank: f32 = exp(-42.0 * abs(own - level_ - 0.05));
  let bubble: Laid_ = things_(uv, 40, 1131, Things_(0.35, 0.2, 0.7, 2.0, 1.1, 9, 1.0, 0.7, 0.0, 0.0, 2.0, 0.12, vec3f(0.03, 0.05, 0.4), 4, 0.0));
  let h: f32 = max(own, level_ + 0.02 * lump);
  return vec2f(0.5 + 0.12 * low + 0.09 * lump + 0.08 * fine * (1.0 - wet) - 0.17 * wet + 0.06 * bank + 0.05 * smoothstep(0.0, 0.15, bubble.h), clamp(h + rests_(bubble, 40, 0.07), 0.0, 1.0));
}
// Drying mud: thick plates two hands wide, smooth, their edges rounded over, deep dark cracks between that narrow as they go, thin ones begun across them; its
// second face, broad.
fn mudDrying_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadPlates_(uv, 1141, 10, 1.0, 0.045, 0.0);
  }
  let low: f32 = swells_(uv, 3, 1151, 3);
  let at: vec2f = bent_(bent_(uv, 0.016, 6, 1153), 0.005, 22, 1155);
  let p: Plate_ = plates_(at, 6, 1157);
  let dry: f32 = smoothstep(-0.32, 0.2, swell_(uv, 3, 1159) + 0.3 * swell_(uv, 9, 1161));
  let wide: f32 = 0.008 + 0.05 * dry * (0.6 + 0.8 * fract(p.id * 6.1));
  let open_: f32 = 1.0 - smoothstep(0.55 * wide, wide + 0.012, p.edge);
  let over: f32 = smoothstep(wide, wide + 0.14, p.edge);
  let j: vec3f = joints_(at, 17, 1163, 0.4 * dry, 0.035);
  let fine: f32 = swells_(uv, 40, 1167, 4);
  let pit: f32 = pits_(uv, 48, 1169, 0.24);
  return vec2f(0.5 + 0.08 * low + 0.08 * (p.id - 0.5) + 0.08 * fine + 0.07 * dry - 0.3 * open_ - 0.05 * (1.0 - over) - 0.14 * j.x - 0.07 * pit,
    clamp(0.12 + 0.1 * low + (1.0 - open_) * (0.36 + 0.2 * over + 0.05 * leaning_(p) + 0.05 * fine - 0.09 * j.x - 0.05 * pit), 0.0, 1.0));
}
// Settled snow: soft swells, a thin crust the wind has scoured here and there, its edges a grain high; its second face, broad: low drifts
// lying no way more than another (ripples, laid metres apart, had shown from afar as a faint weave, 2026-12-12).
fn snowSettled_(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let low: f32 = swells_(uv, 3, 201 + 40 * v, 3);
  let fine: f32 = swells_(uv, 34, 202 + 40 * v, 3);
  let grain: f32 = grain_(uv, 203);
  if (v == 1) {
    let up: f32 = swells_(bent_(uv, 0.03, 5, 204), 9, 205, 3);
    return vec2f(0.5 + 0.05 * low + 0.03 * up + 0.03 * fine, clamp(0.46 + 0.36 * low + 0.16 * up + 0.05 * fine, 0.0, 1.0));
  }
  // (Scoured: a low ragged step where the crust is gone, a hand or two of it here and there, fading out elsewhere: a step all round was a thin line that
  // curled about, seen on a plain of it, 2026-12-24.)
  let edge: f32 = mix(0.09, 0.9, smoothstep(-0.25, 0.1, swells_(uv, 4, 209, 2)));
  let gone: f32 = smoothstep(0.1, 0.1 + edge, swells_(bent_(uv, 0.008, 9, 207), 5, 208, 3));
  return vec2f(0.5 + 0.05 * low + 0.03 * fine + 0.04 * grain - 0.03 * gone, 0.5 + 0.28 * low + 0.07 * fine + 0.02 * grain - 0.06 * gone * (1.0 - 0.5 * fine));
}
// Old snow the sun has eaten: shallow cups a foot wide side by side, thin crests between them, coarse grains; its second face, broad: soft hollows.
fn snowOld_(uv: vec2f) -> vec2f {
  let grain: f32 = grain_(uv, 1251);
  let fine: f32 = swells_(uv, 44, 1253, 3);
  if (fr.u_paint_variant == 1) {
    let broad: f32 = swells_(uv, 4, 1255, 4);
    return vec2f(0.5 + 0.05 * broad + 0.03 * fine, 0.48 + 0.44 * broad + 0.05 * fine);
  }
  let low: f32 = swells_(uv, 3, 1257, 3);
  let at: vec2f = bent_(uv, 0.014, 8, 1259);
  let n: i32 = 6;
  let p: vec2f = at * f32(n);
  let cell: vec2i = vec2i(floor(p));
  // (How far the middles of the cups near are, the nearest most: a bowl round each, a crest where two are as near.)
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 25; k++) {
    let c: vec3f = corner_(cell + vec2i(k % 5 - 2, k / 5 - 2), n, 1261);
    let d: vec2f = c.xy - p;
    sum += exp(-9.0 * dot(d, d) * (0.75 + 0.5 * c.z));
  }
  let bowl: f32 = clamp(-log(max(sum, 1e-6)) / 9.0, 0.0, 0.7);
  let alive: f32 = smoothstep(-0.4, 0.15, swell_(uv, 3, 1263));
  let up: f32 = mix(0.16, bowl, alive);
  return vec2f(0.47 + 0.05 * low + 0.12 * (up - 0.16) + 0.05 * grain + 0.03 * fine, clamp(0.26 + 0.2 * low + 1.05 * up + 0.05 * fine + 0.02 * grain, 0.0, 1.0));
}
fn skinFace_(look: i32, uv: vec2f) -> vec2f {
  switch (look) {
    case 9: { return crustPlates_(uv); }
    case 22: { return crustSalt_(uv); }
    case 10: { return mudWet_(uv); }
    case 23: { return mudDrying_(uv); }
    case 24: { return snowOld_(uv); }
    default: { return snowSettled_(uv); }
  }
}
