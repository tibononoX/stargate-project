//! uses: bound, made/blocks

// The event horizon: its picture (today's `HorizonRenderer`: a square picture of the surface, drawn each frame by what it is told, in one block,
// off a map of each place's own moment in its shimmer, made once a size), and its sheet (today's `GateWorld.disc`: that picture laid on a bent,
// waved disc in the gate, told in another block).
@group(3) @binding(75) var<uniform> hzn: Horizon;
@group(3) @binding(76) var u_phaseMap: texture_2d<f32>;
@group(3) @binding(77) var<uniform> sht: Sheet;
@group(3) @binding(78) var u_disc_: texture_2d<f32>;
@group(3) @binding(79) var surfaced: sampler;
fn look_u_phaseMap(p: vec2f, level: f32) -> vec4f { return textureLoad(u_phaseMap, min(vec2i(p * vec2f(textureDimensions(u_phaseMap))), vec2i(textureDimensions(u_phaseMap)) - 1), 0); }
fn lookHere_u_disc_(p: vec2f) -> vec4f { return textureSample(u_disc_, surfaced, p); }

// The foam of the opening, laid over the surface in the picture; and what smears the picture as the opening grows, read from one drawn aside.
@group(3) @binding(80) var<uniform> fom: Foam;
@group(3) @binding(81) var<uniform> blr: Smear;
@group(3) @binding(82) var u_drawn: texture_2d<f32>;
fn look_u_drawn(p: vec2f, level: f32) -> vec4f { return textureSampleLevel(u_drawn, surfaced, p, 0.0); }

// A corner of a picture's whole square, and what it passes on.
struct SquareSeen {
  @builtin(position) at: vec4f,
  @location(0) v_p: vec2f,
}
// A corner of the sheet as it is kept (how far out, how far round), and what it passes to its pixels.
struct SheetSeen {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_unit: vec2f,
  @location(1) v_st: vec2f,
  @location(2) v_lit: f32,
  @location(3) v_air: vec4f,
  @location(4) v_shine: vec4f,
}
