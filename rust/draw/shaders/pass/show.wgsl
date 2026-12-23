@group(3) @binding(1) var u_view: texture_2d<f32>;
// Where the screen brightens what it is given, it is given what it brightens back to the view's own.
override BRIGHTENS: bool = false;

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let size = vec2i(textureDimensions(u_view));
  let c = textureLoad(u_view, vec2i(i32(at.x), size.y - 1 - i32(at.y)), 0).rgb;
  if (!BRIGHTENS) { return vec4f(c, 1.0); }
  return vec4f(select(c / 12.92, pow((c + 0.055) / 1.055, vec3f(2.4)), c > vec3f(0.04045)), 1.0);
}
