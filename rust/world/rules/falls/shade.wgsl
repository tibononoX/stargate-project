//! uses: bound, made/blocks, made/globe, made/inputs

// What stands between a place and the light, one text for all that is drawn (docs/rust-plan/15-the-new-light/02-the-design.md): 1 none, 0 all of it. The sun's pictures (the
// three round the eye, each wider and coarser), the land's own shadow over a hill's or a peak's shade (world/src/pieces/shade.rs). No other text reads
// them, but for the ship's own within (made/flora `sunny_ship`).

// How far the sun's pictures hold what `openAt` was asked last, 0 to 1: past them, a pass has a shade of its own for what stands close.
var<private> sunMapped_: f32 = 0.0;

// The near picture's shade at a place of it (`q`) on a plane facing `n`, its edge as soft as the light is wide and what casts it is far: under a crown 20 m up a sun as wide
// as ours leaves it two decimetres wide, a boot's own is sharp. Two looks: what stands in the way in as wide a round as the farthest could shade from, how far off it is on the
// mean; then how much of a round that wide is open. Each is asked at eight places turned about by the pixel (`grainAt_`), others each frame, which the frames together
// smooth out (draw/shaders/pass/smooth.wgsl). Each place is held to the plane it is asked for (`landOpen` the same), or a wide edge on a slope would shade itself.
// The pixel that asks, told by what draws it before it asks `openAt`.
var<private> grainAt_: vec2f = vec2f(0.0);
// How many of the eight places it asks, 8 or 4: a blade of grass, too thin to show an edge's own, asks four (a savanna's field cost a millisecond more with eight).
var<private> softLooks_: i32 = 8;
const SOFT_: array<vec2f, 8> = array<vec2f, 8>(vec2f(0.25, 0.0), vec2f(-0.319290, 0.292496), vec2f(0.048872, -0.556877), vec2f(0.402444, 0.524918), vec2f(-0.738535, -0.130636), vec2f(0.699605, -0.445031), vec2f(-0.234004, 0.870484), vec2f(-0.446271, -0.859268));
// The least a shadow's edge is, half of it, in the picture's points; the most, m, as it truly widens till near that and hardly past it: as wide as a true sun has it, a wood's
// spots of light, from gaps some decimetres wide 30 m up, melted away.
const SOFT_LEAST_: f32 = 0.75;
const SOFT_MOST_: f32 = 0.06;
fn softShade_(q: vec3f, n: vec3f) -> f32 {
  let points: f32 = 4096.0;
  let across: f32 = length(vec3f(fr.u_sunsee[0].x, fr.u_sunsee[1].x, fr.u_sunsee[2].x));
  let along: f32 = length(vec3f(fr.u_sunsee[0].z, fr.u_sunsee[1].z, fr.u_sunsee[2].z));
  // How many of its points wide an edge is, by how much deeper than what casts it.
  let widens: f32 = (fr.u_shaded - 1.0) * (across / along) * points;
  let most: f32 = max(select(0.0, 0.5 * SOFT_MOST_ * across * points, widens > 0.0), SOFT_LEAST_);
  let sees: vec3f = (fr.u_sunsee * vec4f(n, 0.0)).xyz;
  // How much deeper that plane goes from one of its points to the next.
  let falls: vec2f = (sees.xy / across) / max(-sees.z / along, 0.15) * (along / across) / points;
  let turn: f32 = 6.2831853 * fract(52.9829189 * fract(dot(grainAt_, vec2f(0.06711056, 0.00583715))) + fr.u_light.y);
  let by: vec2f = vec2f(cos(turn), sin(turn));
  let its: vec2f = q.xy * points;
  var far: f32 = 0.0;
  var many: f32 = 0.0;
  let next: i32 = 8 / softLooks_;
  for (var i: i32 = 0; i < 8; i += next) {
    let o: vec2f = most * vec2f(SOFT_[i].x * by.x - SOFT_[i].y * by.y, SOFT_[i].x * by.y + SOFT_[i].y * by.x);
    let deep: f32 = q.z + dot(falls, o) - fetch_u_sunMap(vec2i(its + o));
    if (deep > 0.00012 + abs(falls.x) + abs(falls.y)) {
      far += deep;
      many += 1.0;
    }
  }
  if (many < 0.5) {
    return 1.0;
  }
  // (In the shade all over a round wider than its edge can be: nothing more to ask.)
  if (many > f32(softLooks_) - 0.5) {
    return 0.0;
  }
  let true_: f32 = widens * far / many;
  let wide: f32 = max(true_ / sqrt(1.0 + (true_ / most) * (true_ / most)), SOFT_LEAST_);
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 8; i += next) {
    let o: vec2f = wide * vec2f(SOFT_[i].x * by.x - SOFT_[i].y * by.y, SOFT_[i].x * by.y + SOFT_[i].y * by.x);
    sum += shade_u_sunMap(vec3f((its + o) / points, q.z + dot(falls, o) - 0.00012));
  }
  return sum / f32(softLooks_);
}

// Past them the land alone asks the wide picture, of what stands on it out to 800 m: `gone`, how far what is nearer holds the place (`sunMapped_`) or its trees' shade is painted
// on it already (a wood's floor, its crowns from afar). The land is not in it, so nothing is to be let off for its own steeps. The far trees do not ask it: a crown has its own
// shade painted, and this one's points are too wide to tell it.
fn wideOpen_(at: vec3f, gone: f32) -> f32 {
  if (gone >= 1.0 || fr.u_shaded < 0.5) {
    return 1.0;
  }
  let q: vec3f = (fr.u_sunseeWide * vec4f(at, 1.0)).xyz * 0.5 + 0.5;
  let in_: f32 = smoothstep(0.0, 0.1, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0) * (1.0 - gone);
  if (in_ <= 0.0) {
    return 1.0;
  }
  return mix(1.0, shadowAt_sunMap2(q, 1, 1.0 / 2048.0, 0.00006), in_);
}

fn openAt(at: vec3f, n: vec3f) -> f32 {
  var open_: f32 = 1.0;
  sunMapped_ = 0.0;
  if (fr.u_shaded < 0.5) {
    return open_;
  }
  let q: vec3f = (fr.u_sunsee * vec4f(at + n * 0.03, 1.0)).xyz * 0.5 + 0.5;
  let in1: f32 = smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0);
  if (in1 < 1.0) {
    let q2: vec3f = (fr.u_sunsee2 * vec4f(at + n * 0.15, 1.0)).xyz * 0.5 + 0.5;
    let in2: f32 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
    if (in2 > 0.0) {
      open_ = mix(1.0, shadowAt_sunMap2(q2, 0, 1.0 / 2048.0, 0.0012), in2);
    }
    sunMapped_ = in2;
  }
  sunMapped_ = max(sunMapped_, in1);
  if (in1 > 0.0) {
    open_ = mix(open_, softShade_(q, n), in1);
  }
  return open_;
}

// The land's shadow at a corner, as the land's own pixels have it: a tree at the edge of a hill's shade is as far in it as its ground.
fn hillOpen_(rel: vec3f) -> f32 { return landOpen(rel, vec3f(0.0, 1.0, 0.0)); }
// Some three quarters of a point of its picture, m: 30 where it reaches 40 km (its points are as wide as its height asks).
fn hillOff_() -> f32 {
  return 0.00075 / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));
}

// How far a plane falls away from the light over its picture, across and along it (up: the way out of the plane, in the eye's axes): so much at the most, by `least`.
fn fallsBy_(up: vec3f, least: f32) -> vec2f {
  let sees: vec3f = (fr.u_landSee * vec4f(up, 0.0)).xyz / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));
  return sees.xy / max(-sees.z, least);
}

// The land's shadow on a plane (up: the way out of it, in the eye's axes), softened from one point of its picture to the next: each reading held to the plane, `least` of what it falls away at a
// low light, let off `lets` of what it falls in a point.
fn planeOpen_(rel: vec3f, up: vec3f, least: f32, lets: f32) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  let falls: vec2f = fallsBy_(up, least);
  let off: f32 = 0.0002 + lets * (abs(falls.x) + abs(falls.y)) / 2048.0;
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    let by: vec2f = (vec2f(f32(i & 1), f32(i >> 1u)) - 0.5) / 2048.0;
    sum += 0.25 * shade_u_landMap(vec3f(q.xy + by, q.z + dot(falls, by) - off));
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

// The same at a pixel of the land, softened from one of its points to the next: each reading held to the ground's own plane there (n), and let off some of what that plane
// falls away in a point. Three quarters of one off it were not enough under a sun lower than some 35 degrees: level land shaded itself a little, point by point, in small
// squares all over smooth snow (ticket 202).
fn landOpen(rel: vec3f, n: vec3f) -> f32 { return planeOpen_(rel + n * hillOff_(), n, 0.1, 0.3); }

// The same the way d from the planet's middle, n as the ground there has its axes: they lean from the eye's as far round the planet as it is off. Told as the
// eye's, a wall some tens of kilometres off on a small moon was held to a plane a few degrees off its own, and a low sun combed it (ticket 299).
fn landFaced_(rel: vec3f, n: vec3f, d: vec3f) -> f32 {
  return landOpen(rel, normalize(carried(fr.u_origin * n, fr.u_origin[1], d) * fr.u_eyeFrame));
}

// The same on the sea, level all over: up, the way up there, in the eye's axes. A low sun's light runs so far along level ground from a point of its picture to
// the next that three quarters of one were not enough: the sea lay in its own shade here and there, in triangles seen on its ice (ticket 91). Each reading is
// held to the sea's own plane there instead, and let off as much as that plane falls away in the one point its smoothing reaches.
fn seaOpen(rel: vec3f, up: vec3f) -> f32 { return planeOpen_(rel, up, 0.02, 1.0); }

// The one or the other, by whether the sea stands there: what is read chosen, then read once. With each in a branch of its own the open sea's program took 1 ms more a frame from 200 m up (2560 by
// 1440). rel, n, d: as `landFaced_` has them.
fn landOrSea_(sea: bool, rel: vec3f, n: vec3f, d: vec3f) -> f32 {
  let up: vec3f = normalize(select(carried(fr.u_origin * n, fr.u_origin[1], d), d, sea) * fr.u_eyeFrame);
  return planeOpen_(rel + up * select(hillOff_(), 0.0, sea), up, select(0.1, 0.02, sea), select(0.3, 1.0, sea));
}

// What stands round the eye in the way of the light of a thing that is in those pictures itself, as it stood when they were drawn: asked from `out_` m on, where the
// light's way has left it. Moving (`still` 0) it is not where they have it: the wide one alone, which it is never in.
fn standsOpen_(at: vec3f, out_: f32, still: f32) -> f32 {
  if (fr.u_shaded < 0.5) {
    return 1.0;
  }
  let q: vec3f = (fr.u_sunsee * vec4f(at + fr.u_sunTo * out_, 1.0)).xyz * 0.5 + 0.5;
  let in1: f32 = still * smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(abs(q.z - 0.5), 0.5);
  var open_: f32 = 1.0;
  if (in1 < 1.0) {
    let q2: vec3f = (fr.u_sunsee2 * vec4f(at, 1.0)).xyz * 0.5 + 0.5;
    let in2: f32 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
    if (in2 > 0.0) {
      open_ = mix(1.0, shadowAt_sunMap2(q2, 0, 1.0 / 2048.0, 0.0012), in2);
    }
  }
  if (in1 > 0.0) {
    open_ = mix(open_, softShade_(q, fr.u_sunTo), in1);
  }
  return open_;
}
