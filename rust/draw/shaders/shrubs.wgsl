// A world's own bushes' leaves (the plant maker's slice 6, docs/plant-maker-plan/09-bushes.md) in the plants' pixels, near, in their pictures and in the
// sun's maps: a spray cut by its kind's own leaf as a tree's is (made/flora `sprayOf`, its numbers `tr.u_leafA` to C), which the plants' had none of.
//! uses: made/blocks, made/flora

fn offSpray_(uv: vec2f) -> bool {
  var q: vec2f;
  return sprayOf(uv, &q) < 0;
}
// (In a sun's map, whose pixels are no measure of a card's.)
fn offSprayShade_(uv: vec2f) -> bool {
  var q: vec2f;
  return sprayOf_shady(uv, &q) < 0;
}
// How light a point of it is, against its spray's colour, as a tree's (made/flora `paintedFlora`): each leaf a little lighter or darker, paler along its
// midrib and towards its tip; needles' ends paler, their heart dark. Under 0: its twig.
fn sprayTone_(uv: vec2f) -> f32 {
  var q: vec2f;
  let i: i32 = sprayOf(uv, &q);
  if (i == 20) {
    return -0.55;
  }
  let own: f32 = h_trees(vec2f(f32(i), 1.7));
  if (tr.u_leafC.w > 0.5) {
    return 0.74 + 0.16 * own + 0.34 * smoothstep(0.55, 1.0, q.x) + 0.14 * q.y;
  }
  return 0.84 + 0.24 * own + 0.1 * q.x + select(smoothstep(0.03, 0.0, q.y) * 0.14, 0.0, tr.u_leafC.x > 0.5);
}
