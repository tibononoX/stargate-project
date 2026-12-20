// Two pictures made smaller together, each point the mean of those over it: a tree's pictures drawn fine and brought to their size, then to their half sizes.
@group(3) @binding(22) var u_finer: texture_2d<f32>;
@group(3) @binding(23) var u_finerToo: texture_2d<f32>;
struct Means {
  @location(0) one: vec4f,
  @location(1) other: vec4f,
}
fn means_(at: vec4f, by: i32) -> Means {
  let p: vec2i = by * vec2i(at.xy);
  var sum: array<vec4f, 2>;
  for (var y: i32 = 0; y < by; y++) {
    for (var x: i32 = 0; x < by; x++) {
      sum[0] += textureLoad(u_finer, p + vec2i(x, y), 0);
      sum[1] += textureLoad(u_finerToo, p + vec2i(x, y), 0);
    }
  }
  return Means(sum[0] / f32(by * by), sum[1] / f32(by * by));
}
