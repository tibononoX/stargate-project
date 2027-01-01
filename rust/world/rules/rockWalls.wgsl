//! uses: hash, ice, iceWalls, lattice, made/blocks, made/inputs, made/turf, soils, sums

// A wall of rock as a pixel sees it (rust-plan/20-the-ground, part 41, C3). The land's triangles are 2.4 m wide and more: of them alone a cliff was one smooth sheet. So each pixel
// follows its own way on into it, as far as its blocks stand back: beds one on another, each cut by its own joints into blocks of unequal width, their faces flat, their sides seen
// between them. Cheaper than the ice's walls (iceWalls.wgsl): a place's bed is known by its height, so that four blocks are asked about and not eight, and fewer steps are taken.

// How thick its beds are, how wide its blocks, m; how far they stand back, m; how much their faces lean: by the stone it is of (rules' `Rock`, in its order).
fn rockCut_() -> vec4f {
  switch (fr.u_paint_rock) {
    case 1: { return vec4f(11.0, 2.6, 1.7, 0.07); }
    case 2: { return vec4f(5.2, 8.5, 3.4, 0.26); }
    case 3: { return vec4f(3.8, 6.0, 3.2, 0.36); }
    case 4: { return vec4f(26.0, 2.3, 1.9, 0.22); }
    case 5: { return vec4f(4.6, 4.6, 2.4, 0.80); }
    default: { return vec4f(24.0, 9.0, 4.2, 0.36); }
  }
}
// A block of it: which; how far it stands back, 0 to 1; how its face leans, a slope each way; its middle, m; how near its nearest edge is, m; the way out of that side.
struct RockBlock_ { id: vec3i, back: f32, leans: vec3f, mid: vec3f, gap: f32, side: vec3f }
fn rockBlock_(at: vec3f, high: f32, wide_: f32, lean: f32, n: i32) -> RockBlock_ {
  // (Its bed, laid a little aslant: three beds' height is one massive bed, or two, or four thin ones. All of one thickness, with joints as even, they were a wall of bricks.)
  let y: f32 = (at.y + 0.03 * at.x + 0.02 * at.z) / (3.0 * high);
  let pack: f32 = floor(y);
  let own: vec3f = iceThree_(u32(i32(pack)) * 668265263u, n + 7);
  let f: f32 = y - pack;
  var row: f32 = 8.0 * pack;
  var ends: vec2f = vec2f(0.0, 1.0);
  if (own.x > 0.86) {
    let cuts: vec4f = vec4f(0.0, 0.18 + 0.12 * own.y, 0.44 + 0.12 * own.z, 0.7 + 0.12 * own.y);
    let i: f32 = f32(f >= cuts.y) + f32(f >= cuts.z) + f32(f >= cuts.w);
    row += i;
    ends = select(select(select(vec2f(cuts.w, 1.0), cuts.zw, i < 2.5), cuts.yz, i < 1.5), cuts.xy, i < 0.5);
  } else if (own.x > 0.48) {
    let cut: f32 = 0.28 + 0.44 * own.y;
    row += select(5.0, 4.0, f < cut);
    ends = select(vec2f(cut, 1.0), vec2f(0.0, cut), f < cut);
  }
  let up: f32 = min(f - ends.x, ends.y - f) * 3.0 * high;
  // (A thick bed breaks in wide blocks, a thin one in narrow.)
  // (In most, the joints run on down through its beds: deep cracks a wall's height long. Each bed's its own, they were courses laid by a mason.)
  let whole: bool = own.y > 0.35;
  let thick: f32 = select((ends.y - ends.x) * 3.0 * high, 1.7 * high, whole);
  let col: f32 = select(row, 8.0 * pack, whole);
  // (Basalt cooled into columns instead: all of a width, upright, side by side as a comb's cells are.)
  let columns: bool = fr.u_paint_rock == 1;
  // (Slate splits in sheets, longer than they are thick, all leaning one way.)
  let sheets: bool = fr.u_paint_rock == 4;
  let long_: vec2f = select(vec2f(1.0), vec2f(1.0, 2.6), sheets);
  let leans: vec2f = select(vec2f(0.0), vec2f(0.55, 0.18), sheets);
  let wide: f32 = select(wide_ * clamp(0.45 + 0.4 * thick / high, 0.5, 1.7) * mix(0.65, 1.9, own.z * own.z), wide_ * mix(0.8, 1.2, own.z), columns);
  // (Its joints, each bed's its own.)
  let p: vec2f = (at.xz + leans * at.y) / (wide * long_) + 17.0 * own.yz;
  let o: vec2f = floor(p - 0.5);
  let loose: f32 = select(0.8, 0.34, columns);
  var least: f32 = 9.0;
  var second: f32 = 9.0;
  var who: vec2f = vec2f(0.0);
  var by: vec2f = vec2f(0.0);
  var a: vec3f = vec3f(0.5);
  for (var k: i32 = 0; k < 4; k++) {
    // (A comb's rows lie half a cell on from one to the next.)
    let row_: f32 = o.y + f32(k >> 1u);
    let on: f32 = select(0.0, fract(0.5 * row_), columns);
    let c: vec2f = vec2f(floor(p.x - 0.5 - on) + f32(k & 1), row_);
    let one: vec3f = iceThree_((u32(i32(c.x)) * 374761393u) ^ (u32(i32(c.y)) * 2246822519u) ^ (u32(i32(col)) * 668265263u), n);
    let q: vec2f = p - c - 0.5 - vec2f(on, 0.0) - loose * (one.xy - 0.5);
    let t: f32 = select(0.9 * (one.z - 0.5), 0.0, columns);
    let d: vec2f = vec2f(q.x + t * q.y, q.y - t * q.x);
    let far: f32 = select(max(abs(d.x), abs(d.y)) + 0.18 * one.x, length(d), columns);
    if (far < least) {
      second = least;
      least = far;
      who = c;
      by = d;
      a = one;
    } else if (far < second) {
      second = far;
    }
  }
  let across: f32 = 0.5 * (second - least) * wide;
  let b: vec3f = iceThree_((u32(i32(who.x)) * 374761393u) ^ (u32(i32(who.y)) * 2246822519u) ^ (u32(i32(row)) * 668265263u), n + 1);
  var side: vec3f = vec3f(0.0, select(-1.0, 1.0, 2.0 * f > ends.x + ends.y), 0.0);
  if (across < up) {
    let t: f32 = 0.9 * (a.z - 0.5);
    side = select(vec3f(0.0, 0.0, sign(by.y)), vec3f(sign(by.x), 0.0, 0.0), abs(by.x) > abs(by.y));
    side = select(normalize(vec3f(side.x - t * side.z, 0.0, side.z + t * side.x)), normalize(vec3f(by.x, 1e-4, by.y)), columns);
  }
  side = select(side, normalize(vec3f(side.x, dot(side.xz, leans), side.z)), sheets && across < up);
  let mid: vec2f = -leans * at.y + long_ * (who + 0.5 + vec2f(select(0.0, fract(0.5 * who.y), columns), 0.0) + loose * (a.xy - 0.5) - 17.0 * own.yz) * wide;
  return RockBlock_(vec3i(vec2i(who), i32(row)).xzy, 0.72 * b.x * b.x + 0.28 * own.y, (b.yzx - 0.5) * vec3f(lean, 0.5 * lean, lean), vec3f(mid.x, at.y + (0.5 * (ends.x + ends.y) - f) * 3.0 * high, mid.y), min(across, up), side);
}
fn rockBack_(b: RockBlock_, at: vec3f, most: f32) -> f32 {
  return clamp(most * b.back + dot(b.leans, at - b.mid) * min(1.0, 0.5 * most), 0.0, most);
}
// Whether what `rockWallMet_` met last is a ledge: a bed's top or its underside, come to from another bed.
var<private> onLedge_: bool = false;
// How much nearer its face one comes for each metre on, the face leaning as it does.
fn rockNears_(b: RockBlock_, way: vec3f, into: f32, most: f32) -> f32 {
  return max(into - dot(b.leans, way) * min(1.0, 0.5 * most), 0.1);
}
// On from a place `at` of a wall that faces `out_`, the way `way`, its blocks standing back so much of what its stone has (`much`). `px`: a pixel there, m. As iceWallMet_ tells it.
fn rockWallMet_(at: vec3f, way: vec3f, out_: vec3f, much: f32, px: f32) -> Broke_ {
  let cut: vec4f = rockCut_();
  let into: f32 = max(-dot(way, out_), 0.22);
  let most: f32 = much * cut.z * (1.0 - lost(px, min(cut.x, cut.y)));
  var t: f32 = 0.0;
  var n: vec3f = out_;
  onLedge_ = false;
  if (most > 0.03) {
    var b: RockBlock_ = rockBlock_(at, cut.x, cut.y, cut.w, 7401);
    let step_: f32 = most / (5.0 * into);
    var was: vec3i = b.id;
    var gaps: vec2f = vec2f(b.gap);
    n = normalize(out_ + b.leans);
    for (var i: i32 = 0; i < 6; i++) {
      let here: vec3f = at + way * t;
      if (i > 0) {
        b = rockBlock_(here, cut.x, cut.y, cut.w, 7401);
        gaps = vec2f(gaps.y, b.gap);
      }
      let past: f32 = t * into - rockBack_(b, here, most);
      if (past >= 0.0) {
        n = normalize(out_ + b.leans);
        if (i > 0 && any(b.id != was)) {
          // (In by its side: where that is, by halves; by whole steps the side was hatched in lines.)
          var lo: f32 = t - step_;
          let seen_: f32 = t;
          var hi: f32 = seen_;
          for (var j: i32 = 0; j < 4; j++) {
            let half_: f32 = 0.5 * (lo + hi);
            let c: RockBlock_ = rockBlock_(at + way * half_, cut.x, cut.y, cut.w, 7401);
            if (any(c.id != b.id)) {
              lo = half_;
              gaps.x = c.gap;
              was = c.id;
            } else {
              hi = half_;
              gaps.y = c.gap;
              b = c;
            }
          }
          // (Then by how far off it either place is, and a few millimetres into its block: left at the last half, a sixteenth of a step, its paint was cut in slices two
          // centimetres wide, each a little aside of the next, as combs all over steep slate: ticket 270.)
          t = mix(lo, hi, gaps.x / max(gaps.x + gaps.y, 1e-5)) + 0.005;
          let deep: f32 = t * into - rockBack_(b, at + way * t, most);
          onLedge_ = deep > 0.03 && was.y != b.id.y;
          // (Come into its block before its face: it is its face that is met, farther on.)
          if (deep < 0.0) {
            t = min(t - deep / rockNears_(b, way, into, most), seen_);
          }
          // (A ledge's top is rock too, too narrow for grass: never told as level ground.)
          // (A side that looks away is a corner's: the one towards the eye. Its paint, laid as on the face before it, was pulled long.)
          let side: vec3f = select(b.side, normalize(out_ - 1.5 * vec3f(way.x, 0.0, way.z)), dot(b.side, way) > -0.02);
          n = normalize(mix(n, side + select(0.0, 1.9, side.y > 0.5) * out_, smoothstep(0.01, 0.07, deep)));
        } else {
          t = clamp(t - past / rockNears_(b, way, into, most), max(0.0, t - step_), t);
        }
        break;
      }
      was = b.id;
      t += step_;
    }
  }
  // (Its smaller pieces: each its own way.)
  let small: vec2f = vec2f(0.24 * cut.x, 0.3 * cut.y);
  let near: f32 = much * (1.0 - lost(px, min(small.x, small.y)));
  if (near > 0.03) {
    // (In places alone: most of a face is whole.)
    let there: vec3f = at + way * t + 0.4 * n;
    let few: f32 = near * mix(0.3, 1.0, smoothstep(0.5, 0.72, same((there.xz + vec2f(0.7, -0.6) * there.y) / 9.0, 7412)));
    if (few > 0.03) {
      let c: RockBlock_ = rockBlock_(there, small.x, small.y, 1.6 * cut.w, 7403);
      n = normalize(n + few * (0.8 * c.leans + 0.4 * c.side * c.back * (1.0 - smoothstep(0.0, 0.16 * small.x, c.gap))));
    }
  }
  return Broke_(way * t, n, t * into, 1.0, false);
}
// What fell from it, in heaps under its bays (canyons.wgsl): boulders of every size, whole in all three ways, each turned its own way, its corners broken off. (A wall's blocks laid
// in beds lay in courses, a roof's tiles; boulders told by their place on the map alone were pulled into posts where a heap is steep.)
const RUBBLE_: vec2f = vec2f(4.2, 1.25);
// How far off the nearest of them is, in cells, under 0 in it; which way its face there looks; how far off the next.
struct Rubble_ { off: f32, n: vec3f, next: f32 }
// `size`: a cell, m; `least`: how small the smallest is, in cells; `top`: the heap's own face, its way out and how far along that it lies: none stands out of it, those near it small.
fn rubble_(at: vec3f, size: f32, least: f32, n: i32, top: vec4f) -> Rubble_ {
  let g: vec3f = at / size;
  let o: vec3f = floor(g - 0.5);
  var met: Rubble_ = Rubble_(0.6, vec3f(0.0, 1.0, 0.0), 0.6);
  for (var k: i32 = 0; k < 8; k++) {
    let c: vec3f = o + vec3f(f32(k & 1), f32((k >> 1u) & 1), f32(k >> 2u));
    let id: u32 = ((u32(i32(c.x)) * 374761393u) ^ (u32(i32(c.y)) * 668265263u)) ^ (u32(i32(c.z)) * 2246822519u);
    let a: vec3f = iceThree_(id, n);
    let mid: vec3f = c + 0.5 + 0.5 * (a - 0.5);
    let q: vec3f = g - mid;
    let far_: f32 = length(q);
    // (One that cannot be among the two nearest, however large it is, is asked no more.)
    let most: f32 = min(0.5, 0.85 * (top.w / size - dot(top.xyz, mid)));
    if (most < 0.04 || far_ - 1.45 * most > met.next) {
      continue;
    }
    let b: vec3f = iceThree_(id, n + 1);
    let r: f32 = min(mix(least, 0.5, b.x * b.x), most);
    if (r < 0.04 || far_ - 1.45 * r > met.next) {
      continue;
    }
    let x: vec3f = normalize(b.zxy - vec3f(0.503, 0.497, 0.511));
    let y: vec3f = normalize(cross(x, a.yzx - vec3f(0.489, 0.507, 0.493)));
    let z: vec3f = cross(x, y);
    let u: vec3f = vec3f(dot(q, x), dot(q, y), dot(q, z));
    let half_: vec3f = r * vec3f(1.0, mix(0.7, 1.0, a.y), mix(0.55, 0.85, b.z));
    let e: vec3f = abs(u) - half_;
    let corner: f32 = 0.577 * (abs(u.x) + abs(u.y) + abs(u.z) - 0.76 * (half_.x + half_.y + half_.z));
    let off: f32 = max(max(e.x, corner), max(e.y, e.z));
    if (off < met.off) {
      var w: vec3f = vec3f(0.577);
      if (off > corner) {
        w = select(select(vec3f(0.0, 0.0, 1.0), vec3f(0.0, 1.0, 0.0), e.y >= e.z), vec3f(1.0, 0.0, 0.0), e.x >= max(e.y, e.z));
      }
      w = w * sign(u);
      met = Rubble_(off, w.x * x + w.y * y + w.z * z, met.off);
    } else {
      met.next = min(met.next, off);
    }
  }
  return met;
}
// How much of the pixel is a canyon's wall (x) and how much such a heap (y), as the land's points tell it (canyons.wgsl `canyonTold_`), their edges torn: by the land's own triangles
// they ended in teeth.
fn rockForm_(p: vec2f, px: f32) -> vec2f {
  if (pieceForm_.x - pieceForm_.y < 0.05) {
    return vec2f(0.0);
  }
  let by: f32 = 1.7 * (same(p / 2.9, 7420) - 0.5) * (1.0 - lost(px, 2.9)) + 0.8 * (same(p / 1.0, 7421) - 0.5) * (1.0 - lost(px, 1.0));
  // (Fallen stones as high as a metre or so over the heap, as its uppermost lie.)
  let which: f32 = smoothstep(0.649, 0.661, pieceForm_.y / max(pieceForm_.x, 0.01) + 0.003 * by);
  let wall: f32 = smoothstep(0.12, 0.2, pieceForm_.x - pieceForm_.y) * smoothstep(0.05, 0.15, pieceForm_.x + pieceForm_.y - 1.0 + 0.07 * by);
  return vec2f(wall * (1.0 - which), fellBy_(pieceForm_, by) * which);
}
// On from a place of such a heap, as rockWallMet_ on from a wall's: the pixel's way down between its great ones, a step at a time as far as the nearest is off, and the small ones
// where it comes between them all.
fn rubbleMet_(at: vec3f, way: vec3f, out_: vec3f, much: f32, px: f32) -> Broke_ {
  let into: f32 = max(-dot(way, out_), 0.25);
  let seen: f32 = much * (1.0 - lost(px, RUBBLE_.x));
  let most: f32 = 2.8 * seen;
  if (most < 0.03) {
    return Broke_(vec3f(0.0), out_, 0.0, 1.0, false);
  }
  let top: vec4f = vec4f(out_, dot(out_, at));
  var t: f32 = 0.0;
  var n: vec3f = out_;
  for (var i: i32 = 0; i < 9; i++) {
    let on: Rubble_ = rubble_(at + way * t, RUBBLE_.x, 0.2, 7431, top);
    n = on.n;
    if (on.off < 0.008) {
      break;
    }
    t += on.off * RUBBLE_.x;
    if (t * into > most) {
      t = most / into;
      let small: Rubble_ = rubble_(at + way * t, RUBBLE_.y, 0.32, 7433, vec4f(0.0, 0.0, 0.0, 1e6));
      n = mix(out_, small.n + 0.8 * out_, 1.0 - lost(px, RUBBLE_.y));
      break;
    }
  }
  return Broke_(way * t, normalize(mix(out_, n + 0.12 * out_, seen)), t * into, 1.0, false);
}
// How much of what is rock by its steepness alone is shown to a pixel so wide, m: its blocks (made/pass_pack.wgsl `rockMet_`) go as it does.
fn steepShown_(px: f32) -> f32 {
  return 1.0 - smoothstep(0.12, 0.5, px);
}
// How much of the pixel is a wall of rock, by how steep the face is that is drawn, not its land's big forms, by which its covers are told: a wall narrower than those was painted as
// the meadow over it. Ragged, and from the slope at its foot on: by the steepness of each triangle alone it ended in a row of teeth.
fn rockWall_(p: vec2f, px: f32, across: f32) -> f32 {
  if (iceFalls_ < 0.7) {
    return 0.0;
  }
  let ragged: f32 = 0.55 * (mix(same(p / 5.5, 7416), 0.5, lost(px, 5.5)) - 0.5) + 0.3 * (mix(same(p / 1.3, 7417), 0.5, lost(px, 1.3)) - 0.5);
  // (Only what stands steeper than some 57 degrees, a canyon's walls being told by its points; and lost by some 300 m: a low bank of sand had dark smudges on it, and its steepest
  // triangles, one in and the next out, made a comb of dark teeth from the air, 2026-12-29.)
  // (`across`: a pixel there straight across, as `rockMet_` goes by it, never as it lies on each block: one seen aslant was told as far too far, lost its rock, and stood pure white with
  // snow beside its bare neighbours: ticket 283.)
  return steepShown_(across) * smoothstep(1.48, 1.68, iceFalls_ + ragged * (1.0 - smoothstep(1.8, 2.4, iceFalls_)));
}
// Its stone's own colour, freshly broken (rules' `rock_colors`), and how much of it a wall shows: its land's, by which all other rock is told, is worn, and dusted by its ground, so
// that a desert's basalt was as pale as granite. (Granite's is its land's.)
fn rockOwn_() -> vec4f {
  switch (fr.u_paint_rock) {
    case 1: { return vec4f(0.271, 0.259, 0.247, 0.70); }
    case 2: { return vec4f(0.690, 0.478, 0.322, 0.80); }
    case 3: { return vec4f(0.804, 0.776, 0.710, 0.60); }
    case 4: { return vec4f(0.365, 0.384, 0.404, 0.70); }
    case 5: { return vec4f(0.788, 0.765, 0.847, 0.50); }
    default: { return vec4f(1.0, 1.0, 1.0, 0.0); }
  }
}
// Its tone there, of its stone's colour: by its beds and its blocks, streaked down where water runs over it.
var<private> rockTone_: vec3f = vec3f(1.0);
fn rockTold_(p: vec2f, px: f32, across: f32, n: vec3f) -> f32 {
  rockTone_ = vec3f(1.0);
  // (What fell from it is its stone too, its edge torn where the last blocks lie in the grass.)
  let both: vec2f = rockForm_(p, px);
  let ends: f32 = both.y;
  let wall: f32 = max(max(rockWall_(p, px, across), both.x), ends);
  if (wall <= 0.0) {
    return wall;
  }
  let its_: vec4f = rockOwn_();
  let fresh: vec3f = mix(vec3f(1.0), its_.xyz / max(fr.u_rock, vec3f(0.05)), its_.w);
  if (ends > max(both.x, 0.02)) {
    // (Each face of a boulder its own tone, paler on top, dark where two meet and where one sees down between them.)
    let on: Rubble_ = rubble_(vec3f(p.x, iceHigh_, p.y), RUBBLE_.x, 0.2, 7431, vec4f(0.0, 0.0, 0.0, 1e6));
    let near: f32 = 1.0 - lost(px, RUBBLE_.x);
    let face: f32 = 0.5 * sin_(dot(n, vec3f(5.1, 3.7, 7.3)));
    let own: f32 = 1.14 - 0.3 * near * (1.0 - smoothstep(0.1, 0.6, ends)) + near * (0.24 * face + 0.10 * n.y - 0.17 * (1.0 - smoothstep(0.0, 0.09, on.next)) - 0.24 * smoothstep(0.02, 0.09, on.off));
    rockTone_ = mix(vec3f(1.0), own * fresh * vec3f(1.0 + 0.05 * face, 1.0, 1.0 - 0.05 * face), wall);
    return wall;
  }
  let cut: vec4f = rockCut_();
  let b: RockBlock_ = rockBlock_(vec3f(p.x, iceHigh_, p.y), cut.x, cut.y, cut.w, 7401);
  let seen: f32 = 1.0 - lost(px, cut.x);
  let bed: vec3f = iceThree_(u32(b.id.y) * 668265263u, 7405);
  let runs: f32 = smoothstep(0.50, 0.78, same(p / 2.7, 7413)) * smoothstep(0.3, 0.65, same(p / 21.0, 7414)) * (1.0 - lost(px, 2.7));
  let light: f32 = 1.0 + seen * (0.17 * (bed.x - 0.5) + 0.07 * (fract(b.back * 37.0) - 0.5)) - 0.30 * runs - 0.14 * seen * (1.0 - smoothstep(0.02, 0.10, b.gap));
  // (Broad patches up and across its face, a warm stain here and there: its paint's own small stones are mostly left out there.)
  let on: vec2f = vec2f(p.x + 0.7 * iceHigh_, p.y - 0.7 * iceHigh_);
  let broad: f32 = same(on / 12.0, 7418) - 0.5;
  let stain: f32 = smoothstep(0.6, 0.85, same(on / 19.0, 7419));
  let warm: f32 = 0.07 * seen * (bed.y - 0.5) + 0.05 * broad + 0.06 * stain;
  // (Sandstone was laid down in thin beds, limestone in some: fine level lines right along its face, some darker, some redder.)
  let thin: f32 = select(select(0.0, 0.35, fr.u_paint_rock == 3), 1.0, fr.u_paint_rock == 2);
  let at: f32 = (iceHigh_ + 0.03 * p.x + 0.02 * p.y) / 0.85;
  let lain: vec3f = iceThree_(u32(i32(floor(at))) * 668265263u, 7406);
  let line_: f32 = thin * (1.0 - lost(px, 0.85));
  let laid: f32 = 1.0 + line_ * (0.20 * (lain.x - 0.5) - 0.16 * step(0.6, lain.y) * (1.0 - smoothstep(0.0, 0.16, fract(at))));
  let red: f32 = warm + 0.10 * line_ * (lain.z - 0.5);
  rockTone_ = mix(vec3f(1.0), fresh * laid * (light + 0.20 * broad) * vec3f(1.0 + red, 1.0, 1.0 - red), wall);
  return wall;
}
