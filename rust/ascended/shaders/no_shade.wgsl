//! uses: textures/told

// In the place of falls/shade: nothing stands between the viewer's ground and its sun but what it is told (a shade over all of it).
fn landOpen(rel: vec3f, n: vec3f) -> f32 { return pieceTold_.light.z; }
fn landFaced_(rel: vec3f, n: vec3f, d: vec3f) -> f32 { return landOpen(rel, n); }
fn landOrSea_(sea: bool, rel: vec3f, n: vec3f, d: vec3f) -> f32 { return landOpen(rel, n); }
fn seaOpen(rel: vec3f, up: vec3f) -> f32 { return pieceTold_.light.z; }
fn openAt(at: vec3f, n: vec3f) -> f32 { return 1.0; }
fn wideOpen_(at: vec3f, gone: f32) -> f32 { return 1.0; }
var<private> sunMapped_: f32 = 0.0;
var<private> grainAt_: vec2f = vec2f(0.0);
