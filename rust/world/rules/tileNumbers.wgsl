// What a tile is worked out from: its own numbers, its first level's planes, its lists (world/src/tiles/lists.rs).
struct Tile_ {
  // Its level, its face, which along it and down it.
  tile: vec4i,
  // Its sea against its land: how high its insides would stand, how much higher its sea stands now, how much lower, how deep its floors are for its plates' own.
  standing: vec4f,
  // The way to its sun, where one face is for ever to it (w 1).
  sunward: vec4f,
  plateAt: array<vec4f, 32>,
  plateSpin: array<vec4f, 32>,
  // A small moon's shape: its three axes, its radius (m; none: no rock); its prime meridian on its map (x, z); its lumps' ways in its own ways and how wide
  // (map/rock.rs Lump), how high, four a texel.
  rock: vec4f,
  rockMeridian: vec4f,
  lumps: array<vec4f, 8>,
  lumpsHigh: array<vec4f, 2>,
  // Each river level's rectangles of cells: face, i0, j0, w; then h, where its entries begin.
  rects: array<vec4i, 12>,
  rectsAt: array<vec4i, 12>,
  // How many sizes finer each noise goes: warp, crust, interior, floor, rift, swell, rough.
  finer: array<vec4i, 8>,
  districtG: vec4i,
  volcanoes: vec2i,
  fans: vec2i,
  mouths: vec2i,
  // How much colder its ice ages' summers were; whether glaciers wore it at all.
  ice: vec2f,
  G: f32,
  radiusKm: f32,
  // A cell of this level: m, radians; the step upwind, radians; a face's side, m.
  cellM: f32,
  cellRad: f32,
  step: f32,
  faceSide: f32,
  peak: f32,
  lapse: f32,
  level: f32,
  spread: f32,
  tropics: f32,
  lastJet: f32,
  spin: f32,
  size: i32,
  saltN: i32,
  own: i32,
  plates: i32,
  streams: i32,
  domesG: i32,
  // Whether the rivers beside each cell are asked too.
  beside: i32,
  // Whether what its cells are too wide to show stands in them as its mean (tiles/levels.rs), or not at all (as today's).
  meant: i32,
  // Its belts of mountains (map/belts.rs): what they are drawn from, how their ages lean, each plate's own draw (x).
  beltSalt: i32,
  beltLean: f32,
  plateDraw: array<vec4i, 32>,
  // Its older plates, whose edges that met are its old belts: as its plates.
  oldAt: array<vec4f, 16>,
  oldSpin: array<vec4f, 16>,
  olds: i32,
}
@group(1) @binding(0) var<uniform> tile_: Tile_;
// The first level, seven planes of its cells: CELLS_...
@group(1) @binding(1) var<storage, read> planes: array<vec4f>;
@group(1) @binding(2) var<storage, read> lists: array<vec4f>;
// Its warmest season at its sea, by latitude, every tenth of a degree from the south pole.
@group(1) @binding(3) var<storage, read> summers: array<f32>;

// Height, warmth, rain, mountains.
const CELLS_: i32 = 0;
// Raised, settled, lakes, surface.
const WATERS_: i32 = 1;
// Salt, the belts' rain, lakes' share, district.
const SALTS_: i32 = 2;
// Benches: how much, from which level, to which, one every so many m.
const BENCHES_: i32 = 3;
// Loess, inselbergs, scablands, how high its insides stand.
const MANTLE_: i32 = 4;
// How far its crust's edge is filled, its shelf's brink, how much steeper its front, its floor's depth for its age.
const SHELVES_: i32 = 5;
// How far its land came down to its great rivers, m.
const LOWERED_: i32 = 6;

fn listed(at: i32) -> vec4f { return lists[at]; }
