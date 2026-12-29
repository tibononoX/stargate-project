//! uses: wear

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

// How much of its plant is at a place of the gate, `q` from its middle.
fn plantRound_(q: vec2f) -> f32 {
  let t: f32 = fract(atan2(q.x, q.y) / 6.2831853 + 1.0) * 32.0 - 0.5;
  let a: u32 = u32(t + 32.0) & 31u;
  let b: u32 = (a + 1u) & 31u;
  return mix(wrn.round[a >> 2u][a & 3u], wrn.round[b >> 2u][b & 3u], fract(t + 32.0));
}

// `at_`: a place of it, m, in a frame that turns with what turns; `plant`: how much of its plant is there; the rest as wear.wgsl `wearsBy_` has it.
fn wornOn_(c: vec3f, at_: vec3f, up: f32, hollow: f32, over: f32, plant: f32, takes: f32, px: f32) -> Wears_ {
  if (takes <= 0.0 || wrn.film.w + wrn.moss.w + wrn.dust.w + wrn.cold.x + wrn.cold.y + plant <= 0.0) {
    return Wears_(c, 0.0, vec3f(0.0));
  }
  return wearsBy_(Lies_(wrn.film, wrn.moss, wrn.dust, wrn.cold), wearGrains_(at_ + wrn.cold.w, px), c, up, hollow, over, plant, takes, px);
}
