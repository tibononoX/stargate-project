//! uses: bound, made/blocks

// What glows by night of a plant (docs/rust-plan/22-how-plants-look/11; which, how bright and in which hue: world/src/numbers/glows.rs): light of its own, added to what
// falls on it, in the measure of all light, so that by day the sun drowns it. Its parts, near: glowed_near. Here, when it glows and what its far pictures have of it.

// The most a hue's eight bits count up to (`glows::HUE`).
const HUE_: f32 = 2.7;

fn glowHash_(a: f32, b: f32) -> f32 { return fract(sin(a * 127.1 + b * 311.7) * 43758.5453); }
// Its hue, as it is told: eight bits a colour.
fn glowHue_(told: f32) -> vec3f {
  let c: u32 = u32(told + 0.5);
  return vec3f(vec3u(c, c >> 8u, c >> 16u) & vec3u(255u)) * (HUE_ / 255.0);
}
// What a cd/m2 is of the eye's units, and how much of its light a plant gives now: each at its own moment of the dusk (`chance`, 0 to 1), as the sun goes from a degree under
// the land to nine. (None where the eye's measure is not told.)
fn glowNow_(chance: f32) -> f32 {
  let at: f32 = -0.02 - 0.12 * clamp(chance, 0.0, 1.0);
  return select(0.0, 1.0 - smoothstep(at - 0.03, at, fr.u_sunway.y), fr.u_adapted.y > 0.0) / max(fr.u_adapted.y, 1e-6);
}
// A chance of its own for a plant, by how light it is among its kind (0.82 to 1.16).
fn glowChance_(light: f32) -> f32 { return fract((light - 0.82) / 0.34 * 7.31); }

// How much more or less of it one far tree has than the next, or a lit wood was one flat colour.
fn glowOwn_(light: f32) -> f32 { return 0.3 + 1.4 * fract(17.3 * glowChance_(light)); }

// What a picture's place has of its lights, `share` of it on the whole: a few of them apart while they are told apart (`near`: 1), forty times as bright; its mean farther.
fn glowSpots_(share: f32, own: f32, near: f32) -> f32 { return share * mix(1.0, 40.0 * step(own, 0.025), near); }
