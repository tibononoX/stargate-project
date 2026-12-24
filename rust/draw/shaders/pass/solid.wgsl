//! uses: solids

// A pixel of a solid by its corners: its surface as light, or its edge, laid over it.
@fragment
fn pixels(in: SolidSeen) -> @location(0) vec4f {
  let s = &solidOf[in.which];
  let strong = (*s).how.x;
  var c = vec4f(in.colour.rgb * 1.2 + 0.06, 0.75) * in.light.w;
  if (in.light.w <= 0.0) {
    c = vec4f(solidLit_(in.colour.rgb, in.out, normalize(in.way), in.light.x, in.light.y), in.light.z);
  }
  return solidForming_(c * strong * in.colour.a, in.along, (*s).eye.w);
}
