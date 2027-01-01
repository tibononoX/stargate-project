//! uses: bound, ship

// How open a place by a ship is to the light all round: worked out once from its own shape (forms::nooks) and kept in a picture of three ways, along the ship, up it and across it: a grid of places a
// field, each in two halves, one behind the other: how much is open towards its +x, +y and +z, with how much of the light off the ground is left; then towards -x, -y and -z.
struct Nook_ {
  at: vec3f,
  cell: f32,
  size: vec3f,
  // (Where it is in the picture: its first slice across, its first row up.)
  first: vec2f,
}
// What the picture has of a place: how much is open its six ways, with the ground's light (`ahead.w`); how far it is told of it at all.
struct By_ {
  ahead: vec4f,
  back: vec4f,
  told: f32,
}
// What is by a face turned `n` there: asked a place's width out of it, so that it is not in the way of itself.
fn nookBy_(f: Nook_, p: vec3f, n: vec3f) -> By_ {
  let all: vec3f = vec3f(textureDimensions(u_nooks));
  // (All of it open, where a ship has none.)
  if (all.x < 2.0) {
    return By_(vec4f(1.0), vec4f(1.0), 0.0);
  }
  let q: vec3f = p / f.cell + n - f.at / f.cell;
  let at: vec3f = clamp(q, vec3f(0.5), f.size - 0.5);
  let first: vec3f = vec3f(at.z, at.y + f.first.y, at.x + f.first.x) / all;
  let ahead: vec4f = textureSampleLevel(u_nooks, held, first, 0.0);
  let back: vec4f = textureSampleLevel(u_nooks, held, first + vec3f(0.0, 0.0, f.size.x / all.z), 0.0);
  // (Off its grid nothing is by it; and it comes on softly, where the ship was there before it.)
  return By_(ahead, back, shp.u_nooked * (1.0 - smoothstep(0.7, 6.0, length(q - at))));
}
// How much of what a face turned `n` would see that way (`way`, of any length) by itself is open there, 0 to 1.
fn nookTo_(by: By_, n: vec3f, way: vec3f) -> f32 {
  let share: vec3f = way * way / dot(way, way);
  // (The six ways are each half of all there is to see: of each the face's own plane leaves it so much, and it is not in the way of itself.)
  let own: f32 = dot(share, 0.5 + 0.5 * n * sign(way));
  return mix(1.0, min(dot(share, select(by.back.xyz, by.ahead.xyz, way > vec3f(0.0))) / max(own, 0.05), 1.0), by.told);
}
// How open that face is there, 0 to 1; how much of the ground's light is left.
fn nookIn_(f: Nook_, p: vec3f, n: vec3f) -> vec2f {
  let by: By_ = nookBy_(f, p, n);
  return vec2f(nookTo_(by, n, n), mix(1.0, by.ahead.w, by.told));
}
// What of the light all round is left there on a face of that colour: it goes back and forth between what stands close, so that more is left between pale things, and it takes their hue: gold's nooks are
// deep and warm, not black (J. Jimenez and others, 2016, "Practical Realtime Strategies for Accurate Indirect Occlusion", its curve).
fn nookHue_(open: f32, c: vec3f) -> vec3f {
  let a: vec3f = 2.0404 * c - 0.3324;
  let b: vec3f = 0.6417 - 4.7951 * c;
  let d: vec3f = 2.7552 * c + 0.6903;
  return max(vec3f(open), ((open * a + b) * open + d) * open);
}
// How much less of the star's or of a lamp's out there, then of a room's lamps', comes to a place little of the light all round gets to, by how open that is: a ship's sheets' edges and its bays throw no
// shade of their own on it, but these.
const NOOK_STAR_: f32 = 0.5;
const NOOK_LAMPS_: f32 = 0.35;
