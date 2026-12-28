//! uses: bound, piece, dots

@group(3) @binding(145) var u_dotted: texture_2d_array<u32>;
const SQUARE_: array<vec2f, 4> = array<vec2f, 4>(vec2f(-1.0, -1.0), vec2f(1.0, -1.0), vec2f(-1.0, 1.0), vec2f(1.0, 1.0));

// A tree standing far, seen as a dot: its square as wide as today's point, so many pixels; what it is told, worked out once (`pass/dotted_corners.wgsl`).
@vertex
fn corners(@builtin(vertex_index) corner: u32, @builtin(instance_index) which: u32) -> Dotted {
  let p: vec2u = vec2u(which % DOTTED_.x, which / DOTTED_.x);
  let told: vec4f = bitcast<vec4f>(textureLoad(u_dotted, p, 0, 0));
  if (told.w == 0.0) {
    return Dotted(vec4f(2.0, 2.0, 2.0, 1.0), vec4u(0u), vec4u(0u), 0.0, 0.0, vec2u(0u), vec2f(0.0));
  }
  let its: vec4u = textureLoad(u_dotted, p, 1, 0);
  let rest: vec4u = textureLoad(u_dotted, p, 3, 0);
  let c: vec2f = SQUARE_[corner];
  let at: vec4f = vec4f(told.xy + c * abs(told.w) / dts.u_window * told.z, 0.0, told.z);
  // (Where a pixel is on it: as today's point has it, from its left, from its top; turned over as its picture is.)
  var on: vec2f = c;
  if (told.w < 0.0) {
    let up: vec2f = unpack2x16snorm(its.y);
    let side: vec2f = vec2f(up.y, -up.x);
    on = c - 2.0 * dot(c, side) * side;
  }
  return Dotted(placed(at), its, textureLoad(u_dotted, p, 2, 0), bitcast<f32>(rest.x), bitcast<f32>(rest.y), rest.zw, vec2f(0.5 + 0.5 * on.x, 0.5 - 0.5 * on.y));
}
