//! uses: bound, made/inputs

// A frozen lake's ice as a whole, for whoever paints one: its mean, all that the land's programs with no lake of their own have of it (draw/shaders/no_lake.wgsl).
// How much of it is under snow, by its summer, °C: three tenths of one that thaws, most of one that never does.
fn lakeSnowed_(summer: f32) -> f32 { return mix(0.85, 0.30, smoothstep(-4.0, 2.0, summer)); }
// `under`: what its water shows there; `snow`: how much of it is under snow.
fn lakeIceOf_(under: vec3f, snow: f32) -> vec3f {
  // (`under` as dark as `underPlates_` has it on the whole.)
  return mix(mix(mix(under * vec3f(0.67, 0.78, 0.81), vec3f(0.42, 0.70, 0.82), 0.08), vec3f(0.80, 0.90, 0.94), 0.09), fr.u_snow * 0.97, snow);
}
