//! uses: bound

// What the things laid on the ground are read by (ground/laid.wgsl), in the game: the sheets of its world's stones, two layers of its ground's own, its woods' leaves' and needles', two each; where a
// place of the chart is on the globe, by which they gather (clusters.wgsl). (The Texture Viewer has its own: ascended/shaders/laid_by.wgsl.)
const LAID_: i32 = 28;
const FALLEN_: i32 = 29;
fn onRead(uv: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec4f { return lookBy_u_ground(vec3f(uv, f32(2 * LAID_ + layer)), dx, dy); }
fn onAt(uv: vec2f, layer: i32, lod: f32) -> vec4f { return look_u_ground(vec3f(uv, f32(2 * LAID_ + layer)), lod); }
fn fallenRead(uv: vec2f, old: i32, needles: bool, dx: vec2f, dy: vec2f) -> vec4f {
  return lookBy_u_ground(vec3f(uv, f32(2 * (FALLEN_ + select(0, 1, needles)) + old)), dx, dy);
}
// (From the place being painted, its way on the globe and its place on the chart told, a stride at the most.)
var<private> laidQ_: vec3f = vec3f(0.0);
var<private> laidP_: vec2f = vec2f(0.0);
fn onWhere_(p: vec2f) -> vec3f { return laidQ_ + fr.u_eyeFrame * vec3f(p.x - laidP_.x, 0.0, p.y - laidP_.y); }
