//! uses: bound, made/blocks, made/strewn, stones/kinds

// A stone wearing a picture of its rock (docs/plant-maker-plan/23-rocks-painted-better.md): as it broke, each flat side its own piece of it up to the very edge, or
// worn, laid from three sides; its beds straight planes through it; its edges chipped and rubbed. Which picture, by its kind's last row (stones/kinds):
// Its world's pictures of them, a layer each (draw/src/looks.rs): a tone, how high it stands, how it climbs across and up.
@group(3) @binding(123) var u_looks: texture_2d_array<f32>;
fn look_u_looks(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_looks, paint, p.xy, i32(p.z + 0.5), lod); }
fn lookBy_u_looks(p: vec3f, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_looks, paint, p.xy, i32(p.z + 0.5), dx, dy); }

// Where one is on it, m, and how that changes from one of the screen's points to the next, across and down; how deep in its beds, m, and the same of that; how fast
// what tells how much of an edge it is changes; its side's own way out, the same all over it (none: it is worn).
struct On_ {
  at: vec3f,
  dx: vec3f,
  dy: vec3f,
  bed: vec3f,
  rim: vec2f,
  side: vec3f,
}
// Its picture's layer (none: it has none yet), by its kind's own or, on some of them, by `chance`, its other one.
fn faceOf_(kind: i32, chance: f32) -> i32 {
  let row: vec4f = stoneTold_(kind, 9);
  return i32(round(select(row.x, row.y, fract(chance * 61.7) < row.z)));
}
// How its rock is painted: worn; in lumps, round all over, no flat face: laid from three sides broken too (by its way out, which turns all along it, the picture folded in
// on itself), where two sides meet the one that stands higher shows, or two pebbles would show through each other; with a brown rind, where its picture's tone is some
// 0.64 and its bare core's some 0.36; how it lies in layers, straight through the stone: 0 not at all, 1 as sandstone, 2 as limestone, 3 as slate, 4 as gneiss in
// bands, 5 as gneiss with eyes (desk/src/dress.rs `row`).
struct Rock_ {
  worn: bool,
  lumps: bool,
  rind: bool,
  beds: i32,
}
fn rockOf_(kind: i32) -> Rock_ {
  let how: i32 = i32(stoneTold_(kind, 9).w + 0.5);
  return Rock_((how & 1) == 1, (how & 2) == 2, (how & 4) == 4, how >> 3u);
}
// How high the picture last read stands there.
var<private> facedHigh_: f32 = 0.5;
// The side what grows on it is laid from there, by two ways of the stone's; how far that is from where another side begins, 0 to 1; how much of a chip it is.
var<private> facedU_: vec3f = vec3f(1.0, 0.0, 0.0);
var<private> facedV_: vec3f = vec3f(0.0, 1.0, 0.0);
var<private> facedFree_: f32 = 1.0;
var<private> facedChip_: f32 = 0.0;
// How wide a picture is laid, m: a stone is seen from nearer than the ground, whose is 1.7 m.
const FACED_WIDE_: f32 = 1.1;

struct Side_ {
  tone: f32,
  climb: vec3f,
}
// A picture laid on it from one side, along two ways of the stone's: its tone there, how it climbs.
fn sideOf_(at: vec3f, dx: vec3f, dy: vec3f, u: vec3f, v: vec3f, by: vec2f, layer: i32, wide: f32) -> Side_ {
  let p: vec2f = vec2f(dot(at, u), dot(at, v)) / wide + by;
  let t: vec4f = lookBy_u_looks(vec3f(p, f32(layer)), vec2f(dot(dx, u), dot(dx, v)) / wide, vec2f(dot(dy, u), dot(dy, v)) / wide);
  facedHigh_ = t.y;
  return Side_(t.x, 2.0 * (t.z - 0.5) * u + 2.0 * (t.w - 0.5) * v);
}
// One layer after another, each so thick, m, its own tone, higher or lower than the next, `sharp` how wide its edge: its tone about 0; how fast it climbs there,
// a metre, were the highest 1 m over the lowest. Gone before the screen's points (`px`) are too wide for it.
fn layer_(b: f32, thick: f32, sharp: f32, own: f32, px: f32) -> vec2f {
  let x: f32 = b / thick + 31.0 * own;
  let id: f32 = floor(x);
  let e: f32 = clamp(max(sharp, 1.5 * px / thick), 0.05, 1.0);
  let t: f32 = clamp((x - id - 1.0 + e) / e, 0.0, 1.0);
  let here: f32 = rockNumber(vec2f(id, floor(own * 97.0)));
  let next: f32 = rockNumber(vec2f(id + 1.0, floor(own * 97.0)));
  return (1.0 - smoothstep(0.3, 0.8, px / thick)) * vec2f(mix(here, next, t * t * (3.0 - 2.0 * t)) - 0.5, (next - here) * 6.0 * t * (1.0 - t) / (e * thick));
}
// A gneiss's eyes there: pale lenses two to five centimetres long, along its bands, a row of them to each few centimetres of its depth `b`, `up` how that climbs on
// the face `f`: how much of one, 0 to 1 at its middle; how fast that climbs.
fn eyes_(at: vec3f, b: f32, up: vec3f, f: vec3f, own: f32) -> Side_ {
  let deep: f32 = b / 0.032 + 17.0 * own;
  let row: f32 = floor(deep);
  let way: vec3f = vec3f(0.8, 0.0, 0.6);
  let side: vec3f = vec3f(-0.6, 0.0, 0.8);
  let p: vec2f = vec2f(dot(at, way), dot(at, side)) / 0.075 + 7.0 * vec2f(rockNumber(vec2f(row, 3.0)), rockNumber(vec2f(row, 11.0)));
  let from_: vec2f = floor(p - 0.5);
  var most: Side_ = Side_(0.0, vec3f(0.0));
  for (var k: i32 = 0; k < 4; k++) {
    let cell: vec2f = from_ + vec2f(f32(k & 1), f32(k >> 1u));
    let one: f32 = rockNumber(cell + row * vec2f(13.0, 29.0));
    let two: f32 = rockNumber(cell.yx + row * vec2f(31.0, 7.0));
    if (one > 0.75) {
      continue;
    }
    let long_: f32 = mix(0.012, 0.03, fract(one * 23.0));
    let thick: f32 = 0.38 * long_;
    let d: vec2f = (p - cell - 0.5 - 0.4 * (vec2f(two, fract(two * 17.0)) - 0.5)) * 0.075;
    let h: f32 = (deep - row - 0.5) * 0.032 - 0.008 * (fract(two * 41.0) - 0.5);
    let in_: f32 = 1.0 - dot(d, d) / (long_ * long_) - h * h / (thick * thick);
    if (in_ > most.tone) {
      let on: vec3f = (d.x * (way - f * dot(way, f)) + d.y * (side - f * dot(side, f))) / (long_ * long_);
      most = Side_(in_, -2.0 * (on + h / (thick * thick) * up));
    }
  }
  return most;
}
// All its layers there, on a face `f` out: straight planes through the stone, so that they run on round its corners.
fn layers_(o: On_, f: vec3f, own: f32, beds: i32) -> Side_ {
  let across: vec3f = cross(o.dy, f);
  let along: vec3f = cross(f, o.dx);
  let all: f32 = dot(o.dx, across);
  let px: f32 = max(length(o.dx), length(o.dy));
  if (abs(all) < 1e-14) {
    return Side_(0.0, vec3f(0.0));
  }
  let up: vec3f = (across * o.bed.y + along * o.bed.z) / all;
  let b: f32 = o.bed.x;
  if (beds == 1) {
    // Sandstone: thin layers within thick beds, in some of these aslant, as a dune or a river's bed laid them.
    let wide: vec2f = layer_(b, 0.13, 0.1, own, px);
    let lean: f32 = select(0.0, 0.36, rockNumber(vec2f(floor(b / 0.13 + 31.0 * own), 5.0)) < 0.4);
    let way: vec3f = vec3f(0.8, 0.0, 0.6);
    let thin: vec2f = layer_(b + lean * dot(o.at, way), 0.015, 0.3, fract(own * 3.7), px);
    return Side_(0.13 * wide.x + 0.17 * thin.x, 0.006 * wide.y * up + 0.0016 * thin.y * (up + lean * (way - f * dot(way, f))));
  }
  if (beds == 2) {
    let wide: vec2f = layer_(b, 0.19, 0.06, own, px);
    let thin: vec2f = layer_(b, 0.047, 0.2, fract(own * 3.7), px);
    return Side_(0.07 * wide.x + 0.05 * thin.x, 0.006 * wide.y * up + 0.0016 * thin.y * up);
  }
  if (beds > 3) {
    // Gneiss: light and dark by turns, wide bands and thin; or thin ones alone, with eyes along them.
    let wide: vec2f = layer_(b, 0.036, 0.2, own, px);
    let thin: vec2f = layer_(b, 0.01, 0.35, fract(own * 3.7), px);
    if (beds == 4) {
      return Side_(0.26 * (smoothstep(-0.16, 0.16, wide.x) - 0.5) + 0.13 * thin.x, (0.0012 * wide.y + 0.0009 * thin.y) * up);
    }
    let eye: Side_ = eyes_(o.at, b, up, f, own);
    let on: f32 = smoothstep(0.0, 0.3, eye.tone) * (1.0 - smoothstep(0.3, 0.9, px / 0.02));
    return Side_(mix(0.08 * wide.x + 0.17 * thin.x - 0.03, 0.12, on), 0.0009 * thin.y * up * (1.0 - on) + 0.0016 * on * eye.climb);
  }
  let wide: vec2f = layer_(b, 0.031, 0.14, own, px);
  let thin: vec2f = layer_(b, 0.0065, 0.4, fract(own * 3.7), px);
  return Side_(0.09 * wide.x + 0.15 * thin.x, 0.0024 * wide.y * up + 0.0011 * thin.y * up);
}
// The rim of a flat side there: that side's own way out, the way out at the edge itself, how far off the edge is and how wide the rim, m (0: it is in none).
// (That side's way out is told whole by its triangle's first corner: reckoned from how fast the way out turned across the rim, what lay on one a few of the
// screen's points wide came out as a comb.)
struct Rim_ {
  face: vec3f,
  mid: vec3f,
  off: f32,
  wide: f32,
}
fn rimOf_(o: On_, f: vec3f, n: vec3f, edge_: f32) -> Rim_ {
  let across: vec3f = cross(o.dy, f);
  let along: vec3f = cross(f, o.dx);
  let all: f32 = dot(o.dx, across);
  let face: vec3f = select(n, o.side, dot(o.side, o.side) > 0.5);
  if (abs(all) < 1e-14 || edge_ < 1e-4) {
    return Rim_(face, n, 1e3, 0.0);
  }
  let steep: f32 = length(across * o.rim.x + along * o.rim.y) / abs(all);
  if (steep < 0.5) {
    return Rim_(face, n, 1e3, 0.0);
  }
  return Rim_(face, normalize(face + (n - face) / max(edge_, 0.2)), (1.0 - edge_) / steep, 1.0 / steep);
}
// Chips off an edge, a cell each of `size` m, so many of them there: how far within one, m, bitten in from the edge as a shell is; how it leans.
struct Chip_ {
  in_: f32,
  lean: vec3f,
}
fn chipsOf_(at: vec3f, rim: Rim_, own: f32, size: f32, many: f32) -> Chip_ {
  let p: vec3f = at / size + 31.0 * vec3f(own, fract(own * 5.3), fract(own * 17.9));
  let from_: vec3f = floor(p - 0.5);
  var most: Chip_ = Chip_(-1.0, vec3f(0.0));
  // (None where the two sides are all but one: there is no edge to break.)
  let sharp: f32 = smoothstep(0.03, 0.14, 1.0 - dot(rim.face, rim.mid));
  if (sharp <= 0.0) {
    return most;
  }
  for (var k: i32 = 0; k < 8; k++) {
    let cell: vec3f = from_ + vec3f(f32(k & 1), f32((k >> 1u) & 1), f32(k >> 2u));
    let a: f32 = rockNumber(cell.xy + cell.z * vec2f(13.0, 29.0));
    if (a > many) {
      continue;
    }
    let b: f32 = rockNumber(cell.yz + cell.x * vec2f(31.0, 7.0));
    let c: vec3f = vec3f(b, fract(b * 23.0), fract(b * 71.0)) - 0.5;
    let away: vec3f = (p - cell - 0.5 - 0.5 * c) * size;
    let r: f32 = size * mix(0.4, 0.75, fract(b * 47.0));
    let deep: f32 = sharp * min(size * mix(0.14, 0.42, fract(a * 37.0)), 0.9 * rim.wide);
    let in_: f32 = deep * (1.0 - dot(away, away) / (r * r)) - rim.off;
    if (in_ > most.in_) {
      most = Chip_(in_, 0.6 * c - 0.45 * away / r);
    }
  }
  return most;
}
// Its own colour there, before what lies on it, and how its relief climbs, along the stone's own axes: `n` its way out, `own` its own number, `edge_` how much of
// an edge it is, `fresh` how pale its breaks are, `wide` its broad swells there.
struct Faced_ {
  colour: vec3f,
  climb: vec3f,
}
fn facedStone_(kind: i32, layer: i32, o: On_, n: vec3f, stone: vec3f, own: f32, edge_: f32, fresh: f32, wide: vec4f) -> Faced_ {
  let broad: f32 = wide.x;
  let rock: Rock_ = rockOf_(kind);
  let at: vec3f = o.at;
  let dx: vec3f = o.dx;
  let dy: vec3f = o.dy;
  let by: vec2f = vec2f(fract(own * 7.31), fract(own * 23.17));
  let px: f32 = max(length(dx), length(dy));
  var s: Side_ = Side_(0.0, vec3f(0.0));
  var f: vec3f = normalize(cross(dx, dy));
  f = select(f, -f, dot(f, n) < 0.0);
  // The way out it is lit by; how much of its edge is rubbed.
  var lit: vec3f = n;
  var rubbed_: f32 = 0.0;
  let all_: bool = rock.worn || rock.lumps;
  if (!all_) {
    // Broken: each flat face its own piece of it, turned its own way, up to the very edge, where the next one's begins; sharp there, but where chips are off it.
    // (Laid by its side's own way out: by the rim's, which turns, or from three sides there, a strip of another piece ran along every edge.)
    let rim: Rim_ = rimOf_(o, f, n, edge_);
    let u0: vec3f = normalize(cross(select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(rim.face.y) > 0.8), rim.face));
    let turn: f32 = 2.7 * rim.face.x + 1.9 * rim.face.z + 6.2832 * own;
    facedU_ = cos(turn) * u0 + sin(turn) * cross(rim.face, u0);
    facedV_ = cross(rim.face, facedU_);
    s = sideOf_(at, dx, dy, facedU_, facedV_, by, layer, FACED_WIDE_);
    // (Never quite flat: as broken rock is.)
    lit = normalize(rim.face - 0.2 * (wide.yzw - 0.5));
    if (rim.wide > 0.0) {
      var chip: Chip_ = chipsOf_(at, rim, own, 0.12, 0.5);
      let small: Chip_ = chipsOf_(at, rim, fract(own * 3.1), 0.045, 0.5);
      if (small.in_ > chip.in_) { chip = small; }
      facedChip_ = smoothstep(0.0, max(0.8 * px, 0.0012), chip.in_);
      lit = normalize(mix(lit, normalize(rim.mid + chip.lean), facedChip_));
      s.climb *= 1.0 - 0.4 * facedChip_;
      // (Between them its edge is rubbed, a thin line that comes and goes.)
      rubbed_ = smoothstep(0.03, 0.14, 1.0 - dot(rim.face, rim.mid)) * (1.0 - smoothstep(0.0012, 0.004 + px, rim.off)) * smoothstep(0.4, 0.6, broad + 0.5 * (s.tone - 0.5));
    }
  } else {
    // Round: from three sides, each where it faces.
    var w: vec3f = pow(abs(n), vec3f(6.0));
    w /= max(w.x, max(w.y, w.z));
    // (What grows on it from the one it faces most: laid over one another, two would show through each other.)
    facedU_ = select(select(vec3f(0.0, 0.0, 1.0), vec3f(0.8, 0.0, 0.6), w.y == 1.0), vec3f(1.0, 0.0, 0.0), w.z == 1.0);
    facedV_ = select(vec3f(0.0, 1.0, 0.0), vec3f(-0.6, 0.0, 0.8), w.y == 1.0);
    facedFree_ = 1.0 - smoothstep(0.45, 0.95, w.x + w.y + w.z - 1.0);
    var high: vec3f;
    let a: Side_ = sideOf_(at, dx, dy, vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), by, layer, FACED_WIDE_);
    high.x = facedHigh_;
    let b: Side_ = sideOf_(at, dx, dy, vec3f(0.8, 0.0, 0.6), vec3f(-0.6, 0.0, 0.8), by.yx, layer, FACED_WIDE_);
    high.y = facedHigh_;
    let c: Side_ = sideOf_(at, dx, dy, vec3f(1.0, 0.0, 0.0), vec3f(0.0, 1.0, 0.0), by + 0.37, layer, FACED_WIDE_);
    high.z = facedHigh_;
    // (Only from sides that face it well: the others' are drawn out long.)
    if (rock.lumps) { w = max(w - 0.2, vec3f(0.0)) * exp(12.0 * (high - 0.5)); }
    w /= w.x + w.y + w.z;
    s = Side_(w.x * a.tone + w.y * b.tone + w.z * c.tone, w.x * a.climb + w.y * b.climb + w.z * c.climb);
    facedHigh_ = dot(w, high);
  }
  var laid: Side_ = Side_(0.0, vec3f(0.0));
  if (rock.beds > 0) { laid = layers_(o, f, own, rock.beds); }
  let climb: vec3f = s.climb + select(1.0, 0.55, rock.worn) * laid.climb + n - lit / max(dot(n, lit), 0.3);
  // (About its own mean: as light as the rock it is, on the whole.)
  var d: f32 = s.tone - look_u_looks(vec3f(0.5, 0.5, f32(layer)), 9.0).x;
  let rind: f32 = smoothstep(0.38, 0.62, s.tone);
  // (Between the two, no paler and no darker line.)
  if (rock.rind) { d = (s.tone - mix(0.36, 0.64, rind)) * (1.0 - 2.4 * rind * (1.0 - rind)); }
  d += laid.tone;
  var c: vec3f = stone * (1.0 + 1.55 * d + 0.18 * (broad - 0.5));
  // Warmer and cooler in broad patches, as the game's.
  c *= mix(vec3f(1.05, 1.0, 0.93), vec3f(0.95, 1.0, 1.06), smoothstep(0.35, 0.6, broad));
  // Its hollows more of its own hue, its pale grains greyer: a grey world's rock stays grey.
  let grey: vec3f = vec3f(dot(c, vec3f(0.3, 0.55, 0.15)));
  c = max(mix(c, grey, 0.45 * smoothstep(0.04, 0.16, d) - 0.3 * (1.0 - smoothstep(-0.2, -0.04, d))), vec3f(0.0));
  if (rock.rind) { c *= mix(vec3f(0.86), vec3f(1.04, 0.87, 0.67), rind); }
  // Its edges paler where they are nicked, chipped or rubbed.
  let nicked: f32 = select(max(0.7 * facedChip_, 0.8 * rubbed_), edge_ * smoothstep(-0.05, 0.06, d + 0.2 * (broad - 0.5)), all_);
  return Faced_(mix(c, c * 1.14 + 0.02, fresh * nicked), climb);
}
