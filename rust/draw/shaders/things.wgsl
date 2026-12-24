//! uses: bound, made/blocks

// What lies among the trees, drawn by its model's corners: the rocks' grain, two small blocks of noises that go on past their sides, each read in place
// of some forty sums a pixel and made smaller as it is farther (`forms::rocks::grain`).
@group(3) @binding(50) var u_relief: texture_3d<f32>;
@group(3) @binding(51) var u_marks: texture_3d<f32>;
@group(3) @binding(52) var grained: sampler;
fn look_u_relief(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_relief, grained, p, lod); }
fn look_u_marks(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_marks, grained, p, lod); }

// A thing's corner as it is kept (its place, its way out, its colour: the world's by number where it is under 0, or a rock's own three numbers); then
// the thing lying: its foot and its size; its turn, how light it is, its ground's slope along x and z; its kind, its cover with its half of the planet
// and how snow lies there, its year's mean warmth and half its swing.
struct Thing {
  @location(0) a_at: vec3f,
  @location(1) a_out: vec3f,
  @location(2) a_color: vec3f,
  @location(3) a_place: vec4f,
  @location(4) a_how: vec4f,
  @location(5) a_own: vec4f,
}
// (Sixteen at the most go from a corner to its pixels: some share one, the level ones with the level, the others with the others.)
struct Lain {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_at: vec3f,
  @location(1) v_out: vec3f,
  @location(2) v_color: vec4f,
  // (Its last: a stone's side's own way out, its triangle's first corner's: stones/kinds `stoneSide_`.)
  @location(3) @interpolate(flat) v_shown: vec4f,
  @location(4) @interpolate(flat) v_ground: vec4f,
  @location(5) v_spot: vec3f,
  @location(6) v_rocky: vec3f,
  @location(7) @interpolate(flat) v_grows: vec4f,
  @location(8) @interpolate(flat) v_moss: vec4f,
  @location(9) @interpolate(flat) v_to0: vec3f,
  @location(10) @interpolate(flat) v_to1: vec3f,
  @location(11) @interpolate(flat) v_to2: vec3f,
  @location(12) v_air: vec4f,
  @location(13) v_shine: vec4f,
  @location(14) v_blue: vec4f,
  @location(15) v_orange: vec4f,
}
