// A bamboo's culms (the plant maker's slice 3, docs/plant-maker-plan/03-bamboo.md; mat 59, `forms::flora::culms`), painted alike near and for its pictures
// (tools/today/lean.mjs puts the call at the head of `paintedFlora` and `paintedFlora_bake`): its nodes, its grooves, its wax, its sheaths. Its relief by
// its light alone, no corner moved. uv: round it, 0 to 1; how many internodes lie below, so that each whole number is a node, however few its rings.
// told: its wax (1 grown this year, -1 a shoot in its sheaths still), how dry it is (1 dead straw), how far up it is.
// A: how swollen its nodes, how deep its grooves, the white ring of wax under each node, the pale hairy band there. B: its second colour (its stripes',
// its sheaths'), how striped. C: how far up its sheaths are kept.

fn culmDraw(a: f32, b: f32) -> f32 { return fract(sin(a * 127.1 + b * 311.7) * 43758.5453); }
// Soft along x, `many` steps round (0 and `many` the same, so that a culm has no seam).
fn culmRound(x: f32, many: f32, own: f32) -> f32 {
  let at = x * many;
  let i = floor(at);
  let f = at - i;
  let k = f * f * (3.0 - 2.0 * f);
  return mix(culmDraw(i % many, own), culmDraw((i + 1.0) % many, own), k);
}

// Its branches (mat 56, a bark's; C.w under 0 tells a bamboo's): its culms' green, duller, no bark's cracks, which would read its nodes' numbers for theirs.
fn culmTwig(at: vec3f, bark: vec3f) -> vec3f {
  return mix(bark, vec3f(0.5, 0.47, 0.3), 0.25) * (0.86 + 0.14 * culmDraw(floor(at.y * 3.0), 7.0));
}

fn culmPaint(uv: vec2f, at: vec3f, told: vec3f, bark: vec3f, A: vec4f, B: vec4f, C: vec4f, n: ptr<function, vec3f>) -> vec3f {
  let k = floor(uv.y);
  let f = uv.y - k;
  // (Finer than a pixel its nodes go into their mean: they would only tremble.)
  let wide = fwidth(uv.y);
  let near = smoothstep(0.45, 0.12, wide);
  let round_ = fract(uv.x);
  let shoot = step(told.x, -0.5);
  let wax = clamp(told.x, 0.0, 1.0) * (1.0 - told.y);
  let edge = min(f, 1.0 - f);
  let soft = max(wide, 0.004);

  // (Its green, a little yellower and greyer up an old culm than on a young one; each internode a hair lighter or darker than the next.)
  var c = bark * (0.95 + 0.1 * culmDraw(k, 3.0) * near) * (1.0 - 0.1 * (1.0 - wax) * (1.0 - told.z));
  // (Striped along, each internode its own stripes, never round it: a golden bamboo's.)
  let line = culmRound(round_, 11.0, 17.0 + k);
  c = mix(c, B.xyz, B.w * mix(0.35, smoothstep(0.52, 0.6, line), near));
  // (Dead: straw, greyer at its foot.)
  let straw = mix(vec3f(0.62, 0.53, 0.36), vec3f(0.74, 0.62, 0.38), told.z);
  c = mix(c, straw * (0.92 + 0.12 * culmDraw(k, 5.0)), told.y);
  // (Its first year's powder, thickest under each node and worn off in streaks.)
  let powdered = 0.65 + 0.35 * culmRound(round_, 7.0, 41.0 + k);
  c = mix(c, vec3f(0.76, 0.83, 0.79), wax * mix(0.38, (0.24 + 0.3 * f * f) * powdered, near));

  // Its nodes: the scar a dark line; the swelling over it, a ridge of its own on some; white wax, or pale hairs, beside it.
  var high = 0.0;
  let scar = smoothstep(0.016 + soft, 0.004, edge);
  high += A.x * (exp(-pow(edge / 0.028, 2.0)) + 0.7 * exp(-pow((f - 0.05) / 0.016, 2.0)));
  c *= 1.0 - 0.42 * scar * near * (1.0 - 0.4 * told.y);
  let under = smoothstep(0.90, 0.935, f) * smoothstep(1.0, 0.975, f);
  c = mix(c, vec3f(0.84, 0.86, 0.82), 0.7 * A.z * under * near * (1.0 - 0.7 * told.y));
  let band = smoothstep(0.085, 0.05, edge) * smoothstep(0.004, 0.016, edge);
  c = mix(c, vec3f(0.80, 0.78, 0.68), 0.75 * A.w * band * near * (1.0 - 0.5 * told.y));

  // (Its groove, over each branch, on the side its node's branch is: one side and the other in turn.)
  let side = 0.5 * abs(k - 2.0 * floor(0.5 * k));
  let off = abs(fract(round_ - side + 0.5) - 0.5);
  let groove = A.y * smoothstep(0.12, 0.03, off) * smoothstep(0.0, 0.10, f) * smoothstep(1.0, 0.86, f);
  c *= 1.0 - 0.22 * groove * near;
  high -= 0.8 * groove;

  // (Its sheaths: papery, streaked along, each from its node most of the way to the next, its edge wrapped over: kept on some, low down; a shoot's all.)
  let kept = max(shoot, step(told.z, 0.45 * C.x) * step(0.001, C.x) * step(culmDraw(k, 9.0), 0.35 + C.x));
  let long = mix(0.62 + 0.25 * culmDraw(k, 11.0), 1.0, shoot);
  let lap = smoothstep(long + 0.02, long - 0.02, f + 0.12 * off);
  let husk = B.xyz * (0.78 + 0.3 * culmRound(round_, 13.0, 23.0 + k)) * mix(1.0, 0.72 + 0.4 * f, shoot);
  c = mix(c, husk, kept * mix(0.6 * long, lap, near) * (1.0 - 0.3 * told.y));
  high += 0.6 * kept * lap;

  let dpx = dpdx(at);
  let dpy = dpdy(at);
  let r1 = cross(dpy, *n);
  let r2 = cross(*n, dpx);
  let det = dot(dpx, r1);
  let tilted = abs(det) * (*n) - sign(det) * (dpdx(high) * r1 + dpdy(high) * r2) * 0.0035 * near;
  *n = select(*n, normalize(tilted), dot(tilted, tilted) > 1e-20);
  return c * (0.94 + 0.12 * culmRound(round_, 5.0, floor(at.y * 1.3)) * near);
}
