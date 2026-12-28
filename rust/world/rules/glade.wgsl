//! uses: made/blocks

// The glade a gate may have before it in a wood (docs/rust-plan/29-where-gates-stand.md, GP4; world/src/glade.rs, the same shape: no tree stands in it): how much of the wood is
// left at a place g of the gate's chart, m from it, 0 in it. `fr.u_glade`: how long it is, m; 0: none.
const GLADE_MIDDLE_: f32 = 0.46;
const GLADE_REACH_: f32 = 0.54;
const GLADE_WIDE_: f32 = 0.34;
const GLADE_STRAYS_: f32 = 0.2;
fn outOfGlade_(g: vec2f) -> f32 {
  let l: f32 = fr.u_glade;
  if (l <= 0.0 || abs(g.x) > l || abs(g.y) > 1.5 * l) {
    return 1.0;
  }
  let at: vec2f = vec2f(g.x / (GLADE_WIDE_ * l), (g.y - GLADE_MIDDLE_ * l) / (GLADE_REACH_ * l));
  let strays: f32 = sin(0.047 * g.x + 0.031 * g.y + l) + 0.6 * sin(0.089 * g.y - 0.071 * g.x + 2.0 * l);
  return smoothstep(0.75, 1.15, dot(at, at) + GLADE_STRAYS_ * strays);
}
