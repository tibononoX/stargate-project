//! uses: hash, ledges, made/blocks, made/inputs, made/pieces, overBeds, sheet, steps, sums, world

// A canyon's walls (rust-plan/20-the-ground, part 41, C3). A river that runs dry land deep cuts down through beds of rock laid one on another: a hard one stands as a wall, what
// falls from it lies on the softer one under it in a slope, and the next wall begins at that slope's foot. The map tells which river does and how deep (tile.wgsl), but its cells are
// half a km wide, four times a step: its canyons were smooth bowls. Here each of the land's own points finds its bed by how high it stands, so that a wall runs level on both sides of
// the river, turns with its bends, and goes back into each side stream's notch.

// How thick a pair of beds is, m; how much of that its slope of fallen stones takes of the land's own rise, and how much of it that slope rises; how high its wall stands to.
const CANYON_BED_: f32 = 96.0;
const CANYON_SLOPE_: vec2f = vec2f(0.62, 0.36);
const CANYON_WALL_: f32 = 0.92;
// How much of that rise the wall itself takes: what is left lies as a ledge on its top.
const CANYON_FACE_: f32 = 0.045;

// How much of a canyon a place lies in, 0 to 1, as the map's squares read last have it.
var<private> canyon_: f32 = 0.0;
fn canyonThere_() {
  canyon_ = 0.0;
  if (read_ < 0) {
    return;
  }
  let z: i32 = read_ + RUNS_KIND * 128;
  let a: vec4f = vec4f(fetch_u_tiles(vec3i(readAt_, z), 0).w, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 0), z), 0).w, fetch_u_tiles(vec3i(readAt_ + vec2i(0, 1), z), 0).w, fetch_u_tiles(vec3i(readAt_ + vec2i(1, 1), z), 0).w);
  let b: vec2f = mix(a.xz, a.yw, readIn_.x);
  canyon_ = smoothstep(0.1, 0.5, mix(b.x, b.y, readIn_.y));
}

// How much of a canyon's side it is: none of the level land round it, however near its river.
fn canyonSide_() -> f32 {
  return canyon_ * smoothstep(0.04, 0.10, length(uphill_));
}

// Where the k-th pair of beds begins, in their thickness.
fn canyonBed_(k: f32) -> f32 {
  return k + 0.5 * (one3(vec3i(i32(k), 41, 7), 7301) - 0.5);
}

// What its walls add to a place's height, m: `high` over its sea (m), `over` its river's line (m), on a piece with points so far apart (px, m); q: the place on the planet, d: the way up.
fn canyonWalls_(q: vec3f, d: vec3f, high: f32, over: f32, px: f32) -> f32 {
  let steep: f32 = length(uphill_);
  let much: f32 = canyonSide_() * smoothstep(4.0, 34.0, over) * (1.0 - lost(px, 90.0));
  if (much <= 0.0) {
    return 0.0;
  }
  let p: vec2f = sheetAt_(q, d);
  let x: f32 = high / CANYON_BED_;
  var k: f32 = floor(x);
  if (x < canyonBed_(k)) {
    k -= 1.0;
  } else if (x >= canyonBed_(k + 1.0)) {
    k += 1.0;
  }
  let from_: f32 = canyonBed_(k);
  let thick: f32 = canyonBed_(k + 1.0) - from_;
  let u: f32 = (x - from_) / thick;
  // (Buttresses and bays, a house's to a tower's size; none where one pair gives way to the next.)
  // (Flat faces that meet in a groove, not round fingers: a soft noise folded at its middle.)
  let folds: f32 = abs(2.0 * sheetSoft_(p, 37, 7303).x - 1.0);
  let turns: f32 = 0.24 * (sheetSoft_(p, 17, 7302).x - 0.5) + 0.06 * (min(folds, 0.55) - 0.35) * (1.0 - lost(px, 15.0));
  let at: f32 = u + 4.0 * u * (1.0 - u) * turns;
  // (Never under one and a half of the land's points across: under that a point is on its top or at its foot, and both its edges were a row of teeth.)
  let face: f32 = max(CANYON_FACE_, 1.6 * px * max(steep, 0.3) / CANYON_BED_);
  // (Its lip in pieces, some sunk, some gone: a wall a little lower here and there, never one height for long.)
  let near_: f32 = 1.0 - lost(px, 9.0);
  let broken: f32 = near_ * 0.10 * smoothstep(0.5, 0.75, sheetSoft_(p, 97, 7305).x);
  let foot: f32 = CANYON_SLOPE_.x;
  let rise: f32 = smoothstep(0.0, 1.0, (at - foot) / face);
  let below: f32 = min(at / foot, 1.0);
  let above: f32 = clamp((at - foot - face) / (1.0 - foot - face), 0.0, 1.0);
  // (What fell from it lies in heaps along its foot, a heap where a bay or a broken lip is over it, none before a sound buttress; gone a third of the way down.)
  let heap: f32 = 0.09 * smoothstep(0.36, 0.76, sheetSoft_(p, 23, 7306).x) * smoothstep(0.55, 1.0, below) * (1.0 - rise);
  // (Under a high wall alone; stones and scree lie on it: stonesUnder.wgsl reads scree_.)
  scree_ = max(scree_, much * smoothstep(0.55, 0.9, below) * (1.0 - smoothstep(0.0, 0.3, rise)) * smoothstep(0.01, 0.06, heap));
  let lip: f32 = CANYON_WALL_ - broken;
  let to: f32 = CANYON_SLOPE_.y * below * mix(0.55, 1.0, below) + heap + (lip - CANYON_SLOPE_.y) * rise + (1.0 - lip) * above;
  // (Some beds are harder than others.)
  let hard: f32 = mix(0.72, 1.0, one3(vec3i(i32(k), 43, 7), 7304));
  return max(much * hard * thick * CANYON_BED_ * (to - u), -0.6 * over);
}
