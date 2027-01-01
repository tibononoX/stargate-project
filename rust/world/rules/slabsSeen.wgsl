//! uses: lattice, made/inputs, rockWalls, sheet, slabs, sums, world

// Bare rock as a pixel sees it (rust-plan/20-the-ground, part 31): how much of the pixel is rock, by what its land's points tell (`pieceSlab_`), its edge torn; its cracks, each a line of its
// own; the ledges where thin sheets of it came away; its stains, its lichen in round pale spots. Whole for tens of metres in places, broken up fine in others. Parted in blocks by a net, each
// its own tone, it was a pavement (the owner, 2026-12-30: "too even, it's like a grid, doesn't look natural").

// What its cracks are at a place: how dark; how far off the edge of the nearest worth a side is, m, how wide that one, which side of it lies higher (-1 to 1) and which way it is; how much turf grows out of one.
struct SlabCracks_ { dark: f32, gap: f32, wide: f32, side: f32, out_: vec2f, turf: f32 }

// The cracks of one bearing. a: how many cells a sheet along it, b: across (whole numbers, so that its squares meet); many: how many of its cells have one, 0 to 1; vary: how wide they are there of
// their own width; widest: m. One a cell: where it lies, how long, how turned, bent once, thinning out to its ends; a few wide, most a hair.
fn slabSet_(it: ptr<function, SlabCracks_>, p: vec2f, a: vec2f, b: vec2f, salt: i32, many: f32, vary: f32, widest: f32, px: f32, beside: f32) {
  let la: f32 = SHEET_ / length(a);
  let lb: f32 = SHEET_ / length(b);
  let q: vec2f = vec2f(dot(a, p), dot(b, p)) / SHEET_;
  let o: vec2f = floor(q);
  // (Farther off than this it is not seen, nor asked for: passed over before its width is worked out.)
  let first: vec2i = slabCell_(a, b, o);
  let most: f32 = max((0.035 + widest) * vary + beside, 0.6 * px);
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let c: vec2f = o + vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let r: vec4f = sheetFour_(first + vec2i(i % 3 - 1, i / 3 - 1), salt);
    let on: f32 = many - r.w;
    if (on <= 0.0) {
      continue;
    }
    let s: f32 = fract(r.x * 17.3);
    let half_: f32 = la * (0.25 + 0.72 * s * sqrt(s));
    let u: f32 = (q.x - c.x - r.x) * la;
    let t: f32 = u / half_;
    if (abs(t) >= 1.0) {
      continue;
    }
    let turn: f32 = 1.5 * (fract(r.y * 29.7) - 0.5) * lb / half_;
    let bend: f32 = 0.5 * (fract(r.z * 13.1) - 0.5) * lb / half_;
    let v: f32 = (q.y - c.y - r.y) * lb - turn * u - bend * abs(u);
    if (abs(v) >= most) {
      continue;
    }
    let k: f32 = fract(r.z * 7.7);
    let w: f32 = (0.035 + widest * k * k * k) * sqrt(1.0 - t * t) * smoothstep(0.0, 0.12, on) * vary;
    let as_: f32 = max(w, 0.6 * px);
    (*it).dark = max((*it).dark, (1.0 - smoothstep(0.35 * as_, as_, abs(v))) * w / as_);
    let gap: f32 = max(0.0, abs(v) - w);
    if (w > 0.05 && gap < (*it).gap) {
      (*it).gap = gap;
      (*it).wide = w;
      (*it).side = sign(v) * (2.0 * r.z - 1.0);
      (*it).out_ = b * (sign(v) / length(b));
    }
    (*it).turf = max((*it).turf, smoothstep(0.10, 0.30, w) * (1.0 - smoothstep(w, w + 0.9, abs(v))));
  }
}
// How cracked it is there, on each of its two bearings, 0 to 1: in swarms, between them hardly at all.
fn slabCracked_(p: vec2f) -> vec2f {
  return smoothstep(vec2f(0.40, 0.44), vec2f(0.78, 0.80), 0.7 * sheetSoft_(p, 7, 7353) + 0.3 * sheetSoft_(p, 19, 7354));
}
// No crack is ruled: each is pushed aside a little, m.
fn slabBent_(p: vec2f) -> vec2f {
  return p + 0.9 * (sheetSoft_(p, 131, 7351) - 0.5) + 0.16 * (sheetSoft_(p, 700, 7352) - 0.5);
}
fn slabVary_(p: vec2f) -> f32 {
  return 0.35 + 1.3 * sheetSoft_(p, 190, 7355).x;
}
// beside: how far off their edges anything of them is asked for, m: none from so far that only their dark shows.
fn slabCracks_(at: vec2f, much: vec2f, vary: f32, px: f32, beside: f32) -> SlabCracks_ {
  var it: SlabCracks_ = SlabCracks_(0.0, 1e3, 0.05, 0.0, vec2f(0.0), 0.0);
  slabSet_(&it, at, vec2f(24.0, 10.0), vec2f(-60.0, 144.0), 7361, 0.20 + 0.66 * much.x, vary, 0.75, px, beside);
  slabSet_(&it, at, vec2f(-6.0, 24.0), vec2f(-160.0, -40.0), 7362, 0.13 + 0.62 * much.y, vary, 0.60, px, beside);
  return it;
}

// The two nearest of a net of pieces of many sides: each its middle in its cells and its number; how far off the edge between them is, m; which way over it.
struct SlabPieces_ { near: vec3f, next: vec3f, off: f32, way: vec2f }
// a, b: its cells' ways, square to each other, whole numbers a sheet.
fn slabPieces_(at: vec2f, a: vec2f, b: vec2f, salt: i32) -> SlabPieces_ {
  let q: vec2f = vec2f(dot(a, at), dot(b, at)) / SHEET_;
  let o: vec2f = floor(q);
  let size: vec2f = SHEET_ / vec2f(length(a), length(b));
  var near: vec4f = vec4f(0.0, 0.0, 0.0, 1e9);
  var next: vec4f = near;
  for (var i: i32 = 0; i < 9 + lattices.zero; i++) {
    let c: vec2f = o + vec2f(f32(i % 3 - 1), f32(i / 3 - 1));
    let r: vec4f = sheetFour_(slabCell_(a, b, c), salt);
    let m: vec2f = c + 0.08 + 0.84 * r.xy;
    let far: f32 = dot((m - q) * size, (m - q) * size);
    if (far < near.w) {
      next = near;
      near = vec4f(m, r.z, far);
    } else if (far < next.w) {
      next = vec4f(m, r.z, far);
    }
  }
  let to_: vec2f = (next.xy - near.xy) * size;
  let long: f32 = max(length(to_), 1e-3);
  return SlabPieces_(near.xyz, next.xyz, 0.5 * (next.w - near.w) / long, (normalize(a) * to_.x + normalize(b) * to_.y) / long);
}

// Where a thin sheet of it came away, a piece at a time, and left a ledge some 20 cm high: .xy which way over its edge, by how much of a ledge it is there, 0 to 1; .z whether that way is up (1)
// or down (-1), 0 where there is none; .w how far off its edge is, m. It thins out along itself into the sound rock.
fn slabLedge_(p: vec2f, at: vec2f) -> vec4f {
  let much: f32 = smoothstep(0.44, 0.76, 0.6 * sheetSoft_(p, 61, 7372).x + 0.4 * sheetSoft_(p, 23, 7373).x);
  if (much <= 0.0) {
    return vec4f(0.0, 0.0, 0.0, 1e3);
  }
  let a: vec2f = vec2f(68.0, 29.0);
  let b: vec2f = vec2f(-38.0, 90.0);
  // (Its edges broken again on their way: straight from corner to corner, they were lightning.)
  let on: SlabPieces_ = slabPieces_(at + 2.6 * (sheetSoft_(p, 233, 7374) - 0.5), a, b, 7371);
  if (on.off > 1.0) {
    return vec4f(0.0, 0.0, 0.0, 1e3);
  }
  // (Some of a piece's edges alone: all of them, it was a ring shut on itself.)
  let some: f32 = step(0.5, fract((on.near.z + on.next.z) * 19.3));
  return vec4f(on.way * much * some, some * sign(slabSheet_(on.next, a, b) - slabSheet_(on.near, a, b)), on.off);
}
// A side it broke off at, the pixel's: which way its face there leans; its own tone, -0.5 to 0.5; how dark the joint it lies in is.
struct SlabBroken_ { lean: vec2f, tone: f32, dark: f32 }
// Long faces some 9 by 4 m, a few of them broken again in lesser ones; most only lean apart, and a joint stands open here and there. All of one size, each in its dark line, they were a
// turtle's shell (2026-12-30).
fn slabBroken_(p: vec2f, px: f32) -> SlabBroken_ {
  let at: vec2f = p + 1.5 * (sheetSoft_(p, 211, 7383) - 0.5) + 0.35 * (sheetSoft_(p, 1301, 7384) - 0.5);
  let great: SlabPieces_ = slabPieces_(at, vec2f(103.0, 44.0), vec2f(-101.0, 236.0), 7381);
  var on: SlabPieces_ = great;
  var small: f32 = 0.0;
  if (fract(great.near.z * 23.0) < 0.36 && px < 1.4) {
    let less: SlabPieces_ = slabPieces_(at, vec2f(260.0, -90.0), vec2f(170.0, 491.0), 7382);
    small = 1.0 - lost(px, 1.6);
    if (less.off < great.off) {
      on = less;
    }
    on.near.z = fract(great.near.z + 0.45 * less.near.z);
  }
  let face: f32 = 1.0 - lost(px, 4.0);
  let turn: vec2f = vec2f(fract(great.near.z * 17.0), fract(great.near.z * 41.0)) - 0.5;
  let own: vec2f = vec2f(fract(on.near.z * 29.0), fract(on.near.z * 53.0)) - 0.5;
  // (Which of its joints stand open: by the two it parts.)
  let open: f32 = smoothstep(0.62, 0.95, fract((on.near.z + on.next.z) * 13.7)) * smoothstep(0.35, 0.65, sheetSoft_(p, 307, 7385).x);
  let wide: f32 = 0.03 + 0.17 * open;
  let dark: f32 = open * (1.0 - smoothstep(0.3 * wide, max(wide, px), on.off)) * min(1.0, wide / px);
  return SlabBroken_(face * (1.0 * turn + 0.5 * small * own), face * (fract(great.near.z * 7.3) - 0.5), face * dark);
}
// How much of a pixel lies on such a side, by how steep its land is: up: how much of its way out is up.
fn slabSteep_(up: f32) -> f32 {
  return 1.0 - smoothstep(0.80, 0.91, up);
}
// How much of a pixel is broken rock: of the steep sides some parts alone, the rest worn smooth.
fn slabBreaks_(p: vec2f) -> f32 {
  if (pieceBroken_ <= 0.0) {
    return 0.0;
  }
  return smoothstep(0.35, 0.65, pieceBroken_ + 1.1 * (0.65 * sheetSoft_(p, 53, 7386).x + 0.35 * sheetSoft_(p, 307, 7387).x - 0.62));
}
// How many sheets lie under a piece: m: its middle in its cells, its own number.
fn slabSheet_(m: vec3f, a: vec2f, b: vec2f) -> f32 {
  let p: vec2f = SHEET_ / (a.x * b.y - a.y * b.x) * vec2f(m.x * b.y - m.y * a.y, m.y * a.x - m.x * b.x);
  return floor(2.6 * sheetSoft_(p, 17, 7357).x + 0.35 * m.z + 0.2);
}

// A soft noise drawn out along the way the ice went, 31 by 5 m, 0 to 1.
fn slabStreaks_(p: vec2f) -> f32 {
  let a: vec2f = vec2f(30.0, -13.0);
  let b: vec2f = vec2f(80.0, 184.0);
  let q: vec2f = vec2f(dot(a, p), dot(b, p)) / SHEET_;
  let o: vec2f = floor(q);
  var f: vec2f = q - o;
  f = f * f * (3.0 - 2.0 * f);
  let low: f32 = mix(sheetFour_(slabCell_(a, b, o), 7344).x, sheetFour_(slabCell_(a, b, o + vec2f(1.0, 0.0)), 7344).x, f.x);
  let high: f32 = mix(sheetFour_(slabCell_(a, b, o + vec2f(0.0, 1.0)), 7344).x, sheetFour_(slabCell_(a, b, o + 1.0), 7344).x, f.x);
  return mix(low, high, f.y);
}

// A soft noise about 0, by so much: none of it, not asked for.
fn slabFine_(p: vec2f, n: i32, salt: i32, by: f32) -> f32 {
  if (by <= 0.0) {
    return 0.0;
  }
  return by * (sheetSoft_(p, n, salt).x - 0.5);
}

// How much of the pixel is such rock; its tone in `rockTone_`. q: its step from its frame's middle; d: its way out; px: a pixel there, m.
fn slabSeen_(q: vec3f, d: vec3f, px: f32) -> f32 {
  let told: f32 = pieceSlab_;
  if (told <= 0.0) {
    return 0.0;
  }
  let p: vec2f = sheetAt_(q, d);
  // (Its edge torn by the turf's own cushions, some 2 m and 40 cm wide; from afar as its points tell it.)
  let near_: f32 = 1.0 - lost(px, 2.1);
  // (Here and below, what a pixel is too wide to show is not asked for.)
  let rag: f32 = slabFine_(p, 487, 7341, 0.55 * near_) + slabFine_(p, 2560, 7342, 0.35 * (1.0 - lost(px, 0.4)));
  if (told + rag < 0.05) {
    return 0.0;
  }
  let at: vec2f = slabBent_(p);
  let much: vec2f = slabCracked_(p);
  let vary: f32 = slabVary_(p);
  let far: f32 = lost(px, 9.0);
  var it: SlabCracks_ = SlabCracks_(0.0, 1e3, 0.05, 0.0, vec2f(0.0), 0.0);
  if (far < 1.0) {
    it = slabCracks_(at, much, vary, px, select(0.0, 0.9, near_ > 0.0));
  }
  // (Turf creeps in along the wide ones, from the rock's edge.)
  let sharp: f32 = mix(0.5, 0.10, near_);
  let bare: f32 = smoothstep(0.5 - sharp, 0.5 + sharp, told + rag - 0.55 * near_ * it.turf * (1.0 - 0.55 * smoothstep(0.75, 1.0, told)));
  if (bare <= 0.0) {
    return 0.0;
  }
  var dark: f32 = it.dark;
  // (Broken up fine where both its swarms are thick.)
  var fine: f32 = 1.0 - lost(px, 0.9);
  if (fine > 0.0) {
    fine *= smoothstep(0.42, 0.72, 0.5 * (much.x + much.y) + 0.7 * (sheetSoft_(p, 43, 7356).x - 0.5));
  }
  if (fine > 0.0) {
    var small: SlabCracks_ = SlabCracks_(0.0, 1e3, 0.05, 0.0, vec2f(0.0), 0.0);
    slabSet_(&small, at, vec2f(96.0, 40.0), vec2f(-250.0, 600.0), 7363, 0.85 * fine, vary, 0.10, px, 0.0);
    slabSet_(&small, at, vec2f(-20.0, 80.0), vec2f(-560.0, -140.0), 7364, 0.75 * fine, vary, 0.10, px, 0.0);
    dark = max(dark, 0.85 * small.dark);
  }
  if (px < 1.2) {
    let ledge: vec4f = slabLedge_(p, at);
    if (ledge.z > 0.0) {
      let high: f32 = 0.25 * length(ledge.xy);
      dark = max(dark, 2.4 * high * (1.0 - smoothstep(0.0, max(high, px), ledge.w)) * min(1.0, high / px));
    }
  }
  // (Broken off steep: its faces, hardly another tone each.)
  var own: f32 = 0.0;
  var broken: f32 = 0.0;
  if (px < 4.0) {
    broken = slabBreaks_(p);
  }
  if (broken > 0.0) {
    let on: SlabBroken_ = slabBroken_(p, px);
    own = 0.16 * broken * on.tone;
    dark = max(dark, broken * on.dark);
  }
  // (Its stains, great and small, drawn out along the way the ice went; pale round lichens where it has lain bare the longest. Of one grey it was cut out of paper.)
  var streaks: f32 = 1.0 - lost(px, 5.0);
  if (streaks > 0.0) {
    streaks *= slabStreaks_(p) - 0.5;
  }
  let broad: f32 = 0.30 * (sheetSoft_(p, 71, 7345).x - 0.5) + 0.34 * (sheetSoft_(p, 23, 7347).x - 0.5) + 0.14 * streaks;
  let old: f32 = smoothstep(0.42, 0.66, sheetSoft_(p, 167, 7348).x);
  let each_: f32 = 1.0 - lost(px, 0.57);
  var spots: f32 = old * 0.15 * (1.0 - each_);
  if (old * each_ > 0.0) {
    spots += old * 0.6 * smoothstep(0.48, 0.85, 0.65 * sheetSoft_(p, 1801, 7346).x + 0.35 * sheetSoft_(p, 5003, 7342).y) * each_;
  }
  // (At one's feet its own grain, some 30 and 9 cm wide.)
  let grain: f32 = slabFine_(p, 3001, 7349, 0.20 * (1.0 - lost(px, 0.34))) + slabFine_(p, 11003, 7350, 0.24 * (1.0 - lost(px, 0.09)));
  let light: f32 = (1.0 + broad + grain + own) * (1.0 - 0.72 * dark * (1.0 - far));
  rockTone_ = mix(vec3f(1.0), light * mix(vec3f(1.0), vec3f(1.16, 1.22, 1.08), 0.6 * spots), bare);
  return bare;
}

// Which way out of the ground a pixel of it faces: rounded down into its cracks, one side the higher; over its ledges. n: as its land has it; `frame`: the chart's ways in the frame q is told in.
fn slabFaces_(n: vec3f, q: vec3f, d: vec3f, frame: mat3x3f, px: f32) -> vec3f {
  let seen: f32 = smoothstep(0.35, 0.65, pieceSlab_) * (1.0 - lost(px, 5.0));
  if (seen <= 0.0) {
    return n;
  }
  let p: vec2f = sheetAt_(q, d);
  let at: vec2f = slabBent_(p);
  let it: SlabCracks_ = slabCracks_(at, slabCracked_(p), slabVary_(p), px, max(0.37, px));
  let worn: f32 = 0.12 + 0.25 * fract(it.wide * 31.0);
  var leans: vec2f = -(0.55 + 0.5 * it.side) * (1.0 - smoothstep(0.0, max(worn, px), it.gap)) * worn / max(worn, px) * it.out_;
  if (px < 1.2) {
    let ledge: vec4f = slabLedge_(p, at);
    if (ledge.z != 0.0) {
      let wide: f32 = 0.18 + 0.5 * length(ledge.xy);
      leans -= (0.9 * ledge.z + 0.1) * (1.0 - smoothstep(0.0, max(wide, px), ledge.w)) * wide / max(wide, px) * ledge.xy;
    }
  }
  var broken: f32 = 0.0;
  if (px < 4.0) {
    broken = slabBreaks_(p);
  }
  if (broken > 0.0) {
    leans += broken * slabBroken_(p, px).lean;
  }
  let from_: vec3f = sheetTo_(p);
  let back: mat3x3f = transpose(frame);
  let x: vec3f = back * (sheetTo_(p + vec2f(4.0, 0.0)) - from_) * 0.25;
  let y: vec3f = back * (sheetTo_(p + vec2f(0.0, 4.0)) - from_) * 0.25;
  return normalize(n + seen * (leans.x * x + leans.y * y));
}
