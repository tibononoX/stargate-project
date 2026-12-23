//! uses: lattice, littered, made/blocks, made/turf

// What a place's ground is made of, by what made it (rust-plan/13, N3): where one cover gives way to another, and where soil cannot hold.

// The covers' borders went by lattices of 3 km, 900 m and 190 m (cover.wgsl choiceAt): finer than that each was a smooth line, and from a hill the land
// lay in round patches with cut edges. They go on by the land's own bumps, of 47, 13 and 3 m (the relief's lattices, made/relief.wgsl fineOf, the same
// numbers), so that a border follows the ground it lies on: what is wetter and greener goes further along the hollows, what is drier over the rises, down to
// a stride. Each lost into its mean as a pixel grows too wide for it. In the choosing field's margins, its sign the field's (up: cooler, wetter).
var<private> ragged_: f32 = 0.0;

// What a pixel's near ground asks of one place several times over (its covers and their snow, its lines, its tone, the far land's covers under it): the choosing
// field (made/cover.wgsl choiceAt) and the roughness's three sizes (fromHigh.wgsl roughOf), nine noises, worked out once where its covers are (made/ground.wgsl
// coversHere) and kept while `told_`. Nothing else tells it: whoever asks of another place finds it false.
var<private> told_: bool = false;
var<private> toldChoice_: f32 = 0.0;
var<private> toldRough_: vec3f = vec3f(0.0);

fn raggedAt(q: vec3f, px: f32) -> f32 {
  ragged_ = 0.0;
  if (fr.u_globe.w < 1.5 || lost(px, 47.0) >= 1.0) {
    return 0.0;
  }
  let a: f32 = softFrom_(latticeIf_(1, R_ALL_[1], SIZE_ALL_[1], q, 2, px, 0), 47.0, px).x - 0.5;
  let b: f32 = softFrom_(latticeIf_(2, R_ALL_[2], SIZE_ALL_[2], q, 3, px, 0), 13.0, px).x - 0.5;
  let c: f32 = softFrom_(latticeIf_(3, R_ALL_[3], SIZE_ALL_[3], q, 4, px, 0), 3.0, px).x - 0.5;
  ragged_ = -(0.5 * a + 0.34 * b + 0.26 * c);
  return 0.7 * ragged_;
}

// How stony its ground is, 0 to 1: loose stones and grit where a slope is too steep for soil to stay and not yet bare rock, from some 20 degrees to the 36
// where rock stands (over: how far past rock's slope, steepOver, in the up of its slope), on a ridge (0 to 1) a little sooner, its edge as ragged as the
// covers' (raggedAt, read before). up: its slope's up; wide: what the slope's up changes across a pixel.
var<private> stony_: f32 = 0.0;

fn stonyBy(up: f32, over: f32, ridge: f32, wide: f32) {
  stony_ = 0.0;
  if (fr.u_globe.w < 1.5) {
    return;
  }
  let e: f32 = length(vec2f(0.035, wide));
  // (Rock stands on gentler slopes the higher it is; ground that lies flat keeps its soil whatever its height: none under some 8 degrees, all from 18.)
  let lies: f32 = smoothstep(0.95, 0.99, up);
  stony_ = 0.85 * (1.0 - lies) * smoothstep(-e, e, over + 0.075 + 0.02 * ridge - 0.12 * ragged_);
}

// What crumbles the edges of its patches of humus, gravel and crust, some metres wide (pass_near.wgsl gHum to gCrust): two finer sizes, of 2 m and 0.6, as
// much over nought as under it, so that no patch ends at a smooth line; on the chart's plane, as those are. None once a pixel is too wide for the patches.
fn crumbled(p: vec2f, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || px > 0.7) {
    return 0.0;
  }
  return 0.42 * (same(p / 2.1, 94) - 0.5) * (1.0 - lost(px, 2.1)) + 0.26 * (same(p / 0.6, 95) - 0.5) * (1.0 - lost(px, 0.6));
}

// How wet its water keeps the ground by it, 0 to 1 (N6): all at the water's edge, none 1.8 m over it (depth: how deep its water is, m, under 0 how far under
// the ground), ragged as the covers' borders are; as wide a step as a pixel sees it. The silt it leaves lies where it is flat (pass_near.wgsl gMud).
fn seepAt(depth: f32, wide: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || depth <= -50.0) {
    return 0.0;
  }
  return smoothstep(-1.8 - wide, -0.1 + wide, depth + 1.5 * ragged_);
}
