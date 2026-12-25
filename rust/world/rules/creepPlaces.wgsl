// Where what creeps over a world's ground lies (docs/rust-plan/22-how-plants-look/08, its second step; its patches: forms::climbers::creep::patch): in the
// small cells of its woods, its jungles and its swamps, by a pattern of its own, one in each cell of a place that has it, so that they are a floor of
// it some metres to some tens of metres wide; as much of the ground as its world's number says (world/src/numbers/creeping.rs `laid`), none in
// today's game. It takes the place of what small would grow there; a stone lies on.
//! uses: made/blocks, made/inputs, made/look, stonePlaces, world

const CREEPER_: i32 = 63;
// How well a place has it, 0 to 1, as last asked.
var<private> creeps_: f32 = 0.0;
fn creepAt_(q: vec3f) -> bool {
  creeps_ = 0.0;
  if (fr.u_what == 2 && world_.creepers_.x > 0.0) {
    let from_: f32 = mix(0.72, 0.47, world_.creepers_.x);
    creeps_ = smoothstep(from_, from_ + 0.09, 0.6 * lookAt_(13, LOOK13_, q, 6151) + 0.4 * lookAt_(7, LOOK7_, q, 6152));
  }
  return creeps_ > 0.0;
}
// How well it grows in each cover.
fn creepIn_(cover: i32) -> f32 {
  return select(select(0.0, 0.7, cover == 20), 1.0, cover == 4 || cover == 8 || cover == 23 || cover == 25);
}
// What lies in a cell, it among them: `own` a number of the cell's own.
fn creepsHere_(kind: i32, cover: i32, own: f32) -> i32 {
  return select(kind, CREEPER_, creeps_ > 0.0 && !isStone_(kind) && own < creeps_ * creepIn_(cover));
}
// How many of them stay: none on bare rock, where too little rain falls or on what is steep.
fn creepKept_(grows: f32, steep: f32, rock: f32) -> f32 {
  return (1.0 - rock) * smoothstep(0.15, 0.5, grows) * (1.0 - smoothstep(0.7, 1.1, steep));
}
