// The galaxy's glow made smaller, each pixel the mean of the four under it (WebGL's generateMipmap, for the picture glGalaxy.ts draws once).
@group(0) @binding(0) var picture: texture_2d<f32>;
@group(0) @binding(1) var read: sampler;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) unit: vec2f,
}
@vertex
fn corners(@location(0) a_unit: vec2f) -> Between {
  return Between(vec4f(a_unit * 2.0 - 1.0, 0.5, 1.0), vec2f(a_unit.x, 1.0 - a_unit.y));
}
@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  return textureSample(picture, read, b.unit);
}
