//! uses: bound, lakeMean, made/inputs

// Where no frozen lake is: nothing of its cracks nor its drifts of snow (lakeIce.wgsl, ground/lake_flat.wgsl), but its mean, for a sliver of one its tile was not told of.
var<private> lakeNet_: vec2f = vec2f(0.0);
fn lakeCovered_(q: vec3f, p: vec2f, some: f32, px: f32) -> f32 { return some; }
fn lakeCracked_(q: vec3f, px: f32) -> vec2f { return vec2f(0.0); }
fn lakeLit_(lit: f32, much: f32, to: vec3f, px: f32) -> f32 { return lit; }
fn lakeIce_(c: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f { return c; }
fn lakeGlint_(p: vec2f, look: vec3f, sun: vec3f, direct: vec3f, px: f32) -> vec3f { return vec3f(0.0); }
