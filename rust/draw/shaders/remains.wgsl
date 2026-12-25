// What a wood, a shore and termites leave on a world's ground (the plant maker's, docs/plant-maker-plan/19-what-is-left.md; forms/src/flora/remains), in
// the plants' pixels, near and for their pictures: dead wood (material 72), its bark left in patches, its bare wood cracked along and grey; earth (73), a
// termites' wall or what a tree's roots tore up. Told in a corner's colour: how much of its bark is left there, or how dark and damp the earth is; its own share; how
// much moss or litter lies on it. uv.x how far round it, uv.y metres along it. Its kind's own numbers (`Remains::painted`): u_barkA its bark's colour, how
// far apart its cracks are, m; u_barkB its bare wood's; u_leafA its earth's, whether termites built it; u_leafB its moss's.
//! uses: made/blocks, made/flora

// How high a termites' wall stands out at a place, m: lobes of mud side by side, a hand or two wide, each a night's work, with a crease round it; the rain's
// runnels down between them; its grains.
fn mudHigh_(at: vec3f, own: f32, px: f32) -> f32 {
  let p: vec3f = at + 0.05 * vn3_plant(at * 6.0 + 17.0 * own);
  let lobe: f32 = sqrt(abs(2.0 * vn3_plant(p * vec3f(5.0, 4.0, 5.0) + 11.0 * own) - 1.0));
  let runnel: f32 = abs(2.0 * vn3_plant(p * vec3f(6.5, 0.7, 6.5) + 29.0 * own) - 1.0);
  let grain: f32 = smoothstep(0.012, 0.004, px) * vn3_plant(at * 45.0);
  return 0.034 * lobe + 0.02 * runnel + 0.006 * grain;
}

// A termites' wall: its lobes and runnels in the light; dark down its creases and between its walls; in patches darker and warmer, where it was mended
// last and is damp yet; paler where the sun has baked it.
fn mudWall_(at: vec3f, told: vec3f, way: ptr<function, vec3f>, px: f32) -> vec3f {
  let own: f32 = told.y;
  let n: vec3f = *way;
  let near: f32 = smoothstep(0.09, 0.03, px);
  var crease: f32 = 0.18;
  if (near > 0.0) {
    let e: f32 = max(0.012, px);
    let h: f32 = mudHigh_(at, own, px);
    let slope: vec3f = (vec3f(mudHigh_(at + vec3f(e, 0.0, 0.0), own, px), mudHigh_(at + vec3f(0.0, e, 0.0), own, px), mudHigh_(at + vec3f(0.0, 0.0, e), own, px)) - h) / e;
    *way = normalize(n - 0.9 * near * (slope - n * dot(n, slope)));
    crease = mix(crease, 1.0 - smoothstep(0.012, 0.034, h), near);
  }
  let broad: f32 = vn3_plant(at * vec3f(1.3, 1.0, 1.3) + 5.0 * own);
  let damp: f32 = smoothstep(0.6, 0.68, broad + 0.12 * (vn3_plant(at * 7.0 + own) - 0.5));
  var col: vec3f = tr.u_leafA.xyz * (0.9 + 0.2 * vn3_plant(at * vec3f(3.1, 2.3, 3.1) + 7.0 * own)) * (0.97 + 0.12 * clamp(n.y, 0.0, 1.0));
  col = mix(col, col * vec3f(0.74, 0.69, 0.65), 0.8 * damp);
  return col * (1.0 - 0.34 * crease) * (1.0 - 0.6 * told.x);
}

fn leftPaint_(m: i32, uv: vec2f, at: vec3f, told: vec3f, way: ptr<function, vec3f>, foliage: ptr<function, f32>) -> vec3f {
  let own: f32 = told.y;
  let n: vec3f = *way;
  let px: f32 = max(length(fwidth(at)), 0.0005);
  // (Moss and litter on what faces the sky, in cushions.)
  let cushion: f32 = fbm3_plant(at * 5.0 + 11.0 * own);
  let mossed: f32 = smoothstep(0.42, 0.58, cushion + 0.55 * (told.z - 0.6) + 0.35 * (n.y - 0.4) * step(0.02, told.z)) * step(0.02, told.z);
  let moss: vec3f = tr.u_leafB.xyz * (0.7 + 0.5 * vn3_plant(at * 38.0)) * (0.85 + 0.3 * cushion);
  if (m == 73 && tr.u_leafA.w > 0.5) {
    *foliage = 0.0;
    return mudWall_(at, told, way, px);
  }
  if (m == 73) {
    let grain: f32 = vn3_plant(at * 60.0);
    let lump: f32 = fbm3_plant(at * 7.0 + 5.0 * own);
    var col: vec3f = tr.u_leafA.xyz * (0.8 + 0.3 * lump + 0.12 * (grain - 0.5) * smoothstep(0.03, 0.008, px));
    // (Torn up: clods, stones a hand wide, root hairs.)
    let stone: f32 = smoothstep(0.7, 0.76, vn3_plant(at * 11.0));
    col = mix(col, vec3f(0.42, 0.4, 0.37) * (0.85 + 0.3 * grain), 0.55 * stone);
    col *= 1.0 - 0.45 * told.x;
    // (Last year's leaves over it, between the moss.)
    let litter: f32 = smoothstep(0.35, 0.6, vn3_plant(at * vec3f(23.0, 9.0, 23.0)) + 0.6 * (told.z - 0.7)) * step(0.02, told.z);
    col = mix(col, mix(tr.u_leafA.xyz, vec3f(0.36, 0.25, 0.14), 0.7) * (0.75 + 0.5 * h_trees(floor(at.xz * 26.0))), 0.75 * litter);
    *foliage = mossed;
    return mix(col, moss, mossed);
  }
  // Its bare wood: grey fibres along it, long cracks running with them, thinner than a pixel into their mean.
  let turns: f32 = uv.x * 6.2831853;
  let round_: vec2f = vec2f(cos(turns), sin(turns));
  let fibre: f32 = vn3_plant(vec3f(round_ * 16.0, uv.y * 3.0 + 19.0 * own));
  let split: f32 = abs(vn3_plant(vec3f(round_ * 6.5, uv.y * 0.9 + 7.0 * own)) - 0.5);
  let fine: f32 = smoothstep(0.02, 0.006, px);
  let crack: f32 = mix(0.12, smoothstep(0.045, 0.0, split), fine);
  var wood: vec3f = tr.u_barkB.xyz * (0.84 + 0.26 * fibre) * (1.0 - 0.5 * crack);
  wood *= 0.92 + 0.16 * vn3_plant(at * 3.0 + own);
  // Its bark, where it is left: plates between furrows; its edge a step up from the wood.
  let left: f32 = fbm3_plant(vec3f(round_ * 1.7, uv.y * 1.6) + 13.0 * own);
  let has: f32 = smoothstep(0.0, 0.035, told.x - 0.28 - 0.9 * (left - 0.3));
  let far: f32 = max(tr.u_barkA.w, 0.03);
  let furrow: f32 = smoothstep(0.02, 0.2, abs(vn3_plant(vec3f(round_ * 0.45 / far, uv.y * 0.22 / far + 3.0 * own)) - 0.5));
  let bark: vec3f = tr.u_barkA.xyz * (0.62 + 0.42 * furrow) * (0.9 + 0.2 * vn3_plant(at * 31.0));
  let edge: f32 = has * (1.0 - has) * 4.0;
  let col: vec3f = mix(wood, bark, has) * (1.0 - 0.45 * edge);
  *foliage = mossed;
  return mix(col, moss, mossed);
}
