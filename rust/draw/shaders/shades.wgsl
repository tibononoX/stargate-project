//! uses: bound

// The trees as the sun's maps see them: their depth alone. A near tree by its corners; a far one by its pictures turned to the sun, each pixel at the
// depth its picture has there.
struct Shady {
  @invariant @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) v_mat: i32,
  @location(1) v_uv: vec2f,
  @location(2) @interpolate(flat) v_k: f32,
  @location(3) @interpolate(flat) v_h: i32,
  @location(4) @interpolate(flat) which: u32,
}
struct Shadowed {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_p: vec3f,
  @location(1) v_centre: vec3f,
  @location(2) v_low: f32,
  @location(3) @interpolate(flat) v_how: vec4f,
  @location(4) @interpolate(flat) v_radius: f32,
  @location(5) @interpolate(flat) v_toward: vec3f,
  @location(6) @interpolate(flat) v_gone: f32,
  @location(7) @interpolate(flat) v_look: vec4f,
  @location(8) @interpolate(flat) v_year: i32,
  @location(9) @interpolate(flat) v_squash: vec3f,
}
// A place as the sun's map sees it (today's ways: its depth from -1 to 1, its first row the lowest), as the card takes it: 0 nearest the light.
fn mapped_(p: vec4f) -> vec4f { return vec4f(p.x, -p.y, 0.5 * (p.z + p.w), p.w); }
