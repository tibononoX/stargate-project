//! uses: stones/looked, made/strewn

// The skin of a cave's rock (docs/rust-plan/27-caves/13-the-photographs.md): pictures of its own rock, each with its height, laid from three sides and seen in
// depth; which one a place wears goes by the bed it is in; its colour by how it stands: clay and dark film in its hollows, its edges pale, its breaks bare.
// How wide a picture is laid, m; how much higher its 1 stands than its 0, m.
const SKIN_WIDE_: f32 = 2.2;
const SKIN_DEEP_: f32 = 0.11;
// The look followed into it goes so far along the wall a step, m.
const SKIN_STEP_: f32 = 0.012;
// Its pictures, by their place after the first.
const CUPPED_: f32 = 0.0;
const BROKEN_: f32 = 1.0;
const BEDDED_: f32 = 2.0;
const STREWN_: f32 = 3.0;
const GRAIN_: f32 = 4.0;
// The layer of its thin beds: seen from its sides alone, on its roof one sees the face of one.
var<private> skinBeds_: f32 = -1.0;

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
  // Whether it is lava, 1 or 0.
  lava: f32,
  // How near the rock it grew on that is, 1 at it.
  rooted: f32,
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
  let layer: f32 = l.z - select(0.0, BEDDED_ - BROKEN_, side == 1 && l.z == skinBeds_);
  return lookBy_u_looks(vec3f((q * w) / wide + l.xy, layer), (dx * w) / wide, (dy * w) / wide);
}
// One of the screen's points as wide each way as it is where it lies least aslant, across and up that picture.
fn skinRound_(side: i32, dx: vec3f, dy: vec3f) -> mat2x3f {
  let w: mat2x3f = skinWays_(side);
  let a: vec2f = dx * w;
  let b: vec2f = dy * w;
  let px: f32 = clamp(abs(a.x * b.y - a.y * b.x) / max(max(length(a), length(b)), 1e-9), 1e-5, 1.0);
  return mat2x3f(px * w[0], px * w[1]);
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
fn skinOf_(r: Rocky_, salt: f32) -> vec3f {
  let a: f32 = rockNumber(vec2f(r.bed + 17.0 * r.own, salt));
  let b: f32 = rockNumber(vec2f(r.bed - 5.0 * r.own, salt + 3.0));
  // (No water wore lava: it broke.)
  let which: f32 = select(select(BEDDED_, BROKEN_, a > 0.28 || r.lava > 0.5), CUPPED_, a > 0.58 && r.lava < 0.5);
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
  // (As many steps as it goes far along the wall; each read as round as its point is narrow: read as long as that lies, the card takes many for one.)
  let many: i32 = i32(clamp(ceil(length(run) / SKIN_STEP_), 5.0, 16.0));
  let round_: mat2x3f = skinRound_(side, dx, dy);
  var before: f32 = 0.0;
  var t: f32 = 0.0;
  for (var k: i32 = 1; k <= many; k++) {
    t = f32(k) / f32(many);
    if (t >= 1.0 - skinRead_(start + run * t, side, l, SKIN_WIDE_, round_[0], round_[1]).y) {
      // (Then halved: a crossing told between two steps alone stood in stairs along a steep edge.)
      for (var j: i32 = 0; j < 4; j++) {
        let middle: f32 = 0.5 * (before + t);
        if (middle >= 1.0 - skinRead_(start + run * middle, side, l, SKIN_WIDE_, round_[0], round_[1]).y) { t = middle; } else { before = middle; }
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
  let round_: mat2x3f = skinRound_(side, dx, dy);
  for (var k: i32 = 1; k <= 6; k++) {
    let t: f32 = f32(k) / 6.0;
    let over: f32 = skinRead_(q + step_ * t, side, l, SKIN_WIDE_, round_[0], round_[1]).y - (high + (1.0 - high) * t);
    least = min(least, 1.0 - 9.0 * over);
  }
  return mix(1.0, clamp(least, 0.0, 1.0), 0.85 * smoothstep(0.0, 0.03, deep));
}
// Its way out as worn, turned no farther from its own face than one can see: `face` the triangle's, either way, `way` from the eye. Worn past that, a niche's sides
// looked away from the eye that saw them, and stood black in the lamp.
fn skinFaced_(n: vec3f, face: vec3f, way: vec3f) -> vec3f {
  let to: vec3f = face * select(1.0, -1.0, dot(face, way) > 0.0);
  return normalize(n + to * 1.4 * max(0.45 - dot(n, to), 0.0));
}
// How its relief stands at a place, a half to a metre, a hand and a grain wide, about 0.5.
struct Near_ {
  mid: f32,
  some: f32,
  grain: f32,
}
// What lies on its bare stone: clay, iron, black film, its edges rubbed pale.
fn skinStained_(stone: vec3f, spot: vec3f, n0: vec3f, r: Rocky_, by: Near_, tone: f32, hollow: f32, high: f32) -> vec3f {
  if (r.lava > 0.5) { return stone * skinMelted_(spot, n0, r, by, tone, hollow, high) / max(r.stone, vec3f(1e-3)); }
  var c: vec3f = stone;
  // (What tells one stain from the next: ragged at every size, and by how it stands.)
  let ragged: f32 = 0.2 * (by.mid - 0.5) + 0.24 * (by.some - 0.5) + 0.12 * (by.grain - 0.5);
  // Clay film: brown, in the hollows first, thick by its floor and on what lies flat.
  let marks: vec4f = rockMarks(spot + 3.0 * r.own, 0.55);
  let film: f32 = smoothstep(0.42, 0.58, 0.55 * marks.z + 0.45 * marks.w + 0.8 * hollow + 0.3 * tone + 0.25 * max(n0.y, 0.0) + ragged);
  c = mix(c, vec3f(0.42, 0.29, 0.17) * (0.8 + 0.5 * by.mid + 0.6 * tone), 0.78 * film);
  // Iron: ochre to rust, metres wide, ragged by the relief; and black film where the air is wet, on its roof most.
  let rusts: f32 = smoothstep(0.49, 0.62, rockRelief(spot.zxy + 5.0 * r.own, 0.21).x - 0.22 * hollow + 0.7 * ragged + 0.12 * (r.iron - 0.5));
  c = mix(c, mix(vec3f(0.6, 0.43, 0.24), vec3f(0.47, 0.27, 0.15), smoothstep(0.35, 0.65, marks.w)) * (0.75 + 0.5 * high + 0.8 * tone), 0.6 * rusts);
  let dark: f32 = smoothstep(0.6, 0.67, rockRelief(spot.yzx - 9.0 * r.own, 0.33).x + 0.06 * max(-n0.y, 0.0) + 0.7 * hollow + 0.3 * tone + 1.3 * ragged);
  c = mix(c, c * vec3f(0.5, 0.48, 0.48), 0.6 * dark);
  // Where water seeps out of a joint it runs down the bed under it and leaves what it held: white lime, or black; straight down, thinner the farther.
  // (A soft noise cut at a level, drawn out far along its fall: no band can wave.)
  let fell: vec3f = spot * vec3f(1.0, 0.045, 1.0) + 31.0 * r.own;
  let runs: f32 = rockRelief(fell, 1.6).x + 0.45 * (rockRelief(fell.zxy, 6.5).x - 0.5) + 0.5 * ragged;
  let seeps: f32 = smoothstep(0.5, 0.6, runs - 0.16 * smoothstep(0.1, 1.6, r.over)) * (1.0 - smoothstep(0.35, 0.75, abs(n0.y))) * smoothstep(0.0, 0.05, r.over);
  let white_: f32 = smoothstep(0.45, 0.55, rockRelief(spot.zxy - 3.0 * r.own, 0.19).x + 0.25 * (r.wet - 0.5));
  c = mix(c, mix(c * 0.5, vec3f(0.74, 0.71, 0.64) * (0.85 + 0.6 * tone), white_), 0.7 * seeps);
  // Its sharp edges rubbed bare and pale, or crusted white.
  let bare: f32 = smoothstep(0.14, 0.3, tone) * smoothstep(0.3, 0.6, high + 0.3 * by.mid);
  c = mix(c, r.stone * 1.25 + 0.06, 0.55 * bare);
  return c;
}
// A tube's lava: near black where it froze, its rust, ochre and cream in stripes down it, ragged and speckled; bare grey rock, holed, where it broke.
fn skinMelted_(spot: vec3f, n0: vec3f, r: Rocky_, by: Near_, tone: f32, hollow: f32, high: f32) -> vec3f {
  let ragged: f32 = 0.12 * (by.mid - 0.5) + 0.22 * (by.some - 0.5) + 0.3 * (by.grain - 0.5) + 0.5 * tone - 0.15 * hollow;
  // (Straight down its walls, a hand to a metre wide; its floor has none.)
  let fell: vec3f = spot * vec3f(1.0, 0.05, 1.0) + 31.0 * r.own;
  let falls: f32 = 1.0 - smoothstep(0.3, 0.7, n0.y);
  let stripes: f32 = 0.6 * rockRelief(fell, 0.9).x + 0.4 * rockRelief(fell.zxy, 3.1).x;
  let narrow: f32 = rockRelief(fell.yzx, 4.3).x;
  var c: vec3f = r.stone * (1.0 + 1.3 * tone + 0.5 * (by.mid - 0.5) + 0.5 * (by.some - 0.5)) * mix(0.75, 1.3, rockNumber(vec2f(r.bed, 5.0 + 91.0 * r.own)));
  c *= mix(vec3f(0.94, 0.98, 1.03), vec3f(1.12, 1.0, 0.86), smoothstep(0.4, 0.6, by.mid));
  let rust: f32 = falls * smoothstep(0.47, 0.63, stripes + ragged);
  c = mix(c, mix(vec3f(0.17, 0.085, 0.05), vec3f(0.27, 0.17, 0.085), smoothstep(0.35, 0.65, narrow)) * (0.8 + 1.1 * tone + 0.5 * high), 0.45 * rust);
  let pale: f32 = falls * smoothstep(0.5, 0.66, 0.55 * rockRelief(fell + 7.0, 1.3).x + 0.45 * narrow + 1.3 * ragged);
  c = mix(c, vec3f(0.36, 0.335, 0.29) * (0.8 + 1.0 * tone), 0.4 * pale);
  let bare: f32 = smoothstep(0.14, 0.3, tone) * smoothstep(0.3, 0.6, high + 0.3 * by.mid);
  return mix(c, r.stone * 1.7, 0.5 * bare);
}
// The colour of stone that dripped.
fn skinGrown_(spot: vec3f, r: Rocky_, broad: f32, by: Near_, tone: f32) -> vec3f {
  // (Ivory to rust, in straight streaks down it; grey with clay here and there.)
  let run: f32 = rockRelief(spot * vec3f(1.0, 0.07, 1.0), 9.0).x;
  let old: f32 = rockRelief(spot * vec3f(1.0, 0.3, 1.0) + 13.0 * r.own, 1.6).x;
  var c: vec3f = mix(vec3f(0.62, 0.55, 0.44), vec3f(0.44, 0.28, 0.16), smoothstep(0.35, 0.65, 0.6 * old + 0.4 * run + 0.5 * (r.iron - 0.5)));
  // (In streaks as well: in patches it was a cloud.)
  let clay: f32 = rockRelief(spot.zyx * vec3f(1.0, 0.05, 1.0) + 7.0 * r.own, 3.2).x;
  c = mix(c, vec3f(0.34, 0.27, 0.2), 0.7 * smoothstep(0.48, 0.62, 0.2 * broad + 0.55 * clay + 0.25 * by.some));
  return c * (0.9 + 0.5 * (run - 0.5) + 0.35 * (by.grain - 0.5) + 0.8 * tone);
}
// A place of its wall as it is seen: `spot` in the cave, m; `n0` its way out; `way` from the eye to it, `far` off; `lamp` the way to the lamp from it.
fn skin_(spot: vec3f, n0: vec3f, dx: vec3f, dy: vec3f, way: vec3f, far: f32, lamp: vec3f, r: Rocky_) -> Skin_ {
  let px: f32 = max(length(dx), length(dy));
  rockPx_ = px;
  skinBeds_ = r.first + BEDDED_;
  var w: vec3f = pow(abs(n0), vec3f(6.0));
  w /= w.x + w.y + w.z;
  let broad: vec4f = rockRelief(spot + 11.0 * r.own, 0.28);
  let mid: vec4f = rockRelief(spot + 7.0 * r.own, 1.4);
  let some: vec4f = rockRelief(spot.yzx + 5.0 * r.own, 5.2);
  let flat_: f32 = abs(n0.y);
  // Its bed's picture; in patches some metres wide another, beginning where that stands higher.
  // (Always from the first towards the second, so far: taken in turns, whichever was the more there, they met in a ragged step.)
  var one: vec3f = skinOf_(r, 3.0);
  var two: vec3f = skinOf_(r, 41.0);
  var turns: f32 = (broad.x + 0.25 * (mid.x - 0.5) - 0.55) / 0.05;
  // (Its floor: clay and broken stone.)
  let lies: f32 = (n0.y + 0.35 * (mid.x - 0.5) - 0.62) / 0.08;
  let floor_: f32 = (1.0 - r.grown) * smoothstep(-1.0, 1.0, lies);
  if (lies > -1.0 && r.grown < 0.5) {
    one = select(one, two, turns > 0.0);
    two = vec3f(0.0, 0.0, r.first + STREWN_);
    turns = lies;
  }
  if (r.grown > 0.5) { one = vec3f(0.0, 0.0, r.first + GRAIN_); two = one; turns = -1.0; }
  let main_: vec3f = select(one, two, turns > 0.0);
  // The look followed into it, down to where it meets its height: by the side it faces most, less where two meet; near alone.
  let side: i32 = select(select(2, 1, w.y > w.x && w.y > w.z), 0, w.x > w.y && w.x >= w.z);
  let ways: mat2x3f = skinWays_(side);
  let most: f32 = max(w.x, max(w.y, w.z));
  let deep: f32 = SKIN_DEEP_ * (1.0 - r.grown) * smoothstep(0.5, 0.85, most) * (1.0 - smoothstep(7.0, 13.0, far)) * select(1.0, smoothstep(0.4, 1.0, abs(turns)), one.z != two.z);
  var q: vec3f = spot;
  if (deep > 0.001) { q = skinInto_(spot, n0, way, deep, side, main_, dx, dy); }
  var three: Three_ = skinThree_(q, w, main_, SKIN_WIDE_, dx, dy);
  var second: f32 = step(0.0, turns);
  if (abs(turns) < 1.0 && one.z != two.z) {
    let other: Three_ = skinThree_(q, w, select(two, one, turns > 0.0), SKIN_WIDE_, dx, dy);
    let higher: f32 = (other.told.y - three.told.y) * select(1.0, -1.0, turns > 0.0);
    second = smoothstep(-0.3, 0.3, turns * (1.0 + 0.3) + 1.2 * higher * (1.0 - abs(turns)));
    let v: f32 = select(second, 1.0 - second, turns > 0.0);
    three = Three_(mix(three.told, other.told, v), mix(three.climb, other.climb, v));
  }
  // (Where it really is, as deep as it lies, and which way that looks: laid on the wall's own face, what is fine ran in streaks down every steep side.)
  let at: vec3f = q + n0 * deep * (three.told.y - 0.55);
  let leans: vec3f = normalize(n0 - 0.8 * (three.climb - n0 * dot(three.climb, n0)));
  var near_: vec3f = pow(abs(leans), vec3f(4.0));
  near_ /= near_.x + near_.y + near_.z;
  // Its grain, a fifth as wide: what is left to see with one's nose on it.
  let close: f32 = 1.0 - smoothstep(0.002, 0.007, px);
  var tiny: Three_ = Three_(vec2f(0.5), vec3f(0.0));
  if (close > 0.0) { tiny = skinThree_(at, near_, vec3f(0.3, 0.7, r.first + GRAIN_), 0.43, dx, dy); }
  // (And once between the two, a finger's to a hand's relief: without it a face was plaster from an arm's length.)
  let between: f32 = (1.0 - r.grown) * (1.0 - smoothstep(0.004, 0.012, px));
  var pitted: Three_ = Three_(vec2f(0.5), vec3f(0.0));
  if (between > 0.0) { pitted = skinThree_(at, near_, vec3f(0.8, 0.1, r.first + GRAIN_), 1.57, dx, dy); }
  let grain: vec4f = rockRelief(at, 55.0);
  let sand: vec4f = rockRelief(at.zxy, 290.0);
  let flecks: vec4f = rockMarks(at, 26.0);
  // And three times as wide: what one sees of it from across a hall.
  let wide: Three_ = skinThree_(spot.zyx + 1.3, w.zyx, vec3f(0.6, 0.2, r.first + BROKEN_), 6.9, dx.zyx, dy.zyx);
  let high: f32 = three.told.y;
  // (Cups are told by the light on them: their colour going with their depth drew a pale net over the wall from a few metres off.)
  let cupped: f32 = (1.0 - r.grown) * mix(step(one.z - r.first, 0.5), step(two.z - r.first, 0.5), second);
  let tone: f32 = (three.told.x - 0.5) * mix(1.0, 0.4, cupped);
  let hollow: f32 = (0.5 - high) * mix(1.0, 0.3, cupped);

  // Its joints: an open crack here and there, crumbled.
  let joint: f32 = min(abs(r.under), abs(r.over)) + 0.03 * (mid.x - 0.5) + 0.05 * (high - 0.5);
  let crack: f32 = (1.0 - flat_) * (1.0 - r.grown) * (1.0 - smoothstep(0.0, 0.02 + px, joint)) * smoothstep(0.46, 0.62, rockRelief(spot, 0.7).x);

  var climb: vec3f = three.climb * (1.0 - 0.75 * r.grown) + 0.55 * close * tiny.climb + 0.7 * between * pitted.climb + 0.45 * (grain.yzw - 0.5) * close + 0.12 * (mid.yzw - 0.5);
  climb += (1.0 - r.grown) * (0.5 * (1.0 - floor_) * (1.0 - 0.8 * between) * wide.climb.zyx + close * 0.55 * (sand.yzw - 0.5));
  // (What dripped grew in rings, a finger apart, never quite level.)
  climb += r.grown * (0.5 * (rockRelief(spot * vec3f(0.15, 1.0, 0.15), 22.0).yzw - 0.5) + (0.8 * (rockRelief(spot * vec3f(1.0, 0.1, 1.0), 12.0).yzw - 0.5) + 0.7 * (rockRelief(spot * vec3f(1.0, 0.07, 1.0), 4.5).yzw - 0.5)) * vec3f(1.0, 0.1, 1.0));
  climb -= n0 * dot(climb, n0);
  // (Water lies over the small of it.)
  let wetter: f32 = smoothstep(0.62 - 0.35 * r.wet, 0.8 - 0.35 * r.wet, rockRelief(spot + 21.0 * r.own, 0.24).x + 0.25 * r.grown + 0.2 * (0.5 - high));
  let n: vec3f = normalize(n0 + r.turned - climb * mix(1.0, 0.8, wetter));

  // Its stone: each bed its own grey, warmer and cooler in wide patches.
  let bedTone: f32 = rockNumber(vec2f(r.bed, 5.0 + 91.0 * r.own));
  var c: vec3f = r.stone * mix(0.72, 1.12, bedTone) * mix(vec3f(0.94, 0.97, 1.0), vec3f(1.08, 1.0, 0.86), smoothstep(0.36, 0.62, broad.x + 0.3 * (mid.x - 0.5) + 0.2 * (some.x - 0.5)));
  c *= 1.0 + 1.1 * tone + 0.6 * close * (tiny.told.x - 0.5) + 0.7 * between * (pitted.told.x - 0.5) + 0.35 * (grain.x - 0.5) + 0.45 * close * (sand.x - 0.5) + 0.3 * (some.x - 0.5) + 0.35 * (wide.told.y - 0.5);
  c *= 1.0 - 0.3 * close * smoothstep(0.55, 0.9, flecks.x);
  // (Its pits hold dirt: lit from beside one's eye, its relief alone is not seen.)
  c *= max(1.0 + 1.5 * between * (pitted.told.y - 0.42) + 1.1 * close * (tiny.told.y - 0.42), 0.3);
  c = skinStained_(c, spot, n0, r, Near_(mid.x, some.x, grain.x), tone, hollow, high);
  c *= 1.0 - 0.75 * crack;

  // (At its root the rock's own colour: cut off from it at one line, it seemed to hang in the air.)
  if (r.grown > 0.5) { c = mix(skinGrown_(spot, r, broad.x, Near_(mid.x, some.x, grain.x), tone), c, 0.9 * r.rooted); }
  // Wet in patches, and where it drips: darker, and it shines.
  let wet: f32 = wetter;
  c *= 1.0 - 0.38 * wet;
  // Its hollows see less of all that falls on it, and what stands before them stops the lamp.
  // (Cups less: across a hall their rims drew a pale net.)
  let shade: f32 = mix(mix(0.3, 0.8, cupped), 1.0, smoothstep(0.05, 0.6, high)) * mix(0.7, 1.0, smoothstep(0.2, 0.6, wide.told.y)) * (1.0 - 0.7 * crack) * (1.0 - 0.45 * r.rooted);
  var lit: f32 = mix(0.62, 1.0, smoothstep(0.1, 0.5, high));
  if (deep > 0.001) { lit *= skinPast_(q, n0, lamp, vec2f(deep, high), side, main_, dx, dy); }
  return Skin_(c, n, high, mix(0.82, 0.55, wet) + 0.1 * (grain.x - 0.5), shade, lit * (1.0 - 0.8 * crack));
}
