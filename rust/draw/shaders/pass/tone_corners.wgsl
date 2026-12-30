//! uses: bound, clearing, made/blocks

// One triangle over all of it, as `window` has it; with it, how much of each sun's light comes through what is laid over the sky before it.
struct Toned {
  @builtin(position) at: vec4f,
  @location(0) @interpolate(flat) clear: vec3f,
}
@vertex
fn corners(@builtin(vertex_index) i: u32) -> Toned {
  var clear = vec3f(1.0, 1.0, 1.0);
  clear.x = clearTo_(fr.u_glareWay, fr.u_seen.x);
  for (var k = 0; k < min(fr.u_sunCount, 2); k++) { clear[k + 1] = clearTo_(fr.u_suns[k].xyz, fr.u_suns[k].w); }
  return Toned(vec4f(f32((i << 1u) & 2u) * 2.0 - 1.0, f32(i & 2u) * 2.0 - 1.0, 0.0, 1.0), clear);
}
