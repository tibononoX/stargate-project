//! uses: lattice, made/blocks, made/cover, made/relief, sheet, sums, world

// What each ground shows of itself from some 300 m up to space (rust-plan/20-the-ground, 40): the owner, 2026-12-26, of the soft lumps of light and dark that lay
// over all of them there: "Those blurry ground textures needs some rework", then "Can you improve all the already made grounds in similar ways too?". The tone a place
// had (fromHigh.wgsl landToneAt: its low ground wetter, its rises drier) says how much there is of each now, in patches whose edges are ragged at every size a pixel
// can tell, each with a grain of its own; so far off that none of it can be told, that tone is what is left of it.

// How much there is of each at the place its covers were read last: grass and what is like it, stony and dry, sand, bare rock and lava. (The far land gives its covers back
// before its tone is asked: `toneFar_`, told there.)
var<private> toneKinds_: vec4f = vec4f(1.0, 0.0, 0.0, 0.0);
var<private> toneFar_: bool = false;
fn toneKindsNow_() -> vec4f {
  let stony: f32 = cw9_ + cw10_ + cw11_ + cw13_ + cw14_ + cw17_ + cw18_;
  let sand: f32 = cw15_ + cw16_;
  let rock: f32 = cw1_ + cw12_ + cw30_ + cw31_;
  return vec4f(max(0.0, 1.0 - stony - sand - rock), stony, sand, rock);
}

// Two soft noises drawn long: their cells' lines run by whole numbers of the sheet's cells (m: how many across, along x and y, then along), so that the same cell is found from anywhere.
fn sheetLong_(p: vec2f, m: vec4i, salt: i32) -> vec2f {
  let by: vec4f = vec4f(m) / SHEET_;
  let g: vec2f = vec2f(dot(by.xy, p), dot(by.zw, p));
  let o: vec2f = floor(g);
  let c: vec2i = vec2i(m.x * sheetCell_.x + m.y * sheetCell_.y, m.z * sheetCell_.x + m.w * sheetCell_.y) + vec2i(o);
  var f: vec2f = g - o;
  f = f * f * (3.0 - 2.0 * f);
  let a: vec2f = mix(sheetFour_(c, salt).xy, sheetFour_(c + vec2i(1, 0), salt).xy, f.x);
  let b: vec2f = mix(sheetFour_(c + vec2i(0, 1), salt).xy, sheetFour_(c + vec2i(1, 1), salt).xy, f.x);
  return mix(a, b, f.y);
}

// So much over a line, its edge as wide as a pixel is; on foot hardly an edge.
fn past_(x: f32, soft: f32) -> f32 { return smoothstep(-soft, soft, x); }

// The same for the patches of a land: little by little, with no edge anywhere. A soft noise cut at one value is a camouflage print, whatever is broken off its edges (2026-12-26 and 27).
fn graded_(x: f32) -> f32 { return past_(x, 0.8); }

// Low scrub, one tuft at the most to a cell of 12 m. thick: how many of them stand, 0 to 1; ragged: how far its edge is out of round. Of many sizes, and never cut from a noise.
fn tufts_(p: vec2f, thick: f32, ragged: f32, px: f32) -> f32 {
  let g: vec2f = p * (83.0 / SHEET_);
  let o: vec2f = floor(g);
  let h: vec4f = sheetFour_(sheetCell_.xy * 83 + vec2i(o), 3212);
  let r: f32 = 0.24 * (0.35 + 0.65 * h.z * h.z);
  let w: f32 = 0.024 + 0.7 * px * 83.0 / SHEET_;
  let off: f32 = length(g - o - (r + h.xy * (1.0 - 2.0 * r))) + ragged * r;
  return smoothstep(0.0, 0.12, thick - 0.15 - 0.85 * h.w) * (1.0 - smoothstep(r - w, r + w, off)) * min(1.0, r / w);
}

// How dark a bare rock's joints are at p, 0 to 1: cracks each with a place, a length and a lean of its own, one at the most by each corner of a net drawn long (m, as `sheetLong_`'s: across them,
// then along them; wide: its cells, m, the same two ways), thinning out to both its ends. Straight all along: as the lines where two soft noises crossed their middles, they were level lines, and
// wound over whole slopes in curls and closed rings (ticket 238).
fn jointsFar_(p: vec2f, m: vec4i, wide: vec2f, salt: i32, px: f32) -> f32 {
  let by: vec4f = vec4f(m) / SHEET_;
  let g: vec2f = vec2f(dot(by.xy, p), dot(by.zw, p));
  let o: vec2f = floor(g);
  let c: vec2i = vec2i(m.x * sheetCell_.x + m.y * sheetCell_.y, m.z * sheetCell_.x + m.w * sheetCell_.y) + vec2i(o);
  var dark: f32 = 0.0;
  for (var k: i32 = 0; k < 4; k++) {
    let at: vec2i = vec2i(k & 1, k >> 1u);
    let h: vec4f = sheetFour_(c + at, salt);
    // (None of it past the next corner: 0.3 cells off its own, 0.62 half its length, 0.25 aside by its lean.)
    let half_: f32 = 0.12 + 0.5 * h.z * h.z;
    let to: vec2f = g - o - vec2f(at) - 0.6 * (h.xy - 0.5);
    let left: f32 = 1.0 - abs(to.y) / half_;
    if (left <= 0.0 || h.w < 0.55) {
      continue;
    }
    let lean: f32 = 0.16 * (fract(7.0 * h.w) - 0.5);
    let thick: f32 = mix(0.6, 2.6, h.z) * sqrt(left);
    let soft: f32 = 0.6 + 0.8 * px;
    dark = max(dark, min(1.0, 2.0 * thick / soft) * smoothstep(0.0, 0.3, left) * (1.0 - smoothstep(max(thick - soft, 0.0), thick + soft, abs(to.x * wide.x - lean * to.y * wide.y))));
  }
  return dark;
}

// A ground's colour c by its water and its wind, a pixel px m wide. d: the way out there; tone: from wet, -1, to dry, 1; much: how strongly (less on snow, none under woods).
fn landShown_(c: vec3f, q: vec3f, d: vec3f, tone: f32, much: f32, px: f32) -> vec3f {
  let soft_tone: vec3f = 1.0 + 0.3 * much * tone * vec3f(1.1, 0.9, 1.1);
  let left: f32 = 1.0 - lost(px, 900.0);
  let kinds: vec4f = select(toneKindsNow_(), toneKinds_, toneFar_);
  toneFar_ = false;
  if (left <= 0.0 || much <= 0.0) {
    return c * soft_tone;
  }
  // (Its rags: four sizes of the land's own lattices, 860 m to 47, each gone while it is still some five pixels wide.)
  let pr: f32 = 1.3 * px;
  let n: vec4f = vec4f(soft_(12, R_ALL_[12], 860.0, q, 3200, pr), soft_(20, R_ALL_[20], 400.0, q, 3201, pr), soft_(0, R_ALL_[0], 130.0, q, 3202, pr), soft_(1, R_ALL_[1], 47.0, q, 3203, pr)) - 0.5;
  let rags: f32 = dot(n, vec4f(0.8, 0.7, 0.4, 0.2));
  let near_: f32 = smoothstep(4.0, 0.5, px);
  let p: vec2f = sheetAt_(q, d);
  let on: f32 = smoothstep(0.0, 2000.0, sheetEdge_);
  // (Its grain, unevenness alone, nowhere cut: 31 m wide and 85 long, as the wind lays the grass, and one of 12 m; each gone as a pixel grows as wide.)
  let fine: f32 = on * (1.0 - near_);
  var grain: vec2f = vec2f(0.0);
  if (fine > 0.0 && px < 20.0) {
    grain.x = fine * (1.0 - smoothstep(7.0, 20.0, px)) * (sheetLong_(p, vec4i(30, 14, -5, 11), 3210).x - 0.5);
    if (px < 9.0) {
      grain.y = fine * (1.0 - smoothstep(3.5, 9.0, px)) * (sheetSoft_(p, 83, 3211).x - 0.5);
    }
  }
  let uneven: f32 = dot(n.zw, vec2f(0.55, 0.75)) + dot(grain, vec2f(0.85, 0.42));
  var by: vec3f = vec3f(0.0);
  // (Of what is told as grass, its bare rock is told by its colour: nearly grey.)
  let most: f32 = max(c.x, max(c.y, c.z));
  let grey: f32 = 1.0 - smoothstep(0.16, 0.34, (most - min(c.x, min(c.y, c.z))) / max(most, 0.02));
  let grass: f32 = kinds.x * (1.0 - grey);
  let rock: f32 = kinds.w + kinds.x * grey;
  // (Snow and ice are grey as well: none of its joints there, less of its patches.)
  let stone: f32 = (1.0 - smoothstep(0.62, 0.8, most)) * (1.0 - smoothstep(0.02, 0.1, (c.z - c.x) / max(most, 0.02)));
  if (kinds.x + kinds.w > 0.0) {
    let wet: f32 = graded_(-1.05 * tone + rags - 0.2);
    let dry: f32 = graded_(1.0 * tone + 0.8 * rags + 0.5 * n.x - 0.2) * (1.0 - wet);
    if (grass > 0.0) {
      // (Its marshes and its dry backs of straw, uneven little by little; low scrub, thicker in the marshes.)
      var g: vec3f = mix(vec3f(1.0), vec3f(0.74, 0.84, 0.72), wet) * mix(vec3f(1.0), vec3f(1.16, 1.09, 0.93), dry);
      g *= 1.0 + uneven * vec3f(0.36, 0.27, 0.3);
      if (fine > 0.0 && px < 9.0) {
        let scrub: f32 = tufts_(p, 0.3 + 0.5 * max(wet, 0.35 * dry) + 0.9 * n.z + 0.5 * n.y, 1.6 * grain.y, px);
        g *= mix(vec3f(1.0), vec3f(0.7, 0.8, 0.68), fine * (1.0 - smoothstep(4.0, 9.0, px)) * scrub);
      }
      by += grass * g;
    }
    if (rock > 0.0) {
      // (Damp and dark with its lichens, or worn pale; its joints, long and straight.)
      var r: vec3f = mix(vec3f(1.0), vec3f(0.86, 0.87, 0.89), wet * (0.4 + 0.6 * stone)) * mix(vec3f(1.0), vec3f(1.05, 1.035, 1.01), dry);
      let joints: f32 = 0.15 * smoothstep(-0.12, 0.2, n.y + 0.5 * n.z) * stone * on * (1.0 - smoothstep(8.0, 30.0, px)) * (1.0 - near_);
      if (joints > 0.0) {
        // (Two sets of them, some 70 degrees from each other, the second fainter; in swarms, with whole slopes between that have none: all over and darker, they were a net thrown on the rock.)
        r *= 1.0 - joints * max(jointsFar_(p, vec4i(9, 4, -1, 2), vec2f(104.0, 458.0), 3220, px), 0.6 * jointsFar_(p, vec4i(-7, 8, 2, 2), vec2f(96.0, 362.0), 3221, px));
      }
      by += rock * r;
    }
  }
  if (kinds.y > 0.0) {
    // (A stony land's dark pavement, whole patches of it, and the pale grit the wind and rare floods have strung out over it.)
    // (A stony desert's own flats and beds are its patches as long as they are drawn, washes.wgsl: these come as those go.)
    let told: f32 = world_.ownForms_ * min(1.0, (cw9_ + cw18_) / max(kinds.y, 0.01)) * (1.0 - smoothstep(14.0, 70.0, px));
    let dark: f32 = (1.0 - told) * graded_(-0.8 * tone + rags - 0.08);
    let long_: f32 = 0.65 * sheetLong_(p, vec4i(3, 5, 1, -1), 3230).x + 0.35 * sheetLong_(p, vec4i(8, 13, 3, -2), 3231).x - 0.5;
    let pale: f32 = (1.0 - told) * on * (1.0 - smoothstep(25.0, 90.0, px)) * past_(long_ + 0.25 * n.y + 0.12 * tone - 0.1, 0.32);
    var s: vec3f = mix(vec3f(1.0), vec3f(0.8, 0.78, 0.78), dark) * mix(vec3f(1.0), vec3f(1.13, 1.1, 1.05), pale);
    s *= 1.0 + 0.2 * uneven;
    by += kinds.y * s;
  }
  if (kinds.z > 0.0) {
    // (Sand: the wind's long ridges in fields, one side of each paler, broken off and begun again; firm greyer flats between the fields. None of the soft tone: it was lumps on it.)
    let ridge: vec2f = vec2f(sheetLong_(p, vec4i(1, 2, 1, 0), 3240).x, sheetLong_(p, vec4i(3, 5, 1, -1), 3241).x);
    let a: f32 = past_(ridge.x - 0.5 + 0.12 * n.z, 0.05 + 0.2 * min(1.0, px / 200.0) + 0.1 * near_) - 0.5;
    let b: f32 = past_(ridge.y - 0.5 + 0.12 * n.w, 0.07 + 0.2 * min(1.0, px / 60.0) + 0.1 * near_) - 0.5;
    let flat_: f32 = graded_(-0.9 * tone + rags - 0.24);
    let dunes: vec3f = 1.0 + on * (1.0 - 0.8 * flat_) * (0.15 * a * (1.0 - lost(px, 450.0)) + 0.12 * b * (1.0 - lost(px, 170.0))) * vec3f(1.0, 1.05, 1.15);
    by += kinds.z * dunes * mix(vec3f(1.0), vec3f(0.9, 0.89, 0.89), flat_);
  }
  return c * mix(soft_tone, vec3f(1.0), left * kinds.z) * mix(vec3f(1.0 + 0.7 * much * tone), mix(vec3f(1.0), by, min(1.0, 3.4 * much) * (1.0 - 0.45 * smoothstep(20.0, 110.0, px))), left);
}
