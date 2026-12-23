//! uses: bound, groups

@fragment
fn pixels(in: Gathered) -> GatheredPixel {
  if (max(abs(in.v_f.x), abs(in.v_f.y)) > 0.995) {
    discard;
  }
  let at: vec2f = (in.v_frame.xy + 0.5 + 0.5 * in.v_f) / 12.0;
  let layer: i32 = i32(round(in.v_frame.z));
  let c: vec4f = textureSampleLevel(u_smallColours, held, at, layer, 0.0);
  if (c.a < 0.5) {
    discard;
  }
  let s: vec4f = textureSampleLevel(u_smallSurfaces, held, at, layer, 0.0) / c.a;
  return GatheredPixel(vec4f(c.rgb / c.a, 1.0), vec4f(s.xy, in.v_frame.w / 255.0, s.w));
}
