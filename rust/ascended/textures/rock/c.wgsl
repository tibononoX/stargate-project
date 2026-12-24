//! uses: bound, made/blocks, textures/painting, textures/stone
// Its colours by the scale.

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
  return Way_(0.2 * (fract(a.id * 7.7) - 0.5) + 0.1 * (b.id - 0.5) + 0.12 * (a.id - 0.5) - 0.12 * (1.0 - gap), high * (0.75 + 0.25 * gap), 0.7 * smoothstep(0.6, 0.0, a.id));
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
fn painted(uv: vec2f) -> vec2f {
  if (fr.u_paint_variant == 1) {
    return broad_(uv, 651, 0.8, 0.8, 0.2);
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
