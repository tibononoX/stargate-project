//! uses: bound, ground/lake_net

// Where no clear ice nor frozen lake is near, or a volcano's fire is: nothing is seen into it, a lake's cracks laid flat (in its place where some is: ice_deep.wgsl).
fn iceDeep_(c: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f { return c; }
fn lakeIce_(c: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f { return lakeFlat_(c, p, rel, px); }
fn iceDull_(px: f32) -> f32 { return 1.0; }
fn iceGlint_(p: vec2f, look: vec3f, sun: vec3f, ambient: vec3f, direct: vec3f, px: f32) -> vec3f { return vec3f(0.0); }
