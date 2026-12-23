// Today's galaxy stars (glGalaxy.ts VS_STARS, FS_STARS), each a quad of the point's size: WGSL has no points of a size. Each where it is (u_cell 0),
// or a box of them kept round what the camera looks at (u_cell its size, light years; u_from where in the box that is), fading out well within it.
struct MapStars {
  u_eye: vec3f,
  u_right: vec3f,
  u_up: vec3f,
  u_back: vec3f,
  u_lens: vec4f,
  u_f: f32,
  u_dpr: f32,
  u_show: f32,
  u_cell: f32,
  u_from: vec4f,
}
@group(0) @binding(0) var<uniform> mp: MapStars;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_color: vec4f,
  @location(1) v_size: f32,
  @location(2) coord: vec2f,
}

@vertex
fn corners(@builtin(vertex_index) k: u32, @location(0) a_star: vec4f, @location(1) a_color: vec4f) -> Between {
  let corner = vec2f(f32(k & 1u), f32(k >> 1u));
  var at = a_star.xyz;
  var show = mp.u_show;
  if (mp.u_cell > 0.0) {
    at = (fract(a_star.xyz - mp.u_from.xyz) - 0.5) * mp.u_cell;
    show *= (1.0 - smoothstep(0.3, 0.5, length(at) / mp.u_cell)) * exp(-abs(at.z + mp.u_from.w) / 1100.0);
  }
  let q = at - mp.u_eye;
  let z = -dot(q, mp.u_back);
  let px = mp.u_lens.xy + vec2f(dot(q, mp.u_right), -dot(q, mp.u_up)) * mp.u_f / max(z, 1e-4);
  let colour = vec4f(a_color.rgb, a_color.a * show);
  let size = a_star.w * mp.u_dpr + 1.0;
  let half = (corner * 2.0 - 1.0) * vec2f(1.0, -1.0) * size / (mp.u_lens.zw * mp.u_dpr);
  let on = vec4f(px / mp.u_lens.zw * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) + half, 0.5, 1.0);
  return Between(select(vec4f(2.0, 2.0, 2.0, 1.0), on, z > 0.0 && colour.a > 0.004), colour, size, corner);
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  let d = length(b.coord - 0.5) * b.v_size;
  return vec4f(b.v_color.rgb * (b.v_color.a * clamp(0.5 * b.v_size - d, 0.0, 1.0)), 0.0);
}
