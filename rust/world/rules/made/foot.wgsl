// Made from the game's shaders by tools/today/modules.mjs.
//! uses: relief

fn footed(relief: f32, about: f32) -> f32 {
  return select(about - (about - relief) * foot_, relief, relief >= about);
}
