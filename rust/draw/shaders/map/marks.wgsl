// Today's systems known on the galaxy (glGalaxy.ts VS_MARK, FS_MARK), each a quad of the point's size: a small crisp sun, pale in its middle, its
// light round it; a ring when its gate can't be reached.
struct MapMarks {
  u_lens: vec4f,
  u_dpr: f32,
}
@group(0) @binding(0) var<uniform> mp: MapMarks;
struct Between {
  @builtin(position) at: vec4f,
  @location(0) v_color: vec4f,
  @location(1) v_mark: vec4f,
  @location(2) coord: vec2f,
}

@vertex
fn corners(@builtin(vertex_index) k: u32, @location(0) a_at: vec4f, @location(1) a_color: vec4f, @location(2) a_hollow: f32) -> Between {
  let corner = vec2f(f32(k & 1u), f32(k >> 1u));
  let size = 2.0 * max(a_at.w, a_at.z + 1.0);
  let half = (corner * 2.0 - 1.0) * vec2f(1.0, -1.0) * size / mp.u_lens.zw;
  let at = vec4f(a_at.xy / mp.u_lens.zw * vec2f(2.0, -2.0) + vec2f(-1.0, 1.0) + half, 0.5, 1.0);
  return Between(at, a_color, vec4f(a_at.zw, a_hollow, size), corner);
}

@fragment
fn pixels(b: Between) -> @location(0) vec4f {
  let d = length(b.coord - 0.5) * b.v_mark.w;
  var disc = clamp((b.v_mark.x - d) * mp.u_dpr + 0.5, 0.0, 1.0);
  if (b.v_mark.z > 0.5) {
    disc = clamp((0.55 - abs(d - b.v_mark.x + 0.55)) * mp.u_dpr + 0.5, 0.0, 1.0);
  }
  let far = clamp(1.0 - d / b.v_mark.y, 0.0, 1.0);
  let c = mix(b.v_color.rgb, vec3f(1.0), select(0.8 * (1.0 - smoothstep(0.2, 0.95, d / b.v_mark.x)), 0.0, b.v_mark.z > 0.5));
  return vec4f(c * disc + b.v_color.rgb * (0.5 * far * far * far * (1.0 - disc) * (1.0 - b.v_mark.z)), disc) * b.v_color.a;
}
