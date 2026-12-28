// In the place of fires, made/fire and made/firePaint, where no volcano reaches.
fn burns() -> bool { return false; }
var<private> fireMask_: i32;
var<private> fireYears_: f32 = 1000000000.0;
var<private> fireEdge_: f32;
var<private> fireMolten_: f32 = -1e5;
var<private> fireAsh_: f32;
var<private> fireAshYears_: f32 = 1000000000.0;
var<private> fireField_: f32 = -1e5;
var<private> fireGlow_: vec3f;
var<private> fireFalls_: vec3f;
fn fireAt(q: vec3f, px: f32) {}
var<private> lavaLow_: f32 = 0.0;
var<private> lavaOn_: vec4f = vec4f(0.0);
var<private> lavaLong_: f32 = 1.0;
fn lavaShape_(px: f32) -> f32 { return 0.0; }
fn fireShares(warm: f32, wets: f32, field: f32, noPlants: f32) -> vec3f { return vec3f(0.0); }
fn groundByFire(px: f32) {}
fn fireLaid() -> vec3f { return vec3f(0.0); }
fn fireFar(c: vec3f, laid: vec3f) -> vec3f { return c; }
fn fireOver(c: vec3f, px: f32) -> vec3f { return c; }
fn moltenLights_(c: vec3f) {}
fn meltOver_(px: f32) {}
