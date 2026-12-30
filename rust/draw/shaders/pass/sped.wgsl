//! uses: sped

// A line's pixel: soft at its edges, thin to nothing at both its ends. Its light laid over what is behind.
@fragment
fn pixels(in: SpedSeen) -> @location(0) vec4f {
  let along = clamp(in.local.y / max(in.long, 1e-3), 0.0, 1.0);
  return sped.light * in.strong * (1.0 - in.local.x * in.local.x) * smoothstep(0.0, 0.14, along) * smoothstep(0.0, 0.14, 1.0 - along) * in.left;
}
