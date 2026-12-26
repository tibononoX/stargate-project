//! uses: bound, made/flora

// The season's snow on what grows (the owner, 2026-12-26: "does vegetation ignore its environment's snow?"): on what faces the sky of a crown, a bough, a
// trunk's lean, in clumps, its underside left dark; by one rule near (made/pass_trees, made/pass_plant), in its pictures (made/pass_afar) and as a dot.

// How much of it lies on a tree now, 0 to 1. Told in its turn, by so many times sixty-four whole ones (world/src/woods.rs `Standing::told`): from which season
// on, of fifteen, a part of a step each by its own turn, so that a wood whitens tree by tree (world/rules/creepPlaces.wgsl `snowTold_`, its other side).
fn snowOnTree_(turn: f32, south: bool) -> f32 {
  let told: i32 = i32(max(turn, 0.0) / 402.12386) & 15;
  let share: f32 = clamp((fract(turn * 0.63661977) - 0.15) / 0.7, 0.0, 1.0);
  let from_: f32 = (f32(told) - 0.5 - share) * 0.15714286 - 1.1;
  let now: f32 = smoothstep(-0.04, 0.04, from_ - select(fr.u_season, -fr.u_season, south));
  return select(select(now, 0.0, told == 0), 1.0, told == 15);
}
// Its colour there: a little under the ground's, which lies deeper, or a wood in the shade shines over its floor.
fn snowOver_() -> vec3f { return 0.84 * fr.u_snow; }
// How much of a point is white: `up`, how far it faces the sky; `at`, where it is on what it grows on, m, which clumps; `px`, how wide a pixel is there, m.
fn snowLies_(snow: f32, up: f32, at: vec3f, px: f32) -> f32 {
  if (snow <= 0.0) {
    return 0.0;
  }
  let clump: f32 = mix(footAt(at, 2.6), 0.5, smoothstep(0.12, 0.5, px));
  return 0.86 * snow * smoothstep(0.34, 0.82, up + 1.2 * (clump - 0.5));
}
