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

// The same for the patches of a land: most of it comes little by little, a hint of an edge alone where it is crossed. Flat tones cut at one line were a camouflage print, 2026-12-26.
// (A third of it was that edge: a moor from 1,500 m up was still one, 2026-12-27. A sixth, and broken into clumps where they are told.)
fn graded_(x: f32, soft: f32) -> f32 { return 0.16 * past_(x, 1.6 * soft) + 0.84 * past_(x, 0.6); }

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
  let rags: f32 = dot(n, vec4f(0.8, 0.7, 0.55, 0.45));
  let near_: f32 = smoothstep(4.0, 0.5, px);
  let soft: f32 = 0.035 + 0.3 * lost(pr, 860.0) + 0.22 * lost(pr, 400.0) + 0.13 * lost(pr, 130.0) + 0.05 * lost(pr, 47.0) + 0.12 * near_;
  let p: vec2f = sheetAt_(q, d);
  let on: f32 = smoothstep(0.0, 2000.0, sheetEdge_);
  // (Its fine grain, 30 m, gone as a pixel grows as wide.)
  let fine: f32 = on * (1.0 - smoothstep(6.0, 16.0, px)) * (1.0 - near_);
  var clumps: f32 = 0.0;
  if (fine > 0.0) {
    clumps = sheetSoft_(p, 37, 3210).x - 0.5 + 0.5 * (sheetSoft_(p, 83, 3211).x - 0.5);
  }
  let grained: f32 = 0.05 + 0.5 * min(1.0, px / 16.0);
  var by: vec3f = vec3f(0.0);
  // (Of what is told as grass, its bare rock is told by its colour: nearly grey.)
  let most: f32 = max(c.x, max(c.y, c.z));
  let grey: f32 = 1.0 - smoothstep(0.16, 0.34, (most - min(c.x, min(c.y, c.z))) / max(most, 0.02));
  let grass: f32 = kinds.x * (1.0 - grey);
  let rock: f32 = kinds.w + kinds.x * grey;
  // (Snow and ice are grey as well: none of its joints there, less of its patches.)
  let stone: f32 = (1.0 - smoothstep(0.62, 0.8, most)) * (1.0 - smoothstep(0.02, 0.1, (c.z - c.x) / max(most, 0.02)));
  if (kinds.x + kinds.w > 0.0) {
    let wet: f32 = graded_(-1.05 * tone + rags + 0.6 * fine * clumps - 0.2, soft);
    let dry: f32 = graded_(1.0 * tone + 0.8 * rags + 0.5 * n.x - 0.6 * fine * clumps - 0.2, soft) * (1.0 - wet);
    if (grass > 0.0) {
      // (Its marshes with darker sedge standing in clumps; its dry backs of straw with low scrub.)
      var g: vec3f = mix(vec3f(1.0), vec3f(0.74, 0.84, 0.72), wet) * mix(vec3f(1.0), vec3f(1.16, 1.09, 0.93), dry);
      let scrub: f32 = past_(clumps - mix(0.2, 0.06, max(wet, 0.6 * dry)) - 0.5 * n.z, grained);
      g *= mix(vec3f(1.0), vec3f(0.78, 0.85, 0.76), fine * scrub);
      by += grass * g;
    }
    if (rock > 0.0) {
      // (Damp and dark with its lichens, or worn pale; its joints, long and straight.)
      var r: vec3f = mix(vec3f(1.0), vec3f(0.86, 0.87, 0.89), wet * (0.4 + 0.6 * stone)) * mix(vec3f(1.0), vec3f(1.05, 1.035, 1.01), dry);
      let joints: f32 = 0.14 * stone * on * (1.0 - smoothstep(8.0, 30.0, px)) * (1.0 - near_);
      if (joints > 0.0) {
        let lines: vec2f = vec2f(sheetLong_(p, vec4i(5, 2, -1, 3), 3220).x, sheetLong_(p, vec4i(-3, 7, 2, 1), 3221).x) - 0.5;
        let thin: vec2f = 1.0 - smoothstep(vec2f(0.012), vec2f(0.05 + 0.02 * px / 10.0), abs(lines));
        r *= 1.0 - joints * max(thin.x, thin.y);
      }
      by += rock * r;
    }
  }
  if (kinds.y > 0.0) {
    // (A stony land's dark pavement, whole patches of it, and the pale grit the wind and rare floods have strung out over it.)
    // (A stony desert's own flats and beds are its patches as long as they are drawn, washes.wgsl: these come as those go.)
    let told: f32 = world_.ownForms_ * min(1.0, (cw9_ + cw18_) / max(kinds.y, 0.01)) * (1.0 - smoothstep(14.0, 70.0, px));
    let dark: f32 = (1.0 - told) * graded_(-0.8 * tone + rags + 0.6 * fine * clumps - 0.08, soft);
    let long_: f32 = 0.65 * sheetLong_(p, vec4i(3, 5, 1, -1), 3230).x + 0.35 * sheetLong_(p, vec4i(8, 13, 3, -2), 3231).x - 0.5;
    let pale: f32 = (1.0 - told) * on * (1.0 - smoothstep(25.0, 90.0, px)) * past_(long_ + 0.25 * n.y + 0.12 * tone - 0.1, 0.04 + 0.2 * min(1.0, px / 60.0) + 0.1 * near_);
    var s: vec3f = mix(vec3f(1.0), vec3f(0.8, 0.78, 0.78), dark) * mix(vec3f(1.0), vec3f(1.13, 1.1, 1.05), pale);
    s *= 1.0 - 0.13 * fine * past_(clumps - 0.16 - 0.4 * n.z, grained);
    by += kinds.y * s;
  }
  if (kinds.z > 0.0) {
    // (Sand: the wind's long ridges in fields, one side of each paler, broken off and begun again; firm greyer flats between the fields. None of the soft tone: it was lumps on it.)
    let ridge: vec2f = vec2f(sheetLong_(p, vec4i(1, 2, 1, 0), 3240).x, sheetLong_(p, vec4i(3, 5, 1, -1), 3241).x);
    let a: f32 = past_(ridge.x - 0.5 + 0.12 * n.z, 0.05 + 0.2 * min(1.0, px / 200.0) + 0.1 * near_) - 0.5;
    let b: f32 = past_(ridge.y - 0.5 + 0.12 * n.w, 0.07 + 0.2 * min(1.0, px / 60.0) + 0.1 * near_) - 0.5;
    let flat_: f32 = graded_(-0.9 * tone + rags - 0.24, soft);
    let dunes: vec3f = 1.0 + on * (1.0 - 0.8 * flat_) * (0.15 * a * (1.0 - lost(px, 450.0)) + 0.12 * b * (1.0 - lost(px, 170.0))) * vec3f(1.0, 1.05, 1.15);
    by += kinds.z * dunes * mix(vec3f(1.0), vec3f(0.9, 0.89, 0.89), flat_);
  }
  return c * mix(soft_tone, vec3f(1.0), left * kinds.z) * mix(vec3f(1.0 + 0.7 * much * tone), mix(vec3f(1.0), by, min(1.0, 3.4 * much) * (1.0 - 0.45 * smoothstep(20.0, 110.0, px))), left);
}
