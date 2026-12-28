//! uses: grassSeen, ground/drift, ground/scale

// The colours of a grass's ground (rust-plan/20, part 9, "The grass again"), by the three bands of its tone.
// A colour, its light made 1.
fn asLight_(c: vec3f) -> vec3f { return c / max(dot(c, LIGHT_), 1e-4); }
// Straw, wherever it grew: what is left of a blade once its own colour is gone (world/src/sky/seasons.rs STRAW).
const STRAW_: vec3f = vec3f(0.79, 0.70, 0.42);
// A grass's ground (ground/sward), in the place of stained_ and scaled_: its tone `t` (1 its mean) says which of three a place is, `soil` in the gaps, the
// grass's own `c` on the blades, its `straw`, and how light it is among its like; mended to be, over a sheet, nearly as light as `c` at every half size. Every
// colour here is the world's own, its seed's, as its standing grass has it: a violet world's is violet to its last blade, and nothing is made greener or
// yellower but towards its own straw. Over it, patches of a step or two and of a hand: dead, brown with some straw, the palest blades first, so that a patch
// has no edge; younger or drier; lighter or darker. Far off, where no blade is seen, the grass's own colour in those patches.
fn sward_(c: vec3f, soil: vec3f, straw: vec3f, t: f32, p: vec2f, px: f32) -> vec3f {
  // (By as much at each doubling of the pixel, as the rings are to each other.)
  let near: f32 = 1.0 - clamp(log2(max(px, 0.004) / 0.004) / 3.0, 0.0, 1.0);
  let inSoil: f32 = near * (1.0 - smoothstep(0.9, 1.0, t));
  let inStraw: f32 = near * smoothstep(1.56, 1.7, t);
  let g: f32 = clamp((t - 1.0) / 0.45, 0.0, 1.1);
  let old: f32 = stainAt_(p, 2.6, 0.4, 71u, px) + 0.8 * stainAt_(p, 0.7, 1.7, 72u, px) + 0.6 * stainAt_(p, 0.2, 2.9, 73u, px);
  let rich: f32 = stainAt_(p, 1.5, 1.1, 74u, px) + 0.6 * stainAt_(p, 0.4, 2.3, 75u, px);
  let wash: f32 = 1.0 + 0.36 * stainAt_(p, 1.9, 0.7, 76u, px) + 0.3 * stainAt_(p, 0.33, 2.0, 77u, px);
  let dead: f32 = mix(0.4, 1.0, near) * smoothstep(0.08, 0.6, old + 0.35 * (g - 0.6));
  let dry: vec3f = asLight_(straw);
  // (What rots between the blades: the soil's and the straw's, brown on an olive soil too.)
  let rot: vec3f = asLight_(richer_(mix(soil, straw, 0.45), 1.35));
  let green: vec3f = mix(asLight_(richer_(c, 1.3)), mix(asLight_(richer_(c, 1.15)), dry, 0.34), clamp(0.05 + 0.75 * g + 0.8 * rich, 0.0, 1.0));
  let blade: vec3f = mix(mix(asLight_(c), green, near), mix(rot, dry, 0.35 + 0.6 * g), 0.88 * dead);
  let to: vec3f = asLight_(mix(mix(blade, mix(asLight_(soil), rot, 0.6), inSoil), dry, inStraw));
  let lit: f32 = mix(mix(0.8 + 1.05 * g, 0.48 + 0.5 * clamp((t - 0.66) / 0.2, 0.0, 1.0), inSoil), 1.5 + 0.4 * clamp((t - 1.75) / 0.25, 0.0, 1.0), inStraw);
  // (Its bands' light over a sheet is the same at each doubling of the pixel, or a ring of the ground kept shows beside the next: they came out 2 % too light at one's feet
  // and as much too dark a doubling or two off, by a savanna's rings: ticket 204.)
  let even: f32 = 1.0 + near * (0.090 - 0.110 * near);
  return to * dot(c, LIGHT_) * wash * even * mix(t, lit, near);
}
// The soil under the grass there, and its straw: told once a place, before its colour is asked for.
var<private> swardSoil_: vec3f = vec3f(0.3);
var<private> swardStraw_: vec3f = STRAW_;
fn swardHere_(soil: vec3f, summer: f32) {
  swardSoil_ = soil;
  swardStraw_ = strawHere_(summer, STRAW_);
}
