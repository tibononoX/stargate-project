//! uses: made/blocks, made/inputs, soils

// What its woods shed (docs/rust-plan/20, part 12), by the covers a place has (`cw0_` to `cw31_`) and the time of year in its half of the planet (`fr.u_shed`, the
// north's and the south's: world/src/sky/shed.rs): one rule for the leaves laid near and for the floor's colour far off.

// Under a wood that hides the sky: how much of the ground they were shed over, 0 to 1; how many of them are fresh; how many are needles.
struct Shed_ {
  much: f32,
  fresh: f32,
  needles: f32,
}
// `firs`: how much of a mixed wood is firs (`firShare`).
fn shedBy_(firs: f32, north: f32) -> Shed_ {
  let f: f32 = clamp(firs, 0.0, 1.0);
  let now: vec4f = mix(fr.u_shed[1], fr.u_shed[0], north);
  // (Those that fall in autumn; those that stay green and shed a few all the year, which rot in weeks in a jungle; needles.)
  // (Each by the trees that stand there, world/src/numbers/kinds.rs: an evergreen wood's are gums and laurels, no fir; a mediterranean land has its cypresses, a temperate rain forest
  // nine firs of ten. A savanna's fall in its dry season, taken as its winter's half: autumn's, till its rains are told.)
  let fall: f32 = now.x * (cw4_ * (1.0 - f) + 0.1 * cw3_ + 0.5 * cw7_ + 0.5 * cw22_ + 0.1 * cw23_ + 0.6 * cw24_ + 0.7 * cw25_ + 0.6 * cw29_ + 0.4 * cw31_);
  let green: f32 = 0.35 * cw8_ + 0.35 * cw20_ + 0.2 * cw21_ + 0.15 * cw27_;
  let firs_: f32 = now.z * (0.9 * cw3_ + cw4_ * f + 0.4 * cw21_ + 0.3 * cw22_ + 0.9 * cw23_);
  let all: f32 = fall + green + firs_;
  let by: f32 = 1.0 / max(all, 1e-4);
  // (Few in an old stream's bed and those dark and wet, half as many on a mound's back, where moss is: the same leaves over all of it, a wood's floor had no shape one could see, 2026-12-27.)
  let bed: f32 = bedOfWoods_();
  let lies: f32 = (1.0 - 0.72 * bed) * (1.0 - 0.6 * max(backOfWoods_(), 0.75 * dampOfWoods_()));
  return Shed_(min(all, 1.0) * lies, (1.0 - 0.75 * bed) * by * (fall * now.y + 0.15 * green + firs_ * now.w), by * firs_);
}
// How much of a cell one covers, the mean: what it comes to where they are smaller than a pixel; four grids of them lie over one another (ground/fallen.wgsl).
// (Measured on the painted sheet, near against far, 2026-12-24.)
const FALL_MEAN_: f32 = 0.18;
// How much darker the ground is by the shade under them and round them, a grid's.
const FALL_SHADE_: f32 = 0.02;
fn fallOld_() -> vec3f { return 0.92 * fr.u_floor; }
fn fallNew_(leaf: vec3f) -> vec3f { return 1.06 * leaf; }
// A wood's floor as it is seen from afar, with what lies on it now: `leaf`, the colour of the leaves on its trees.
fn floorNow_(leaf: vec3f, firs: f32, north: f32) -> vec3f {
  let s: Shed_ = shedBy_(firs, north);
  let bare: f32 = 1.0 - FALL_MEAN_ * s.much;
  let lit: f32 = 1.0 - FALL_SHADE_ * s.much;
  return mix(mix(fallOld_(), fallNew_(leaf), clamp(s.fresh * 0.96, 0.0, 1.0)), fr.u_floor * lit * lit * lit * lit, bare * bare * bare * bare);
}
