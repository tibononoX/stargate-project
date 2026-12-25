//! uses: bound, made/blocks

// What the northern lights cast on level ground at the way `d` of the planet, before the eye's opening: under their ring, less by its day's side
// (world/src/sky/northern.rs `share`, the same).
fn northernOn_(d: vec3f) -> vec3f {
  if (fr.u_auroraLand.y <= 0.0) { return vec3f(0.0); }
  let z_: f32 = dot(d, fr.u_aurora_pole);
  let flat_: vec3f = d - fr.u_aurora_pole * z_;
  let nightward_: f32 = 0.5 + 0.5 * dot(flat_, fr.u_aurora_night) / max(length(flat_), 1e-6);
  let lat_: f32 = asin(min(1.0, abs(z_))) - (1.0 - nightward_) * fr.u_aurora_oval.z;
  let km_: f32 = 1.0 / fr.u_aurora_oval.w;
  let wide_: f32 = (225.0 + 187.5 * fr.u_aurora_state.x) * km_;
  let edge_: f32 = 250.0 * km_;
  let from_: f32 = fr.u_aurora_oval.x - wide_;
  let to_: f32 = fr.u_aurora_oval.x + 360.0 * km_ + wide_;
  let in_: f32 = smoothstep(from_ - edge_, from_ + edge_, lat_) * (1.0 - smoothstep(to_ - edge_, to_ + edge_, lat_));
  return fr.u_auroraLand.xyz * (in_ * (0.25 + 0.75 * nightward_));
}
