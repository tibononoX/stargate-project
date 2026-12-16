// What every pass of the land reads: made from the game's own shaders by rust/tools/makeShaders.mjs.

diagnostic(off, derivative_uniformity);

struct Frame {
  u_adapted: vec2f,
  u_airglow: vec3f,
  u_airs: vec4f,
  u_airs2: vec4f,
  u_albedo: f32,
  u_ambient: vec3f,
  u_around: vec3f,
  u_bodyAt: array<vec3f, 6>,
  u_bodyLight: array<vec4f, 6>,
  u_cell: array<vec3i, 23>,
  u_chart: mat3x3f,
  u_coverBlooms: array<vec4f, 20>,
  u_coverCrowns: array<vec4f, 160>,
  u_coverFirs: array<vec4f, 10>,
  u_crowns: array<vec4f, 8>,
  u_crownWays: array<vec4f, 8>,
  u_direct: vec3f,
  u_dust: vec3f,
  u_dustG: vec3f,
  u_dustScatters: vec3f,
  u_dustTakes: vec3f,
  u_eye: f32,
  u_eyeAt: vec3f,
  u_eyeFrame: mat3x3f,
  u_eyeTurn: mat3x3f,
  u_fade: array<vec4f, 32>,
  u_farAir: vec4f,
  u_finer: f32,
  u_fireCount: i32,
  u_fires: array<vec4f, 210>,
  u_floor: vec3f,
  u_frame: mat3x3f,
  u_gasScatters: vec3f,
  u_gasTakes: vec3f,
  u_gateAt: vec2f,
  u_glare: vec4f,
  u_glareWay: vec3f,
  u_globe: vec4f,
  u_glowAt: vec2f,
  u_grassReach: f32,
  u_gridShown: f32,
  u_groundLight: vec3f,
  u_groundMeans: array<vec4f, 22>,
  u_groundOn: f32,
  u_hazeDust: vec3f,
  u_hazeEye: f32,
  u_hazeGas: vec3f,
  u_hazeHaze: vec3f,
  u_hazeHigh: vec3f,
  u_hazeScatters: vec3f,
  u_hazeTakes: vec3f,
  u_in: array<vec3f, 23>,
  u_land: vec3f,
  u_landSee: mat4x4f,
  u_landShaded: f32,
  u_leaves: array<vec3f, 13>,
  u_levelReach: vec4f,
  u_levelSeen: vec4f,
  u_lift: vec3f,
  u_lookCell: array<vec3i, 36>,
  u_lookIn: array<vec3f, 36>,
  u_manyOn: f32,
  u_mapFocus: vec3f,
  u_mist: vec4f,
  u_mistDust: vec3f,
  u_mistEye: f32,
  u_mistFog: vec3f,
  u_nearGround: vec2f,
  u_night: vec3f,
  u_origin: mat3x3f,
  u_ozoneTakes: vec3f,
  u_parallax: f32,
  u_range: array<vec4f, 17>,
  u_rock: vec3f,
  u_sea: f32,
  u_season: f32,
  u_shaded: f32,
  u_skyHdr: vec2f,
  u_snow: vec3f,
  u_stands: vec3f,
  u_star: vec3f,
  u_start: array<vec4f, 17>,
  u_sunAt: vec3f,
  u_sunCount: i32,
  u_suns: array<vec4f, 2>,
  u_sunsee: mat4x4f,
  u_sunsee2: mat4x4f,
  u_sunsee3: mat4x4f,
  u_sunsGlare: array<vec4f, 2>,
  u_sunShows: f32,
  u_sunTo: vec3f,
  u_terrain: vec2f,
  u_tintLevels: f32,
  u_toMap: mat3x3f,
  u_tones: array<vec3f, 192>,
  u_treesTo: f32,
  u_turned: array<vec4f, 8>,
  u_up: vec3f,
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

struct Gate_ {
  gateOn_: vec4f,
  gateDisc_: vec4f,
  gatePlume_: vec4f,
  gatePlumeLight_: vec4f,
  gateChevrons_: vec4f,
  gateLamps_: array<vec4f, 9>,
  lavaOn_: vec4f,
  lavaAt_: array<vec4f, 8>,
}

@group(0) @binding(2) var<uniform> gate_: Gate_;

struct Torch_ {
  torchAt_: vec4f,
  torchTo_: vec4f,
  torchLight_: vec4f,
  torchCone_: vec4f,
  torchMore_: vec4f,
}

@group(0) @binding(3) var<uniform> torch_: Torch_;

struct Mounds_ {
  moundsAt_: vec4f,
  mound_: array<vec4f, 96>,
  moundCell_: array<vec4i, 256>,
}

@group(0) @binding(4) var<uniform> mounds_: Mounds_;

// The tables of constants read by an index: in a block, not in the shaders' text.
struct Tables {
  DHD_FEET: array<vec4f, 12>,
  G_BUMP: array<vec4f, 33>,
  G_DEPTH: array<vec4f, 11>,
  G_REPEAT: array<vec4f, 3>,
  G_TONE: array<vec4f, 33>,
  G_TURN: array<vec4f, 3>,
  Q_LAT_: array<vec4i, 7>,
  Q_SEED_: array<vec4i, 7>,
  R_ALL_: array<mat3x3f, 23>,
  RING1: array<vec4i, 8>,
  RING2: array<vec4i, 16>,
  SIZE_ALL_: array<vec4f, 23>,
  W_LAT_: array<vec4i, 5>,
  W_SEED_: array<vec4i, 5>,
}

@group(0) @binding(10) var<uniform> tables: Tables;

@group(1) @binding(0) var u_map: texture_cube<f32>;

fn look_u_map(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_map, s1_0, p, lod); }

@group(1) @binding(1) var u_water: texture_cube<f32>;

fn look_u_water(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_water, s1_0, p, lod); }

@group(1) @binding(2) var u_climate: texture_cube<f32>;

fn look_u_climate(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_climate, s1_0, p, lod); }

@group(1) @binding(3) var u_tiles: texture_2d_array<f32>;

fn look_u_tiles(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_tiles, s1_0, p.xy, i32(round(p.z)), lod); }

@group(1) @binding(4) var<storage, read> u_where: array<u32>;

// (A byte each, four by four.)
fn fetch_u_where(p: vec3i, lod: i32) -> vec4u {
  let i = u32((p.z * 384 + p.y) * 384 + p.x);
  return vec4u((u_where[i / 4u] >> (8u * (i % 4u))) & 255u, 0u, 0u, 1u);
}

@group(1) @binding(5) var<storage, read> u_slopes: array<vec4u>;

fn fetch_u_slopes(p: vec2i, lod: i32) -> vec4u { return u_slopes[p.y * 2080 + p.x]; }

@group(1) @binding(6) var<storage, read> u_atlas: array<vec4u>;

fn fetch_u_atlas(p: vec2i, lod: i32) -> vec4u { return u_atlas[p.y * 1120 + p.x]; }

@group(2) @binding(0) var u_skyView: texture_2d<f32>;

fn look_u_skyView(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_skyView, s2_0, p, lod); }

@group(2) @binding(1) var u_through: texture_2d<f32>;

fn look_u_through(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_through, s2_1, p, lod); }

@group(2) @binding(2) var u_manyTimes: texture_2d<f32>;

fn look_u_manyTimes(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_manyTimes, s2_1, p, lod); }

@group(2) @binding(3) var u_skyLight: texture_2d<f32>;

fn look_u_skyLight(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_skyLight, s2_1, p, lod); }

@group(2) @binding(4) var u_farAirs: texture_2d<f32>;

fn look_u_farAirs(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_farAirs, s2_0, p, lod); }

@group(2) @binding(5) var u_landMap: texture_depth_2d;

fn shade_u_landMap(p: vec3f) -> f32 { return textureSampleCompareLevel(u_landMap, s2_2, p.xy, p.z); }

@group(2) @binding(6) var u_gateWaves: texture_2d<f32>;

fn look_u_gateWaves(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_gateWaves, s2_3, p, lod); }

@group(1) @binding(20) var s1_0: sampler;

@group(2) @binding(20) var s2_0: sampler;

@group(2) @binding(21) var s2_1: sampler;

@group(2) @binding(22) var s2_2: sampler_comparison;

@group(2) @binding(23) var s2_3: sampler;
