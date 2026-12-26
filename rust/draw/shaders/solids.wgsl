// The solids of the displays on the jumper's glass, drawn as light in small (draw/src/solids.rs): the jumper itself, a piece of land, a world, the gate. All
// go in one picture, each in its own corner of it. What each is told; its light; how it is formed.
struct Solid {
  // From the frame it stands in to its corner of the picture; from its own frame to that one.
  seen: mat4x4f,
  stood: mat4x4f,
  // The eye there; how far the line of light that forms it has gone (0 to 1: all there).
  eye: vec4f,
  // How strong it is; the first of its parts; a land's cover, a world's kind; one spare.
  how: vec4f,
  // How far along it a place is, 0 to 1, as it is formed: along this way, from there (no way: out from its middle, over the ground).
  grows: vec4f,
  // Its colours, low and high.
  low: vec4f,
  high: vec4f,
  // Its own, by what it is (draw/src/solids.rs `Land`, `Ball`).
  own: array<vec4f, 6>,
}
// A part of a solid: where it is on it, its colour, how lit it is by the lamp and at its edges, how much of what is behind it hides, whether it is a line.
struct SolidPart {
  at: mat4x4f,
  colour: vec4f,
  light: vec4f,
}
@group(3) @binding(116) var<storage, read> solidOf: array<Solid>;
@group(3) @binding(117) var<storage, read> solidParts: array<SolidPart>;
// The heights of the lands drawn, m, each with what is told of it (0 dry, 1 water, 2 clear to set down on), squares of so many places a side, each a
// place's own by its count along both ways (over and over).
@group(3) @binding(119) var<storage, read> solidHigh: array<vec2f>;

struct SolidSeen {
  @builtin(position) at: vec4f,
  @location(0) out: vec3f,
  @location(1) way: vec3f,
  @location(2) @interpolate(flat) colour: vec4f,
  @location(3) @interpolate(flat) light: vec4f,
  @location(4) along: f32,
  @location(5) @interpolate(flat) which: u32,
}
struct SolidLand {
  @builtin(position) at: vec4f,
  @location(0) out: vec3f,
  @location(1) way: vec3f,
  @location(2) place: vec3f,
  // How high of its highest (0 to 1; less than 0 on its cut sides); how far it may be set down on; how near the jumper's way; water.
  @location(3) told: vec4f,
  @location(4) along: f32,
  @location(5) @interpolate(flat) which: u32,
  // Where on the ground, its squares of lines a unit.
  @location(6) ground: vec2f,
}
struct SolidWorld {
  @builtin(position) at: vec4f,
  // Where on the ball, its edge 1 from its middle; where in its corner of the picture, 0 to 1 across and up.
  @location(0) q: vec2f,
  @location(1) part: vec2f,
  @location(2) @interpolate(flat) which: u32,
}

// Formed by a line of light: `formed`, how far it has gone; `v`, how far along the solid a spot is. Past the line none of it is there yet.
fn solidForming_(c: vec4f, v: f32, formed: f32) -> vec4f {
  if (formed >= 1.0) {
    return c;
  }
  let k = formed * 1.12 - v;
  if (k < 0.0) {
    discard;
  }
  return c * smoothstep(0.0, 0.22, k) + vec4f(0.55, 0.95, 1.0, 0.7) * exp(-k * 26.0) * (1.0 - formed * formed);
}
// A surface as light: brighter where it turns away from the eye, a little shaded.
fn solidLit_(colour: vec3f, out: vec3f, to_eye: vec3f, body: f32, rim: f32) -> vec3f {
  var n = normalize(out);
  if (dot(n, to_eye) < 0.0) {
    n = -n;
  }
  let edge = pow(1.0 - clamp(dot(n, to_eye), 0.0, 1.0), 2.4);
  let lamp = 0.5 + 0.5 * dot(n, normalize(vec3f(-0.35, 0.85, 0.4)));
  return colour * (body * lamp * lamp + rim * edge);
}
