//! uses: craters, gullies, relief, sums

// What is asked of the rules from outside: each with all it needs told in its arguments.
fn reliefHere(q: vec3f, land: vec2f, over: f32, climate: vec3f, px: f32, px2: f32, up: vec3f) -> f32 {
  gullyUp_ = up;
  byShore_ = hilled(over);
  formBy(climate.x, climate.y, climate.z);
  return byShore_ * reliefOf(q, land, px, px2);
}

fn riseHere(q: vec3f, land: vec2f, over: f32, climate: vec3f, px: f32, px2: f32, up: vec3f) -> f32 {
  gullyUp_ = up;
  byShore_ = hilled(over);
  formBy(climate.x, climate.y, climate.z);
  return reliefRise(q, land, px, px2);
}

fn slopesHere(q: vec3f, land: vec2f, over: f32, climate: vec3f, px: f32, held: f32, up: vec3f) -> vec3f {
  gullyUp_ = up;
  byShore_ = hilled(over);
  formBy(climate.x, climate.y, climate.z);
  reliefSlopes(q, land, px, 3.0 * px, held, held);
  return slopeSeen_ - slopeHeld_;
}

fn cratersHere(q: vec3f, up: vec3f, over: f32, px: f32, levels: i32) -> f32 { return cratersOf2(q, up, over, px, px, levels, false).x; }

fn freshHere(q: vec3f, up: vec3f, over: f32, px: f32) -> f32 { return craterFresh(q, up, over, px); }

fn sumsHere(x: f32, y: f32) -> vec4f { return vec4f(exp_(x), log_(abs(y)), sin_(x), atan2_(x, y)); }
