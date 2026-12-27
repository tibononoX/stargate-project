//! uses: climbers, foot, glowed, made/blocks, made/flora

// Which parts of a plant glow, near (`glowed`): by its kind's own number (`Tree::u_shares` z: the parts, a bit each, and how bright they are, cd/m2; w: the hue).
const LEAVES_GLOW_: u32 = 1u;
const VEINS_GLOW_: u32 = 2u;
const FOOT_GLOWS_: u32 = 4u;
const ENDS_GLOW_: u32 = 8u;
const BLOOMS_GLOW_: u32 = 16u;
const FLESH_GLOWS_: u32 = 32u;

// Lights on a card of leaves, two on some cards, each with a soft round about it; `px`: how much of the card a pixel is, past which its mean.
fn glowLights_(uv: vec2f, k: f32, px: f32) -> f32 {
  if (glowHash_(k, 3.1) > 0.35) {
    return 0.0;
  }
  var much: f32 = 0.0;
  for (var i: i32 = 0; i < 2; i++) {
    let own: f32 = k + 0.37 * f32(i);
    let d: vec2f = vec2f(2.4 * (uv.x - 0.25 - 0.65 * glowHash_(own, 1.7)), uv.y - 1.3 * (glowHash_(own, 5.3) - 0.5));
    let far: f32 = length(d);
    much = max(much, (0.6 + 0.4 * glowHash_(own, 8.9)) * smoothstep(0.09 + px, 0.02, far) + 0.12 * exp(-30.0 * far * far));
  }
  return mix(much, 0.012, smoothstep(0.15, 0.6, px));
}
// Along the veins of a leaf, `q` its place in it (along; across, of its length), thinner to its tip; faint between them. `own`: its own share, a few leaves much, most a little.
fn glowVeins_(q: vec2f, px: f32, own: f32) -> f32 {
  let thin: f32 = 1.0 - 0.7 * q.x;
  let rib: f32 = smoothstep((0.03 + px) * thin, 0.0, q.y) * thin;
  let side: f32 = smoothstep(0.1 + 4.0 * px, 0.0, abs(fract(6.0 * q.x - 3.1 * q.y) - 0.5)) * (1.0 - smoothstep(0.05, 0.3, q.y)) * (1.0 - q.x);
  return mix(0.02 * thin + max(rib, 0.4 * side), 0.06 * thin, smoothstep(0.04, 0.16, px)) * (0.12 + 0.88 * own * own * own);
}

// How much of its light a place of a plant gives, 0 to 1, by what it is there: its material and its place on it, in its own frame (m), its own number, what its year makes of it (1 a
// flower, 2 a fruit), whether it is a leaf's, how deep in its bark.
fn glowOf_(parts: u32, mat: i32, uv: vec2f, at: vec3f, k: f32, is_: i32, leaf: bool, low: f32) -> f32 {
  let px: f32 = 0.7 * length(fwidth(uv));
  if (mat == 46) {
    // (Its gills or its pores, lit through its cap a little, the more to its rim; its stem's top by them.)
    if ((parts & FLESH_GLOWS_) == 0u) {
      return 0.0;
    }
    let part: i32 = i32(floor(0.5 * uv.x));
    let along: f32 = fract(0.5 * uv.y) * 2.0;
    return select(select(0.9 * (0.55 + 0.45 * along), 0.12 + 0.3 * (1.0 - along) * (1.0 - along), part == 1), 0.3 * along * along, part == 0);
  }
  if (is_ > 0) {
    return select(0.0, select(0.95, 0.5, is_ == 1), (parts & BLOOMS_GLOW_) != 0u);
  }
  if (mat == 67 || mat == 51) {
    return select(0.0, climbTip_(uv), (parts & ENDS_GLOW_) != 0u);
  }
  if (mat == 65 || mat == 66) {
    if ((parts & VEINS_GLOW_) == 0u) {
      return select(0.0, glowLights_(fract(uv), k, px), (parts & LEAVES_GLOW_) != 0u && uv.x > -0.2);
    }
    var q: vec4f;
    let i: i32 = climbLeaf_(uv, k, &q);
    // (Its stem on a card; of a mat, what is dark between its leaves stays so. Some leaves more than others.)
    return select(glowVeins_(q.xy, 1.5 * px, climbHash_(vec2f(f32(i), 7.0 + 40.0 * k))), select(0.0, 0.2, uv.x > -0.2), i == 20 || i < 0);
  }
  if (leaf) {
    var much: f32 = 0.0;
    if ((parts & LEAVES_GLOW_) != 0u) {
      much = glowLights_(uv, k, px);
    }
    if ((parts & VEINS_GLOW_) != 0u) {
      much = max(much, select(1.0, 0.4, (parts & BLOOMS_GLOW_) != 0u) * glowVeins_(vec2f(clamp(uv.x, 0.0, 1.0), 0.45 * abs(uv.y)), px, 0.4 + 0.6 * glowHash_(k, 6.3)));
    }
    return much;
  }
  if ((parts & FOOT_GLOWS_) == 0u || mat == 64) {
    return 0.0;
  }
  // (Where it rots: patches from its roots up to a man's height or two, brightest in its bark's cracks.)
  let up: f32 = 1.0 - smoothstep(0.0, 1.9, at.y + 1.6 * (fbm3(at * 0.9 + 11.0) - 0.5));
  let patch_: f32 = smoothstep(0.42, 0.72, fbm3(at * vec3f(2.6, 1.2, 2.6) + 4.0));
  // (Where a pixel is coarser than its cracks, what they leave on the whole.)
  return up * up * patch_ * mix(0.05 + 0.95 * low * low * low, 0.25, smoothstep(0.01, 0.05, length(fwidth(at))));
}

// Its light there, in the eye's units: `told` its kind's shares, `chance` its own moment, `hidden` how much of it snow or soil covers.
fn glows_plant(told: vec4f, chance: f32, mat: i32, uv: vec2f, at: vec3f, k: f32, is_: i32, leaf: bool, low: f32, hidden: f32) -> vec3f {
  let parts: u32 = u32(max(told.z, 0.0));
  if (parts == 0u) {
    return vec3f(0.0);
  }
  return glowHue_(told.w) * (fract(told.z) * (1.0 - hidden) * glowNow_(chance) * glowOf_(parts, mat, uv, at, k, is_, leaf, low));
}
