//! uses: bound

// What the things laid on the Texture Viewer's piece of ground are read by, in the place of the game's (ground/laid_by.wgsl): what is asked for by its own sheets,
// painted: the large ones', the small ones'; its ground a plane through the globe's cells. Where nothing is, the game's own stones lie there, read as it reads them.
const LAID_: i32 = 28;
var<private> laidOwn_: bool = false;
@group(3) @binding(121) var u_things_: texture_2d_array<f32>;
fn onRead(uv: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec4f {
  if (laidOwn_) { return textureSampleGrad(u_things_, paint, uv, layer, dx, dy); }
  return lookBy_u_ground(vec3f(uv, f32(2 * LAID_ + layer)), dx, dy);
}
fn onAt(uv: vec2f, layer: i32, lod: f32) -> vec4f {
  if (laidOwn_) { return textureSampleLevel(u_things_, paint, uv, layer, lod); }
  return look_u_ground(vec3f(uv, f32(2 * LAID_ + layer)), lod);
}
// What fell on it, painted, leaves or needles: the fresh ones' sheet, the old ones'; the game's own where none are asked for.
const FALLEN_: i32 = 29;
var<private> fellOwn_: bool = false;
@group(3) @binding(122) var u_fallen_: texture_2d_array<f32>;
fn fallenRead(uv: vec2f, old: i32, needles: bool, dx: vec2f, dy: vec2f) -> vec4f {
  if (fellOwn_) { return textureSampleGrad(u_fallen_, paint, uv, old, dx, dy); }
  return lookBy_u_ground(vec3f(uv, f32(2 * (FALLEN_ + select(0, 1, needles)) + old)), dx, dy);
}
var<private> laidQ_: vec3f = vec3f(0.0);
var<private> laidP_: vec2f = vec2f(0.0);
fn onWhere_(p: vec2f) -> vec3f {
  if (laidOwn_) { return vec3f(p.x, 0.0, p.y); }
  return laidQ_ + fr.u_eyeFrame * vec3f(p.x - laidP_.x, 0.0, p.y - laidP_.y);
}
