//! uses: made/flora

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

// A place's colour with all that, and how much of it is covered, 0 to 1 (what is covered is dull, its cast grain filled).
struct Wears_ {
  colour: vec3f,
  over: f32,
}

// How much of its plant is at a place of the gate, `q` from its middle.
fn plantRound_(q: vec2f) -> f32 {
  let t: f32 = fract(atan2(q.x, q.y) / 6.2831853 + 1.0) * 32.0 - 0.5;
  let a: u32 = u32(t + 32.0) & 31u;
  let b: u32 = (a + 1u) & 31u;
  return mix(wrn.round[a >> 2u][a & 3u], wrn.round[b >> 2u][b & 3u], fract(t + 32.0));
}

// `at`: a place of it, m, in a frame that turns with what turns; `up`: how far it faces the sky; `hollow`: how shut in it is; `over`: how high over its ground, m;
// `plant`: how much of its plant is there; `takes`: how much of it all it takes, 1 bare metal, less what is to be read; `px`: how wide a pixel is there, m.
fn wornOn_(c: vec3f, at_: vec3f, up: f32, hollow: f32, over: f32, plant: f32, takes: f32, px: f32) -> Wears_ {
  if (takes <= 0.0 || wrn.film.w + wrn.moss.w + wrn.dust.w + wrn.cold.x + wrn.cold.y + plant <= 0.0) {
    return Wears_(c, 0.0);
  }
  let at: vec3f = at_ + wrn.cold.w;
  let grey: vec3f = vec3f(0.3, 0.55, 0.15);
  let broad: f32 = footAt(at, 0.8);
  let patches: f32 = footAt(at, 2.7);
  let bits: f32 = mix(footAt(at, 11.0), 0.5, smoothstep(0.03, 0.09, px));
  let grit: f32 = mix(footAt(at, 46.0), 0.5, smoothstep(0.007, 0.022, px));
  let low: f32 = 1.0 - smoothstep(0.3, 4.5, over);
  // (Noise spread over all its range: each patch has its edge, bare metal between.)
  let clumps: f32 = clamp(0.5 + 1.9 * (0.4 * broad + 0.4 * patches + 0.2 * bits - 0.5), 0.0, 1.0);
  var d: vec3f = c;
  var whole: f32 = 0.0;
  // Green: a thin film that keeps the metal's own light and dark, thicker in what is shut in and where its plant is, broken as a film dries.
  let green: f32 = max(plant, wrn.film.w * (0.35 + 0.65 * low));
  if (green > 0.0) {
    let film: f32 = smoothstep(0.55, 1.05, 0.6 * green + 0.3 * hollow * min(1.0, 2.0 * green) + 0.75 * clumps) * min(1.0, 3.0 * green);
    let light: f32 = dot(d, grey) / max(dot(wrn.film.xyz, grey), 0.02);
    d = mix(d, wrn.film.xyz * mix(light * 0.92, 0.9, 0.35), 0.68 * film * takes);
    // Moss: its cushions, on what it can hold to, small and many where there is some, one over the other where there is much. Paler on their tops.
    let holds: f32 = 0.42 * hollow + 0.2 * max(up, 0.0) + 0.14 * low + 0.42 * green;
    let lies: f32 = holds + 0.55 * (0.55 * clumps + 0.3 * bits + 0.15 * grit) - 0.27;
    let soft: f32 = 0.05 + min(2.0 * px, 0.2);
    let moss: f32 = wrn.moss.w * smoothstep(0.5 - soft, 0.5 + soft, lies) * takes;
    d = mix(d, wrn.moss.xyz * (0.55 + 0.75 * smoothstep(0.45, 0.8, lies) + 0.4 * (grit - 0.5)), 0.93 * moss);
    whole = max(0.55 * film * takes, moss);
  }
  // Dust, sand: a breath of it all over, more low down and in broad drifts, lying in what holds it and on what faces the sky.
  if (wrn.dust.w > 0.0) {
    let drift: f32 = smoothstep(0.42, 0.85, clumps + 0.15 * low);
    let lies: f32 = wrn.dust.w * clamp(0.05 + 0.4 * drift + 0.22 * low * low * clumps + 0.5 * hollow + 0.85 * smoothstep(0.2, 0.85, up + 0.5 * (clumps - 0.5)), 0.0, 1.0) * mix(takes, 1.0, 0.3 * max(up, 0.0));
    d = mix(d, wrn.dust.xyz * (0.9 + 0.2 * grit), 0.88 * lies);
    whole = max(whole, lies);
  }
  // Rime: a pale bloom in feathered patches, thickest on what stands out into the wind and up high; then snow, where it can lie and caught in what is shut in.
  if (wrn.cold.x + wrn.cold.y > 0.0) {
    let feather: f32 = 0.6 * clumps + 0.25 * bits + 0.15 * grit;
    let rime: f32 = wrn.cold.y * takes * clamp(0.24 + 0.76 * smoothstep(0.38, 0.62, feather + 0.12 * (1.0 - low) + 0.12 * up - 0.08 * hollow), 0.0, 1.0);
    d = mix(d, vec3f(0.7, 0.78, 0.85) * (0.86 + 0.28 * grit), 0.72 * rime);
    let held_: f32 = up + 0.55 * hollow + 0.7 * (0.6 * clumps + 0.4 * bits - 0.5);
    let snow: f32 = wrn.cold.x * smoothstep(0.24, 0.42, held_) * mix(takes, 1.0, 0.5 * max(up, 0.0));
    d = mix(d, 0.84 * fr.u_snow, 0.94 * snow);
    whole = max(whole, max(0.7 * rime, snow));
  }
  return Wears_(d, whole);
}
