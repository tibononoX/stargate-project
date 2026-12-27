//! uses: metal, noised

// The Tel'tak's paints (forms::teltak, docs/TELTAK_PLAN.md): its stone of a hull, the gold of its inlays, the signs in its side windows. The gold's pattern and the
// signs are the game's own, of straight strokes only. `l`: where on its sheet, m; `px`: how wide a pixel is there, m.

// What a pixel of an inlay is: its colour's share, how far it is a groove, which way its face leans on its sheet.
struct Inlay_ {
  tone: f32,
  groove: f32,
  lean: vec2f,
}

fn inlayHash_(p: vec2f) -> vec2f {
  let q: vec3f = fract(vec3f(p.xyx) * vec3f(0.1031, 0.1030, 0.0973));
  let r: vec3f = q + dot(q, q.yzx + 33.33);
  return fract((r.xx + r.yz) * r.zy);
}
// The cells about places strewn one a square: how far the nearest border is (its third: the way to it, an angle's two; its fourth and on the cell's own number).
struct Cell_ {
  far: f32,
  to: vec2f,
  own: f32,
}
fn inlayCell_(p: vec2f) -> Cell_ {
  let i: vec2f = floor(p);
  let f: vec2f = p - i;
  var best: f32 = 9.0;
  var at: vec2f = vec2f(0.0);
  var on: vec2f = vec2f(0.0);
  for (var y: i32 = -1; y <= 1; y++) {
    for (var x: i32 = -1; x <= 1; x++) {
      let g: vec2f = vec2f(f32(x), f32(y));
      let r: vec2f = g + 0.1 + 0.8 * inlayHash_(i + g) - f;
      let d: f32 = dot(r, r);
      if (d < best) {
        best = d;
        at = r;
        on = g;
      }
    }
  }
  var far: f32 = 9.0;
  var to: vec2f = vec2f(1.0, 0.0);
  for (var y: i32 = -2; y <= 2; y++) {
    for (var x: i32 = -2; x <= 2; x++) {
      let g: vec2f = on + vec2f(f32(x), f32(y));
      let r: vec2f = g + 0.1 + 0.8 * inlayHash_(i + g) - f;
      let w: vec2f = r - at;
      let l: f32 = dot(w, w);
      if (l > 1e-4) {
        let way: vec2f = w / sqrt(l);
        let d: f32 = dot(0.5 * (r + at), way);
        if (d < far) {
          far = d;
          to = way;
        }
      }
    }
  }
  return Cell_(far, to, inlayHash_(i + on + 71.7).x);
}
// A groove so wide, m, its border so far off; no thinner than a pixel, but then as much fainter.
fn grooved_(far: f32, wide: f32, px: f32) -> f32 {
  let w: f32 = max(wide, 0.6 * px);
  return smoothstep(w + 0.6 * px, max(w - 0.6 * px, 0.0), far) * min(1.0, wide / w);
}
// Broad plates parted by deep grooves, most of them cut across again by finer strokes that run one way in each.
fn inlay_(l: vec2f, px: f32) -> Inlay_ {
  let big: f32 = 2.3;
  let a: Cell_ = inlayCell_(l * big);
  let deep: f32 = a.far / big;
  let turn_: f32 = 6.2832 * a.own;
  let c: f32 = cos(turn_);
  let s: f32 = sin(turn_);
  let many: vec2f = vec2f(3.0, 8.5);
  let q: vec2f = vec2f(c * l.x + s * l.y, c * l.y - s * l.x) * many + 40.0 * a.own;
  let b: Cell_ = inlayCell_(q);
  // (Told in m again: its strokes lie closer one way than the other.)
  let across: vec2f = b.to * many;
  let fine: f32 = b.far / max(length(across), 1e-3);
  let some: f32 = step(0.3, a.own);
  let g1: f32 = grooved_(deep, 0.017, px);
  let g2: f32 = 0.8 * some * grooved_(fine, 0.009, px);
  let shown: f32 = smoothstep(0.02, 0.006, px);
  let round1: f32 = smoothstep(0.055, 0.02, deep) * (1.0 - g1);
  let round2: f32 = some * smoothstep(0.028, 0.010, fine) * (1.0 - g2);
  let back: vec2f = normalize(vec2f(c * across.x - s * across.y, s * across.x + c * across.y));
  let tone: f32 = 1.0 + 0.24 * (a.own - 0.5) + 0.16 * some * (b.own - 0.5) * smoothstep(0.05, 0.02, px);
  return Inlay_(tone, max(g1, g2), (0.55 * a.to * round1 + 0.40 * back * round2) * shown);
}
// The signs in its side windows: strokes along and across, on a net, two in three of them there; how much one is there.
fn signs_(l: vec2f, px: f32) -> f32 {
  let p: vec2f = l / 0.075;
  let i: vec2f = floor(p);
  let f: vec2f = p - i;
  let here: vec2f = inlayHash_(i);
  let right: vec2f = inlayHash_(i + vec2f(1.0, 0.0));
  let over: vec2f = inlayHash_(i + vec2f(0.0, 1.0));
  var far: f32 = 1.0;
  if (here.x < 0.62) { far = min(far, f.y); }
  if (over.x < 0.62) { far = min(far, 1.0 - f.y); }
  if (here.y < 0.62) { far = min(far, f.x); }
  if (right.y < 0.62) { far = min(far, 1.0 - f.x); }
  return mix(0.38, 1.0 - smoothstep(0.16, 0.16 + max(0.08, px / 0.05), far), smoothstep(0.06, 0.02, px));
}
// What the hull's stone makes of its colour, and the slope of its grain: soft clouds a metre or two wide, hardly rubbed, a grain; clean (the owner, 2026-12-25, of
// the jumper's: "more uniform, clean", then "a bit more grain").
struct HullStone_ {
  tone: vec3f,
  slope: vec3f,
}
fn hullStone_(p: vec3f, px: f32) -> HullStone_ {
  let m: Metal_ = metal_(0.7 * p + 5.0, 0.7 * px);
  let cloud: f32 = 0.6 * metalNoise_(p * 0.55 + 3.0).w + 0.4 * metalNoise_(p * 1.7 + 11.0).w;
  let light: f32 = 1.0 + 0.30 * (cloud - 0.5) + 0.42 * (m.tones_ - 1.0);
  return HullStone_(mix(vec3f(1.03, 1.0, 0.96), vec3f(0.97, 1.0, 1.04), cloud) * light, m.slope);
}
