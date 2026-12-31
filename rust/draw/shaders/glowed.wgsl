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

// What a place of a far crown has of its lights, times what its leaves have on the whole: `p` in its own frame, its sprays `spray` wide, `seen` a pixel there. Told in places two pixels
// wide at least, twice as wide each time, one size giving way to the next: of one spray, one in forty is lit, forty times as bright; the more sprays a place holds, the nearer
// all are to their mean, by degrees. (Each its mean as soon as a spray was under two pixels, near woods were dark with lights in them and those behind one flat grey: ticket 237.)
const GLOW_FEW_: f32 = 40.0;
fn glowLit_(cell: vec3f, seed: f32, many: f32) -> f32 {
  let a: f32 = GLOW_FEW_ / many;
  return (1.0 + a) * pow(abs(fract(sin(dot(cell, vec3f(12.9898, 78.233, 37.719)) + 7.13 * seed) * 43758.5453)), a);
}
fn glowAfar_(p: vec3f, seed: f32, spray: f32, seen: f32) -> f32 {
  let by: f32 = max(log2(2.0 * max(seen, 1e-9) / spray), 0.0);
  let k: f32 = floor(by);
  let wide: f32 = spray * exp2(k);
  let many: f32 = exp2(2.0 * k);
  // (Seen some pixels wide it is a round light, as many times brighter as it is smaller; or it was a square.)
  let disc_: f32 = smoothstep(0.5, 0.15, length(fract(p / spray) - 0.5)) / 0.169;
  let first: f32 = glowLit_(floor(p / wide), seed + k, many) * mix(1.0, disc_, smoothstep(2.5, 5.0, spray / max(seen, 1e-9)));
  return mix(first, glowLit_(floor(0.5 * p / wide), seed + k + 1.0, 4.0 * many), by - k);
}
