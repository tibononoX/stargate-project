// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls, falls/lamps, falls/leaves, falls/shade, falls/suns, foot, glowed, glowed_near, gloss, made/blocks, made/flora, made/globe, shaped, shrubs, snowed

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  let is_: i32 = yearOf(v_mat, v_k_trees);
  // (A bare twig as much of a pixel as it covers: some of its pixels, the same in both passes, others each frame, as `shownNow`'s.)
  var t1_: bool;
  if (v_mat == 20) {
    t1_ = twigCover(v_uv) < 0.06 + 0.88 * fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))) + fr.u_light.y);
  } else {
    t1_ = cutFlora(v_mat, v_uv, is_);
  }
  // (Asked by the first of its two passes alone: the second is where that one left its depth, 0.5 to 0.7 ms of a jungle.)
  if (isEarly_() && t1_) {
    discard;
  }
  if (isEarly_() && !shownNow(v_how.zw)) {
    discard;
  }
  // (The first of its two passes in the view: its depth alone, so that the second lights each pixel once, the nearest leaf's: Forest.draw.)
  if (isEarly_()) {
    o = vec4f(0.0);
    return;
  }
  let footPx_: f32 = 0.7 * length(fwidth(v_at));
  var n: vec3f = normalize(v_normal);
  var foliage: f32;
  var col: vec3f = paintedFlora(v_mat, v_uv, v_local, v_colour, inward_(fr.u_sunTo, v_how.x), &n, &foliage, v_k_trees, is_) * v_how.y;
  if (is_ == 0) {
    col *= sunned_(v_local, foliage);
  }
  // (What it glows by night, before its ground and its snow lie on it.)
  let glowing_: vec3f = glows_plant(tr.u_shares[v_h], glowChance_(v_how.y), v_mat, v_uv, v_local, v_k_trees, is_, foliage > 0.5, barkLow_(col, tr.u_bark * v_how.y), 0.0);
  // (Its ground on its foot: foot. Its bark's furrows are its low places, a leaf has none.)
  var soiled_: f32 = 0.0;
  if (v_foot.x < 2.2 * v_foot.y && foliage < 1.0) {
    let kept_: vec4f = groundKept_(v_at.xz);
    if (kept_.w > 0.0) {
      let foot_: vec4f = footed_(col, kept_.xyz, v_at, v_foot.x, barkLow_(col, tr.u_bark * v_how.y), normalize(outward_(n, v_how.x)).y, Foot_(v_foot.y, 0.15 * (1.0 - smoothstep(1.0, 2.2, v_foot.x / v_foot.y)), 0.6, footPx_));
      col = mix(col, foot_.xyz * (1.0 - 0.2 * (1.0 - smoothstep(0.0, 0.05, v_foot.x))), kept_.w * (1.0 - foliage));
      soiled_ = foot_.w * kept_.w * (1.0 - foliage);
    }
  }
  // (The season's snow on what of it faces the sky, a crown by its mass: snowed.)
  let white_: f32 = snowLies_(v_foot.z, normalize(outward_(normalize(v_normal), v_how.x)).y, v_local, footPx_);
  col = mix(col, snowOver_(), white_);
  foliage *= 1.0 - 0.8 * white_;
  // (That ground lit as the ground beside it is, from above: as a wall in the shade, a trunk looked dipped in dark paint.)
  let ao: f32 = mix(crownShade(v_local, foliage), 1.0, soiled_);
  let world: vec3f = normalize(mix(normalize(outward_(n, v_how.x)), vec3f(0.0, 1.0, 0.0), 0.65 * soiled_));
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  var open_: f32 = openAt(v_at, world);
  open_ = mix(open_, 1.0, 0.2 * foliage) * v_shine_trees.w;
  // (The place's lamps, lamps.ts: his flashlight, the gate's light; through the leaves a little, less of it inside the crown.)
  // (What it reflects, lit by the star and the sky through the air, through the eye's curve: docs/real-sky-plan/05 phase 2.)
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(col, vec3f(1.0)), 1.0);
    return;
  }
  // (Its wax's sheen: none on a flower.)
  let falls_: Falls_ = fallsHere_();
  let glossy_: f32 = waxOf_(v_mat, tr.u_shares[v_h].y, select(0.0, foliage, is_ == 0));
  let lit_: vec3f = waxed_(litTree(falls_, reflects(col), world, foliage, ao, vec4f(0.0), way, open_), falls_, v_at, normalize(outward_(normalize(v_normal), v_how.x)), world, way, glossy_, ao, open_, (v_mat == 65 || v_mat == 66) && v_uv.x < -0.2);
  o = vec4f(dithered(aired(lit_ + reflects(col) * ao * (lampsFall_(v_at - fr.u_eyeAt, world, 0.6 * foliage, gateFalls_(v_at, world) + besideFalls_(v_at, world))) + glowing_ * (1.0 - white_), v_air_trees, v_shine_trees)), 1.0);
}

var<private> o: vec4f;

