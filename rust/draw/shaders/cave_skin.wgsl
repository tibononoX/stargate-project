//! uses: stones/looked, made/strewn

// The skin of a cave's rock (docs/rust-plan/27-caves/13-the-photographs.md): pictures of its own rock, each with its height, laid from three sides and seen in
// depth; which one a place wears goes by the bed it is in; its colour by how it stands: clay and dark film in its hollows, its edges pale, its breaks bare.
// How wide a picture is laid, m; how much higher its 1 stands than its 0, m.
const SKIN_WIDE_: f32 = 2.2;
const SKIN_DEEP_: f32 = 0.11;
// Its pictures, by their place after the first.
const CUPPED_: f32 = 0.0;
const BROKEN_: f32 = 1.0;
const BEDDED_: f32 = 2.0;
const STREWN_: f32 = 3.0;

// What its rock is told by: its picture's first layer, its own number, how wet it is, how much iron there is in it.
struct Rocky_ {
  first: f32,
  own: f32,
  wet: f32,
  iron: f32,
  // A place's height in its beds, and how far it is from the joint under it and over it, m; its bed's number.
  bed: f32,
  under: f32,
  over: f32,
  // Whether it is stone that dripped, 1 or 0.
  grown: f32,
  // How far its way out turned as its face wandered.
  turned: vec3f,
  stone: vec3f,
}
struct Skin_ {
  colour: vec3f,
  n: vec3f,
  high: f32,
  rough: f32,
  // How much of what falls on it from all round gets into its hollows; how much of the lamp's light gets past what stands before it.
  shade: f32,
  lit: f32,
}
// Which way across and up its picture runs, seen from one side.
fn skinWays_(side: i32) -> mat2x3f {
  if (side == 0) { return mat2x3f(vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0)); }
  if (side == 1) { return mat2x3f(vec3f(0.8, 0.0, 0.6), vec3f(-0.6, 0.0, 0.8)); }
  return mat2x3f(vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0));
}
fn skinRead_(q: vec3f, side: i32, l: vec3f, wide: f32, dx: vec3f, dy: vec3f) -> vec4f {
  let w: mat2x3f = skinWays_(side);
  return lookBy_u_looks(vec3f((q * w) / wide + l.xy, l.z), (dx * w) / wide, (dy * w) / wide);
}
// Its three sides laid together, the one that stands higher showing where two meet: its tone, its height; how it climbs along the cave's own ways, m a m.
struct Three_ {
  told: vec2f,
  climb: vec3f,
}
fn skinThree_(q: vec3f, w: vec3f, l: vec3f, wide: f32, dx: vec3f, dy: vec3f) -> Three_ {
  var told: vec2f = vec2f(0.0);
  var climb: vec3f = vec3f(0.0);
  var sum: f32 = 0.0;
  for (var s: i32 = 0; s < 3; s++) {
    if (w[s] < 0.05) { continue; }
    let t: vec4f = skinRead_(q, s, l, wide, dx, dy);
    let v: f32 = (w[s] - 0.05) * exp(10.0 * (t.y - 0.5));
    told += v * t.xy;
    climb += v * (skinWays_(s) * ((t.zw - 0.5) * 5.0));
    sum += v;
  }
  return Three_(told / sum, climb / sum);
}
// What a bed wears: its picture's layer, moved to a place of its own.
fn skinOf_(r: Rocky_, salt: f32, flat_: f32) -> vec3f {
  let a: f32 = rockNumber(vec2f(r.bed + 17.0 * r.own, salt));
  let b: f32 = rockNumber(vec2f(r.bed - 5.0 * r.own, salt + 3.0));
  var which: f32 = select(select(BEDDED_, BROKEN_, a > 0.28), CUPPED_, a > 0.58);
  // (Its thin beds are seen from its sides alone: on its roof one sees the face of one.)
  if (flat_ > 0.6 && which == BEDDED_) { which = BROKEN_; }
  return vec3f(b, fract(b * 37.0), r.first + which);
}
// How far a cave's walls wander from where they were cut, so that no edge is ruled: one smooth way in space, a decimetre or two, the same for all that is near.
// `fine` 1: down to a hand's width; 0: its broad sway alone, for what hangs or stands in it.
fn skinSways_(p: vec3f, cells: f32, off: f32) -> vec3f {
  let q: vec3f = p * (cells / 16.0) + off;
  return vec3f(look_u_relief(q, 0.0).x, look_u_relief(q.zxy + 0.31, 0.0).x, look_u_relief(q.yzx + 0.71, 0.0).x) - 0.5;
}
fn skinWander_(p: vec3f, fine: f32) -> vec3f {
  var by: vec3f = vec3f(0.45, 0.25, 0.45) * skinSways_(p, 0.42, 0.0);
  if (fine > 0.0) {
    by += fine * (vec3f(0.22, 0.15, 0.22) * skinSways_(p, 1.2, 0.17) + 0.12 * skinSways_(p, 2.6, 0.43) + 0.08 * skinSways_(p, 4.6, 0.19));
  }
  return by;
}
// Where the look meets its picture's height, from where it met the wall: `way` from the eye, `deep` how far its lowest lies under its highest, m.
fn skinInto_(spot: vec3f, n0: vec3f, way: vec3f, deep: f32, side: i32, l: vec3f, dx: vec3f, dy: vec3f) -> vec3f {
  let into: f32 = max(-dot(way, n0), 0.12);
  // (From its highest to its lowest, along the wall: no farther than 1.7 times as deep.)
  let along: vec3f = (way + n0 * into) / into;
  let run: vec3f = along * deep * min(1.0, 1.7 / max(length(along), 1e-3));
  let start: vec3f = spot - 0.45 * run;
  var before: f32 = 0.0;
  var t: f32 = 0.0;
  for (var k: i32 = 1; k <= 16; k++) {
    t = f32(k) / 16.0;
    if (t >= 1.0 - skinRead_(start + run * t, side, l, SKIN_WIDE_, dx, dy).y) {
      // (Then halved: a crossing told between two steps alone stood in stairs along a steep edge.)
      for (var j: i32 = 0; j < 5; j++) {
        let middle: f32 = 0.5 * (before + t);
        if (middle >= 1.0 - skinRead_(start + run * middle, side, l, SKIN_WIDE_, dx, dy).y) { t = middle; } else { before = middle; }
      }
      break;
    }
    before = t;
  }
  return start + run * t;
}
// How much of the lamp's light gets past what stands before a place of it, so deep and so high.
fn skinPast_(q: vec3f, n0: vec3f, lamp: vec3f, stands: vec2f, side: i32, l: vec3f, dx: vec3f, dy: vec3f) -> f32 {
  let deep: f32 = stands.x;
  let high: f32 = stands.y;
  let up: f32 = max(dot(lamp, n0), 0.1);
  let to: vec3f = (lamp - n0 * up) / up * deep * (1.0 - high);
  let step_: vec3f = to * min(1.0, 0.25 / max(length(to), 1e-3));
  var least: f32 = 1.0;
  for (var k: i32 = 1; k <= 6; k++) {
    let t: f32 = f32(k) / 6.0;
    let over: f32 = skinRead_(q + step_ * t, side, l, SKIN_WIDE_, dx, dy).y - (high + (1.0 - high) * t);
    least = min(least, 1.0 - 9.0 * over);
  }
  return mix(1.0, clamp(least, 0.0, 1.0), 0.85 * smoothstep(0.0, 0.03, deep));
}
// A place of its wall as it is seen: `spot` in the cave, m; `n0` its way out; `way` from the eye to it, `far` off; `lamp` the way to the lamp from it.
fn skin_(spot: vec3f, n0: vec3f, dx: vec3f, dy: vec3f, way: vec3f, far: f32, lamp: vec3f, r: Rocky_) -> Skin_ {
  let px: f32 = max(length(dx), length(dy));
  rockPx_ = px;
  var w: vec3f = pow(abs(n0), vec3f(6.0));
  w /= w.x + w.y + w.z;
  let broad: vec4f = rockRelief(spot + 11.0 * r.own, 0.28);
  let mid: vec4f = rockRelief(spot + 7.0 * r.own, 1.4);
  let some: vec4f = rockRelief(spot.yzx + 5.0 * r.own, 5.2);
  let flat_: f32 = abs(n0.y);
  // Its bed's picture; in patches some metres wide another, beginning where that stands higher.
  let one: vec3f = skinOf_(r, 3.0, flat_);
  let two: vec3f = skinOf_(r, 41.0, flat_);
  let patch_: f32 = broad.x + 0.25 * (mid.x - 0.5);
  var main_: vec3f = select(one, two, patch_ > 0.55);
  var also: vec3f = select(two, one, patch_ > 0.55);
  // (Its floor: clay and broken stone.)
  let floor_: bool = n0.y + 0.35 * (mid.x - 0.5) > 0.62 && r.grown < 0.5;
  if (floor_) { main_ = vec3f(0.0, 0.0, r.first + STREWN_); also = main_; }
  if (r.grown > 0.5) { main_ = vec3f(0.0, 0.0, r.first + CUPPED_); also = main_; }
  // The look followed into it, down to where it meets its height: by the side it faces most, less where two meet; near alone.
  let side: i32 = select(select(2, 1, w.y > w.x && w.y > w.z), 0, w.x > w.y && w.x >= w.z);
  let ways: mat2x3f = skinWays_(side);
  let most: f32 = max(w.x, max(w.y, w.z));
  let deep: f32 = SKIN_DEEP_ * (1.0 - r.grown) * smoothstep(0.5, 0.85, most) * (1.0 - smoothstep(7.0, 13.0, far));
  var q: vec3f = spot;
  if (deep > 0.001) { q = skinInto_(spot, n0, way, deep, side, main_, dx, dy); }
  var three: Three_ = skinThree_(q, w, main_, SKIN_WIDE_, dx, dy);
  let turns: f32 = smoothstep(0.035, 0.0, abs(patch_ - 0.55) - 0.05 * (three.told.y - 0.5));
  if (turns > 0.01 && also.z != main_.z) {
    let other: Three_ = skinThree_(q, w, also, SKIN_WIDE_, dx, dy);
    let v: f32 = 0.5 * turns * smoothstep(-0.2, 0.2, other.told.y - three.told.y + turns - 0.5);
    three = Three_(mix(three.told, other.told, v), mix(three.climb, other.climb, v));
  }
  // The same rock once more, a fifth as wide: what is left to see with one's nose on it.
  let close: f32 = 1.0 - smoothstep(0.002, 0.007, px);
  var tiny: Three_ = Three_(vec2f(0.5), vec3f(0.0));
  if (close > 0.0) { tiny = skinThree_(q.yzx * vec3f(1.0, 1.0, -1.0) + 0.7, w.yzx, vec3f(0.3, 0.7, r.first + BROKEN_), 0.43, dx.yzx, dy.yzx); }
  let grain: vec4f = rockRelief(q, 55.0);
  let sand: vec4f = rockRelief(q.zxy, 170.0);
  let flecks: vec4f = rockMarks(q, 26.0);
  // And three times as wide: what one sees of it from across a hall.
  let wide: Three_ = skinThree_(spot.zyx + 1.3, w.zyx, vec3f(0.6, 0.2, r.first + BROKEN_), 6.9, dx.zyx, dy.zyx);
  let high: f32 = three.told.y;
  // (Cups are told by the light on them: their colour going with their depth drew a pale net over the wall from a few metres off.)
  let cupped: f32 = select(0.0, 1.0, main_.z - r.first < 0.5 && r.grown < 0.5);
  let tone: f32 = (three.told.x - 0.5) * mix(1.0, 0.4, cupped);
  let hollow: f32 = (0.5 - high) * mix(1.0, 0.3, cupped);

  // Its joints: an open crack here and there, crumbled.
  let joint: f32 = min(r.under, r.over) + 0.03 * (mid.x - 0.5) + 0.05 * (high - 0.5);
  let crack: f32 = (1.0 - flat_) * (1.0 - r.grown) * (1.0 - smoothstep(0.0, 0.02 + px, joint)) * smoothstep(0.46, 0.62, rockRelief(spot, 0.7).x);

  var climb: vec3f = three.climb * (1.0 - 0.75 * r.grown) + 0.4 * close * (tiny.climb.zxy * vec3f(1.0, 1.0, 1.0)) + 0.45 * (grain.yzw - 0.5) * close + 0.12 * (mid.yzw - 0.5);
  climb += (1.0 - r.grown) * (select(0.5, 0.0, floor_) * wide.climb.zyx + close * 0.55 * (sand.yzw - 0.5));
  climb -= n0 * dot(climb, n0);
  // (Water lies over the small of it.)
  let wetter: f32 = smoothstep(0.62 - 0.35 * r.wet, 0.8 - 0.35 * r.wet, rockRelief(spot + 21.0 * r.own, 0.24).x + 0.25 * r.grown + 0.2 * (0.5 - high));
  let n: vec3f = normalize(n0 + r.turned - climb * mix(1.0, 0.62, wetter));

  // Its stone: each bed its own grey, warmer and cooler in wide patches.
  let bedTone: f32 = rockNumber(vec2f(r.bed, 5.0 + 91.0 * r.own));
  var c: vec3f = r.stone * mix(0.72, 1.12, bedTone) * mix(vec3f(0.94, 0.97, 1.0), vec3f(1.08, 1.0, 0.86), smoothstep(0.36, 0.62, broad.x + 0.3 * (mid.x - 0.5) + 0.2 * (some.x - 0.5)));
  c *= 1.0 + 1.1 * tone + 0.6 * close * (tiny.told.x - 0.5) + 0.35 * (grain.x - 0.5) + 0.45 * close * (sand.x - 0.5) + 0.3 * (some.x - 0.5) + 0.35 * (wide.told.y - 0.5);
  c *= 1.0 - 0.3 * close * smoothstep(0.55, 0.9, flecks.x);
  // (What tells one stain from the next: ragged at every size, and by how it stands.)
  let ragged: f32 = 0.2 * (mid.x - 0.5) + 0.24 * (some.x - 0.5) + 0.12 * (grain.x - 0.5);
  // Clay film: brown, in the hollows first, thick by its floor and on what lies flat.
  let marks: vec4f = rockMarks(spot + 3.0 * r.own, 0.55);
  let film: f32 = smoothstep(0.38, 0.62, 0.55 * marks.z + 0.45 * marks.w + 0.6 * hollow + 0.25 * max(n0.y, 0.0) + ragged);
  c = mix(c, vec3f(0.42, 0.29, 0.17) * (0.8 + 0.5 * mid.x + 0.6 * tone), 0.78 * film);
  // Iron: ochre to rust, metres wide, ragged by the relief; and black film where the air is wet, on its roof most.
  let rusts: f32 = smoothstep(0.49, 0.62, rockRelief(spot.zxy + 5.0 * r.own, 0.21).x - 0.22 * hollow + 0.7 * ragged + 0.12 * (r.iron - 0.5));
  c = mix(c, mix(vec3f(0.6, 0.43, 0.24), vec3f(0.47, 0.27, 0.15), smoothstep(0.35, 0.65, marks.w)) * (0.75 + 0.5 * high + 0.8 * tone), 0.6 * rusts);
  let dark: f32 = smoothstep(0.56, 0.66, rockRelief(spot.yzx - 9.0 * r.own, 0.33).x + 0.06 * max(-n0.y, 0.0) + 0.4 * hollow + 1.3 * ragged);
  c = mix(c, c * vec3f(0.42, 0.4, 0.41), 0.75 * dark);
  // Its sharp edges rubbed bare and pale, or crusted white.
  let bare: f32 = smoothstep(0.14, 0.3, tone) * smoothstep(0.3, 0.6, high + 0.3 * mid.x);
  c = mix(c, r.stone * 1.25 + 0.06, 0.55 * bare);
  c *= 1.0 - 0.75 * crack;

  if (r.grown > 0.5) { c = mix(vec3f(0.8, 0.74, 0.63), vec3f(0.6, 0.44, 0.29), smoothstep(0.3, 0.7, 0.5 * broad.x + 0.5 * mid.x + 0.5 * (r.iron - 0.5))) * (0.8 + 0.3 * mid.x + 0.5 * (grain.x - 0.5) + 0.7 * (rockRelief(spot * vec3f(1.0, 0.12, 1.0), 9.0).x - 0.5)); }
  // Wet in patches, and where it drips: darker, and it shines.
  let wet: f32 = wetter;
  c *= 1.0 - 0.38 * wet;
  // Its hollows see less of all that falls on it, and what stands before them stops the lamp.
  let shade: f32 = mix(0.3, 1.0, smoothstep(0.05, 0.6, high)) * mix(0.7, 1.0, smoothstep(0.2, 0.6, wide.told.y)) * (1.0 - 0.7 * crack);
  var lit: f32 = mix(0.62, 1.0, smoothstep(0.1, 0.5, high));
  if (deep > 0.001) { lit *= skinPast_(q, n0, lamp, vec2f(deep, high), side, main_, dx, dy); }
  return Skin_(c, n, high, mix(0.8, 0.46, wet) + 0.1 * (grain.x - 0.5), shade, lit * (1.0 - 0.8 * crack));
}
