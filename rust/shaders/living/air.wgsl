// What every pass of the air reads: made from the game's own shaders by rust/tools/makeShaders.mjs.

diagnostic(off, derivative_uniformity);

struct Frame {
  u_airglow: vec3f,
  u_airs: vec4f,
  u_airs2: vec4f,
  u_bodyAt: array<vec3f, 6>,
  u_bodyLight: array<vec4f, 6>,
  u_dustG: vec3f,
  u_dustScatters: vec3f,
  u_dustTakes: vec3f,
  u_farAir: vec4f,
  u_frame: mat3x3f,
  u_gasScatters: vec3f,
  u_gasTakes: vec3f,
  u_globe: vec4f,
  u_glowAt: vec2f,
  u_hazeScatters: vec3f,
  u_hazeTakes: vec3f,
  u_manyOn: f32,
  u_ozoneTakes: vec3f,
  u_star: vec3f,
  u_sunAt: vec3f,
  u_zero: i32,
}

@group(0) @binding(0) var<uniform> fr: Frame;

struct World_ {
  R_: f32,
  twiceR_: f32,
  warpK_: f32,
  midK_: f32,
  midAt_: vec3f,
  cutK_: f32,
  sunward_: vec3f,
  locked_: f32,
  globeUnder_: f32,
  bentBy_: f32,
  spacing_: f32,
  cellAngle_: f32,
  perAngle_: f32,
  cells_: i32,
  fineCells_: i32,
  kit_: vec4f,
  rust_: f32,
  oldSea_: f32,
  forms_: i32,
  tall_: f32,
  bulge_: vec4f,
  bulgeLook_: vec4f,
  bulgeShift_: f32,
  craterAges_: vec4f,
  craterRule_: vec4f,
  craterComplex_: f32,
  craterSalt_: i32,
  craterFill_: f32,
}

@group(0) @binding(1) var<uniform> world_: World_;

@group(1) @binding(0) var u_through: texture_2d<f32>;

fn look_u_through(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_through, s1_0, p, lod); }

@group(1) @binding(1) var u_manyTimes: texture_2d<f32>;

fn look_u_manyTimes(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_manyTimes, s1_0, p, lod); }

@group(1) @binding(20) var s1_0: sampler;
