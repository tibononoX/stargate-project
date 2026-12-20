//! uses: groups

const QUAD_: array<vec2f, 6> = array<vec2f, 6>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, -1.0), vec2f(1.0, 1.0), vec2f(-1.0, 1.0));

// `place`: where its middle is in the picture and its radius, both over the picture's reach, and its depth (0 to 1, the nearest least); `frame`: its
// picture seen the group's way, its layer of the small pictures, its kind and one. (A picture's first rows are its foot: as the trees' own.)
@vertex
fn corners(@location(0) place: vec4f, @location(1) frame: vec4f, @builtin(vertex_index) k: u32) -> Gathered {
  let c: vec2f = QUAD_[k];
  let p: vec2f = place.xy + c * place.z;
  return Gathered(vec4f(p.x, -p.y, place.w, 1.0), c, frame);
}
