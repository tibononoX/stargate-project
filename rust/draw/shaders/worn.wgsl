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
  // What they keep for good, 0 to 1: rubbed smooth, stained, scuffed; where its patches begin (kept.wgsl).
  kept: vec4f,
}
@group(3) @binding(71) var<uniform> wrn: Worn;

// How much of its plant is at a place of the gate, `q` from its middle.
fn plantRound_(q: vec2f) -> f32 {
  let t: f32 = fract(atan2(q.x, q.y) / 6.2831853 + 1.0) * 32.0 - 0.5;
  let a: u32 = u32(t + 32.0) & 31u;
  let b: u32 = (a + 1u) & 31u;
  return mix(wrn.round[a >> 2u][a & 3u], wrn.round[b >> 2u][b & 3u], fract(t + 32.0));
}

// `at_`: a place of it, m, in a frame that turns with what turns; `n`: the way out there, as the thing stands; `up`: how far it faces the sky; `hollow`: how shut in it is; `over`: how high over its
// ground, m; `plant`: how much of its plant is there; `takes`: how much of it all it takes; `px`: how wide a pixel is there, m.
// (Its noise twice as fine as a ship's: it is a smaller thing.)
fn wornOn_(c: vec3f, at_: vec3f, n: vec3f, up: f32, hollow: f32, over: f32, plant: f32, takes: f32, px: f32) -> Wears_ {
  var w: Wears_ = Wears_(c, 0.0, vec3f(0.0));
  if (takes <= 0.0 || wrn.film.w + wrn.moss.w + wrn.dust.w + wrn.cold.x + wrn.cold.y + plant <= 0.0) {
    return w;
  }
  let l: Lies_ = Lies_(wrn.film, wrn.moss, wrn.dust, wrn.cold);
  let g: WearGrains_ = wearGrains_(1.9 * at_ + l.cold.w, vec3f(0.0), 1.9 * px, false);
  let low: f32 = 1.0 - smoothstep(0.3, 4.5, over);
  let p: WearAt_ = WearAt_(up, dot(n, wearSide_(l.cold.w)), hollow, low, takes, wearSoft_(px));
  // (Green where its plant is, thinner elsewhere, and more of it low down.)
  let green: f32 = max(0.7 * plant, l.film.w * (0.35 + 0.65 * low));
  if (green + l.moss.w > 0.0) {
    w = wearGreen_(w, l, g, p, 0.5 * hollow + 0.2 * max(up, 0.0) + 0.06 * low + 0.16 * p.side + 0.24 * plant - 0.17, green);
  }
  if (l.dust.w > 0.0) {
    w = wearDust_(w, l, g, p, smoothstep(0.1, 0.85, up), over, 0.2);
  }
  if (l.cold.x + l.cold.y > 0.0) {
    w = wearCold_(w, l, g, p);
  }
  return w;
}
