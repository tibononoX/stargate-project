//! uses: ground/drift, ice, made/look

// Ice's colours (rust-plan/20, part 15): by a scale, from what melted in and the blue of its hollows to its white crust, not by how light its paint is alone. The
// ice a place shows has its colour from afar already (ice.wgsl iceSeen_); near, that colour goes through the scale, about its mean: the same from any distance.

// A colour on the way from one to the next, by a tone from `a` to `b`.
fn towards_(c: vec3f, to: vec3f, a: f32, b: f32, t: f32) -> vec3f { return mix(c, to, smoothstep(a, b, t)); }
// Its colour by its tone, 1 its mean. `how`: 1, weathered: what melted in, blue where it is smooth, white where it is full of air; 2, clear: `into`, what is seen
// into it, frost over that; 3, dusty: grit, grey ice, packed white; 4, a frozen lake's: as clear. Over it, patches bluer or paler. `frost`: how much of it hides
// what is under it: all, but on clear ice.
fn iceOf_(how: i32, tone: f32, p: vec2f, px: f32, into: vec3f, frost: ptr<function, f32>) -> vec3f {
  let wide: f32 = patches_(p, 5.3, 2.2, 82u, px);
  let less: f32 = patches_(p, 1.9, 0.9, 81u, px);
  *frost = 1.0;
  if (how == 2 || how == 4) {
    *frost = 0.88 * smoothstep(1.08, 1.45, tone + 0.3 * wide + 0.2 * less);
    return mix(into * mix(0.8, 1.0, smoothstep(0.7, 1.0, tone)), vec3f(0.80, 0.90, 0.93), *frost);
  }
  let t: f32 = tone + 0.1 * less + 0.14 * wide;
  if (how == 3) {
    var dusty: vec3f = towards_(vec3f(0.23, 0.21, 0.19), vec3f(0.44, 0.41, 0.38), 0.3, 0.6, t);
    dusty = towards_(dusty, vec3f(0.62, 0.66, 0.68), 0.6, 0.84, t);
    dusty = towards_(dusty, vec3f(0.79, 0.84, 0.87), 0.84, 1.0, t);
    return towards_(dusty, vec3f(0.93, 0.95, 0.97), 1.0, 1.2, t);
  }
  var to: vec3f = towards_(vec3f(0.24, 0.25, 0.25), vec3f(0.10, 0.34, 0.44), 0.2, 0.5, t);
  to = towards_(to, vec3f(0.34, 0.58, 0.68), 0.5, 0.8, t);
  to = towards_(to, vec3f(0.66, 0.78, 0.83), 0.8, 1.0, t);
  to = towards_(to, vec3f(0.80, 0.88, 0.91), 1.0, 1.15, t);
  return towards_(to, vec3f(0.93, 0.96, 0.97), 1.15, 1.5, t);
}
// Its mean over a sheet, by its kind of ground: 11 weathered, 12 clear, 13 dusty.
fn iceMean_(kind: i32) -> vec3f {
  return select(select(vec3f(0.65, 0.775, 0.825), ICE_CLEAR_, kind == 12), vec3f(0.78, 0.825, 0.85), kind == 13);
}
// What is seen into clear ice, on the whole (measured over some thousand places and ways, 2026-12-24): what the ground is painted with, its depth being worked out
// each frame, near (ice_deep.wgsl).
const ICE_INTO_: vec3f = vec3f(0.13, 0.40, 0.50);
// How much of clear ice shows there, no frost on it: it shines as wet ground does, and its depth is seen.
var<private> iceInto_: f32 = 0.0;

// How much of a place is of ground `kind`, `snow` of it being under snow or ice: the ices' own shares (iceGrounds_), or the snow's, the rest.
fn iceShare_(kind: i32, snow: f32) -> f32 {
  return snow * select(select(select(1.0 - dot(iceGrounds_, vec3f(1.0)), iceGrounds_.x, kind == 11), iceGrounds_.y, kind == 12), iceGrounds_.z, kind == 13);
}
fn toned_(c: vec3f, t: f32, kind: i32, share: f32, p: vec2f, px: f32) -> vec3f {
  if (kind < 11) {
    return c * t;
  }
  var frost: f32;
  let to: vec3f = iceOf_(kind - 10, t, p, px, ICE_INTO_, &frost);
  iceInto_ += share * (1.0 - frost);
  // (Its mean once its paint is smaller than a pixel: clear ice's holds its thin frost, which a tone of 1 alone tells nothing of.)
  return c * mix(to / iceMean_(kind), vec3f(1.0), smoothstep(0.3, 1.3, px));
}
// A ground's colour `c` by its tone: times it, but where one of its two kinds, `a` (so much of it, `by`) and `b`, is an ice.
fn iceToned_(c: vec3f, t: f32, a: i32, b: i32, by: f32, p: vec2f, px: f32) -> vec3f {
  if (max(a, b) < 11) {
    return c * t;
  }
  return mix(toned_(c, t, b, 1.0 - by, p, px), toned_(c, t, a, by, p, px), by);
}
// How wet a ground shines, clear ice with it, which shines no more where a pixel is too wide for it (so that it ends at no line); `px` 0 as it is kept in its rings.
// Between a tongue's sides, bare, what is kept is how much of clear ice shows, nothing else: no ground shines as wet there, nor in the strip beside it that is
// still told of its ice (glaciers.wgsl: as far as a cell outside).
fn iceGloss_(wet: f32, px: f32) -> f32 {
  let beside: f32 = max(smoothstep(0.8, 0.95, abs(acrossIce_)), 1.0 - smoothstep(0.04, ICE_CLEARS_, bareIce_));
  return max(select(wet * beside, 0.0, iceInto_ > 0.0), 0.85 * min(iceInto_, 1.0) * (1.0 - smoothstep(0.9, 2.58, px)));
}
fn iceKeeps_() -> bool { return bareIce_ > ICE_CLEARS_ && abs(acrossIce_) < 0.8; }
fn iceKept_(gloss: f32) { iceInto_ = min(1.0, gloss / 0.85); }
