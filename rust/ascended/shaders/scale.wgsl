//! uses: bound, ground/clear, ground/drift, ground/ice_tones, ground/scale, made/inputs, textures/plates

// The colours of the proposed grounds the game has not yet, over the scale of those it has (draw/shaders/ground/scale.wgsl): a grass's, a frozen lake's.
// Straw, wherever it grew: what is left of a blade once its own colour is gone (world/src/sky/seasons.rs STRAW).
const STRAW_: vec3f = vec3f(0.79, 0.70, 0.42);
// A grass's ground (textures/sward), in the place of stained_ and scaled_: its tone `t` (1 its mean) says which of three a place is, `soil` in the gaps, the
// grass's own `c` on the blades, its `straw`, and how light it is among its like; mended to be, over a sheet, nearly as light as `c` at every half size. Every
// colour here is the world's own, its seed's, as its standing grass has it: a violet world's is violet to its last blade, and nothing is made greener or
// yellower but towards its own straw. Over it, patches of a step or two and of a hand: dead, brown with some straw, the palest blades first, so that a patch
// has no edge; younger or drier; lighter or darker. Far off, where no blade is seen, the grass's own colour in those patches.
fn sward_(c: vec3f, soil: vec3f, straw: vec3f, t: f32, p: vec2f, px: f32) -> vec3f {
  let near: f32 = 1.0 - smoothstep(0.003, 0.02, px);
  let inSoil: f32 = near * (1.0 - smoothstep(0.9, 1.0, t));
  let inStraw: f32 = near * smoothstep(1.56, 1.7, t);
  let g: f32 = clamp((t - 1.0) / 0.45, 0.0, 1.1);
  let old: f32 = patches_(p, 2.6, 0.4, 71u, px) + 0.8 * patches_(p, 0.7, 1.7, 72u, px) + 0.6 * patches_(p, 0.2, 2.9, 73u, px);
  let rich: f32 = patches_(p, 1.5, 1.1, 74u, px) + 0.6 * patches_(p, 0.4, 2.3, 75u, px);
  let wash: f32 = 1.0 + 0.36 * patches_(p, 1.9, 0.7, 76u, px) + 0.3 * patches_(p, 0.33, 2.0, 77u, px);
  let dead: f32 = mix(0.4, 1.0, near) * smoothstep(0.08, 0.6, old + 0.35 * (g - 0.6));
  let dry: vec3f = asLight_(straw);
  // (What rots between the blades: the soil's and the straw's, brown on an olive soil too.)
  let rot: vec3f = asLight_(richer_(mix(soil, straw, 0.45), 1.35));
  let green: vec3f = mix(asLight_(richer_(c, 1.3)), mix(asLight_(richer_(c, 1.15)), dry, 0.34), clamp(0.05 + 0.75 * g + 0.8 * rich, 0.0, 1.0));
  let blade: vec3f = mix(mix(asLight_(c), green, near), mix(rot, dry, 0.35 + 0.6 * g), 0.88 * dead);
  let to: vec3f = asLight_(mix(mix(blade, mix(asLight_(soil), rot, 0.6), inSoil), dry, inStraw));
  let lit: f32 = mix(mix(0.8 + 1.05 * g, 0.48 + 0.5 * clamp((t - 0.66) / 0.2, 0.0, 1.0), inSoil), 1.5 + 0.4 * clamp((t - 1.75) / 0.25, 0.0, 1.0), inStraw);
  return to * dot(c, LIGHT_) * wash * mix(t, lit, near);
}
// How much of clear ice's top is bare there, which shines as what is wet does: 0 where frost lies, or nothing of it is.
var<private> iceShine_: f32 = 0.0;
// Ice's colour by its tone `t`, 1 its mean, in the place of stained_ and scaled_: the game's own rule (draw/shaders/ground/ice_tones.wgsl), with what is seen into
// clear ice (`how` 2) and a frozen lake's (4) worked out here at every point, however far. `c`: its snow's colour, as its world lights it.
fn frozen_(c: vec3f, tone: f32, p: vec2f, px: f32, how: i32) -> vec3f {
  let sun_: vec2f = fr.u_sunTo.xz / max(length(fr.u_sunTo.xz), 1e-3);
  var into: vec3f = vec3f(0.0);
  if (how == 2) { into = clearIce_(p, v_rel, sun_, px); }
  if (how == 4) { into = platedIce_(p, v_rel, sun_, px); }
  var frost: f32 = 1.0;
  let to: vec3f = iceOf_(how, tone, p, px, into, &frost);
  iceShine_ = 0.85 * (1.0 - frost);
  // (Shown in grey: as light, no hue.)
  let hued: f32 = step(1e-3, max(abs(c.x - c.y), abs(c.y - c.z)));
  return c / 0.95 * mix(vec3f(dot(to, LIGHT_)), to, hued);
}
// A colour, its light made 1.
fn asLight_(c: vec3f) -> vec3f { return c / max(dot(c, LIGHT_), 1e-4); }
// How deep a proposed ground is seen, m, by its kind: its relief is that of its first face, laid 1.7 m wide, where its stones, its clods and its columns are
// (today's, all but sand's, is that of its second, 7.3 m wide); some twice and a half as deep as it is shaded, a boot's height over it.
fn closeDepth_(kind: i32) -> f32 {
  switch (kind) {
    case 0: { return 0.02; }
    case 1: { return 0.035; }
    case 2: { return 0.03; }
    case 3: { return 0.06; }
    case 4: { return 0.06; }
    case 5: { return 0.03; }
    case 6: { return 0.015; }
    case 7: { return 0.03; }
    case 8: { return 0.04; }
    case 9: { return 0.02; }
    default: { return 0.03; }
  }
}
