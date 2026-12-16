// What every pass of the sky reads: made from the game's own shaders by rust/tools/makeShaders.mjs.

diagnostic(off, derivative_uniformity);

struct Frame {
  u_adapted: vec2f,
  u_airglow: vec3f,
  u_airs: vec4f,
  u_airs2: vec4f,
  u_auroraOn: vec2f,
  u_bandCount: i32,
  u_bands: array<vec4f, 12>,
  u_bodyAt: array<vec3f, 6>,
  u_bodyLight: array<vec4f, 6>,
  u_dustG: vec3f,
  u_dustScatters: vec3f,
  u_dustTakes: vec3f,
  u_frame: mat3x3f,
  u_galaxies: array<vec4f, 8>,
  u_galaxyAxes: array<vec4f, 8>,
  u_galaxyCount: i32,
  u_galaxyLight: array<vec4f, 8>,
  u_galaxyTurn: mat3x3f,
  u_gasScatters: vec3f,
  u_gasTakes: vec3f,
  u_giant: vec4f,
  u_giantAbsorb: vec3f,
  u_giantAir: vec4f,
  u_giantAxis: vec3f,
  u_giantHaze: vec3f,
  u_giantHome: vec4f,
  u_giantMeridian: vec3f,
  u_glare: vec4f,
  u_glareWay: vec3f,
  u_globe: vec4f,
  u_glowAt: vec2f,
  u_hazeScatters: vec3f,
  u_hazeTakes: vec3f,
  u_laws: array<vec4f, 4>,
  u_manyOn: f32,
  u_mist: vec4f,
  u_mistDust: vec3f,
  u_mistFog: vec3f,
  u_moonCount: i32,
  u_moonLit: vec4f,
  u_moons: array<vec4f, 4>,
  u_moonShows: f32,
  u_near: i32,
  u_nearClose: vec3f,
  u_nearGlow: vec3f,
  u_nearGlowAt: vec2f,
  u_nearMoonLight: array<vec3f, 6>,
  u_nearMoons: array<vec4f, 6>,
  u_ozoneTakes: vec3f,
  u_planetCount: i32,
  u_planetLight: array<vec4f, 17>,
  u_planets: array<vec4f, 17>,
  u_planetSun: array<vec4f, 17>,
  u_planetTurn: array<vec4f, 17>,
  u_refract: f32,
  u_ringAlbedo: vec3f,
  u_ringlets: array<vec4f, 10>,
  u_rings: vec4f,
  u_seen: vec2f,
  u_shine: array<vec3f, 4>,
  u_skyHdr: vec2f,
  u_spot: vec4f,
  u_spotAlbedo: vec3f,
  u_star: vec3f,
  u_starLight: f32,
  u_stars: f32,
  u_starsMapped: f32,
  u_starTurn: mat3x3f,
  u_sun: vec4f,
  u_sunAt: vec3f,
  u_sunCount: i32,
  u_suns: array<vec4f, 2>,
  u_sunsGlare: array<vec4f, 2>,
  u_sunsLight: array<vec4f, 2>,
  u_sunway: vec3f,
  u_tints: array<vec4f, 4>,
  u_umbra: vec3f,
  u_way: mat3x3f,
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

@group(1) @binding(0) var u_aurora: texture_2d<f32>;

fn look_u_aurora(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_aurora, s1_0, p, lod); }

@group(1) @binding(1) var u_planetAirs: texture_2d<f32>;

fn fetch_u_planetAirs(p: vec2i, lod: i32) -> vec4f { return textureLoad(u_planetAirs, p, lod); }

@group(1) @binding(2) var u_planetGrounds: texture_2d_array<f32>;

fn look_u_planetGrounds(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_planetGrounds, s1_1, p.xy, i32(round(p.z)), lod); }

@group(1) @binding(3) var u_planetNear: texture_2d_array<f32>;

fn look_u_planetNear(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_planetNear, s1_1, p.xy, i32(round(p.z)), lod); }

@group(1) @binding(4) var u_skyView: texture_2d<f32>;

fn look_u_skyView(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_skyView, s1_2, p, lod); }

@group(1) @binding(5) var u_through: texture_2d<f32>;

fn look_u_through(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_through, s1_0, p, lod); }

@group(1) @binding(6) var u_manyTimes: texture_2d<f32>;

fn look_u_manyTimes(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_manyTimes, s1_0, p, lod); }

@group(1) @binding(7) var u_starCells: texture_2d<f32>;

fn lookHere_u_starCells(p: vec2f) -> vec4f { return textureSample(u_starCells, s1_0, p); }

fn fetch_u_starCells(p: vec2i, lod: i32) -> vec4f { return textureLoad(u_starCells, p, lod); }

@group(1) @binding(20) var s1_0: sampler;

@group(1) @binding(21) var s1_1: sampler;

@group(1) @binding(22) var s1_2: sampler;
