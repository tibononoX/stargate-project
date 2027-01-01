// The HUD's hologram of the ground under a hover (draw/src/holo.rs): what its own picture is told each frame, and what it draws there.
struct Holo {
  // From the block's own frame (points: right, up, ahead) to its picture; the same for the ship seen from its side.
  see: mat4x4f,
  aside: mat4x4f,
  // The chart's x and z in the block's frame (each as right and ahead: the ship's heading on the chart), so many points a metre, half its side.
  ways: vec4f,
  // Where its light comes from (a unit way in the block's frame), and how lit what faces away from it still is.
  light: vec4f,
  // What stands and what stands in the ship's room, before it is lit, and how much of it.
  thing: vec4f,
  room: vec4f,
  // Where the eye it is seen from is, in the block's frame.
  eye: vec4f,
  // Where the spot is among the places its ground is told at (`holoLand`), how many of them a metre, how many a side.
  land: vec4f,
  // How far right and ahead of the spot it is drawn, points; from how far out it fades, to nothing, over half its side.
  reach: vec4f,
  // 1 seen flat, from straight above; how much of what is behind it its ground hides; how many pixels of its picture a point is; how far a rise lifts its ground at the most, points.
  how: vec4f,
  // Its lines on the land: where the spot is between them, m; how far apart they are, m; how strong.
  lines: vec4f,
  // Its colours: ground one may set down on, ground one may not, too steep, water; its lines, and how much is seen of those half as far apart, between them; the light on its hills' edges; the ship.
  clear: vec4f,
  held: vec4f,
  steep: vec4f,
  sea: vec4f,
  line: vec4f,
  rim: vec4f,
  hull: vec4f,
  // The ship's outline (`u_outlines`): its first place in its own frame, m, how many places a metre (0: not there), its layer; its colour, and 1 where it may not set down.
  sole: vec4f,
  print: vec4f,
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
// A flat face's corner on it: its place in the block's frame, its colour as it is lit (premultiplied).
struct HoloFlat {
  @builtin(position) at: vec4f,
  @location(0) place: vec3f,
  @location(1) colour: vec4f,
}
// The ship's own model on it: its place in the block's frame, its way out there.
struct HoloHull {
  @builtin(position) at: vec4f,
  @location(0) place: vec3f,
  @location(1) out: vec3f,
  // 0 the ship flown, 1 another, 2 another in its way.
  @location(2) @interpolate(flat) which: f32,
}

// How much of it is there at a place of the block's frame: all about the spot, gently gone toward its rim (the owner, 2026-12-29: "with gently fading edges").
fn holoThere_(p: vec3f) -> f32 {
  return 1.0 - smoothstep(holo.reach.z, holo.reach.w, length(p.xz) / holo.ways.w);
}
// How far a rise over the spot's ground lifts it, points: true to its width, eased.
fn holoLift_(rise: f32) -> f32 {
  return holo.how.w * tanh(rise * holo.ways.z / holo.how.w);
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
