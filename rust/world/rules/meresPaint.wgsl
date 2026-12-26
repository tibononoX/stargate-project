//! uses: fromHigh, lakeIce, made/blocks, made/cover, made/crowns, made/globe, made/ground, made/nearWaterPaint, meres, thaw, world

// The meres a piece is too coarse to hold, their share of the near land (9b, q; the owner's even rule: no size of detail appears or vanishes on the way
// down). The near land draws a lake district's smallest lakes where its pieces' points are near enough to hold them (meres.wgsl: from 1 to 2 of their
// spacing in a mere's radius); the far land lays their share over its land wherever a pixel is too wide (fromHigh.wgsl pondsFar). Between, where a
// pixel is narrower than a mere and a piece still too coarse for it, the near land had neither, and the land's mean changed where the far land took
// over. Here, as the far land does, so much of each pixel of land as the meres its piece leaves out are (by their radii, spread evenly from
// 0.15 to 0.3 of their lattice, each held from 1.5 times its spacing on the mean), drawn as still water some 4 m deep, frozen as the near land's lakes
// are; its district's share read where the far land reads it (the map's water's fourth number). Behind the high look, as the far land's share.

// How much of a lake-bearing cell's land the meres the near land leaves out at a spacing so wide (m) are: their part 0.165 of it (that of a radius
// spread evenly from 0.15 to 0.3 of the lattice, pondsLeft's), those the map's finest level draws left out, those a piece so fine holds left out.
fn meresLeft(spacing: f32) -> f32 {
  let r0: f32 = 0.15 * MERE_G_;
  let r1: f32 = 0.3 * MERE_G_;
  let box: f32 = 1.5 * world_.R_ / MERE_FINEST_;
  let most: f32 = select(r1, clamp(0.8 * box, r0, r1), MERE_G_ >= 2.0 * box);
  let cut: f32 = clamp(1.5 * spacing, r0, most);
  return 0.165 * (cut * cut * cut - r0 * r0 * r0) / (r1 * r1 * r1 - r0 * r0 * r0);
}

// How much of the pixel they are, lit as level water is (meresOver's).
var<private> meresK_: f32 = 0.0;

// The near land's colour c at a pixel so high (m over the gate's ground), its piece's points so far apart (m): with its meres' share where its piece
// holds none of them, as the far land has it, none over its water. Its way: the near land's (nearWay_), told before its covers are read.
fn meresOver(c: vec3f, high: f32, spacing: f32) -> vec3f {
  meresK_ = 0.0;
  if (fr.u_globe.w < 1.5 || (world_.meres_ <= 0.0 && plainHere_ <= 0.0)) {
    return c;
  }
  // (Its water's points are half its spacing apart. None left out, as near: nothing more read.)
  let thaws: f32 = thawLeft_(plainHere_, 0.0, 0.5 * spacing) * (1.0 - waterK_);
  var left: f32 = 0.0;
  if (world_.meres_ > 0.0) {
    left = meresLeft(0.5 * spacing) * (1.0 - waterK_);
  }
  if (left <= 0.0 && thaws <= 0.0) {
    return c;
  }
  var share: f32 = thaws;
  if (left > 0.0) {
    share = max(share, left * min(1.0, 2.0 * max(0.0, -look_u_water(asideOf(fr.u_toMap * nearWay_), 0.0).w)));
  }
  if (share <= 0.0) {
    return c;
  }
  meresK_ = share;
  // (Still water 4 m deep, its ice as the near land's lakes have theirs (waterOver), a lake's at that depth.)
  let deep: f32 = 4.0;
  let sooner: f32 = 1.5 * smoothstep(-300.0, 0.0, -deep);
  let ice: f32 = max(smoothstep(2.0, -1.0, own_.x - fr.u_land.z * high - sooner), smoothstep(-1.0, 1.0, (-1.0 - (seasonC_ - 1.5 * fieldC_) + sooner) / 0.3));
  let still: vec3f = mix(seaAt(-deep), lakeIceOf_(seaAt(-deep), lakeSnowed_(own_.x - fr.u_land.z * high)), ice);
  return mix(c, still, share);
}
