//! uses: bound, ground/lake_net

// A lake's ice where it is far, or where a volcano's fire is near: nothing is seen into it, its cracks laid flat (in its place where some is near: lake_deep.wgsl).
fn lakeIce_(c: vec3f, p: vec2f, rel: vec3f, px: f32) -> vec3f { return lakeFlat_(c, p, rel, px); }
fn lakeGlint_(p: vec2f, look: vec3f, sun: vec3f, direct: vec3f, px: f32) -> vec3f { return vec3f(0.0); }
