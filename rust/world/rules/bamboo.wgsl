//! uses: made/look

// Where a monsoon forest's bamboo stands, or a cloud forest's (the plant maker's slice 3, docs/plant-maker-plan/03-bamboo.md): in tracts, as it grows, over half the forest,
// not sown evenly through it (docs/biomes-plan/08: some 40 clumps a hectare over half of it). How many of its trees are bamboo at a place: two in five
// in a tract, none out of one, its edge some metres wide; one in five over all, as before, so that every other tree has the share it had. Tracts some
// 200 m across, ragged at some 60.
fn bambooIn(q: vec3f) -> f32 {
  let tract: f32 = 0.68 * lookAt_(16, LOOK16_, q, 6051) + 0.32 * lookAt_(13, LOOK13_, q, 6052);
  return 0.4 * smoothstep(0.47, 0.53, tract);
}
