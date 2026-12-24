//! uses: sped

// A grain's four corners on the window: along it from its tail to its head and a pixel past them, across it by its half width at each end, never under a
// pixel. Cut where it comes nearer than 10 cm.
@vertex
fn corners(@builtin(vertex_index) v: u32, @builtin(instance_index) i: u32) -> SpedSeen {
  let m0 = spedMarks[2u * i];
  let m1 = spedMarks[2u * i + 1u];
  let near = 0.1;
  var a = m0.xyz;
  var b = m1.xyz;
  if (a.z < near && b.z < near) {
    return SpedSeen(vec4f(0.0, 0.0, -1.0, 1.0), vec2f(0.0), 0.0, 0.0, 0.0);
  }
  if (a.z < near) {
    a = mix(b, a, (b.z - near) / (b.z - a.z));
  } else if (b.z < near) {
    b = mix(a, b, (a.z - near) / (a.z - b.z));
  }
  let mid = 0.5 * sped.window;
  let pa = mid + vec2f(a.x, -a.y) / (a.z * sped.per_px);
  let pb = mid + vec2f(b.x, -b.y) / (b.z * sped.per_px);
  // (Half its width at each end, px; one narrower than a pixel is drawn a pixel wide and as much fainter.)
  let wide = m0.w / (vec2f(a.z, b.z) * sped.per_px);
  let half = max(wide, vec2f(1.0));
  let d = pb - pa;
  let far = length(d);
  let t = select(vec2f(1.0, 0.0), d / max(far, 1e-3), far > 1e-3);
  let n = vec2f(-t.y, t.x);
  let s = vec2f(f32(v & 1u), f32(v >> 1u));
  let end = s.y > 0.5;
  let px = select(pa - t, pb + t, end) + n * (s.x * 2.0 - 1.0) * select(half.x, half.y, end);
  let stands = select(a.z, b.z, end);
  // (The pictures' first row is their lowest: `placed` in piece.wgsl. Their depth: 0.05 m over how far.)
  let ndc = px / sped.window * 2.0 - 1.0;
  return SpedSeen(vec4f(ndc * stands, 0.05, stands), vec2f(s.x * 2.0 - 1.0, select(-1.0, far + 1.0, end)), far, m1.w, min(select(wide.x, wide.y, end), 1.0));
}
