//! uses: made/blocks

// A frozen lake's ice as a whole (rust-plan/20, part 15, I8): clear, its water dark under it, thin snow in drifts on it. One mean for the near land's lakes, whose
// plates are seen near (draw/shaders/ground/plates.wgsl), the small ones its pieces leave out, and the far land's.

// How much of it is under snow, by its summer, °C: three tenths of one that thaws, most of one that never does.
fn lakeSnowed_(summer: f32) -> f32 { return mix(0.85, 0.30, smoothstep(-4.0, 2.0, summer)); }
// `under`: what its water shows there; `snow`: how much of it is under snow.
fn lakeIceOf_(under: vec3f, snow: f32) -> vec3f {
  return mix(mix(mix(under, vec3f(0.42, 0.70, 0.82), 0.08), vec3f(0.80, 0.90, 0.94), 0.18), fr.u_snow * 0.97, snow);
}
