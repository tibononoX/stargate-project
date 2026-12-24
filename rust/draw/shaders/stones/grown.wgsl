//! uses: bound, made/blocks, made/strewn, stones/faced, stones/kinds

// What grows on a stone (docs/plant-maker-plan/23-rocks-painted-better.md): its lichens in crusts, its world's two mosses. Their pictures are the first of those
// its world's stones wear, where anything grows: its common crust, its rarer one; its moss in mats, in tufts (desk/src/dress.rs `LIFE`).
// How wide the picture of its lichens is laid, m; of its moss: its shoots are seen.
const CRUST_WIDE_: f32 = 0.8;
const MOSS_WIDE_: f32 = 0.55;
// A colour in one number (desk/src/dress.rs `in_one`).
fn unpacked_(told: f32) -> vec3f {
  let c: i32 = i32(told);
  return vec3f(f32(c & 255), f32((c >> 8u) & 255), f32((c >> 16u) & 255)) / 255.0;
}
// Its world's moss from afar, its mats and its tufts together.
fn mossFar_(kind: i32) -> vec3f { return 0.6 * (unpacked_(stoneTold_(kind, 5).w) + unpacked_(stoneTold_(kind, 6).w)); }

// A moss's picture there: its tone, how high it stands, how it climbs. Laid from above, from its sides where it is steep (`w`), the higher over the lower: it
// runs on over the stone's edges.
struct Turf_ {
  tone: f32,
  high: f32,
  climb: vec3f,
}
fn turfOf_(o: On_, w_in: vec3f, by: vec2f, layer: i32) -> Turf_ {
  var w: vec3f = w_in;
  var all: f32 = 0.0;
  var t: Turf_ = Turf_(0.0, 0.0, vec3f(0.0));
  for (var k: i32 = 0; k < 3; k++) {
    if (w[k] <= 0.0) {
      continue;
    }
    let u: vec3f = select(select(vec3f(1.0, 0.0, 0.0), vec3f(0.8, 0.0, 0.6), k == 1), vec3f(0.0, 0.0, 1.0), k == 0);
    let v: vec3f = select(vec3f(0.0, 1.0, 0.0), vec3f(-0.6, 0.0, 0.8), k == 1);
    let s: Side_ = sideOf_(o.at, o.dx, o.dy, u, v, by + 0.37 * f32(k), layer, MOSS_WIDE_);
    let g: f32 = w[k] * exp(9.0 * (facedHigh_ - 0.5));
    all += g;
    t.tone += g * s.tone;
    t.high += g * facedHigh_;
    t.climb += g * s.climb;
  }
  return Turf_(t.tone / all, t.high / all, t.climb / all);
}
// Moss on it: on its tops, on its shaded side, and first in what is hollow there; its world's two, a few hands wide each, some stones with more of the one, some
// of the other. A picture's height says which shoot or which tuft comes first, so that at its rim they stand alone on the stone.
fn mossed_(kind: i32, c_in: vec3f, o: On_, n: ptr<function, vec3f>, n0: vec3f, much: f32, q: vec3f, near: vec4f, ready: f32, faces: vec3f, own: f32) -> vec3f {
  // (How much of it is under moss there: 0 none, 1 all.)
  let share: f32 = min((ready - 0.97 + 0.95 * much + 0.2 * clamp(0.5 - facedHigh_, -0.12, 0.12)) / 0.34, 1.2);
  if (share <= 0.0) {
    return c_in;
  }
  let by: vec2f = vec2f(fract(own * 19.1), fract(own * 3.3));
  var w: vec3f = pow(abs(n0), vec3f(4.0));
  w = max(w / max(w.x, max(w.y, w.z)) - 0.12, vec3f(0.0));
  // Which of the two: 0 its mat, 1 its tufts; between them the higher.
  var round_: f32 = clamp(0.5 + 5.0 * (rockRelief(q + 7.0, 4.0).x - 0.5) + 0.9 * (fract(own * 11.3) - 0.5), 0.0, 1.0);
  var t: Turf_ = Turf_(0.0, 0.0, vec3f(0.0));
  if (round_ < 1.0) { t = turfOf_(o, w, by, 2); }
  if (round_ > 0.0) {
    let u: Turf_ = turfOf_(o, w, by.yx, 3);
    round_ = clamp((round_ - 0.5 + 1.4 * (u.high - t.high) + 0.5 * (near.x - 0.5)) * 6.0 + 0.5, 0.0, 1.0);
    t = Turf_(mix(t.tone, u.tone, round_), mix(t.high, u.high, round_), mix(t.climb, u.climb, round_));
  }
  let in_: f32 = t.high - 1.0 + 1.12 * share;
  let soft: f32 = clamp(8.0 * max(length(o.dx), length(o.dy)), 0.02, 0.35);
  let on: f32 = smoothstep(-soft, soft, in_);
  // (It stands out of the stone: its shade lies round it.)
  let c: vec3f = c_in * (1.0 - 0.24 * smoothstep(-0.2, 0.0, in_) * (1.0 - on));
  if (on <= 0.0) {
    return c;
  }
  // Dark and of its own hue between its shoots, paler at their tips; lighter and darker in broad lumps, thinner at its rim; more golden the more sun it has.
  let moss: vec3f = mix(unpacked_(stoneTold_(kind, 5).w), unpacked_(stoneTold_(kind, 6).w), round_) * (0.9 + 0.2 * fract(own * 29.7));
  let x: f32 = t.tone + 0.12 * (smoothstep(0.0, 0.5, in_) - 0.6) + 0.3 * (near.x - 0.5);
  let light: f32 = dot(moss, vec3f(0.3, 0.55, 0.15));
  let sunny: f32 = clamp(faces.x * (0.55 + 0.45 * faces.y) - 0.8 * faces.z, 0.0, 1.0);
  let deep: vec3f = 0.42 * mix(moss, moss * moss / max(light, 1e-3), 0.7);
  let pale: vec3f = 1.32 * mix(moss, light * vec3f(1.14, 1.02, 0.6), 0.06 + 0.22 * sunny);
  let own_: vec3f = mix(mix(deep, 0.95 * moss, smoothstep(0.08, 0.42, x)), pale, smoothstep(0.4, 0.84, x));
  let aslant: mat3x3f = mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  let up: vec3f = 1.4 * t.climb + 0.55 * (near.yzw - 0.5) * aslant;
  *n = normalize(mix((*n), normalize(n0 - up + n0 * dot(n0, up)), on));
  return mix(c, own_, on);
}

// Its lichens there (`grows`: how much of them it bears), on its colour and on its way out `n`: `stone` its own colour, `marks` two of its marks there, `up` how much it
// faces up.
fn crusted_(kind: i32, c_in: vec3f, o: On_, n: ptr<function, vec3f>, stone: vec3f, grows: f32, marks: vec2f, up: f32, own: f32) -> vec3f {
  let px: f32 = max(length(o.dx), length(o.dy));
  // Crusts in companies, the biggest in the middle of each, fewer where it chipped and where another side of the picture begins.
  let p: vec2f = vec2f(dot(o.at, facedU_), dot(o.at, facedV_)) / CRUST_WIDE_ + vec2f(fract(own * 13.7), fract(own * 5.9));
  let x: vec2f = vec2f(dot(o.dx, facedU_), dot(o.dx, facedV_)) / CRUST_WIDE_;
  let y: vec2f = vec2f(dot(o.dy, facedU_), dot(o.dy, facedV_)) / CRUST_WIDE_;
  let one: vec4f = lookBy_u_looks(vec3f(p, 0.0), x, y);
  let two: vec4f = lookBy_u_looks(vec3f(p + 0.41, 1.0), x, y);
  let often: f32 = grows * smoothstep(0.34, 0.66, marks.y) * (0.85 + 0.15 * up) * facedFree_ * (1.0 - 0.7 * facedChip_);
  let soft: f32 = clamp(10.0 * px, 0.015, 0.4);
  let light: f32 = 0.45 + 0.6 * dot(stone, vec3f(0.34));
  // The common one: a dark line round it if it is the map lichen, yellow-green; else its rim paler, and it a little darker than a pale stone.
  let hue: vec3f = stoneTold_(kind, 5).xyz;
  let in1: f32 = one.y - 1.0 + min(2.6 * often, 0.94);
  let on1: f32 = smoothstep(-soft, soft, in1);
  let rim1: f32 = 1.0 - smoothstep(0.03, 0.09 + soft, in1);
  var c: vec3f = mix(c_in, hue * light * (0.5 + 0.6 * one.x) * mix(1.0, select(1.28, 0.42, hue.z < 0.6 * hue.y), rim1), 0.88 * on1);
  // The rarer: rosettes, most where birds sit.
  let in2: f32 = two.y - 1.0 + min(2.4 * often * smoothstep(0.5, 0.72, marks.x + 0.12 * up), 0.94);
  let on2: f32 = smoothstep(-soft, soft, in2);
  c = mix(c, stoneTold_(kind, 6).xyz * light * (0.6 + 0.8 * two.x), 0.9 * on2);
  // (They stand a little out of the stone: their rims catch the light.)
  let k1: f32 = 0.7 * on1 * (1.0 - on2) * rim1;
  let k2: f32 = 1.1 * on2 * (1.0 - smoothstep(0.03, 0.2 + soft, in2));
  let climb: vec3f = (k1 * (one.z - 0.5) + k2 * (two.z - 0.5)) * facedU_ + (k1 * (one.w - 0.5) + k2 * (two.w - 0.5)) * facedV_;
  *n = normalize((*n) - climb + (*n) * dot((*n), climb));
  return c;
}
