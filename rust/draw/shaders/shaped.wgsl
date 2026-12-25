//! uses: made/flora

// A tree's own shape, so that no two neighbours of one species and one age are one tree twice (docs/seeded-trees-plan/11-no-two-neighbours-alike.md): told in
// its turn, its look by so many whole turns more, which turn it no further (world/src/woods.rs `Standing::told`, its `SHAPES` these same numbers: desk's `forest`
// holds the two alike). What is told no more than one turn stands as its model was made: other plants, the dead, a tree stood by hand.

// How much broader and taller than its model one of each look stands.
const SHAPES_: array<vec2f, 16> = array<vec2f, 16>(vec2f(1.0, 1.0), vec2f(1.08, 0.94), vec2f(0.93, 1.06), vec2f(1.04, 1.08), vec2f(0.96, 0.92), vec2f(1.1, 1.0), vec2f(0.9, 1.0), vec2f(1.0, 1.1), vec2f(1.06, 1.04), vec2f(0.94, 0.97), vec2f(1.02, 0.9), vec2f(0.97, 1.12), vec2f(1.12, 0.96), vec2f(0.92, 1.09), vec2f(1.0, 0.95), vec2f(1.05, 1.02));

// How far it has given way to its pictures, seen from so far in its own sizes, m (`seenBig`): 0 to 1. Its last level goes on till there, `models` (by the
// Graphics setting: `Afar`'s `u_models`; desk/src/forest.rs `level_at`, `FADE_OVER`: held alike by its test).
const PICTURED_OVER_: f32 = 16.0;
fn pictured_(seen: f32, models: f32) -> f32 { return clamp((seen - models) / PICTURED_OVER_ + 0.5, 0.0, 1.0); }

// What a place in its model's frame is times, before it is turned: across it, up it; under 0 along its x, its mirror image: every other look.
fn shape_(turn: f32) -> vec3f {
  let look: i32 = clamp(i32(turn / 6.2831853), 0, 15);
  let by: vec2f = SHAPES_[look];
  return vec3f(select(by.x, -by.x, ((look ^ (look >> 2u)) & 1) == 1), by.y, by.x);
}
// A place of its model's frame as it stands in the world; a way out of its model as it is there; a way of the world's as its model has it.
fn stood_(p: vec3f, turn: f32) -> vec3f { return spin(p * shape_(turn), turn); }
fn outward_(n: vec3f, turn: f32) -> vec3f { return spin(n / shape_(turn), turn); }
fn inward_(way: vec3f, turn: f32) -> vec3f { return spin(way, -turn) * sign(shape_(turn)); }
