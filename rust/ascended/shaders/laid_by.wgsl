//! uses: bound

// What the things laid on the Texture Viewer's piece of ground are read by, in the place of the game's (ground/laid_by.wgsl): its own sheets, painted: the large
// ones', the small ones'; its ground a plane through the globe's cells.
@group(3) @binding(121) var u_things_: texture_2d_array<f32>;
fn onRead(uv: vec2f, layer: i32, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_things_, paint, uv, layer, dx, dy); }
fn onAt(uv: vec2f, layer: i32, lod: f32) -> vec4f { return textureSampleLevel(u_things_, paint, uv, layer, lod); }
// What fell on it, painted, leaves or needles: the fresh ones' sheet, the old ones'.
@group(3) @binding(122) var u_fallen_: texture_2d_array<f32>;
fn fallenRead(uv: vec2f, old: i32, needles: bool, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_fallen_, paint, uv, old, dx, dy); }
var<private> laidQ_: vec3f = vec3f(0.0);
var<private> laidP_: vec2f = vec2f(0.0);
fn onWhere_(p: vec2f) -> vec3f { return vec3f(p.x, 0.0, p.y); }
