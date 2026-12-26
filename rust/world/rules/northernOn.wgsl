//! uses: bound, made/blocks

// The way the northern lights are from there on the whole, `northernOn_` asked before: over it under their ring, low towards their pole or away from it beside it
// (world/src/sky/northern.rs `side`, the same).
var<private> northernOff_: f32 = 0.0;
fn northernTo_(d: vec3f) -> vec3f {
  let pole_: vec3f = fr.u_aurora_pole * select(1.0, -1.0, dot(d, fr.u_aurora_pole) < 0.0);
  let to_: vec3f = pole_ - d * dot(pole_, d);
  return normalize(d * 150.0 + to_ * (northernOff_ / max(length(to_), 1e-4)));
}
// What they cast on level ground at the way `d` of the planet, before the eye's opening: under their ring, less by its day's side (`share`, the same).
fn northernOn_(d: vec3f) -> vec3f {
  if (fr.u_auroraLand.y <= 0.0) { return vec3f(0.0); }
  let z_: f32 = dot(d, fr.u_aurora_pole);
  let flat_: vec3f = d - fr.u_aurora_pole * z_;
  let nightward_: f32 = 0.5 + 0.5 * dot(flat_, fr.u_aurora_night) / max(length(flat_), 1e-6);
  let lat_: f32 = asin(min(1.0, abs(z_))) - (1.0 - nightward_) * fr.u_aurora_oval.z;
  let km_: f32 = 1.0 / fr.u_aurora_oval.w;
  let off_: f32 = (fr.u_aurora_oval.x - lat_) * fr.u_aurora_oval.w + 180.0;
  northernOff_ = sign(off_) * max(abs(off_) - 0.7 * (405.0 + 187.5 * fr.u_aurora_state.x), 0.0);
  let wide_: f32 = (225.0 + 187.5 * fr.u_aurora_state.x) * km_;
  let edge_: f32 = 400.0 * km_;
  let from_: f32 = fr.u_aurora_oval.x - wide_;
  let to_: f32 = fr.u_aurora_oval.x + 360.0 * km_ + wide_;
  let in_: f32 = smoothstep(from_ - edge_, from_ + edge_, lat_) * (1.0 - smoothstep(to_ - edge_, to_ + edge_, lat_));
  return fr.u_auroraLand.xyz * (in_ * (0.25 + 0.75 * nightward_));
}
