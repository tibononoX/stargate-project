// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/cover, made/ground, made/inputs

var<private> v_k: vec3f;

// Its own place's climate (docs/LAND_UP_CLOSE_PLAN.md phase 1: no country of the gate's): its warmth at the sea's level and its rain, its patch's
// (terrainGlsl.ts pass 0), its seasons' swing and its rain's season, its first level's: its summer so high (m over the gate's ground), what grows by it
// (land.ts woodedAt, the trees: their climate the same, globe.ts climateAt).
// Where it lies (terrainGlsl.ts pass 0): a valley's floor, a ridge, a closed hollow's depth, m (to 64).
// Its climate's year and the way north (TERRAIN_VS, at its vertices: read aside as the trees' is, globe.ts climateAt). (B: G's, glLandOnce.ts.)
var<private> own_: vec4f;

var<private> k_: vec3f;

const v_look: vec2f = vec2f(0.0);

var<private> crownNorth_: f32 = 1.0;

// The eye's height over the level there (its sine); how many firs among its trees; its crowns' colour; how much of what is painted there is crowns.
var<private> crownUp_: f32 = 0.0;

var<private> firs_: f32 = 0.0;

var<private> crown_: vec3f = vec3f(0.0);

var<private> canopy_: f32 = 0.0;

// How much of the place is wooded covers' (none: its crowns have no colour); its crowns' light.
var<private> crownedBy_: f32 = 0.0;

var<private> crownLit_: vec3f = vec3f(0.0);

// (The light the land's functions read: the eye's, but in a program that lights pixel by pixel (glTrial.ts's terrain: its own LIGHT_DIRECT, LIGHT_AMBIENT).)
fn edge(v: f32, w: f32) -> f32 {
  let e: f32 = max(fwidth(v), w);
  return smoothstep(-e, e, v);
}

// Its woods as their trees are seen from afar, lit as they are (canopy.ts, docs/land-up-close-plan/12-the-trees.md).
// (The light the land's functions read: the eye's, but in a program that lights pixel by pixel (glTrial.ts's terrain: its own LIGHT_DIRECT, LIGHT_AMBIENT).)
// (Before its colour is made a little richer: as many times brighter as col is, each of its three numbers apart.)
// (d: how much of the sun it has by how it faces it, litFacing.)
fn litFacing(facing: f32, foliage: f32) -> f32 {
  return select(smoothstep(-0.05, 0.6, facing), smoothstep(-0.25, 0.75, facing), foliage > 0.5);
}

fn litLight(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = landAmbient_ * (0.9 + 0.16 * up) * mix(0.5, 1.0, ao) + landDirect_ * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * landDirect_ * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * landDirect_ * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * landGround_ * (0.5 - 0.5 * up) * (0.4 + 0.6 * open_);
}

fn richer(c: vec3f) -> vec3f {
  return max(mix(vec3f(dot(c, vec3f(0.3, 0.59, 0.11))), c, 1.1), vec3f(0.0));
}

// How steeply a way goes up over ground whose own way up is n (its tangent).
fn steepOn(n: vec3f, to: vec3f) -> f32 {
  let s: f32 = clamp(dot(n, to), 0.0, 0.999);
  return s / sqrt(1.0 - s * s);
}

// A wood's crowns together, seen that way (to the eye), the sun that way: how much of what is seen of them it reaches.
fn crownsLit(n: vec3f, thick: f32, eye: vec3f, sun: vec3f) -> f32 {
  let k: f32 = 1.0 / max(thick, 0.02);
  return 1.0 - exp(-k * steepOn(n, sun) * length(vec2f(2.1, 1.15 / max(0.02, k * steepOn(n, eye)))));
}

fn crownTone(g: i32) -> vec4f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  return mix(fr.u_crowns[g + i], fr.u_crowns[g + i + 1], x - f32(i));
}

fn coverCrown(cover: i32, g: i32) -> vec3f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  let n: i32 = (cover * 2 + g) * 4 + i;
  let s: i32 = n + 80;
  return mix(mix(fr.u_coverCrowns[s].xyz, fr.u_coverCrowns[s + 1].xyz, x - f32(i)), mix(fr.u_coverCrowns[n].xyz, fr.u_coverCrowns[n + 1].xyz, x - f32(i)), crownNorth_);
}

fn coverBloom(cover: i32) -> vec4f {
  return mix(fr.u_coverBlooms[cover + 10], fr.u_coverBlooms[cover], crownNorth_);
}

fn crownWay(g: i32) -> vec2f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  return mix(fr.u_crownWays[g + i].xy, fr.u_crownWays[g + i + 1].xy, x - f32(i));
}

// Two colours side by side, too small to tell apart (k: the second's share): their light's mean, not their screen's numbers', darker by far where one is dark.
fn among(a: vec3f, b: vec3f, k: f32) -> vec3f {
  return sqrt(mix(a * a, b * b, k));
}

// Its crowns' colour: as many firs as its woods have there (firs: cover.ts firShare; the taiga's TAIGA_FIRS), stand by stand (groves: the noise there; three
// trees in four their stand's kind, treePlaces.ts ONE_KIND), lost into their share as a pixel grows too big to see them (fine 1 to 0); none in the jungle
// and the savanna (treePlaces.ts kindOf); the others' leaves its covers' canopies' now (leaf: their tone, cover.ts tonesNow).
fn firsBy(share: f32, groves: f32, fine: f32) -> f32 {
  let stood: f32 = 1.0 - smoothstep(share - 0.02, share + 0.02, smoothstep(0.03, 0.97, groves));
  return mix(share, 0.75 * stood + 0.25 * share, fine);
}

// Each wooded cover its own trees (CROWN_SHARES, coverCrowns): its broadleaves under its canopy's leaves now, its conifers a fir's, its flowers over them.
fn crownsHere(firs: f32, groves: f32, fine: f32, leaf: vec3f) -> vec3f {
  let some: f32 = firsBy(clamp(firs, 0.04, 0.96), groves, fine);
  var broad: vec3f = vec3f(0.0);
  var con: vec3f = vec3f(0.0);
  var bloom: vec3f = vec3f(0.0);
  var all_: f32 = 0.0;
  var fir: f32 = 0.0;
  var blooms: f32 = 0.0;
  {
    let w: f32 = cw3_;
    if (w > 0.0) {
      let s: f32 = firsBy(0.9, groves, fine);
      let b_: vec3f = coverCrown(0, 0);
      let c_: vec3f = coverCrown(0, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(0);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw4_;
    if (w > 0.0) {
      let s: f32 = some;
      let b_: vec3f = coverCrown(1, 0);
      let c_: vec3f = coverCrown(1, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(1);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw7_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[2].x;
      let b_: vec3f = coverCrown(2, 0);
      let c_: vec3f = coverCrown(2, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(2);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw8_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[3].x;
      let b_: vec3f = coverCrown(3, 0);
      let c_: vec3f = coverCrown(3, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(3);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw20_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[4].x;
      let b_: vec3f = coverCrown(4, 0);
      let c_: vec3f = coverCrown(4, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(4);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw21_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[5].x;
      let b_: vec3f = coverCrown(5, 0);
      let c_: vec3f = coverCrown(5, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(5);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw22_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[6].x;
      let b_: vec3f = coverCrown(6, 0);
      let c_: vec3f = coverCrown(6, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(6);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw23_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[7].x;
      let b_: vec3f = coverCrown(7, 0);
      let c_: vec3f = coverCrown(7, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(7);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw25_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[8].x;
      let b_: vec3f = coverCrown(8, 0);
      let c_: vec3f = coverCrown(8, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(8);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw29_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[9].x;
      let b_: vec3f = coverCrown(9, 0);
      let c_: vec3f = coverCrown(9, 1);
      broad += w * (1.0 - s) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(9);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw16_ + cw24_ + cw26_ + cw27_ + cw31_;
    let b_: vec3f = crownTone(4).xyz;
    let c_: vec3f = crownTone(0).xyz;
    broad += w * (1.0 - some) * b_ * b_;
    con += w * some * c_ * c_;
    fir += w * some;
    all_ += w;
  }
  crownedBy_ = all_;
  all_ = max(all_, 1e-4);
  firs_ = fir / all_;
  // (Their light's mean, as among's: summed as their squares.)
  let of_: vec3f = leaf / vec3f(0.228, 0.353, 0.173);
  crown_ = (broad * of_ * of_ + con * fr.u_leaves[12] * fr.u_leaves[12]) / all_;
  crown_ = sqrt(mix(crown_, bloom / max(blooms, 1e-4), blooms / all_));
  return crown_;
}

// Their light, over their colour: as a far tree is lit (forest.ts dotFs), by its crown's mean face to the eye (way: from the eye there; sun: the way to it), as
// the ground there has its axes.
fn crownLight(way: vec3f, sun: vec3f, open_: f32) -> vec3f {
  let ao: f32 = mix(crownTone(4).w, crownTone(0).w, firs_);
  let n: vec2f = mix(crownWay(4), crownWay(0), firs_);
  let flat_: f32 = sqrt(max(1e-4, 1.0 - crownUp_ * crownUp_));
  let to: f32 = -dot(way, sun);
  let facing: f32 = n.x * (sun.y - crownUp_ * to) / flat_ + n.y * to;
  // (Their faces round, not one flat: some turned more to the sun than the whole, some less.)
  let d: f32 = (litFacing(0.8 * facing - 0.4, 1.0) + litFacing(0.8 * facing, 1.0) + litFacing(0.8 * facing + 0.4, 1.0)) / 3.0;
  return richer(litLight(crown_, d, n.x * flat_ + n.y * crownUp_, 1.0, ao, max(-to, 0.0), open_)) / max(crown_, vec3f(0.02));
}

fn woodGaps(full: f32, up: f32, hides: f32) -> f32 {
  return pow(1.0 - hides * min(full, 1.0), 1.0 / max(up, 0.08));
}

fn crownsShown(full: f32, up: f32, off: f32) -> f32 {
  let gone: f32 = select(1.0, smoothstep(0.84, 1.0, off / fr.u_treesTo), fr.u_treesTo > 0.0);
  let all_: f32 = woodGaps(full, up, 0.95);
  var t1_: f32;
  if (gone >= 1.0) {
    t1_ = all_;
  } else {
    t1_ = all_ / mix(woodGaps(full, up, 0.65), 1.0, gone);
  }
  return 1.0 - t1_;
}

fn floorShare(wood: f32, soil: f32) -> f32 {
  return smoothstep(0.15, 0.6, wood) * (1.0 - (1.0 - soil) * smoothstep(0.3, 0.55, 0.9 * (1.0 - 0.8 * wood)));
}

fn shadeOnFloor(full: f32, sun: f32) -> f32 {
  return floor_ * (1.0 - woodGaps(full, sun, 0.65));
}
