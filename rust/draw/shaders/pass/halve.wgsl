//! uses: bound, made/blocks

// A layer's half size: each point the mean of the four over it (one size of `u_ground` bound).
@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let p: vec2i = 2 * vec2i(at.xy);
  let layer: i32 = 2 * fr.u_paint_material + fr.u_paint_variant;
  return 0.25 * (textureLoad(u_ground, p, layer, 0) + textureLoad(u_ground, p + vec2i(1, 0), layer, 0) + textureLoad(u_ground, p + vec2i(0, 1), layer, 0) + textureLoad(u_ground, p + vec2i(1, 1), layer, 0));
}
