// A world's fields of flowers (docs/plant-maker-plan/27-many-more-flowers.md; the owner, 2026-12-27: "I want some places to have flower fields"): stretches of
// its open ground some 100 to 500 m across where its flowers stand so close that they meet, one kind of them giving way to the next in broad bands. How
// much of its ground they take is its block's `fields_` (world/src/numbers/fields.rs), none in today's game. Read by what lays the plants (herbPlaces.wgsl), by the
// grass, low among them, and by the ground's colour from afar (fieldsSeen.wgsl): the same place in all of them.
//! uses: made/blocks, made/look, world

// Which of the four sorts of open ground a cover is, their flowers their own: meadows; steppes and savannas; tundra and moors of tussocks; deserts. Under 0: none.
fn fieldGround_(cover: i32) -> i32 {
  return select(select(select(select(-1, 3, cover == 9 || cover == 18), 2, cover == 2 || cover == 19), 1, cover == 6 || cover == 7), 0, cover == 5);
}
// How far a place is in one, 0 to 1 (q the planet's point there as a step from the eye's): its flowers thin out over tens of metres, with no edge to see (a soft noise cut at one
// value reads as camouflage from the air). Rarer in a desert.
fn fieldAt_(q: vec3f, ground: i32) -> f32 {
  let from_: f32 = world_.fields_.x + select(0.0, world_.fields_.y, ground == 3);
  if (world_.fields_.x <= 0.0 || ground < 0) {
    return 0.0;
  }
  // (Most places are told by the broadest alone.)
  let broad: f32 = 0.62 * lookAt_(15, LOOK15_, q, 6130);
  if (broad + 0.38 <= from_) {
    return 0.0;
  }
  return smoothstep(from_, from_ + 0.11, broad + 0.26 * lookAt_(13, LOOK13_, q, 6131) + 0.12 * lookAt_(7, LOOK7_, q, 6132));
}
// Its bands there: from one whole number to the next, one of the four parts of a cover's flowers; near one the two are mixed.
fn fieldBand_(q: vec3f) -> f32 {
  return 8.0 * (0.8 * lookAt_(15, LOOK15_, q, 6133) + 0.2 * lookAt_(13, LOOK13_, q, 6134));
}
