// A seed stem's head near the eye, cut out of its blade's last triangle: an ear of overlapping scales, a plume of hairs, a panicle of thin branches with
// their grains, each by its form (forms::grass::genes `Head`). Whole, that triangle was a flat strip of paper half a metre long, white where a world's
// heads are silver: a wood's floor covered with them (World 27, 2026-12-24). Its outlines, and about where up its stem it begins, are its pictures' far
// off (forms::grass::paint `head_line`, stems `HEAD_FROM`).

// How wide a head may be, of its triangle's half width at its foot: the triangle narrows from there, the head not before its middle.
const HEAD_: f32 = 0.45;

fn headHash_(i: f32, own: f32) -> f32 {
  return fract(sin(i * 12.9898 + own * 78.233) * 43758.547);
}

// Whether a place of a head's triangle is in it (x > 0.5), and its brightness there, some 0.9 on the whole (y). `h`: how far aside its stalk, of the triangle's
// half width at its foot; how far up it; its form; its own share. `px`: a pixel there, in the first two. What is finer than two or three pixels goes into
// its mean: a plain slender shape as wide as it covers, never scattered dots; then its whole outline once a few pixels hold it, where its pictures take over
// (the owner's rule, 2026-12-22: far as near).
fn headCut_(h: vec4f, px: vec2f) -> vec2f {
  let form: i32 = i32(h.z + 0.5);
  let own: f32 = h.w;
  // (Its stalk alone under where it begins.)
  var from_: f32 = 0.0;
  switch form {
    case 3: { from_ = 0.2; }
    case 4: { from_ = 0.1; }
    case 7: { from_ = 0.33; }
    case 9: { from_ = 0.47; }
    default: {}
  }
  let t: f32 = (h.y - from_) / (1.0 - from_);
  let py: f32 = px.y / (1.0 - from_);
  let a: f32 = abs(h.x) / HEAD_;
  if (t < 0.0) {
    return vec2f(select(0.0, 1.0, a < 0.15), 0.8);
  }
  let side: f32 = select(0.0, 0.5, h.x > 0.0);
  let room: f32 = 0.98 * (1.0 - h.y) / HEAD_;
  let bell: f32 = min(2.0 * sqrt(max(t * (1.0 - t), 0.0)), room);
  // (A pixel across it, its full width 1. What is thin in it fills out to its mean as it nears a pixel's width, never at once: a ring of them changed
  // shape as one walked.)
  let ax: f32 = px.x / HEAD_;
  let fill: f32 = smoothstep(0.06, 0.17, ax);
  let whole: f32 = smoothstep(0.2, 0.9, ax);
  switch form {
    case 6, 9: { return plumeCut_(t, a, vec2f(ax, py), side, max(bell, 0.16 * (1.0 - t)), whole, own, form); }
    case 1: {
      // (An open panicle: thin branches out and up, grains along them.)
      let q: f32 = t * 7.0 - 1.3 * a + side + own;
      let f: f32 = fract(q) - 0.5;
      let r: f32 = headHash_(floor(q), own);
      let wide: f32 = min(1.45 * (1.0 - t) * min(1.0, 0.45 + 3.0 * t), room);
      let full: f32 = smoothstep(0.04, 0.1, max(ax, 5.5 * py));
      let reach: f32 = wide * mix(0.6 + 0.4 * r, mix(0.42, 0.9, whole), full);
      let k: f32 = 5.0 * a / max(wide, 1e-3) + 3.0 * r;
      let off: f32 = f - 0.16 * (headHash_(floor(k) + 31.0 * floor(q), own) - 0.5);
      let g: f32 = fract(k) - 0.5;
      let grain: bool = a > 0.22 * wide * (0.6 + 0.4 * r) && off * off / 0.03 + g * g / 0.13 < 1.0;
      let held: bool = a < reach && (grain || abs(f) <= mix(0.045, 0.5, full));
      return vec2f(select(0.0, 1.0, held || a < 0.07), select(0.72, mix(0.8 + 0.3 * r, 0.9, full), held));
    }
    case 4: { return fingersCut_(t, h.x / HEAD_, fill, whole, py, own); }
    case 5: {
      // (Short ears held out on one side.)
      let q: f32 = t * 4.0 - 0.9 * a + own;
      let r: f32 = headHash_(floor(q), own);
      let reach: f32 = bell * mix(0.6 + 0.4 * r, mix(0.5, 1.0, whole), fill);
      let held: bool = h.x > 0.0 && a < reach && abs(fract(q) - 0.5) <= mix(0.17, 0.5, fill);
      return vec2f(select(0.0, 1.0, held || a < 0.07), select(0.72, mix(0.8 + 0.3 * r, 0.9, fill), held));
    }
    case 8: {
      // (A rush's cluster on its side, its stem going on over it.)
      let f: f32 = fract(t * 9.0 - 0.7 * a + own);
      let u: f32 = min(t / 0.4, 1.0);
      let edge_: f32 = min(2.0 * sqrt(u * (1.0 - u)) * mix(0.55 + 0.45 * f, mix(0.8, 1.0, whole), fill), room);
      let on: bool = (h.x > 0.0 && a < edge_) || a < 0.12;
      return vec2f(select(0.0, 1.0, on), mix(0.7 + 0.4 * smoothstep(0.0, 0.5, f), 0.85, select(fill, 1.0, t > 0.4)));
    }
    default: {}
  }
  // (An ear: scales one over the other up both its sides, their tips out and up, dark where one goes under the next, a bristle off many a tip. Round, so
  // darker to its sides, one of them its light one. Slender near the eye, by degrees nearly as wide as its pictures: as wide there, it was a flat leaf with
  // teeth, and a meadow of them weighed more than its blades: World 27, 2026-12-24.)
  let many: f32 = select(select(26.0, 22.0, form == 3), 17.0, form == 7);
  let q: f32 = t * many - 1.1 * a + side + own;
  let f: f32 = fract(q);
  let r: f32 = headHash_(floor(q), own);
  let mean: f32 = smoothstep(0.15, 0.4, max(py * many, 0.7 * ax));
  let slender: f32 = min(select(min((1.0 - t) * 5.0, 1.0) * min(1.0, 0.5 + 6.0 * t), bell, form == 2), room) * mix(0.34, 0.78, whole);
  let edge_: f32 = slender * mix(0.66 + 0.34 * f, mix(0.82, 1.0, whole), mean);
  let bristle: bool = r > 0.35 && a < slender * (1.0 + 0.9 * r * (1.0 - mean)) && abs(f - 0.86) < 0.09 * (1.0 - mean);
  let out_: f32 = min(a / max(edge_, 1e-3), 1.0);
  let tone_: f32 = (0.78 + 0.32 * smoothstep(0.0, 0.45, f) - 0.1 * smoothstep(0.75, 1.0, f)) * (0.92 + 0.16 * r) * (1.05 - 0.26 * out_ * out_ + select(-0.07, 0.07, h.x > 0.0) * out_);
  return vec2f(select(0.0, 1.0, a < edge_ || (bristle && form != 7)), mix(tone_, 0.9, mean));
}

// A plume, cotton: tufts of fine hairs, out and up from its stalk, thinner to their tips. `t` up it, `a` aside (its full width 1), `px` a pixel aside, up.
fn plumeCut_(t: f32, a: f32, px: vec2f, side: f32, full: f32, whole: f32, own: f32, form: i32) -> vec2f {
  let many: f32 = select(9.0, 5.0, form == 9);
  let q: f32 = t * many - 1.5 * a + side + own;
  let r: f32 = headHash_(floor(q), own);
  let tufts_: f32 = 1.0 - smoothstep(0.12, 0.35, max(px.y * many, 1.5 * px.x));
  let under: f32 = 1.0 - fract(q);
  let tuft: f32 = 1.0 - under * under;
  let k: f32 = (t - 0.2 * a - 0.07 * a * a) * 120.0 + side + 17.0 * own;
  let hair: f32 = headHash_(floor(k), own + 0.37);
  let hairs: f32 = 1.0 - smoothstep(0.25, 0.6, max(px.y * 120.0, 28.0 * px.x));
  let edge_: f32 = full * mix(mix(0.74, 1.0, whole), (0.5 + 0.5 * tuft) * (0.82 + 0.18 * r), tufts_) * mix(mix(0.88, 1.0, whole), 0.68 + 0.32 * hair, hairs);
  let gap: f32 = 0.3 * hairs * smoothstep(0.55, 1.0, a / max(edge_, 1e-3));
  let tone_: f32 = (1.0 + tufts_ * (0.16 * tuft - 0.11 + 0.1 * (r - 0.5))) * (1.0 + 0.16 * hairs * (hair - 0.5)) * (0.9 + 0.1 * smoothstep(0.0, 0.25, a));
  return vec2f(select(0.0, 1.0, a < edge_ && abs(fract(k) - 0.5) < 0.5 - gap), 0.93 * tone_);
}

// Four thin ears set off from the stalk's top, apart the more the higher; closer and thicker as they `fill`, till they are one. `x`: aside, its full width 1.
fn fingersCut_(t: f32, x: f32, fill: f32, whole: f32, py: f32, own: f32) -> vec2f {
  let apart: f32 = smoothstep(0.0, 1.0, t / 0.72) * mix(1.05, mix(0.25, 0.4, whole), fill);
  let half: f32 = mix(0.085, mix(0.12, 0.15, whole), fill);
  for (var i: i32 = 0; i < 4; i++) {
    let e: f32 = f32(i) / 1.5 - 1.0;
    let ends: f32 = mix(0.72 * (1.0 - 0.16 * abs(e) - 0.1 * headHash_(f32(i), own)), 0.65, fill);
    let d: f32 = abs(x - e * apart * (0.9 + 0.2 * headHash_(f32(i + 3), own)));
    if (t < ends && d < half * min(1.0, (ends - t) * 12.0)) {
      return vec2f(1.0, mix(0.74 + 0.34 * fract(t * 26.0 + 0.3 * f32(i) - 5.0 * d), 0.9, max(fill, smoothstep(0.15, 0.4, py * 26.0))));
    }
  }
  return vec2f(select(0.0, 1.0, abs(x) < 0.1 && t < 0.03), 0.75);
}
