//! uses: bound, made/blocks, made/inputs, made/pass_colour, made/pieces, textures/told

// The viewer's piece of ground written as the game's `pack` writes its land (made/pass_pack), for the game's own near pass, uncut, to draw: what the viewer is
// held against (ascended/tests/textures.rs). Never drawn by the viewer.
struct Written {
  @location(0) a: vec4u,
  @location(1) b: vec4u,
  @location(2) c: vec4u,
  @location(3) d: vec4u,
}
@fragment
fn pixels(@builtin(position) at: vec4f) -> Written {
  fromTold(at.xy);
  var w: Written;
  w.a = vec4u(bitcast<vec3u>(v_q), bitcast<u32>(g_L));
  w.b = vec4u(bitcast<u32>(v_at.y), waterPacked(pieceWater_.x, pieceWater_.y, pieceWater_.z, pieceWater_.w), bitcast<vec2u>(v_climate));
  w.c = vec4u(pack2x16float(v_k.xy), pack2x16float(vec2f(v_k.z, 0.0)), 0u, octOf(v_out));
  w.d = vec4u(octOf(v_out), pack2x16float(vec2f(0.0, 0.0)), pack2x16float(vec2f(v_north.z, v_shape.z)), pack2x16float(vec2f(v_shape.x - v_shape.y, v_depth)));
  // (Off the piece: none, as the sky's pixels are.)
  if (metOff_ < 0.0 || max(abs(metAt_.x), abs(metAt_.y)) > pieceTold_.place.x) { w.a = vec4u(0u); }
  return w;
}
