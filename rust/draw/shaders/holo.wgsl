// The jumper's HUD's hologram in hover (draw/src/holo.rs): what its own picture is told each frame, and what it draws there.
struct Holo {
  // From the block's own frame (points: right, up, ahead) to its picture.
  see: mat4x4f,
  // The chart's x and z in the block's frame (each as right and ahead: the jumper's heading on the chart), so many points a metre, half its side.
  ways: vec4f,
  // Where its light comes from (a unit way in the block's frame), and how lit what faces away from it still is.
  light: vec4f,
  // What stands and what stands in the jumper's room, before it is lit, and how much of it.
  thing: vec4f,
  room: vec4f,
  // Where the eye it is seen from is, in the block's frame.
  eye: vec4f,
}
@group(3) @binding(114) var<uniform> holo: Holo;

// A tree's corner on it: what cuts its leaves and its twigs (as the sun's map has them), which of the pool it is, its way out and its place in the
// block's frame, whether it stands in the jumper's room.
struct HoloLeaf {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) v_mat: i32,
  @location(1) v_uv: vec2f,
  @location(2) @interpolate(flat) v_k: f32,
  @location(3) @interpolate(flat) v_h: i32,
  @location(4) @interpolate(flat) which: u32,
  @location(5) normal: vec3f,
  @location(6) place: vec3f,
  @location(7) @interpolate(flat) in_room: f32,
}
// A flat face's corner on it: its place in the block's frame, its colour as it is lit (premultiplied; none: the ground, its depth alone).
struct HoloFlat {
  @builtin(position) at: vec4f,
  @location(0) place: vec3f,
  @location(1) colour: vec4f,
}

// Whether a place of the block's frame is past its sides: none of it is drawn there.
fn holoOff_(p: vec3f) -> bool {
  return max(abs(p.x), abs(p.z)) > holo.ways.w;
}
