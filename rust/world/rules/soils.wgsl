//! uses: lattice, made/blocks, made/turf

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

// How far down a wood's dell or an old tree's pit a place lies, 0 to 1, all of it in an old stream's bed; how much of a fallen tree's mound it is (woodland.wgsl): told with its covers.
var<private> dell_: f32 = 0.0;
var<private> knoll_: f32 = 0.0;
// How much of an old stream's wet bed or of a deep pit; how much of a low damp place, ferns' own; how much of a mound's back.
fn bedOfWoods_() -> f32 { return smoothstep(0.40, 0.72, dell_); }
fn dampOfWoods_() -> f32 { return smoothstep(0.17, 0.5, dell_); }
fn backOfWoods_() -> f32 { return smoothstep(0.2, 0.6, knoll_); }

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
// How much of it is stones fallen from a wall of rock (canyons.wgsl), 0 to 1: its covers told, made/cover.wgsl.
var<private> fell_: f32 = 0.0;
// By how low and how high it is told: both at once and more low than high, as nothing else is. `by`: what breaks its edge.
fn fellBy_(told: vec2f, by: f32) -> f32 {
  // (However torn, none where both together are not over one by more than a clay side's rim is (1.07 at most): every deep hollow's floor, all low, was told some, no wall near it.)
  let both: f32 = told.x + told.y;
  return smoothstep(0.12, 0.3, told.x - told.y) * smoothstep(0.02, 0.32, both - 1.0 + 0.3 * by) * smoothstep(1.07, 1.18, both);
}
// How high it is told for how low, on a wall of rock and on what fell from it (canyons.wgsl): both far enough over one together for its edge to be read in the middle of how it goes out,
// not at its very top. So little over it (0.2 of it, 2026-12-29), the edge was found anew from each of the land's points to the next, and sand ran down every wall in teeth.
const WALL_TOLD_: f32 = 7.0 / 15.0;
const FELL_TOLD_: f32 = 10.0 / 15.0;
// Bare rock (slabs.wgsl): this low and, at once, from so high up to 1 by how much of it is rock, as nothing else is told. By each point alone, never by what lies between two.
const SLAB_TOLD_: f32 = 7.0 / 15.0;
const SLAB_FROM_: f32 = 10.0 / 15.0;
// A shore's bare sand (shores.wgsl): the same, told so low.
const SHORE_TOLD_: f32 = 8.0 / 15.0;
fn shorePoint_(told: vec2f) -> f32 {
  return step(abs(told.x - SHORE_TOLD_), 0.034) * clamp((told.y - SLAB_FROM_) / (1.0 - SLAB_FROM_), 0.0, 1.0);
}
fn slabPoint_(told: vec2f) -> f32 {
  return step(abs(told.x - SLAB_TOLD_), 0.034) * clamp((told.y - SLAB_FROM_) / (1.0 - SLAB_FROM_), 0.0, 1.0);
}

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

// What breaks the covers' borders up under one's feet, added to the field they are chosen by, for the ground's paint alone (what grows and what lies there keep
// to raggedAt): that one's finest bumps are 3 m wide, so that an island of one cover in another was a smooth disc some 3 m across, grass cut round in a
// wood's litter (ticket 105). Three sizes, of 1.1 m, 0.45 and 0.13: where that field changes by some 0.1 a metre, the border wanders by half a metre and
// the one thins out into the other down to a hand's width. As much over nought as under it; on the chart's plane, as `crumbled`.
fn coverEnds(p: vec2f, px: f32) -> f32 {
  if (fr.u_globe.w < 1.5 || px > 0.9) {
    return 0.0;
  }
  let wide: f32 = (same(p / 1.1, 98) - 0.5) * (1.0 - lost(px, 1.1));
  let mid: f32 = (same(p / 0.45, 99) - 0.5) * (1.0 - lost(px, 0.45));
  let fine: f32 = (same(p / 0.13, 100) - 0.5) * (1.0 - lost(px, 0.13));
  return 0.20 * wide + 0.12 * mid + 0.10 * fine;
}
// And how wide that border is there, in the same field: some half a metre where a pixel is finer, so that both covers' ground is there in part and the higher of the
// two shows, leaf by leaf and blade by blade (pass_near.wgsl gBy); a pixel wide, as it was, the edge was cut like paper however it wandered.
const ENDS_WIDE_: f32 = 0.12;
fn endsWide(px: f32) -> f32 {
  return select(ENDS_WIDE_ * (1.0 - lost(px, 0.45)), 0.0, fr.u_globe.w < 1.5 || px > 0.9);
}

// How wet its water keeps the ground by it, 0 to 1 (N6): all at the water's edge, none 1.8 m over it (depth: how deep its water is, m, under 0 how far under
// the ground), ragged as the covers' borders are; as wide a step as a pixel sees it. The silt it leaves lies where it is flat (pass_near.wgsl gMud).
fn seepAt(depth: f32, wide: f32) -> f32 {
  if (fr.u_globe.w < 1.5) {
    return 0.0;
  }
  // (A wood's low places keep their damp far from any water.)
  let sunk: f32 = 0.6 * smoothstep(0.12, 0.75, dell_ + 0.3 * ragged_);
  if (depth <= -50.0) {
    return sunk;
  }
  return max(sunk, smoothstep(-1.8 - wide, -0.1 + wide, depth + 1.5 * ragged_));
}
