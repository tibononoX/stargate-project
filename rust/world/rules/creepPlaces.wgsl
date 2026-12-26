// Where what creeps over a world's ground lies (docs/rust-plan/22-how-plants-look/08, its second step; its patches: forms::climbers::creep::patch): in the
// small cells of its woods, its jungles and its swamps, by a pattern of its own, one in each cell of a place that has it, so that they are a floor of
// it some metres to some tens of metres wide; as much of the ground as its world's number says (world/src/numbers/creeping.rs `laid`), none in
// today's game. It takes the place of what small would grow there; a stone lies on.
//! uses: made/blocks, made/inputs, made/look, stonePlaces, world

const CREEPER_: i32 = 63;
// How well a place has it, 0 to 1, as last asked.
var<private> creeps_: f32 = 0.0;
// The same where it is but in gaps, a jungle's: some sixth of its ground at the most, its floor else open, dark and brown.
var<private> creepsGap_: f32 = 0.0;
// Whether its world's plants keep to the winters they bear (docs/rust-plan/22-how-plants-look/09-the-right-plants.md): all but today's game's.
fn wintry_() -> bool {
  return world_.creepers_.w > 0.0;
}
// The place's coldest season, °C; in today's game none is cold.
var<private> winterHere_: f32 = 0.0;
// How far that is too cold for its world's climber, 0 to 1: `creepers_.z`, the coldest season it has all its leaves in (world/src/numbers/creeping.rs `least`; 0:
// none asked). So much less of it on the ground.
fn climbCold_() -> f32 {
  return select(1.0 - smoothstep(world_.creepers_.z - 2.0, world_.creepers_.z, winterHere_), 0.0, world_.creepers_.z == 0.0);
}
// The same for what climbs a kind of tree, by the coldest season its own evergreen climbers bear: told in twos over how much of the kind stands in the roof
// (world/src/numbers/mod.rs `tree_rows`, forms::climbers `Climber::bears`): 0 any, 1 an ivy's or a twiner's, 2 a liana's, 3 a big leaf's.
fn treeCold_(kind: i32) -> f32 {
  let which: f32 = floor(0.5 * world_.treeOwn_[kind].w);
  let least: f32 = select(select(-0.1, 3.0, which > 1.5), 7.0, which > 2.5);
  return select(0.0, 1.0 - smoothstep(least - 2.0, least, winterHere_), which > 0.5);
}
// From which season on snow lies where a tree stands, of fifteen: its year's mean and half its swing against the -1 °C it lies under (made/flora `snowOn`). 0
// never, 15 all year; between, a part of a step more by the tree's own turn, `draw` as world/src/woods.rs `Standing::of` turns it by, which the card takes
// off again (draw/shaders/snowed.wgsl `snowOnTree_`). None told in today's game.
fn snowTold_(mean: f32, half_: f32, draw: u32) -> u32 {
  let from_: f32 = (-1.0 - mean) / max(half_, 0.05);
  let share: f32 = f32(draw & 1023u) / 1024.0;
  let step_: f32 = clamp(floor((clamp(from_, -1.1, 1.1) + 1.1) / 0.15714286 + share), 0.0, 13.0);
  return select(select(select(1u + u32(step_), 0u, from_ < -1.06), 15u, from_ > 1.06), 0u, !wintry_());
}
fn creepAt_(q: vec3f) -> bool {
  creeps_ = 0.0;
  creepsGap_ = 0.0;
  if (fr.u_what == 2 && world_.creepers_.x > 0.0) {
    let from_: f32 = mix(0.72, 0.47, world_.creepers_.x);
    let by_: f32 = 0.6 * lookAt_(13, LOOK13_, q, 6151) + 0.4 * lookAt_(7, LOOK7_, q, 6152);
    creeps_ = smoothstep(from_, from_ + 0.09, by_);
    creepsGap_ = smoothstep(from_ + 0.1, from_ + 0.19, by_);
  }
  return creeps_ > 0.0;
}
// How well it grows in each cover: in a jungle any but an ivy (`creepers_.y`: 2 more for one).
fn creepIn_(cover: i32) -> f32 {
  return select(select(0.0, 0.7, cover == 20), 1.0, cover == 4 || (cover == 8 && world_.creepers_.y < 1.5) || cover == 23 || cover == 25);
}
// What lies in a cell, it among them: `own` a number of the cell's own.
fn creepsHere_(kind: i32, cover: i32, own: f32) -> i32 {
  return select(kind, CREEPER_, creeps_ > 0.0 && !isStone_(kind) && own < select(creeps_, creepsGap_, cover == 8) * creepIn_(cover));
}
// How many of them stay: none on bare rock, where too little rain falls, where the winter is too cold for it, or on what is steep.
fn creepKept_(grows: f32, steep: f32, rock: f32) -> f32 {
  return (1.0 - rock) * (1.0 - climbCold_()) * smoothstep(0.15, 0.5, grows) * (1.0 - smoothstep(0.7, 1.1, steep));
}
