//! uses: sped

// A grain's pixel: bright at its head, thin to nothing at its tail. Its light added to what is behind.
@fragment
fn pixels(in: SpedSeen) -> @location(0) vec4f {
  let along = clamp(in.local.y / max(in.long, 1e-3), 0.0, 1.0);
  let head = clamp((in.long - in.local.y) * 0.5 + 0.5, 0.0, 1.0);
  return sped.light * in.strong * (1.0 - in.local.x * in.local.x) * along * along * smoothstep(0.0, 0.12, 1.0 - along) * head * in.left;
}
