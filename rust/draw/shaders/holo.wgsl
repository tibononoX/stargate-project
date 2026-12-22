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

// A tree's card on it (the owner, 2026-12-22: "draw the impostor cards instead of the middle lod for the trees"): where on the card a pixel is (-1 to
// 1 each way), which cell of its pictures and which layer (the nearest of its 12 by 12 ways to the eye's), its place in the block's frame, whether it
// stands in the jumper's room and how much of it is seen (a small one far off fades); that picture's right, up and way out, in the block's frame, for its surface's turn.
struct HoloCard {
  @builtin(position) at: vec4f,
  @location(0) f: vec2f,
  @location(1) @interpolate(flat) cell: vec2f,
  @location(2) @interpolate(flat) layer: i32,
  @location(3) place: vec3f,
  @location(4) @interpolate(flat) how: vec2f,
  @location(5) @interpolate(flat) right: vec3f,
  @location(6) @interpolate(flat) up: vec3f,
  @location(7) @interpolate(flat) out: vec3f,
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

// A way on the chart (m: x, up, z) in the block's frame, its height eased by `lift` (as a whole tree's is), not yet so many points a metre.
fn holoTurned_(v: vec3f, lift: f32) -> vec3f {
  let w = holo.ways;
  return vec3f(-w.y * v.x + w.x * v.z, lift * v.y, w.x * v.x + w.y * v.z);
}
// A tree's own way turned on the chart by its turn (radians), as its corners are (made/flora `spin`).
fn holoSpin_(v: vec3f, a: f32) -> vec3f {
  let c = cos(a);
  let s = sin(a);
  return vec3f(v.x * c - v.z * s, v.y, v.x * s + v.z * c);
}
// Its pictures' ways over the ground, by a cell's place (-1 to 1 each way), and back (made/flora `wayOf`, made/afar `octOf_afar`); a way's picture's
// right and up (made/flora `frameOf`).
fn holoWayOf_(uv: vec2f) -> vec3f {
  let x = 0.5 * (uv.x + uv.y);
  let z = 0.5 * (uv.x - uv.y);
  return normalize(vec3f(x, 1.0 - abs(x) - abs(z), z));
}
fn holoOctOf_(d_in: vec3f) -> vec2f {
  var d = d_in;
  d.y = max(d.y, 0.0);
  d /= abs(d.x) + abs(d.y) + abs(d.z);
  return vec2f(d.x + d.z, d.x - d.z);
}
fn holoRightOf_(d: vec3f) -> vec3f {
  let r = cross(vec3f(0.0, 1.0, 0.0), d);
  return select(normalize(r), vec3f(1.0, 0.0, 0.0), length(r) < 1e-4);
}
