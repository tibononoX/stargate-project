//! uses: craters, gullies, north, overBeds, relief, sums

// What is asked of the rules from outside: each with all it needs told in its arguments.
// (How its squares have its land lie, overBeds.wgsl: the way up its slope, how high it stands over its stream's bed. Today's own land has none.)
fn lying_(lies: vec4f, over: f32) {
  uphill_ = lies.xyz;
  overBed_ = lies.w;
  bedUnder_ = 2000.0 * lies.w;
  mapHigh_ = select(0.0, over, world_.ranges_ > 0.0);
}

fn reliefHere(q: vec3f, land: vec2f, over: f32, climate: vec3f, px: f32, px2: f32, up: vec3f, lies: vec4f) -> f32 {
  lying_(lies, over);
  gullyUp_ = up;
  byShore_ = hilled(over);
  formBy(climate.x, climate.y, climate.z);
  return byShore_ * reliefOf(q, land, px, px2);
}

fn riseHere(q: vec3f, land: vec2f, over: f32, climate: vec3f, px: f32, px2: f32, up: vec3f, lies: vec4f) -> f32 {
  lying_(lies, over);
  gullyUp_ = up;
  byShore_ = hilled(over);
  formBy(climate.x, climate.y, climate.z);
  return reliefRise(q, land, px, px2);
}

fn slopesHere(q: vec3f, land: vec2f, over: f32, climate: vec3f, px: f32, held: f32, up: vec3f, lies: vec4f) -> vec3f {
  lying_(lies, over);
  gullyUp_ = up;
  byShore_ = hilled(over);
  formBy(climate.x, climate.y, climate.z);
  reliefSlopes(q, land, px, 3.0 * px, held, held);
  return slopeSeen_ - slopeHeld_;
}

fn cratersHere(q: vec3f, up: vec3f, over: f32, px: f32, levels: i32) -> f32 { return cratersOf2(q, up, over, px, px, levels, false).x; }

fn freshHere(q: vec3f, up: vec3f, over: f32, px: f32) -> f32 { return craterFresh(q, up, over, px); }

// A way round the horizon, told by one number and read back (north.wgsl).
fn northHere(n: vec2f) -> vec2f { return northFrom_(northTo_(n)); }

fn sumsHere(x: f32, y: f32) -> vec4f { return vec4f(exp_(x), log_(abs(y)), sin_(x), atan2_(x, y)); }
