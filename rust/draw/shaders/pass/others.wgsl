// Another world's land beside this one's (desk/src/beside.rs): its own scene drew it from the same eye, into its colour and its depth; laid in here
// where it is nearer than all this one has drawn, before the sky, which is drawn only where nothing is. Its depth is told as this one's is (piece.wgsl
// `placed`): so near over how far, the eye the same.
@group(3) @binding(105) var u_other: texture_2d<f32>;
@group(3) @binding(106) var u_otherDeep: texture_depth_2d;

struct Beside {
  @location(0) o: vec4f,
  @builtin(frag_depth) deep: f32,
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> Beside {
  let p = vec2i(at.xy);
  let deep = textureLoad(u_otherDeep, p, 0);
  // (Where it drew nothing but its sky, this one's own sky.)
  if (deep <= 0.0) { discard; }
  return Beside(textureLoad(u_other, p, 0), deep);
}
