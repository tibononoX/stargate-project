//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

// The way of its own each stone breaks in, over a tone and a height, with how near the foot of something higher one is: crumbs lie there.
struct Way_ {
  tone: f32,
  high: f32,
  foot: f32,
}
// In flat layers, stepped: beds one on another, broken back block by block, each bed its own tone. A granite's are few and thick, sheets that peel.
fn layered_(uv: vec2f, v: i32, many: f32, n: i32) -> Way_ {
  let at: vec2f = bent_(bent_(bent_(uv, 0.02, 7, 145), 0.008, 24, 143), 0.003, 70, 144);
  let a: vec4f = beds_(at, n + 2 * v, 151 + 40 * v, many, 0.24);
  let b: vec4f = beds_(at, 15 + 6 * v, 161 + 40 * v, 2.0, 0.24);
  let bed: f32 = fract(0.37 + 0.382 * floor(a.x + 0.5));
  let step_: f32 = (0.84 - 0.2 * f32(v)) / (many + 0.6);
  return Way_(0.17 * (bed - 0.5) + 0.06 * (a.y - 0.5) + 0.03 * (b.y - 0.5) + 0.02 * max(a.w, 0.2 * b.w), 0.06 + step_ * (a.x + 0.22 * b.x), max(a.z, 0.35 * b.z));
}
// A basalt's columns, seen from above: each its own height, its top a little hollow, some broken lower.
fn columned_(uv: vec2f, v: i32) -> Way_ {
  let n: vec2i = select(vec2i(7, 8), vec2i(24, 28), v == 1);
  let c: Plate_ = columns_(bent_(bent_(uv, 0.006 - 0.004 * f32(v), 9, 381), 0.0022, 44, 382), n, 383 + 40 * v);
  let gap: f32 = clear_(c.edge - 0.012, n.x);
  let near: f32 = smoothstep(0.0, 0.16, c.edge);
  let low: f32 = step(0.8, fract(c.id * 9.7));
  let up: f32 = 0.52 + 0.2 * (fract(c.id * 5.3) - 0.5) + 0.12 * swell_(uv, 2, 386) - 0.16 * low;
  return Way_(0.16 * (fract(c.id * 3.1) - 0.5) - 0.24 * (1.0 - gap) - 0.05 * (1.0 - near), (up + 0.05 * leaning_(c) - 0.03 * smoothstep(0.1, 0.45, c.edge)) * (0.35 + 0.65 * gap), 0.5 * low);
}
// A limestone pavement: blocks with worn round lips, deep gaps between them, hollows and runnels on their tops.
fn paved_(uv: vec2f, v: i32) -> Way_ {
  let n: i32 = 5 + 9 * v;
  let j: Plate_ = plates_(bent_(bent_(uv, 0.02, 6, 391), 0.006, 26, 392), n, 393 + 40 * v);
  let wide: f32 = 0.05 + 0.05 * fract(j.id * 6.1);
  let up: f32 = smoothstep(wide, wide + 0.05, j.edge);
  let round_: f32 = smoothstep(wide, wide + 0.3, j.edge);
  let pan: f32 = smoothstep(0.1, 0.26, swells_(uv, 9 + 9 * v, 395, 2)) * round_;
  return Way_(0.08 * (j.id - 0.5) - 0.24 * (1.0 - up) + 0.05 * round_ - 0.09 * pan, 0.06 + 0.36 * up + 0.24 * round_ + 0.1 * (fract(j.id * 3.3) - 0.5) * up - 0.12 * pan, 1.0 - up);
}
// A slate's leaves on edge, broken off at every height, all one way.
fn edged_(uv: vec2f, v: i32) -> Way_ {
  let p: vec2f = aslant_(bent_(bent_(uv, 0.006, 5, 401), 0.0014, 44, 402));
  let n: vec2i = select(vec2i(2, 17), vec2i(5, 34), v == 1);
  let a: Plate_ = onEdge_(p, n, 403 + 40 * v);
  let b: Plate_ = onEdge_(p, vec2i(2 * n.x, 2 * n.y + 5), 405 + 40 * v);
  let gap: f32 = smoothstep(0.0, RIM_, a.edge);
  let high: f32 = 0.24 + 0.5 * a.id + 0.12 * b.id + 0.1 * (a.in_.x - 0.5);
  return Way_(0.2 * (fract(a.id * 7.7) - 0.5) + 0.1 * (b.id - 0.5) + 0.12 * (a.id - 0.5) - 0.12 * (1.0 - gap), high * (0.75 + 0.25 * gap), 0.7 * smoothstep(0.6, 0.0, a.id));
}
// A quartz's: long broken faces that lean every way, over larger ones, hairlines through them.
fn splintered_(uv: vec2f, v: i32) -> Way_ {
  let at: vec2f = bent_(uv, 0.005, 20, 411);
  let a: vec3f = faces_(at, 6 + 5 * v, 412 + 40 * v, 0.3, 0.34);
  let b: vec3f = faces_(at, 17 + 9 * v, 414 + 40 * v, 0.14, 0.12);
  let line: f32 = splits_(uv, 5, 416, 0.7, 1.9, 0.02) * f32(1 - v);
  return Way_(0.16 * (a.y - 0.5) + 0.1 * (b.y - 0.5) + 0.14 * a.x - 0.13 * line, 0.42 + a.x + b.x - 0.04 * line, 0.0);
}
// Its own way: sheets, columns, ledges, a pavement, leaves on edge or splinters, by its stone; crumbs at their feet; its second face, broad (no line holds in
// it): the same, wider.
fn painted(uv: vec2f) -> vec2f {
  let v: i32 = fr.u_paint_variant;
  let own: vec2f = grained_(uv, stoneOf_());
  let rough: f32 = swells_(uv, 30, 148 + 40 * v, 5);
  let low: f32 = swells_(uv, 3, 142 + 40 * v, 2);
  var w: Way_;
  switch (fr.u_paint_rock) {
    case BASALT_: { w = columned_(uv, v); }
    case SANDSTONE_: { w = layered_(uv, v, f32(4 - v), 6); }
    case LIMESTONE_: { w = paved_(uv, v); }
    case SLATE_: { w = edged_(uv, v); }
    case QUARTZ_: { w = splintered_(uv, v); }
    default: { w = layered_(uv, v, 3.0 - f32(v), 4); }
  }
  let n: i32 = 50 + 30 * v;
  let p: Laid_ = things_(uv, n, 149, Things_(0.95, 0.35, 1.4, 1.8, 1.5, 5, 0.3, 0.8, 0.15, 0.4, 2.2, 0.12, vec3f(1.0, 0.0, 1.0), 4, 0.9));
  let on: f32 = step(p.id, 0.7 * w.foot * w.foot + 0.03) * rests_(p, n, 0.2);
  let is: f32 = smoothstep(0.0, 0.05, on);
  return vec2f(0.48 + w.tone + 0.16 * rough + 0.05 * low + own.x - 0.15 * w.foot * (1.0 - is) + is * (0.02 + 0.08 * rounded_(p) + 0.14 * (fract(p.id * 9.0) - 0.4)),
    clamp(w.high + 0.1 * rough + 0.09 * low + own.y + on, 0.0, 1.0));
}
