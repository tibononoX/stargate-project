//! uses: made/blocks

// 0: the frame and the world. 0 to 5 are blocks of numbers (made/blocks, world, lattice), 10 the tables, 11 to 15 the samplers.
@group(0) @binding(11) var held: sampler;
@group(0) @binding(12) var rounds: sampler;
@group(0) @binding(13) var shaded: sampler_comparison;
@group(0) @binding(14) var paint: sampler;
@group(0) @binding(15) var turned: sampler;

// 1: the land's data.
@group(1) @binding(0) var u_map: texture_cube<f32>;
@group(1) @binding(1) var u_water: texture_cube<f32>;
@group(1) @binding(2) var u_climate: texture_cube<f32>;
@group(1) @binding(3) var u_tiles: texture_2d_array<f32>;
@group(1) @binding(4) var<storage, read> u_where: array<u32>;
@group(1) @binding(5) var<storage, read> u_slopes: array<vec4u>;
@group(1) @binding(6) var<storage, read> u_atlas: array<vec4u>;
fn look_u_map(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_map, held, p, lod); }
fn look_u_water(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_water, held, p, lod); }
fn look_u_climate(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_climate, held, p, lod); }
fn fetch_u_tiles(p: vec3i, lod: i32) -> vec4f { return textureLoad(u_tiles, p.xy, p.z, lod); }
fn look_u_tiles(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_tiles, held, p.xy, i32(round(p.z)), lod); }
// A byte each, four by four; a face 384 wide.
fn fetch_u_where(p: vec3i, lod: i32) -> vec4u {
  let i = u32((p.z * 384 + p.y) * 384 + p.x);
  return vec4u((u_where[i / 4u] >> (8u * (i % 4u))) & 255u, 0u, 0u, 1u);
}
// Piece after piece, each its own rows together (so that one made is copied in at once), though they are asked as 32 pieces a row, as today's pictures had them.
const ACROSS_: i32 = 32;
const HEIGHTS_: i32 = 35;
const SLOPES_: i32 = 65;
fn pieceAt_(p: vec2i, side: i32) -> i32 {
  let at: vec2i = p / side;
  let in_: vec2i = p - at * side;
  return ((at.y * ACROSS_ + at.x) * side + in_.y) * side + in_.x;
}
fn fetch_u_slopes(p: vec2i, lod: i32) -> vec4u { return u_slopes[pieceAt_(p, SLOPES_)]; }
fn fetch_u_atlas(p: vec2i, lod: i32) -> vec4u { return u_atlas[pieceAt_(p, HEIGHTS_)]; }
// The land baked for afar (draw/src/afar.rs): its pages, each with its half sizes: what lies there and how much of it is water, what stands there and how much
// of it is seen, its woods' numbers (fromHigh.wgsl `Page_`); which page each place has (world/src/pieces/afar.rs `Leaf::index`): the page counted from 1, how far it has come in from the 16th bit.
@group(1) @binding(7) var u_baked: texture_2d_array<f32>;
@group(1) @binding(8) var u_bakedMore: texture_2d_array<f32>;
@group(1) @binding(9) var<storage, read> u_bakedOf: array<u32>;
@group(1) @binding(10) var u_bakedWoods: texture_2d_array<f32>;
fn look_u_baked(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_baked, held, p.xy, i32(round(p.z)), lod); }
fn look_u_bakedMore(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_bakedMore, held, p.xy, i32(round(p.z)), lod); }
fn look_u_bakedWoods(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_bakedWoods, held, p.xy, i32(round(p.z)), lod); }
fn fetch_u_bakedOf(k: i32) -> u32 { return u_bakedOf[k]; }

// 2: the air and the light.
@group(2) @binding(0) var u_skyView: texture_2d<f32>;
@group(2) @binding(1) var u_through: texture_2d<f32>;
@group(2) @binding(2) var u_manyTimes: texture_2d<f32>;
@group(2) @binding(3) var u_skyLight: texture_2d<f32>;
@group(2) @binding(4) var u_landMap: texture_depth_2d;
@group(2) @binding(5) var u_gateWaves: texture_2d<f32>;
fn look_u_skyView(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_skyView, rounds, p, lod); }
fn look_u_through(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_through, held, p, lod); }
// (These two are held so many times as bright as they are, draw/src/tables.rs: in 16 bits the least step is 6e-8 of the star's light, as much as a deep dusk has, and it came
// down the clouds in stairs, each a straight edge across the sky: ticket 227.)
const FAINTS_: f32 = 16384.0;
fn look_u_manyTimes(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_manyTimes, held, p, lod) / FAINTS_; }
fn look_u_skyLight(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_skyLight, held, p, lod) / FAINTS_; }
fn look_u_gateWaves(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_gateWaves, turned, p, lod); }
fn shade_u_landMap(p: vec3f) -> f32 { return textureSampleCompareLevel(u_landMap, shaded, p.xy, p.z); }
// (The same picture read as it is, a point of it: what a tree's corner asks, forest.ts round_.)

// 3: a pass's and a draw's own.
struct Draw { u_see: mat4x4f }
@group(3) @binding(0) var<uniform> dr: Draw;
@group(3) @binding(2) var u_g: texture_2d_array<u32>;
// The coarsest pieces' own normal and how fresh their craters are, 0 where there is none of them.
@group(3) @binding(3) var u_onceN: texture_2d<u32>;
@group(3) @binding(4) var u_onceColor: texture_2d<f32>;
@group(3) @binding(5) var u_onceDepth: texture_depth_2d;
@group(3) @binding(6) var u_sunMap: texture_depth_2d;
@group(3) @binding(7) var u_sunMap2: texture_depth_2d_array;
@group(3) @binding(8) var u_sunMap3: texture_depth_2d;
@group(3) @binding(9) var u_ground: texture_2d_array<f32>;
// (The air before the far land: its light, and what it lets through, a layer each.)
@group(3) @binding(10) var u_farAirs: texture_2d_array<f32>;
@group(3) @binding(11) var u_aurora: texture_2d<f32>;
@group(3) @binding(12) var u_planetAirs: texture_2d<f32>;
@group(3) @binding(13) var u_planetGrounds: texture_2d_array<f32>;
@group(3) @binding(14) var u_planetNear: texture_2d_array<f32>;
@group(3) @binding(15) var u_starCells: texture_2d<f32>;
// Pieces being made, one after another (`fr.u_making`: which, by thousands): its heights; its heights at twice its resolution and its rivers there, one more
// all round; its slopes.
const FINE_: i32 = 67;
const MAKING_: i32 = 14428;
@group(3) @binding(16) var<storage, read_write> making: array<vec4u>;
fn makingAt_(p: vec2i, side: i32, from_: i32) -> i32 { return fr.u_making.x / 1000 * MAKING_ + from_ + p.y * side + p.x; }
fn fetch_u_fineHeights(p: vec2i, lod: i32) -> vec4u { return making[makingAt_(p, FINE_, 1225)]; }
fn fetch_u_fineRivers(p: vec2i, lod: i32) -> vec4u { return making[makingAt_(p, FINE_, 5714)]; }
// Pieces' finer slopes, a quarter a page, its half sizes their own; how fresh its craters are there, on a world without air.
@group(3) @binding(17) var u_pages: texture_2d_array<f32>;
@group(3) @binding(18) var u_fresh: texture_2d_array<f32>;
// And how much higher they stand than their mesh, m.
@group(3) @binding(20) var u_rises: texture_2d_array<f32>;
// Which pages each quarter drawn reads: its own, its parent's (world::pieces::round::Pages).
@group(3) @binding(19) var<storage, read> pagesOf: array<vec2u>;
// So many of a page's points to a pixel it is seen by, each way: read between its points, it is blurred less.
const DENSE_: f32 = 1.2;
// Where a page has a place of its quarter (0 to 1 each way), and the half size, as a pixel so many of its points wide sees it (their logarithm).
fn pagedAt_(page: u32, at: vec2f, wide: f32) -> vec3f {
  let by: f32 = f32((page >> 12u) & 7u);
  return vec3f((at + vec2f(f32((page >> 16u) & 255u), f32(page >> 24u))) / exp2(by), clamp(wide - by, 0.0, f32(textureNumLevels(u_pages) - 1u)));
}
fn slopesKept_(page: u32, at: vec2f, wide: f32) -> vec2f {
  if (page == 0u) { return vec2f(0.0); }
  let p: vec3f = pagedAt_(page, at, wide);
  return textureSampleLevel(u_pages, held, p.xy, i32(page & 4095u) - 1, p.z).xy;
}
fn riseKept_(page: u32, at: vec2f, wide: f32) -> f32 {
  if (page == 0u) { return 0.0; }
  let p: vec3f = pagedAt_(page, at, wide);
  return textureSampleLevel(u_rises, held, p.xy, i32(page & 4095u) - 1, p.z).x;
}
fn freshKept_(page: u32, at: vec2f, wide: f32) -> f32 {
  if (page == 0u || textureNumLayers(u_fresh) == 1u) { return 0.0; }
  let p: vec3f = pagedAt_(page, at, wide);
  return textureSampleLevel(u_fresh, held, p.xy, i32(page & 4095u) - 1, p.z).x;
}
fn fetch_u_g(p: vec3i, lod: i32) -> vec4u { return textureLoad(u_g, p.xy, p.z, lod); }
fn fetch_u_onceColor(p: vec2i, lod: i32) -> vec4f { return textureLoad(u_onceColor, p, lod); }
fn fetch_u_onceN(p: vec2i, lod: i32) -> vec4u { return textureLoad(u_onceN, p, lod); }
fn fetch_u_onceDepth(p: vec2i, lod: i32) -> vec4f { return vec4f(textureLoad(u_onceDepth, p, lod)); }
fn size_u_onceDepth() -> vec2i { return vec2i(textureDimensions(u_onceDepth)); }
fn shade_u_sunMap(p: vec3f) -> f32 { return textureSampleCompareLevel(u_sunMap, shaded, p.xy, p.z); }
// Its depths as they are kept, a point each: what stands nearest the light there.
fn fetch_u_sunMap(p: vec2i) -> f32 { return textureLoad(u_sunMap, p, 0); }
// The far picture (`which` 0) and the wide one (1).
fn shade_u_sunMap2(p: vec3f, which: i32) -> f32 { return textureSampleCompareLevel(u_sunMap2, shaded, p.xy, which, p.z); }
fn shade_u_sunMap3(p: vec3f) -> f32 { return textureSampleCompareLevel(u_sunMap3, shaded, p.xy, p.z); }
fn look_u_ground(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_ground, paint, p.xy, i32(round(p.z)), lod); }
fn lookBy_u_ground(p: vec3f, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_ground, paint, p.xy, i32(round(p.z)), dx, dy); }
fn look_u_farAirs(p: vec2f, layer: i32) -> vec4f { return textureSampleLevel(u_farAirs, rounds, p, layer, 0.0); }
fn look_u_aurora(p: vec2f, lod: f32) -> vec4f { return textureSampleLevel(u_aurora, held, p, lod); }
fn fetch_u_planetAirs(p: vec2i, lod: i32) -> vec4f { return textureLoad(u_planetAirs, p, lod); }
fn look_u_planetGrounds(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_planetGrounds, turned, p.xy, i32(round(p.z)), lod); }
fn look_u_planetNear(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_planetNear, turned, p.xy, i32(round(p.z)), lod); }
fn lookHere_u_starCells(p: vec2f) -> vec4f { return textureSample(u_starCells, held, p); }
fn fetch_u_starCells(p: vec2i, lod: i32) -> vec4f { return textureLoad(u_starCells, p, lod); }
