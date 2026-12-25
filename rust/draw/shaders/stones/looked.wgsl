//! uses: bound

// Its world's pictures of its rocks, of what grows on them and of its trees' barks, a layer each (draw/src/looks.rs): a tone, how high it stands, how it climbs across
// and up.
@group(3) @binding(123) var u_looks: texture_2d_array<f32>;
fn look_u_looks(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_looks, paint, p.xy, i32(p.z + 0.5), lod); }
fn lookBy_u_looks(p: vec3f, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_looks, paint, p.xy, i32(p.z + 0.5), dx, dy); }
