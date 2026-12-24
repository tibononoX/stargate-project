//! uses: bound, ground/broad_faces, ground/painting, ground/stone, made/blocks

// Rock as it is painted, by its world's stone (fr.u_paint_rock): broken in blocks, worn smooth, in its own beds, columns or leaves (rust-plan/20, parts 9 and 16; the owner, 2026-12-24: "Yes, all of them"), once for a world: three looks of one kind of
// ground, each of two faces, one 1.7 m wide and a broad one. Their colours are by the scale (ground/scale.wgsl).
// Broken: blocks of every size locked against one another, flat faces that meet at edges and lean every way, dark and deep between them, each stone's in the
// shape it breaks in: a granite's heavy and rounded, a basalt's even and square, a sandstone's and a slate's in slabs, a quartz's in splinters. Its second face,
// broad: its blocks, some of the gaps between them open.
fn rockBroken_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadRock_(uv, 591, 0, fr.u_paint_life);
  }
  let s: Stone_ = itsStone_();
  let own: vec2f = grained_(uv, s);
  let rough: f32 = swells_(uv, 28, 108, 5);
  let low: f32 = swells_(uv, 3, 109, 3);
  let at: vec2f = bent_(bent_(uv, 0.009, 9, 101), 0.0025, 40, 103);
  // (Blocks of three sizes locked against one another, all angles: the large lean up out of the small, which fill what is between. A basalt's are of one size.)
  let every: vec3f = vec3f(1.0, 0.0, 1.0);
  let even: f32 = select(0.0, 1.0, fr.u_paint_rock == 1);
  let few: vec3f = vec3f(0.6, 0.95, 1.0) * mix(vec3f(1.0), vec3f(0.25, 1.0, 1.0), even);
  let least: vec3f = mix(vec3f(0.7, 0.75, 0.8), vec3f(0.9, 1.05, 1.0), even);
  let most: vec3f = mix(vec3f(1.4, 1.5, 1.6), vec3f(1.1, 1.35, 1.4), even);
  let a: Laid_ = things_(at, 5, 105, broken_(Things_(few.x, least.x, most.x, 1.2, 0.0, 0, 0.0, 0.0, 0.3, 0.0, 0.0, 0.08, every, 4, 0.0), s));
  let b: Laid_ = things_(at, 10, 106, broken_(Things_(few.y, least.y, most.y, 1.4, 0.0, 0, 0.0, 0.0, 0.25, 0.0, 0.0, 0.1, every, 4, 0.0), s));
  let c: Laid_ = things_(at, 25, 107, broken_(Things_(few.z, least.z, most.z, 1.4, 0.0, 0, 0.0, 0.0, 0.2, 0.0, 0.0, 0.12, every, 4, 0.0), s));
  let hs: vec3f = vec3f(0.2 + rests_(a, 5, 0.6) * step(1e-4, a.h), 0.1 + rests_(b, 10, 0.5), rests_(c, 25, 0.3));
  let on: f32 = max(select(0.0, hs.x, a.h > 0.0), max(select(0.0, hs.y, b.h > 0.0), hs.z));
  var l: Laid_ = c;
  if (b.h > 0.0 && hs.y >= on) { l = b; }
  if (a.h > 0.0 && hs.x >= on) { l = a; }
  // (Dark where it is deep between them; each block its own tone, a bed of paler ones here and there.)
  let deep: f32 = 1.0 - smoothstep(0.02, 0.26, on);
  return vec2f(0.5 + 0.22 * (l.id - 0.5) + 0.05 * rounded_(l) + 0.15 * rough + 0.1 * low - 0.24 * deep + own.x * (1.0 - deep), clamp(0.06 + on + 0.07 * rough + 0.08 * low + own.y, 0.0, 1.0));
}
// What wears into each stone's smooth face: a limestone's flutes, where rain ran down it side by side; a sandstone's hollows; a slate's fine straight edges;
// a basalt's shrinking cracks; a quartz's broken faces, glassy. Over its tone and its height.
fn worn_(uv: vec2f) -> vec2f {
  switch (fr.u_paint_rock) {
    case 1: {
      let j: vec3f = joints_(bent_(bent_(uv, 0.01, 9, 361), 0.003, 40, 362), 6, 363, 0.6, 0.02);
      return vec2f(-0.2 * j.x - 0.03 * j.y + 0.05 * (j.z - 0.5), -0.1 * j.x);
    }
    case 2: {
      let hole: f32 = pits_(bent_(uv, 0.004, 40, 364), 21, 365, 0.17);
      return vec2f(-0.12 * hole, -0.17 * hole);
    }
    case 3: {
      let there: f32 = smoothstep(-0.12, 0.22, swell_(uv, 3, 366));
      let flute: f32 = smoothstep(0.0, 0.42, abs(streaks_(aslant_(bent_(uv, 0.004, 5, 367)), vec2i(1, 17), 368)));
      return there * vec2f(0.1 * (0.5 - flute), 0.24 * (0.6 - flute));
    }
    case 4: {
      let p: vec2f = aslant_(bent_(uv, 0.0015, 9, 369));
      let e: Plate_ = onEdge_(p, vec2i(1, 9), 371);
      let fine: f32 = streaks_(p, vec2i(2, 66), 373);
      return vec2f(0.1 * (e.id - 0.5) + 0.16 * fine, 0.12 * (e.id - 0.5) + 0.1 * fine);
    }
    case 5: {
      let f: vec3f = faces_(bent_(uv, 0.006, 16, 375), 9, 376, 0.16, 0.16);
      return vec2f(0.1 * (f.y - 0.5) + 0.12 * f.x, f.x);
    }
    default: { return vec2f(0.0); }
  }
}
// Worn smooth: long swells, a few long cracks that thin out to nothing, shallow pans with grit in them, lichen in pale rounds; its second face, broad:
// its long cracks, stained where water runs, its lichen in small rounds, crowded.
fn rockWorn_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadRock_(uv, 621, 1, fr.u_paint_life);
  }
  let own: vec2f = grained_(uv, itsStone_());
  let low: f32 = swells_(uv, 3, 121, 2);
  let mid: f32 = swells_(uv, 8, 122, 4);
  let rough: f32 = swells_(uv, 44, 123, 4);
  let worn: vec2f = worn_(uv);
  let j: f32 = splits_(bent_(bent_(bent_(uv, 0.03, 5, 124), 0.007, 18, 125), 0.002, 60, 126), 4, 127, 0.3, 2.4, 0.015) * smoothstep(-0.3, 0.12, swell_(uv, 14, 128));
  let fresh: f32 = smoothstep(-0.05, 0.3, swell_(uv, 6, 129));
  // (Lichen: rounds with a ragged rim, paler to their edge, some grown into one another; hardly any on quartz, which has nothing for it; none on a lifeless world.)
  let much: f32 = select(0.7, 0.12, fr.u_paint_rock == 5) * fr.u_paint_life;
  let r: Laid_ = things_(bent_(bent_(uv, 0.006, 26, 131), 0.003, 70, 132), 13, 130, Things_(much, 0.15, 1.0, 2.0, 1.2, 9, 0.9, 1.0, 0.0, 0.0, 6.0, 0.05, vec3f(0.02, -0.05, 0.3), 4, 0.0));
  let grown: f32 = smoothstep(0.0, 0.12, r.h) * (1.0 - j);
  let ring: f32 = 1.0 - smoothstep(0.45, 0.95, r.h / max(r.top, 1e-4));
  let g: Laid_ = things_(uv, 58, 135, Things_(0.7, 0.3, 1.1, 1.8, 1.4, 6, 0.6, 0.9, 0.15, 0.3, 2.0, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.6));
  let pit: f32 = pits_(uv, 66, 171, 0.22) * (1.0 - 0.7 * grown);
  let pan: f32 = smoothstep(0.14, 0.34, -low - 0.2 * mid);
  let on: f32 = pan * (1.0 - grown) * rests_(g, 58, 0.2);
  let is: f32 = smoothstep(0.0, 0.04, on);
  let bare: f32 = 1.0 - max(0.75 * grown, is);
  return vec2f(0.48 + 0.1 * low + 0.12 * mid + (0.09 + 0.09 * fresh) * rough - 0.11 * pan - 0.15 * pit - 0.32 * j + bare * (worn.x + own.x) + grown * (0.07 + 0.1 * ring + 0.1 * (r.id - 0.5) + 0.1 * rough) - 0.06 * pan * g.foot * (1.0 - is) + is * (0.07 * rounded_(g) + 0.18 * (g.id - 0.4)),
    clamp(0.56 + 0.38 * low + 0.24 * mid + (0.06 + 0.07 * fresh) * rough + (1.0 - 0.8 * is) * (worn.y + own.y) + grown * (0.03 + 0.06 * rough) - 0.09 * j - 0.08 * pit + on, 0.0, 1.0));
}
// The way of its own each stone breaks in, over a tone and a height, with how near the foot of something higher one is: crumbs lie there.
struct Way_ {
  tone: f32,
  high: f32,
  foot: f32,
}
// In flat layers, stepped: beds one on another, broken back block by block, each bed its own tone, pale along its broken lip, dark at the
// foot of the next (`strong`: how much). A granite's are few and thick, sheets that peel.
fn layered_(uv: vec2f, many: f32, n: i32, strong: f32) -> Way_ {
  let at: vec2f = bent_(bent_(bent_(uv, 0.02, 7, 145), 0.008, 24, 143), 0.003, 70, 144);
  let a: vec4f = beds_(at, n, 151, many, 0.24);
  let b: vec4f = beds_(at, 15, 161, 2.0, 0.24);
  let bed: f32 = fract(0.37 + 0.382 * floor(a.x + 0.5));
  let step_: f32 = 0.84 / (many + 0.6);
  return Way_(strong * (0.19 * (bed - 0.5) + 0.07 * a.w * a.w - 0.09 * a.z * a.z) + 0.06 * (a.y - 0.5) + 0.05 * (b.y - 0.5) + 0.03 * b.w * b.w, 0.06 + step_ * (a.x + 0.22 * b.x), max(a.z, 0.35 * b.z));
}
// A basalt's columns, seen from above: each its own height, its top a little hollow, some broken lower.
fn columned_(uv: vec2f) -> Way_ {
  let n: vec2i = vec2i(7, 8);
  let c: Plate_ = columns_(bent_(bent_(uv, 0.006, 9, 381), 0.0022, 44, 382), n, 383);
  let gap: f32 = clear_(c.edge - 0.012, n.x);
  let near: f32 = smoothstep(0.0, 0.16, c.edge);
  let low: f32 = step(0.8, fract(c.id * 9.7));
  let up: f32 = 0.52 + 0.2 * (fract(c.id * 5.3) - 0.5) + 0.12 * swell_(uv, 2, 386) - 0.16 * low;
  return Way_(0.16 * (fract(c.id * 3.1) - 0.5) - 0.24 * (1.0 - gap) - 0.05 * (1.0 - near), (up + 0.05 * leaning_(c) - 0.03 * smoothstep(0.1, 0.45, c.edge)) * (0.35 + 0.65 * gap), 0.5 * low);
}
// A limestone pavement: blocks with worn round lips, deep gaps between them, hollows and runnels on their tops.
fn paved_(uv: vec2f) -> Way_ {
  let n: i32 = 5;
  let j: Plate_ = plates_(bent_(bent_(uv, 0.02, 6, 391), 0.006, 26, 392), n, 393);
  let wide: f32 = 0.05 + 0.05 * fract(j.id * 6.1);
  let up: f32 = smoothstep(wide, wide + 0.05, j.edge);
  let round_: f32 = smoothstep(wide, wide + 0.3, j.edge);
  let pan: f32 = smoothstep(0.1, 0.26, swells_(uv, 9, 395, 2)) * round_;
  return Way_(0.08 * (j.id - 0.5) - 0.24 * (1.0 - up) + 0.05 * round_ - 0.09 * pan, 0.06 + 0.36 * up + 0.24 * round_ + 0.1 * (fract(j.id * 3.3) - 0.5) * up - 0.12 * pan, 1.0 - up);
}
// A slate's leaves on edge, broken off at every height, all one way.
fn onItsEdge_(uv: vec2f) -> Way_ {
  let p: vec2f = aslant_(bent_(bent_(uv, 0.006, 5, 401), 0.0014, 44, 402));
  let n: vec2i = vec2i(2, 17);
  let a: Plate_ = onEdge_(p, n, 403);
  let b: Plate_ = onEdge_(p, vec2i(2 * n.x, 2 * n.y + 5), 405);
  let gap: f32 = smoothstep(0.0, RIM_, a.edge);
  let high: f32 = 0.24 + 0.5 * a.id + 0.12 * b.id + 0.1 * (a.in_.x - 0.5);
  return Way_(0.2 * (fract(a.id * 7.7) - 0.5) + 0.1 * (b.id - 0.5) + 0.12 * (a.id - 0.5) - 0.12 * (1.0 - gap), high * (0.75 + 0.25 * gap), 0.7 * (1.0 - smoothstep(0.0, 0.6, a.id)));
}
// A quartz's: broken faces that lean every way, over larger ones, each as bright as it leans, their edges glassy, hairlines through them.
fn splintered_(uv: vec2f) -> Way_ {
  let at: vec2f = bent_(uv, 0.005, 20, 411);
  let a: vec3f = faces_(at, 6, 412, 0.4, 0.4);
  let b: vec3f = faces_(at, 17, 414, 0.17, 0.14);
  let line: f32 = splits_(uv, 5, 416, 0.7, 1.9, 0.02);
  return Way_(0.24 * (a.y - 0.5) + 0.14 * (b.y - 0.5) + 0.2 * a.x + 0.1 * (1.0 - smoothstep(0.0, 0.05, a.z)) + 0.05 * (1.0 - smoothstep(0.0, 0.06, b.z)) - 0.13 * line, 0.42 + a.x + b.x - 0.04 * line, 0.0);
}
// Its own way: sheets, columns, ledges, a pavement, leaves on edge or splinters, by its stone; crumbs at their feet; its second face, broad.
fn rockBedded_(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broadRock_(uv, 651, 2, fr.u_paint_life);
  }
  let own: vec2f = grained_(uv, itsStone_());
  let rough: f32 = swells_(uv, 30, 148, 5);
  let low: f32 = swells_(uv, 3, 142, 2);
  var w: Way_;
  switch (fr.u_paint_rock) {
    case 1: { w = columned_(uv); }
    case 2: { w = layered_(uv, 4.0, 6, 1.6); }
    case 3: { w = paved_(uv); }
    case 4: { w = onItsEdge_(uv); }
    case 5: { w = splintered_(uv); }
    default: { w = layered_(uv, 3.0, 4, 1.15); }
  }
  let n: i32 = 50;
  let p: Laid_ = things_(uv, n, 149, Things_(0.95, 0.35, 1.4, 1.8, 1.5, 5, 0.3, 0.8, 0.15, 0.4, 2.2, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.9));
  let on: f32 = step(p.id, 0.7 * w.foot * w.foot + 0.03) * rests_(p, n, 0.2);
  let is: f32 = smoothstep(0.0, 0.05, on);
  return vec2f(0.48 + w.tone + 0.16 * rough + 0.05 * low + own.x - 0.15 * w.foot * (1.0 - is) + is * (0.02 + 0.08 * rounded_(p) + 0.14 * (fract(p.id * 9.0) - 0.4)),
    clamp(w.high + 0.1 * rough + 0.09 * low + own.y + on, 0.0, 1.0));
}
// The look `kind` paints: 3, 18 or 19 (ground/looks.wgsl).
fn rockFace_(kind: i32, uv: vec2f) -> vec2f {
  switch (kind) {
    case 18: { return rockWorn_(uv); }
    case 19: { return rockBedded_(uv); }
    default: { return rockBroken_(uv); }
  }
}
