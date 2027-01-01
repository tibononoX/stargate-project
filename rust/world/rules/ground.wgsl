//! uses: bound, craters, forms, kit, made/blocks, made/cover, made/fire, made/globe, made/look, made/pieces, made/sky, made/wetGround, runs, soils, treePlaces, world

// The ground at a place, `e` cells of the trees' lattice from its tile's middle: what one stands on, what lies on it, what grows there.
struct Ground_ {
  // Its bed over its tile's level (`level_`), m; the water on it, m deep (under 0: so far under the ground); its salt; its gravel.
  bed: vec4f,
  // Its summer so high, °C; its rain, m a year; half its year's swing, °C; what its rain's season adds to its dry edge.
  climate: vec4f,
  // Its year's warmth, °C; how many times its dry edge it has of rain; how far it lies in a valley, on a ridge.
  lies: vec4f,
  // Its cover that has the most of it, how much; how it slopes, its big forms, rise over run; whether its water is the sea's.
  cover: vec4f,
}
var<private> ground_: Ground_;
// A place's covers, for the grass on it: each one's share (the covers' order, four by four); then how far north it is (1 the north's seasons, 0 the
// south's), how many of its woods' trees are left, and the only cover there (-1: more than one).
struct Covered_ {
  s0: vec4f, s1: vec4f, s2: vec4f, s3: vec4f, s4: vec4f, s5: vec4f, s6: vec4f, s7: vec4f,
  by: vec4f,
}
var<private> covered_: Covered_;
// (How high it is over its sea, how its year's warmth and its water stand, its choosing field: what `groundCovers` goes on with.)
var<private> groundAbove_: f32;
var<private> groundGrows_: vec4f;

// Its height alone, its water's top where that is over it, over its tile's level; its water and its map left in `lastWater`, `lastMap`, `lastShape`.
fn heightAt(e: vec2f, px: f32) -> f32 {
  let x: vec3f = stepIn(e);
  return landAt(normalize(fr.u_middle + x), x, 16.0 + e * 0.38095238095238093, px, fr.u_level, 0.0);
}
fn bedAt(e: vec2f) -> f32 {
  let top: f32 = heightAt(e, 0.0);
  // (A world without water has none over its low land: it is drawn no lower than its old sea's level, and stood on there.)
  if (isDry() > 0.5) {
    lastWater.x = -60.0;
    return top;
  }
  return top - max(0.0, lastWater.x);
}

fn groundHere(e: vec2f) {
  groundBy(e, 0.0);
}
// The same, its covers' borders as soft as its choosing field changes over `wide` m (0: crisp), its fires read so wide.
fn groundBy(e: vec2f, wide: f32) {
  let d: vec3f = normalize(fr.u_middle + stepIn(e));
  let q: vec3f = stepTo(stepIn(e));
  // Its big forms a cell either way along its face's two ways: how it slopes.
  var ways: array<vec3f, 2>;
  ways[0] = vec3f(0.0);
  ways[1] = vec3f(0.0);
  var falls_: vec2f = vec2f(0.0);
  for (var i: i32 = 0; i < 4; i++) {
    let side: f32 = select(-1.0, 1.0, (i & 1) == 1);
    let by: vec2f = e + select(vec2f(0.0, side), vec2f(side, 0.0), i < 2);
    let y_: f32 = heightAt(by, 70.0);
    let x: vec3f = stepIn(by);
    let bed_: f32 = y_ - select(0.0, max(0.0, lastWater.x), seaHere_);
    falls_ += bed_ * select(vec2f(0.0, side), vec2f(side, 0.0), i < 2);
    ways[i / 2] += side * (stepTo(x) * (1.0 + level_() / world_.R_) + y_ * normalize(fr.u_middle + x));
  }
  let bed: f32 = bedAt(e);
  let water: vec4f = lastWater;
  let map: vec4f = lastMap;
  let shape: vec3f = lastShape;
  let form: vec2f = vec2f(formLow_, formHigh_);
  let tides: bool = seasOwn(-water.x, bed - fr.u_land.x + level_());
  let y: f32 = bed + level_();
  let above: f32 = overSea(y - fr.u_land.x, select(1.0, 0.0, seaHere_));
  var n: vec3f = normalize(cross(ways[0], ways[1]));
  n *= sign(dot(n, d));
  let up: f32 = dot(n, d);
  let steep: f32 = sqrt(max(0.0, 1.0 - up * up)) / max(up, 1e-3);
  // Its climate so high, moved by where it lies and how its slope faces; then its covers, as they are drawn.
  let pole: vec3f = poleOf();
  let lat: f32 = dot(pole, d);
  let north: f32 = northBy(lat);
  let sunny: f32 = -sign(north) * smoothstep(0.05, 0.3, abs(north)) * dot(n, normalize(pole - d * lat));
  let k: vec3f = look_u_climate(asideOf(fr.u_toMap * d), 0.0).xyz;
  let lapse: f32 = fr.u_land.z;
  let summer: f32 = map.y + lapse * (map.x + fr.u_land.x) + k.x - lapse * y;
  let moved: vec2f = shiftedBy(summer, map.z, shape.x, shape.y, shape.z, sunny);
  let warm: f32 = moved.x - k.x;
  let wets: f32 = moved.y / max(0.02, 0.02 * warm + k.y);
  let field: f32 = choiceAt(q, 0.0) + farField(d, 0.0);
  stonyBy(up, steepOver(up, y), shape.y, 0.0);
  wetLow_ = select(-water.x, 1000.0, tides || water.x <= -60.0 || water.z > 0.05);
  wetRun_ = step(0.011811023622047244, water.y);
  wetTan_ = steep;
  wetBed_ = length(falls_ / max(vec2f(length(ways[0]), length(ways[1])), vec2f(1e-3)));
  wetFloor_ = shape.x;
  wetTide_ = 0.0;
  if (abs(above) < 2.4 && steep < 0.06) {
    wetTide_ = tideOf(lookAt_(20, LOOK20_, q, 97), wetLow_);
  }
  // (A world without water's high ground and its plains are told by its ground under its craters.)
  craterUnder_ = 0.0;
  if (isDry() > 0.5 && world_.craterRule_.x > 0.0 && craterNear(above)) {
    craterUnder_ = cratersOf2(q, d, map.x, 0.0, 0.0, 3, false).x * smoothstep(20.0, 50.0, world_.R_ * angleOf(length(d.xz), d.y));
  }
  var soft: f32 = 0.0;
  if (wide > 0.0) {
    // (So many cells of the lattice: 5.6 m each.)
    let by: f32 = wide / 5.6;
    soft = 0.6 * (abs(choiceAt(stepTo(stepIn(e + vec2f(by, 0.0))), 0.0) - field) + abs(choiceAt(stepTo(stepIn(e + vec2f(0.0, by))), 0.0) - field)) + 0.002;
  }
  formGiven_(form.x, form.y);
  coverWeights(moved.x, warm, warm - k.x, wets, growingWarmth(warm, k.x), dryOf(moved.y, k.z), k.y, 0.0, field, soft, above);
  fireAt(q, wide);
  groundAbove_ = above;
  groundGrows_ = vec4f(growingWarmth(warm, k.x), wets, field, north);
  fired(warm, wets, field, above);
  let most: vec2f = mostCover();
  ground_ = Ground_(vec4f(bed, water.x, water.z, water.w), vec4f(summer, map.z, k.x, k.y), vec4f(warm, wets, shape.x, shape.y), vec4f(most.x, most.y, steep, select(0.0, 1.0, tides)));
}

// How much of the water that stands there is ice, 0 to 1, as it is drawn (`waterOver`, made/nearWaterPaint.wgsl), in that `season` (`u_season`): what holds one up.
fn icedAt(e: vec2f, season: f32) -> f32 {
  return icedOver(e, bedAt(e), season);
}
// The same, its bed just read (`bedAt`).
fn icedOver(e: vec2f, bed: f32, season: f32) -> f32 {
  let deep: f32 = lastWater.x;
  if (deep <= 0.0 || isDry() > 0.5) {
    return 0.0;
  }
  let x: vec3f = stepIn(e);
  let d: vec3f = normalize(fr.u_middle + x);
  // (Its climate at its water's top, which is level: no side of it faces the sun.)
  let high: f32 = bed + deep + level_();
  let half_: f32 = look_u_climate(asideOf(fr.u_toMap * d), 0.0).x;
  let summer: f32 = lastMap.y + fr.u_land.z * (lastMap.x + fr.u_land.x - high) + half_;
  let warm: f32 = shiftedBy(summer, lastMap.z, lastShape.x, lastShape.y, lastShape.z, 0.0).x - half_;
  let now: f32 = warm + half_ * mix(-season, season, smoothstep(-0.05, 0.05, northBy(dot(poleOf(), d))));
  nearWay_ = d;
  return iceBy_(summer, now, deep, high - fr.u_land.x, stepTo(x), 0.0);
}

// A place's covers as the grass on it reads them (today's `coversAt`): their borders soft over `wide` m; bare rock in a hot springs' field, and
// where water bars grass: in its lakes and its rivers, on their salt and their gravel (a wet cover's, down to its water's edge), and where a
// river's water comes within 0.7 `wide`.
fn groundCovers(e: vec2f, wide: f32) {
  groundBy(e, wide);
  let most: f32 = ground_.cover.x;
  let water: vec4f = ground_.bed;
  // (Hardly any on bare peat: cover.wgsl formBare_.)
  let thin: f32 = (0.2 + 0.8 * grownIn(groundGrows_.x, 0.0, groundGrows_.y, groundGrows_.z)) * (1.0 - 0.95 * max(formBare_, fell_));
  var bare: bool = fireField_ > 0.0 && groundAbove_ > 0.0;
  if (!bare && isDry() <= 0.5 && water.y > -60.0) {
    let wet: bool = most >= 24.0 && most <= 29.0;
    bare = (wet && water.y > -0.03) || (!wet && (water.y > -0.4 || water.z > 0.3 || water.w > 0.45));
    if (!bare) {
      let by: f32 = 0.7 * wide / 5.6;
      for (var i: i32 = 0; i < 4; i++) {
        let side: f32 = select(-by, by, (i & 1) == 1);
        heightAt(e + select(vec2f(0.0, side), vec2f(side, 0.0), i < 2), 0.0);
        bare = bare || (lastWater.x > -0.03 && lastWater.y >= 0.011811023622047244);
      }
    }
  }
  var only: f32 = -1.0;
  if (bare) {
    covered_ = Covered_(vec4f(0.0, 1.0, 0.0, 0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0));
    only = 1.0;
  } else {
    covered_ = Covered_(vec4f(cw0_, cw1_, cw2_, cw3_), vec4f(cw4_, cw5_, cw6_, cw7_), vec4f(cw8_, cw9_, cw10_, cw11_), vec4f(cw12_, cw13_, cw14_, cw15_),
      vec4f(cw16_, cw17_, cw18_, cw19_), vec4f(cw20_, cw21_, cw22_, cw23_), vec4f(cw24_, cw25_, cw26_, cw27_), vec4f(cw28_, cw29_, cw30_, cw31_), vec4f(0.0));
    let found: vec2f = mostCover();
    if (found.y > 0.999) { only = found.x; }
  }
  covered_.by = vec4f(smoothstep(-0.05, 0.05, groundGrows_.w), thin, only, 0.0);
}

// The cover that has the most of a spot, and how much.
fn mostCover() -> vec2f {
  let all: array<f32, 32> = array<f32, 32>(
    cw0_, cw1_, cw2_, cw3_, cw4_, cw5_, cw6_, cw7_, cw8_, cw9_, cw10_, cw11_, cw12_, cw13_, cw14_, cw15_,
    cw16_, cw17_, cw18_, cw19_, cw20_, cw21_, cw22_, cw23_, cw24_, cw25_, cw26_, cw27_, cw28_, cw29_, cw30_, cw31_);
  var most: vec2f = vec2f(0.0, all[0]);
  for (var i: i32 = 1; i < 32; i++) {
    if (all[i] > most.y) { most = vec2f(f32(i), all[i]); }
  }
  return most;
}
