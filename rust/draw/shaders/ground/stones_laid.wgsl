//! uses: bound, clusters, ice, iceStands, iceYears, ground/laid, ground/laid_by, ground/looks, ground/scale, ground/stone, made/crowns, made/ground, made/groundPaint, made/inputs, made/plants, made/relief, stonesUnder, world

// The stones too small to be things, laid on the ground one by one (rust-plan/20, part 16, its fourth piece): as many as the law of its world's stones has there
// (stonesUnder.wgsl), in the groups its solid ones lie in, of its own stone. Told once a pixel (`stonesTold_`), then laid on its colour (`stonesLaid_`): in the
// rings as they are painted, and where the ground is worked out anew; there they lie on its relief, no part of it, which is asked up to twenty times a pixel.

// How much of its cell one covers, on the mean, by how its world's stone breaks (measured on the six's sheets, 2026-12-24: 0.103 to 0.125).
fn laidCovers_() -> f32 { return 0.095 + 0.028 * itsStone_().cut; }
// How much of that is seen of each size, its foot in the soil, `deep` m more of it over them (measured by the rule itself on soils of 1.5 to 4 cm and on snow, the
// same day: a large one is seen by its top alone).
fn laidShows_(deep: f32) -> vec3f { return vec3f(0.32, 0.46, 0.47) * (1.0 - smoothstep(vec3f(0.0), vec3f(0.028, 0.024, 0.012), vec3f(deep))); }
// How much of the ground is seen as stone for each of a cell's, by its size.
var<private> laidSeen_: vec3f = vec3f(0.0);
var<private> laidMuch_: Much_;
// The share of the ground under each size, the mean of the land round: its cover's colour is that of both, so the soil between them is what is left of it, and
// near is as far.
var<private> laidMean_: vec3f = vec3f(0.0);
// Whether they are bits of its ice (iceStands.wgsl), no stones.
var<private> laidIce_: bool = false;
// How far any may stand out of the ground there, m (0: none lies there); how much deeper the ground lies over them.
var<private> laidTop_: f32 = 0.0;
// Its warmest month, °C, as cold as its ice keeps it, and its rain, m a year: told before `stonesTold_`.
var<private> laidYear_: vec2f = vec2f(0.0);
var<private> laidDeep_: f32 = 0.0;
// What was laid at the place: how high it stands (under -0.5: none does), how far the ground rises against it; m, over the ground's mean.
var<private> laidHigh_: f32 = -1.0;
var<private> laidBank_: f32 = 0.0;

// `p` its place on the chart, `q` and `way` its way on the globe; `up`: how it faces the sky, by its big forms or its gullies, whichever is steeper (by the first alone, stones lay smeared down a
// gully's wall: ticket 124); `clear`: how much of the ground nothing hides them on;
// `snow`: how much of it the season's lies on; `gravel`: a river's or a shore's; how high over the sea, m.
fn stonesTold_(q: vec3f, p: vec2f, way: vec3f, up: f32, clear: f32, snow: f32, gravel: f32, seaOver: f32, px: f32) {
  laidMuch_ = Much_(vec3f(0.0), vec3f(0.0), 0.0, 1.0, 0.25);
  laidIce_ = topCover_ == 0;
  laidMean_ = vec3f(0.0);
  laidSeen_ = vec3f(0.0);
  laidTop_ = 0.0;
  laidDeep_ = 0.03 * snow;
  laidHigh_ = -1.0;
  laidBank_ = 0.0;
  laidQ_ = q;
  laidP_ = p;
  let steep: f32 = sqrt(max(0.0, 1.0 - up * up)) / max(up, 0.05);
  var by: vec4f = vec4f(0.0);
  if (laidIce_ && world_.stoneIce_.x > 0.0) {
    by.z = iceCrowd_(q);
    // (Before a wall of it, all along that: stonePlaces.wgsl.)
    let foot: f32 = smoothstep(APRON_BARE_ - 0.015, APRON_BARE_ + 0.003, bareIce_) * (1.0 - smoothstep(APRON_BARE_ + APRON_NEARS_, APRON_BARE_ + APRON_NEARS_ + 0.03, bareIce_)) * (1.0 - smoothstep(0.01, 0.03, abs(acrossIce_)));
    by.z = max(by.z, foot * mix(0.56, 0.68, smoothstep(APRON_BARE_, APRON_BARE_ + APRON_NEARS_, bareIce_)));
    // (Fallen since the snow: they lie on it.)
    if (iceMost_(by.z) > 0.0) {
      let lasts: f32 = select(select(0.0, iceLasts_(laidYear_.x, laidYear_.y, bareIce_), pieceWater_.x < -59.0), 1.0, world_.stoneIce_.z > 0.5);
      by.w = lasts * max(foot, iceBreaks_(q, steep, bareIce_));
      laidDeep_ *= 1.0 - 0.8 * by.w * iceMost_(by.z);
    }
  }
  // (None where they would roll off, nor under as much snow as hides them all, `laidShows_`; fewer towards its cover's border, never cut along it; none once the largest is a
  // point or two, by the widest ring.)
  let keep: f32 = clamp(clear, 0.0, 1.0) * (1.0 - smoothstep(0.018, 0.028, laidDeep_)) * (1.0 - smoothstep(0.58, 0.84, steep)) * smoothstep(0.5, 0.75, topShare_) * (1.0 - clamp(0.5 * log2(max(px, 1e-5) * 45.0), 0.0, 1.0));
  if (fr.u_globe.w < 1.5 || keep < 0.004 || world_.stoneMany_ < 0.5) {
    return;
  }
  by.x = stonyPatch_(q);
  if (world_.craterRule_.x > 0.0 && stonesThrown_(topCover_)) {
    by.y = craterBlocks(q, way);
  }
  // (Its law off the gravel and on it: one call in a loop.)
  let bar: f32 = smoothstep(0.3, 0.6, gravel);
  var none: vec4f = vec4f(0.0);
  var mean: vec4f = vec4f(0.0);
  for (var i: i32 = 0; i < 2 + fr.u_zero; i++) {
    let share: f32 = select(1.0 - bar, bar, i == 1);
    if (share > 0.0) {
      let some: Under_ = stonesUnder_(topCover_, steep, f32(i), by, seaOver, 0.4);
      none += share * some.none;
      mean += share * some.mean;
    }
  }
  // (As many as show as much stone as the law has.)
  let each: vec3f = laidCovers_() * laidShows_(0.0);
  let even: vec3f = min(keep * none.xyz / each, vec3f(1.0));
  let all: vec3f = clamp(keep * mean.xyz / each, even, vec3f(1.0));
  let most: f32 = max(all.x, max(all.y, all.z));
  if (most < 0.0005) {
    return;
  }
  // (No more in a group than there are places for; what does not fit lies anywhere, none lost.)
  let gathers: vec3f = min(all - even, (1.0 - all) / (vec3f(0.5 * (GROUP_PEAK_.x + GROUP_PEAK_.y), GROUP_PEAK_.x, GROUP_PEAK_.x) - 1.0));
  laidMuch_ = Much_(all - gathers, gathers, mean.w, onRise_(), 0.25);
  laidSeen_ = laidCovers_() * laidShows_(laidDeep_);
  laidMean_ = laidSeen_ * all;
  laidTop_ = ON_TOP_ * smoothstep(0.0, 0.04, most);
}

// The ground's relief at a place (`h`, 0 to 1 of `sole` m), of `sole` and of as much more as what lies on it stands; the same with what was laid there.
fn laidGround_(h: f32, sole: f32) -> f32 { return h * sole / max(sole + laidTop_, 1e-5); }
fn laidOver_(h: f32, sole: f32) -> f32 {
  return clamp(max(h * sole + laidBank_, laidHigh_ + 0.5 * sole) / max(sole + laidTop_, 1e-5), 0.0, 1.0);
}

// Laid over a ground's colour and its slopes there: `a` and `b` its two looks, so much of the first.
fn stonesLaid_(c: ptr<function, vec3f>, tilt: ptr<function, vec4f>, p: vec2f, dx: vec2f, dy: vec2f, a: i32, b: i32, by: f32, px: f32) {
  if (laidTop_ <= 0.0) {
    return;
  }
  let kind: i32 = kindOfLook_(select(b, a, by >= 0.5));
  var own: f32 = 0.0;
  if (by < 1.0) {
    own = (1.0 - by) * groundHeight(b, p, px);
  }
  if (by > 0.0) {
    own += by * groundHeight(a, p, px);
  }
  let sole: f32 = mix(G_DEPTH[b], G_DEPTH[a], by);
  let o: On_ = onSeen(p, dx, dy, kind, own, sole, laidMuch_, laidDeep_, px);
  laidHigh_ = o.high;
  laidBank_ = o.bank;
  // (Stained where it rains much and things live, darker and a little green, as its solid stones are grown over; less where a river washes them, none on snow. Pale as a dry
  // land's, they were white specks on a wet wood's floor.)
  let stained: f32 = select(0.0, 0.85, plantsOn_) * smoothstep(0.9, 2.4, own_.y) * select(select(1.0, 0.4, kind == 8), 0.0, kind == 5);
  var its: vec3f = onOwn(stone_, *c, kind) * mix(vec3f(1.0), vec3f(0.46, 0.51, 0.4), stained);
  if (laidIce_) {
    // (Of the ice they lie on, a little bluer where they broke; an airless world's as old and grey as it is.)
    its = *c * mix(vec3f(0.80, 0.94, 1.0), vec3f(0.92, 0.95, 0.98), world_.stoneIce_.z);
  }
  let share: f32 = min(laidMean_.x + laidMean_.y + laidMean_.z, 0.4);
  let lost_: vec3f = onLost_(px);
  // (Lighter by as much as the ground is darker at their feet, or near was 4 % darker than far; in sand fewer are seen than told, which makes up for it.)
  let feet: f32 = select(0.8, 0.0, kind == 6) * share * (1.0 - lost_.y);
  let bare: vec3f = max((*c - share * its) / (1.0 - share), 0.6 * *c) * (1.0 + feet);
  // (Those too small to be seen: their share there, in their groups.)
  var far: f32 = 0.0;
  if (lost_.z > 0.0 && laidSeen_.x > 0.0) {
    var many: vec2f = vec2f(0.0);
    if (dot(lost_, laidMuch_.gathers) > 0.0) {
      many = gathered_(onWhere_(p)).many;
    }
    far = dot(lost_ * laidSeen_, min(laidMuch_.even + laidMuch_.gathers * vec3f(0.5 * (many.x + many.y), many.x, many.x), vec3f(1.0)));
  }
  let dust: vec3f = 1.04 * bare / mix(1.0, max((*tilt).x, 0.3), 0.5);
  let thing: vec3f = scaled_(its, its, o.tone, 3) * o.tint;
  *c = mix(mix(mix(bare, its, min(far, 0.6)) * (1.0 - o.foot), select(stone_, its, laidIce_), o.through), mix(thing, dust, o.dust), o.cover);
  // (The soil over its lower part lies smooth, as the ground it is of: lit by the stone's own steep side, it was a dark ring round it.)
  *tilt = vec4f((*tilt).x, mix((*tilt).yzw, vec3f(o.lean.x, 0.0, o.lean.y) * (1.0 - 0.85 * o.dust), o.cover));
}
