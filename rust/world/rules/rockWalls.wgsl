//! uses: hash, iceWalls, lattice, made/blocks

// A wall of rock as a pixel sees it (rust-plan/20-the-ground, part 41, C3). The land's triangles are 2.4 m wide and more: of them alone a cliff was one smooth sheet. So each pixel
// follows its own way on into it, as far as its blocks stand back: beds one on another, each cut by its own joints into blocks of unequal width, their faces flat, their sides seen
// between them. Cheaper than the ice's walls (iceWalls.wgsl): a place's bed is known by its height, so that four blocks are asked about and not eight, and fewer steps are taken.

// How thick its beds are, how wide its blocks, m; how far they stand back, m; how much their faces lean: by the stone it is of (rules' `Rock`, in its order).
fn rockCut_() -> vec4f {
  switch (fr.u_paint_rock) {
    case 1: { return vec4f(11.0, 2.3, 1.1, 0.35); }
    case 2: { return vec4f(5.2, 8.5, 1.7, 0.22); }
    case 3: { return vec4f(3.4, 5.2, 1.4, 0.30); }
    case 4: { return vec4f(7.5, 3.2, 1.3, 0.75); }
    case 5: { return vec4f(4.6, 4.2, 1.6, 0.80); }
    default: { return vec4f(12.0, 7.5, 2.0, 0.45); }
  }
}
// A block of it: which; how far it stands back, 0 to 1; how its face leans, a slope each way; its middle, m; how near its nearest edge is, m; the way out of that side.
struct RockBlock_ { id: vec3i, back: f32, leans: vec3f, mid: vec3f, gap: f32, side: vec3f }
fn rockBlock_(at: vec3f, high: f32, wide: f32, lean: f32, n: i32) -> RockBlock_ {
  // (Its bed: of unequal thickness, laid a little aslant.)
  let y: f32 = (at.y + 0.03 * at.x + 0.02 * at.z) / high;
  var row: f32 = floor(y);
  let low_: f32 = row + 0.6 * (iceThree_(u32(i32(row)) * 668265263u, n + 7).x - 0.5);
  if (y < low_) {
    row -= 1.0;
  }
  let own: vec3f = iceThree_(u32(i32(row)) * 668265263u, n + 7);
  let next: vec3f = iceThree_(u32(i32(row) + 1) * 668265263u, n + 7);
  let from_: f32 = row + 0.6 * (own.x - 0.5);
  let to: f32 = row + 1.0 + 0.6 * (next.x - 0.5);
  let up: f32 = min(y - from_, to - y) * high;
  // (Its joints, each bed's its own.)
  let p: vec2f = at.xz / wide + 17.0 * own.yz;
  let o: vec2f = floor(p - 0.5);
  var least: f32 = 9.0;
  var second: f32 = 9.0;
  var who: vec2f = vec2f(0.0);
  var by: vec2f = vec2f(0.0);
  var a: vec3f = vec3f(0.5);
  for (var k: i32 = 0; k < 4; k++) {
    let c: vec2f = o + vec2f(f32(k & 1), f32(k >> 1u));
    let one: vec3f = iceThree_((u32(i32(c.x)) * 374761393u) ^ (u32(i32(c.y)) * 2246822519u) ^ (u32(i32(row)) * 668265263u), n);
    let q: vec2f = p - c - 0.5 - 0.6 * (one.xy - 0.5);
    let t: f32 = 0.9 * (one.z - 0.5);
    let d: vec2f = vec2f(q.x + t * q.y, q.y - t * q.x);
    let far: f32 = max(abs(d.x), abs(d.y)) + 0.18 * one.x;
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
  var side: vec3f = vec3f(0.0, select(-1.0, 1.0, 2.0 * y > from_ + to), 0.0);
  if (across < up) {
    let t: f32 = 0.9 * (a.z - 0.5);
    side = select(vec3f(0.0, 0.0, sign(by.y)), vec3f(sign(by.x), 0.0, 0.0), abs(by.x) > abs(by.y));
    side = normalize(vec3f(side.x - t * side.z, 0.0, side.z + t * side.x));
  }
  let mid: vec2f = (who + 0.5 + 0.6 * (a.xy - 0.5) - 17.0 * own.yz) * wide;
  return RockBlock_(vec3i(vec2i(who), i32(row)).xzy, 0.72 * b.x * b.x + 0.28 * own.y, (b.yzx - 0.5) * vec3f(lean, 0.5 * lean, lean), vec3f(mid.x, at.y + (0.5 * (from_ + to) - y) * high, mid.y), min(across, up), side);
}
fn rockBack_(b: RockBlock_, at: vec3f, most: f32) -> f32 {
  return clamp(most * b.back + dot(b.leans, at - b.mid) * min(1.0, 0.5 * most), 0.0, most);
}
// On from a place `at` of a wall that faces `out_`, the way `way`, its blocks standing back so much of what its stone has (`much`). `px`: a pixel there, m. As iceWallMet_ tells it.
fn rockWallMet_(at: vec3f, way: vec3f, out_: vec3f, much: f32, px: f32) -> Broke_ {
  let cut: vec4f = rockCut_();
  let into: f32 = max(-dot(way, out_), 0.22);
  let most: f32 = much * cut.z * (1.0 - lost(px, min(cut.x, cut.y)));
  var t: f32 = 0.0;
  var n: vec3f = out_;
  if (most > 0.03) {
    var b: RockBlock_ = rockBlock_(at, cut.x, cut.y, cut.w, 7401);
    let step_: f32 = most / (4.0 * into);
    var was: vec3i = b.id;
    n = normalize(out_ + b.leans);
    for (var i: i32 = 0; i < 5; i++) {
      let here: vec3f = at + way * t;
      if (i > 0) {
        b = rockBlock_(here, cut.x, cut.y, cut.w, 7401);
      }
      let past: f32 = t * into - rockBack_(b, here, most);
      if (past >= 0.0) {
        n = normalize(out_ + b.leans);
        if (i > 0 && any(b.id != was)) {
          // (In by its side: as far back as its edge.)
          t = max(t - 0.5 * step_, 0.0);
          n = normalize(mix(n, b.side, smoothstep(0.03, 0.2, past) * smoothstep(0.1, -0.1, dot(b.side, way))));
        } else {
          t = max(t - past / into, 0.0);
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
    let c: RockBlock_ = rockBlock_(at + way * t + 0.4 * n, small.x, small.y, 1.6 * cut.w, 7403);
    n = normalize(n + near * (0.8 * c.leans + 0.5 * c.side * (0.25 + c.back) * (1.0 - smoothstep(0.0, 0.16 * small.x, c.gap))));
  }
  return Broke_(way * t, n, t * into, 1.0, false);
}
