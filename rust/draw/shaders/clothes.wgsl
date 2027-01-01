//! uses: bound, made/blocks, made/flora, made/globe, person

// What a person wears, as cloth, nylon and leather are: their folds, pockets and stitches off the picture of them (rust/tailor draws it, forms::person::worn has it), their weave,
// from near, worked out here in the cloth's own metres. A dot of the picture: which way it looks beside the mesh (across, up); how open to the sky; how worn.
@group(3) @binding(180) var u_tailored: texture_2d<f32>;
@group(3) @binding(181) var tailored: sampler;
var<private> v_on_person: vec2f;

struct Clothes_ {
  // Whether there is any here; its colour, reflecting; the way it looks; how open; of what it is (`Stuff`, rust/tailor/src/sheet.rs); how much it shines, how sharply.
  is_: bool,
  own: vec3f,
  n: vec3f,
  open: f32,
  stuff: i32,
  shine: vec2f,
}
// Threads side by side, so many metres apart: how it leans across them, how low it is between them. None once a pixel holds half of one.
fn clothThreads_(x: f32, each: f32, px: f32) -> vec2f {
  let a: f32 = x / each * 6.2831853;
  return vec2f(cos(a), sin(a) * 0.5 - 0.5) * (1.0 - smoothstep(0.22, 0.5, px / each));
}
// A thin line every so far: its lean either side of it, how much of it is here.
fn clothRibs_(x: f32, each: f32, wide: f32, px: f32) -> vec2f {
  let d: f32 = (fract(x / each + 0.5) - 0.5) * each / wide;
  let here: f32 = exp(-d * d);
  return vec2f(-d * here, here) * (1.0 - smoothstep(0.6, 1.8, px / wide));
}
fn clothSpeck_(q: vec2f) -> f32 {
  return fract(sin(dot(floor(q), vec2f(12.9898, 78.233))) * 43758.547);
}
// The weave of a stuff at a place of it, m: how it leans across and up, how much darker it is.
fn clothWeave_(stuff: i32, q: vec2f, px: f32) -> vec3f {
  switch stuff {
    // Cotton: a fine twill, a stronger thread every few millimetres both ways that keeps it from tearing.
    case 0: {
      let twill: vec2f = clothThreads_(q.x + q.y * 0.55, 0.00075, px);
      let a: vec2f = clothRibs_(q.x, 0.0058, 0.00042, px);
      let b: vec2f = clothRibs_(q.y, 0.0058, 0.00042, px);
      return vec3f(0.16 * twill.x + 0.34 * a.x, 0.09 * twill.x + 0.34 * b.x, 0.1 * twill.y + 0.07 * max(a.y, b.y));
    }
    case 1: {
      let rib: vec2f = clothThreads_(q.x, 0.0034, px);
      return vec3f(0.62 * rib.x, 0.0, 0.42 * rib.y);
    }
    // Nylon: thick threads over and under.
    case 2: {
      let a: vec2f = clothThreads_(q.x, 0.00125, px);
      let b: vec2f = clothThreads_(q.y, 0.00125, px);
      let some: f32 = (clothSpeck_(q / 0.00125) - 0.5) * (1.0 - smoothstep(0.22, 0.5, px / 0.00125));
      return vec3f(0.24 * a.x + 0.2 * some, 0.24 * b.x - 0.2 * some, 0.16 * (a.y + b.y));
    }
    case 3: {
      let a: vec2f = clothThreads_(q.x + q.y, 0.0021, px);
      let b: vec2f = clothThreads_(q.x - q.y, 0.0021, px);
      return vec3f(0.2 * (a.x + b.x), 0.2 * (a.x - b.x), 0.14 * (a.y + b.y));
    }
    case 7: {
      let some: f32 = (clothSpeck_(q / 0.0009) - 0.5) * (1.0 - smoothstep(0.22, 0.6, px / 0.0009));
      return vec3f(0.7 * some, 0.5 * some, 0.25 * some);
    }
    case 9: {
      let a: vec2f = clothThreads_(q.x, 0.0017, px);
      return vec3f(0.3 * a.x, 0.0, 0.2 * a.y);
    }
    default: { return vec3f(0.0); }
  }
}
fn clothShine_(stuff: i32) -> vec2f {
  switch stuff {
    case 0, 1, 7, 8, 9: { return vec2f(0.012, 5.0); }
    case 2, 3: { return vec2f(0.045, 9.0); }
    case 4: { return vec2f(0.16, 28.0); }
    case 5: { return vec2f(0.04, 12.0); }
    default: { return vec2f(0.13, 40.0); }
  }
}
// What is worn here (`n`: as the mesh has it). Asked for every pixel of him, for its neighbours are asked.
fn clothesHere_(n: vec3f) -> Clothes_ {
  let told: vec4f = textureSample(u_tailored, tailored, v_on_person);
  let px: vec3f = dpdx(v_at);
  let py: vec3f = dpdy(v_at);
  let ox: vec2f = dpdx(v_on_person);
  let oy: vec2f = dpdy(v_on_person);
  if (v_on_person.x <= 0.0) { return Clothes_(false, vec3f(0.0), n, 1.0, 0, vec2f(0.0)); }
  // (Across the sheet, as the picture was told it: tailor's `ways` and `frame`.)
  let turned: f32 = select(-1.0, 1.0, ox.x * oy.y - ox.y * oy.x >= 0.0);
  let across: vec3f = (px * oy.y - py * ox.y) * turned;
  let up: vec3f = (py * ox.x - px * oy.x) * turned;
  let t: vec3f = normalize(across - n * dot(across, n) + vec3f(1e-9, 0.0, 0.0));
  let b: vec3f = cross(n, t);
  let stuff: i32 = i32(v_paint_person.w * 15.9375);
  let metres: f32 = f32(textureDimensions(u_tailored).x) / prs.u_dots;
  let over: f32 = max(length(ox), length(oy)) * metres;
  let weave: vec3f = clothWeave_(stuff, v_on_person * metres, over);
  let two: vec2f = told.xy * 2.0 - 1.0;
  let lean: vec2f = two - vec2f(weave.x, weave.y * select(-1.0, 1.0, dot(up, b) >= 0.0));
  let out: vec3f = normalize(t * lean.x + b * lean.y + n * sqrt(max(1.0 - dot(two, two), 0.02)));
  let own: vec3f = reflects(mix(v_paint_person.xyz, v_color, told.w)) * (1.0 + weave.z);
  // (What lies over it for good, the vest on the jacket, is told by its corners: the picture has the jacket alone.)
  return Clothes_(true, own, out, told.z * (1.0 - v_look_person.x), stuff, clothShine_(stuff));
}
// The light on them: it falls off evenly as they turn from it, a little of it goes round cloth; the sky's comes to what is open to it; cloth is paler at its edge, by its fibres.
fn clothesLit_(c: Clothes_, l: Falls_, eye: vec3f, open_: f32) -> vec3f {
  let all_: vec3f = l.ambient + l.direct;
  let strong: f32 = clamp(dot(l.direct, vec3f(1.0)) / max(dot(all_, vec3f(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  let from_: vec3f = normalize(mix(vec3f(0.0, 1.0, 0.0) + 0.25 * vec3f(eye.x, 0.0, eye.z), l.to * 1.6, strong));
  let soft_: f32 = select(0.04, 0.14, c.stuff < 4 || c.stuff > 6);
  let facing: f32 = dot(c.n, from_);
  let lit: f32 = clamp((facing + soft_) / (0.9 + soft_), 0.0, 1.0) * mix(1.0, open_, strong) * mix(1.0, c.open, 0.4);
  let low: f32 = 0.76 - 0.14 * strong;
  let dim: vec3f = mix(all_ * vec3f(low, low + 0.015, low + 0.06), l.ambient * (0.75 + 0.25 * c.n.y) + l.ground * (0.5 - 0.5 * c.n.y), strong) * c.open;
  let light: vec3f = dim + max(all_ * 1.05 - dim, vec3f(0.0)) * lit;
  let side: f32 = 1.0 - clamp(dot(c.n, eye), 0.0, 1.0);
  let fuzz: f32 = select(0.0, 0.3, c.stuff < 2 || c.stuff > 6) * pow(side, 3.0) * c.open;
  let glint: f32 = c.shine.x * pow(clamp(dot(c.n, normalize(from_ + eye)), 0.0, 1.0), c.shine.y) * lit;
  let sky: f32 = c.shine.x * 0.35 * pow(side, 4.0) * c.open;
  return c.own * light * (1.0 + fuzz) + l.direct * glint * 1.6 + l.ambient * sky;
}
