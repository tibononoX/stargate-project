//! uses: noised

// What its place lays on the gate and its DHD (docs/rust-plan/22-how-plants-look/10-the-gate-s-wear.md; the owner, 2026-12-26: "Can the gate itself get matching
// colored decals? So it shows overgrown on its texture too … a frost and dusty/sandy effect on it too depending on the gate's environment"): a green film and
// moss where its plant climbs it, dust or sand, rime, snow; told by world::moment::gate_worn. Over what the ground lays at its foot (foot.wgsl `standsIn_`).
struct Worn {
  // Its plant's green as it stays on the metal; how much of a green film there is anywhere on it.
  film: vec4f,
  // Its moss's colour, how much of that.
  moss: vec4f,
  // The dust's, or the sand's.
  dust: vec4f,
  // How much snow lies, how much rime; how much its plant has of the DHD; where its patches begin, each world its own.
  cold: vec4f,
  // How much of its plant is on it, by the thirty-second of the way round, from its top on by its right.
  round: array<vec4f, 8>,
}
@group(3) @binding(71) var<uniform> wrn: Worn;

// A place's colour with all that; how much of it is covered, 0 to 1 (what is covered is dull, its cast grain filled); how what lies there slopes, in `at`'s frame.
struct Wears_ {
  colour: vec3f,
  over: f32,
  slope: vec3f,
}

// How much of its plant is at a place of the gate, `q` from its middle.
fn plantRound_(q: vec2f) -> f32 {
  let t: f32 = fract(atan2(q.x, q.y) / 6.2831853 + 1.0) * 32.0 - 0.5;
  let a: u32 = u32(t + 32.0) & 31u;
  let b: u32 = (a + 1u) & 31u;
  return mix(wrn.round[a >> 2u][a & 3u], wrn.round[b >> 2u][b & 3u], fract(t + 32.0));
}

// The noise it all lies by, 0 to 1 about 0.5, in six sizes: a metre, a hand and a half, a hand, four centimetres, one, some three millimetres, each its own way;
// each its mean where a pixel is too wide for it. `lies`: them all; `slope`: how the three finest slope.
struct WearGrains_ {
  lies: f32,
  bits: f32,
  grain: f32,
  grit: f32,
  slope: vec3f,
}
fn wearGrains_(at: vec3f, px: f32) -> WearGrains_ {
  let mean_: vec4f = vec4f(0.0, 0.0, 0.0, 0.5);
  let p1: vec3f = noiseTurned_(at);
  let p2: vec3f = noiseTurned_(p1);
  let p3: vec3f = noiseTurned_(p2);
  let p4: vec3f = noiseTurned_(p3);
  let p5: vec3f = noiseTurned_(p4);
  let broad: f32 = 0.45 * roundNoise_(p1 * 1.1).w + 0.55 * roundNoise_(p2 * 3.1 + 9.0).w;
  let hand: f32 = mix(roundNoise_(p3 * 8.7 + 4.0).w, 0.5, smoothstep(0.03, 0.09, px));
  var bits: vec4f = mean_;
  if (px < 0.026) {
    bits = mix(roundNoise_(p4 * 27.0), mean_, smoothstep(0.01, 0.026, px));
  }
  var grain: vec4f = mean_;
  if (px < 0.008) {
    grain = mix(roundNoise_(p5 * 88.0), mean_, smoothstep(0.003, 0.008, px));
  }
  var grit: vec4f = mean_;
  if (px < 0.0026) {
    let p6: vec3f = noiseTurned_(p5);
    grit = roundNoise_(p6 * 310.0);
    if (px < 0.0009) {
      grit = mix(grit, 0.45 * grit + 0.55 * roundNoise_(p6.yzx * 870.0 + 5.0).zxyw, smoothstep(0.0009, 0.0004, px));
    }
    grit = mix(grit, mean_, smoothstep(0.0009, 0.0026, px));
  }
  let lies: f32 = 0.5 + 1.75 * (0.36 * broad + 0.24 * hand + 0.2 * bits.w + 0.13 * grain.w + 0.07 * grit.w - 0.5);
  // (Each slope back the way its noise was turned.)
  let slope: vec3f = noiseBack_(noiseBack_(noiseBack_(noiseBack_(0.4 * bits.xyz + noiseBack_(0.35 * grain.xyz + noiseBack_(0.25 * grit.xyz))))));
  // (Each spread over its range, or a grain is hardly another tone than the next.)
  let told: vec3f = clamp(0.5 + 1.7 * (vec3f(bits.w, grain.w, grit.w) - 0.5), vec3f(0.0), vec3f(1.0));
  return WearGrains_(lies, told.x, told.y, told.z, slope);
}

// `at_`: a place of it, m, in a frame that turns with what turns; `up`: how far it faces the sky; `hollow`: how shut in it is; `over`: how high over its ground, m;
// `plant`: how much of its plant is there; `takes`: how much of it all it takes, 1 bare metal, less what is to be read; `px`: how wide a pixel is there, m.
fn wornOn_(c: vec3f, at_: vec3f, up: f32, hollow: f32, over: f32, plant: f32, takes: f32, px: f32) -> Wears_ {
  if (takes <= 0.0 || wrn.film.w + wrn.moss.w + wrn.dust.w + wrn.cold.x + wrn.cold.y + plant <= 0.0) {
    return Wears_(c, 0.0, vec3f(0.0));
  }
  let g: WearGrains_ = wearGrains_(at_ + wrn.cold.w, px);
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  let low: f32 = 1.0 - smoothstep(0.3, 4.5, over);
  let faces: f32 = smoothstep(0.15, 0.85, up);
  // (How sharp an edge is: its own grains wide, a pixel from afar.)
  let soft: f32 = 0.045 + min(4.0 * px, 0.14);
  var d: vec3f = c;
  var whole: f32 = 0.0;
  var slope: vec3f = vec3f(0.0);
  // Green: a thin film that keeps the metal's own light and dark, thicker in what is shut in and where its plant is, broken as a film dries, down to its specks.
  let green: f32 = max(plant, wrn.film.w * (0.35 + 0.65 * low));
  if (green > 0.0) {
    let there: f32 = 0.6 * green + 0.3 * hollow * min(1.0, 2.0 * green) + 0.75 * g.lies;
    let film: f32 = (0.45 * smoothstep(0.5, 1.1, there) + 0.55 * smoothstep(0.78 - 2.0 * soft, 0.78 + 2.0 * soft, there)) * min(1.0, 3.0 * green);
    let light: f32 = dot(d, grey) / max(dot(wrn.film.xyz, grey), 0.02);
    d = mix(d, wrn.film.xyz * mix(light * 0.92, 0.9, 0.35) * (0.76 + 0.3 * g.grain + 0.18 * g.grit), 0.68 * film * takes);
    // Moss: its cushions, on what it can hold to, small and many where there is some, one over the other where there is much: dark between them, paler on their
    // tops, rough with their shoots.
    let holds: f32 = 0.42 * hollow + 0.2 * max(up, 0.0) + 0.08 * low + 0.42 * green;
    let lies: f32 = holds + 0.5 * g.lies + 0.1 * (g.bits - 0.5) - 0.27;
    let moss: f32 = wrn.moss.w * smoothstep(0.5 - soft, 0.5 + soft, lies) * takes;
    let tall: f32 = clamp(0.5 * smoothstep(0.5, 0.75, lies) + 0.9 * (g.bits - 0.5) + 0.6 * (g.grain - 0.5) + 0.25, 0.0, 1.0);
    d = mix(d, wrn.moss.xyz * (0.6 + 0.75 * tall + 0.5 * (g.grit - 0.5)), 0.95 * moss);
    slope += 0.42 * moss * g.slope;
    whole = max(0.55 * film * takes, moss);
  }
  // Dust, sand: a veil of it, never an edge: deep in what holds it, less on what faces the sky, thin on a wall, in drifts at every size, the wind and the hands
  // having kept some of it bare; what it lies on seen through it but where it is deep. Its own grain is faint: powder.
  if (wrn.dust.w > 0.0) {
    let ready: f32 = 0.05 + 0.3 * faces + 0.5 * hollow + 0.14 * low * low;
    let deep: f32 = ready + g.lies - 0.86;
    let laid: f32 = wrn.dust.w * takes * (0.12 * smoothstep(-0.6, 0.0, deep) + 0.82 * smoothstep(-0.34, 0.62, deep));
    let grains: f32 = 0.96 + 0.16 * (g.bits - 0.5) + 0.2 * (g.grain - 0.5) + 0.26 * (g.grit - 0.5);
    d = mix(d, wrn.dust.xyz * grains, laid);
    slope = mix(slope, 0.16 * g.slope, laid);
    whole = max(whole, laid);
  }
  // Rime: a pale bloom, and its needles in ragged patches, thickest on what stands out into the wind and up high; then snow, where it can lie and caught in what
  // is shut in.
  if (wrn.cold.x + wrn.cold.y > 0.0) {
    let lies: f32 = g.lies + 0.12 * (1.0 - low) + 0.12 * up - 0.08 * hollow;
    let needles: f32 = 0.55 * (1.0 - abs(2.0 * g.grain - 1.0)) + 0.45 * (1.0 - abs(2.0 * g.grit - 1.0));
    let patch_: f32 = 0.6 * smoothstep(0.1, 0.72, lies) + 0.4 * smoothstep(0.46 - 3.0 * soft, 0.46 + 3.0 * soft, lies);
    let rime: f32 = wrn.cold.y * takes * (0.2 + 0.8 * patch_) * (0.62 + 0.5 * needles);
    d = mix(d, vec3f(0.7, 0.78, 0.85) * (0.78 + 0.34 * needles), min(0.78 * rime, 0.92));
    slope += 0.22 * min(rime, 1.0) * g.slope;
    let held_: f32 = up + 0.55 * hollow + 0.7 * (g.lies - 0.5);
    let snow: f32 = wrn.cold.x * smoothstep(0.32 - soft, 0.32 + soft, held_) * mix(takes, 1.0, 0.25 * max(up, 0.0));
    d = mix(d, fr.u_snow * (0.72 + 0.07 * g.bits + 0.08 * g.grain + 0.06 * g.grit), 0.96 * snow);
    slope = mix(slope, 0.32 * g.slope, snow);
    whole = max(whole, max(0.7 * min(rime, 1.0), snow));
  }
  return Wears_(d, whole, slope);
}
