//! uses: made/blocks, trees

// The plants among the things, drawn by their corners as a tree is: each kind's own numbers (its bark, its crown, its year now) kept in the trees'
// list, after the trees' own.
const PLANTS_AT: u32 = 448u;

// A plant's corner as it is made (forms::flora: its place, the way it is lit from, its colour, its material with a leaf's own number and its two
// own); then the plant lying, as any thing: its foot and its size; its turn, how light it is, its ground's slope along x and z; its kind, its cover
// with its half of the planet and how snow lies there, its year's mean warmth and half its swing.
struct Sprig {
  @location(0) a_at: vec3f,
  @location(1) a_normal: vec3f,
  @location(2) a_colour: vec3f,
  @location(3) a_mat: vec3f,
  @location(4) a_place: vec4f,
  @location(5) a_how: vec4f,
  @location(6) a_own: vec4f,
}
struct Sprung {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_local: vec3f,
  @location(1) v_normal: vec3f,
  @location(2) v_colour: vec3f,
  @location(3) @interpolate(flat) v_mat: i32,
  @location(4) v_uv: vec2f,
  @location(5) @interpolate(flat) v_how: vec4f,
  @location(6) v_at: vec3f,
  @location(7) @interpolate(flat) v_k: f32,
  @location(8) @interpolate(flat) v_h: i32,
  @location(9) v_air: vec4f,
  @location(10) v_shine: vec4f,
  @location(11) @interpolate(flat) v_leaf: vec3f,
  @location(12) @interpolate(flat) which: u32,
  // (How fast it goes along the wind, m/s: sway.wgsl.)
  @location(13) v_swift: f32,
  // (How high over the ground, m, and how high that climbs it: foot.wgsl; how much of the season's snow lies on what faces up: on what is left on the ground
  // alone, a plant wears none.)
  // (Then how much of the sky's light is left there inside its plant, kept with its corners: `keptOf_`.)
  @location(14) v_foot: vec4f,
}
