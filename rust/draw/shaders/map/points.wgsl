// Today's far stars of the star map (glMap.ts VS_POINTS, FS_POINTS), each a quad of the point's size: WGSL has no points of a size. The same
// place, size and edge, by hand.
struct MapPoints {
  u_right: vec3f,
  u_up: vec3f,
  u_back: vec3f,
  u_lens: vec4f,
  u_dpr: f32,
  u_show: f32,
}
@group(0) @binding(0) var<uniform> mp: MapPoints;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_color: vec4f,
  @location(1) v_size: f32,
  // (gl_PointCoord.)
  @location(2) coord: vec2f,
}

@vertex
fn corners(@builtin(vertex_index) k: u32, @location(0) a_star: vec4f, @location(1) a_color: vec4f) -> Between {
  let corner = vec2f(f32(k & 1u), f32(k >> 1u));
  let z = -dot(a_star.xyz, mp.u_back);
  let f = 0.5 * mp.u_lens.w / 0.30934;
  let px = mp.u_lens.xy + vec2f(dot(a_star.xyz, mp.u_right), -dot(a_star.xyz, mp.u_up)) * f / max(z, 1e-3);
  let size = a_star.w * mp.u_dpr + 1.0;
  // (As many of the window's pixels across as the point is: off the screen behind the eye.)
  let half = (corner * 2.0 - 1.0) * vec2f(1.0, -1.0) * size / (mp.u_lens.zw * mp.u_dpr);
  let at = select(vec4f(2.0, 2.0, 2.0, 1.0), vec4f(px / mp.u_lens.zw * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) + half, 0.999995, 1.0), z > 0.05);
  return Between(at, vec4f(a_color.rgb, a_color.a * mp.u_show), size, corner);
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  let d = length(b.coord - 0.5) * b.v_size;
  let a = clamp(0.5 * b.v_size - d, 0.0, 1.0) * b.v_color.a;
  return vec4f(b.v_color.rgb * a, a);
}
