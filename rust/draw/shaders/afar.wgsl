//! uses: bound, world, made/blocks

// The trees drawn by their pictures: what each of the pool's is (its ball, its layer of the pictures, its stretch), each kind's year, in a block; the
// pictures themselves, a layer a tree (`pictured.rs`).
@group(3) @binding(24) var<uniform> fa: Afar;
@group(3) @binding(25) var u_colours: texture_2d_array<f32>;
@group(3) @binding(26) var u_surfaces: texture_2d_array<f32>;
fn lookHere_u_colours(p: vec3f) -> vec4f { return textureSample(u_colours, held, p.xy, i32(round(p.z))); }
fn lookHere_u_surfaces(p: vec3f) -> vec4f { return textureSample(u_surfaces, held, p.xy, i32(round(p.z))); }
// Read as fine as the screen has them along each way of the picture apart: a narrow tree is stretched to fill its picture, some three points of it to a
// pixel across and one up it, and read by the coarser of the two it was a soft cone.
fn lookFine_u_colours(p: vec3f, x: vec2f, y: vec2f) -> vec4f { return textureSampleGrad(u_colours, paint, p.xy, i32(round(p.z)), x, y); }
fn lookFine_u_surfaces(p: vec3f, x: vec2f, y: vec2f) -> vec4f { return textureSampleGrad(u_surfaces, paint, p.xy, i32(round(p.z)), x, y); }

// A tree standing far, as the processor lists it: its foot and its size; its turn, how light it is, a chance of its own, how thick its wood is round
// it; its ground's way up, and its half of the planet; which of the pool it is. A corner of the square it is drawn on, by the draw's own number.
struct Far {
  @location(4) a_place: vec4f,
  @location(5) a_how: vec4f,
  @location(6) a_ground: vec4f,
  @location(7) which: u32,
  @location(9) bend: vec4f,
  @builtin(vertex_index) corner: u32,
}
struct Sided {
  @invariant @builtin(position) at: vec4f,
  @location(0) v_p: vec3f,
  @location(1) v_centre: vec3f,
  @location(2) v_low: f32,
  @location(3) @interpolate(flat) v_how: vec4f,
  @location(4) @interpolate(flat) v_radius: f32,
  @location(5) @interpolate(flat) v_toward: vec3f,
  @location(6) @interpolate(flat) v_gone: f32,
  @location(7) @interpolate(flat) v_look: vec4f,
  @location(8) @interpolate(flat) v_year: i32,
  @location(9) @interpolate(flat) v_squash: vec3f,
  @location(10) @interpolate(flat) v_own: vec4f,
  @location(11) v_air: vec4f,
  @location(12) v_shine: vec4f,
  // (How much snow lies on it: snowed.wgsl.)
  @location(13) @interpolate(flat) v_snowy: f32,
}
// (That, as its pixels have it.)
var<private> v_snowy: f32;
// Its colour, and its depth where its picture has it: a tree's own form, not its square's.
struct SidedPixel {
  @location(0) colour: vec4f,
  @builtin(frag_depth) depth: f32,
}

// Where a far tree of a tile stands on the chart now, and its ground's way: as it was laid, turned and moved by its tile's move, (cos, sin) and
// (x, z) (trees.rs `MOVE`).
fn movedOn_(place: vec4f, moved: vec4f) -> vec4f {
  return vec4f(moved.x * place.x - moved.y * place.z + moved.z, place.y, moved.y * place.x + moved.x * place.z + moved.w, place.w);
}
fn turnedOn_(ground: vec4f, moved: vec4f) -> vec4f {
  return vec4f(moved.x * ground.x - moved.y * ground.z, ground.y, moved.y * ground.x + moved.x * ground.z, ground.w);
}

// A far tree's foot as it is seen: on its chart it stands as high as its ground is over the sea; from the eye, the planet's round has it lower by so
// much, so far off.
fn fallen_(place: vec4f) -> vec4f {
  let by: vec2f = place.xz - fr.u_eyeAt.xz;
  return vec4f(place.x, place.y - dot(by, by) / world_.twiceR_, place.z, place.w);
}

// A far tree's foot moved as its bent crown is, its picture leaning as a whole (it can be moved, not bent): `b` its bend (draw::trees `BEND`).
fn bentFoot_(place: vec4f, b: vec4f) -> vec4f {
  return vec4f(place.x + 0.45 * b.x * b.w, place.y, place.z + 0.45 * b.y * b.w, place.w);
}
