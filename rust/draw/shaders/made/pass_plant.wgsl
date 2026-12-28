// Made from the game's shaders by tools/today/modules.mjs.
//! uses: blooms, falls, falls/lamps, falls/leaves, falls/shade, falls/suns, foot, glowed, glowed_near, gloss, made/blocks, made/flora, made/globe, snowed, sown/opens

var<private> v_at: vec3f;

// Its wood's own colour, where it is `c`: dead wood's bark or its bare wood, whichever is nearer; earth's; else its stem's.
fn ownWood_(c: vec3f) -> vec3f {
  let bark_: vec3f = 0.85 * tr.u_barkA.xyz;
  let dead_: vec3f = select(tr.u_barkB.xyz, bark_, distance(c, bark_) < distance(c, tr.u_barkB.xyz));
  return select(select(tr.u_bark, dead_, v_mat == 72), tr.u_leafA.xyz, v_mat == 73);
}

// How much of the season's snow lies on it (sown/near).
var<private> v_snowed: f32;

// How much of the sky's light is left there inside its plant, as its corners have it (falls/leaves `keptOf_`).
var<private> v_kept: f32;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  herbOne_ = v_how.y;
  if (v_mat == 61) {
    herbOpen_ = opens_(v_k_plant, v_h, v_how.y);
  }
  let is_: i32 = yearOf_plant(v_mat, v_k_plant);
  // (Asked by the first of its two passes alone: the second is where that one left its depth, 0.5 to 0.7 ms of a jungle.)
  if (isEarly_() && cutFlora_plant(v_mat, v_uv, is_)) {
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
  var col: vec3f = paintedFlora_plant(v_mat, v_uv, v_local, v_colour, spin(fr.u_sunTo, -v_how.x), &n, &foliage, v_k_plant, is_) * v_how.y;
  let earthy_: bool = v_mat == 73;
  col *= mix(vec3f(1.0), v_leaf, select(foliage, 0.0, earthy_));
  // (What it glows by night, before its ground and its snow lie on it.)
  let glowing_: vec3f = glows_plant(tr.u_shares[v_h], glowChance_(v_how.y), v_mat, v_uv, v_local, v_k_plant, is_, foliage > 0.5, barkLow_(col, ownWood_(col / max(v_how.y, 0.1)) * v_how.y), 0.8 * v_snowed);
  // (Its ground on its foot: foot. Its bark's furrows are its low places, a leaf has none.)
  var soiled_: f32 = 0.0;
  if ((v_foot.x < 2.2 * v_foot.y || earthy_) && foliage < 1.0) {
    var kept_: vec4f = groundKept_(v_at.xz);
    let low_: f32 = barkLow_(col, ownWood_(col / max(v_how.y, 0.1)) * v_how.y);
    // (A mound's earth, by what its corners say of it, never its snow's: that whitened its bare walls. Its foot's ground past where it is kept, that earth.)
    if (earthy_) {
      kept_ = vec4f(mix(v_leaf, kept_.xyz, kept_.w), 1.0);
      // (On the whole: its own light and dark in it kept, its creases, its damp patches.)
      let mean_: vec3f = max(tr.u_leafA.xyz * v_how.y, vec3f(0.02));
      col = mix(col, col * earthOf_(mean_, v_leaf) / mean_, (1.0 - foliage) * (1.0 - v_snowed));
    }
    if (kept_.w > 0.0) {
      let foot_: vec4f = footed_(col, kept_.xyz, v_at, v_foot.x, low_, normalize(spin(n, v_how.x)).y, Foot_(v_foot.y, 0.15 * (1.0 - smoothstep(1.0, 2.2, v_foot.x / v_foot.y)), 0.6, footPx_));
      col = mix(col, foot_.xyz * (1.0 - 0.2 * (1.0 - smoothstep(0.0, 0.05, v_foot.x))), kept_.w * (1.0 - foliage));
      soiled_ = foot_.w * kept_.w * (1.0 - foliage);
    }
  }
  // (The season's snow on what faces up: of a plant by its mass, as a tree's (snowed); of what is left on the ground as on a stone, stones/lit.)
  if (v_snowed > 0.0) {
    let leafy_: f32 = select(foliage, 0.0, earthy_);
    // (A mound, a pit: under the ground's own blanket, moss and all, their walls alone bare.)
    let bare_: f32 = select(0.2, -0.1, earthy_);
    let snow_: f32 = mix(v_snowed * smoothstep(bare_, bare_ + 0.45, normalize(spin(n, v_how.x)).y + 0.5 * (footAt(v_at, 6.0) - 0.5)), snowLies_(v_snowed, normalize(spin(normalize(v_normal), v_how.x)).y, 2.0 * v_at, footPx_), leafy_);
    col = mix(col, mix(fr.u_snow, snowOver_(), leafy_), snow_);
    foliage *= 1.0 - snow_;
    soiled_ = max(soiled_, snow_ * (1.0 - leafy_));
  }
  // (That ground lit as the ground beside it is, from above: as a wall in the shade, a trunk looked dipped in dark paint.)
  let ao: f32 = mix(select(crownShade(v_local, foliage), keptShade_(v_kept), v_kept < 1.5), 1.0, soiled_);
  let world: vec3f = normalize(mix(normalize(spin(n, v_how.x)), vec3f(0.0, 1.0, 0.0), 0.65 * soiled_));
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  let open_: f32 = openAt(v_at, world) * v_shine_plant.w;
  // (The place's lamps, lamps.ts: his flashlight, the gate's light; through the leaves a little, less of it inside the crown.)
  // (What it reflects, lit by the star and the sky through the air, through the eye's curve: docs/real-sky-plan/05 phase 2.)
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(col, vec3f(1.0)), 1.0);
    return;
  }
  // (Its wax's sheen: none on a flower.)
  let falls_: Falls_ = fallsHere_();
  let glossy_: f32 = waxOf_(v_mat, tr.u_shares[v_h].y, select(0.0, foliage, is_ == 0));
  let lit_: vec3f = waxed_(litTree(falls_, reflects(col), world, foliage, ao, vec4f(0.0), way, open_), falls_, v_at, normalize(spin(normalize(v_normal), v_how.x)), world, way, glossy_, ao, open_, (v_mat == 65 || v_mat == 66) && v_uv.x < -0.2);
  o = vec4f(dithered(aired(lit_ + reflects(col) * ao * (lampsFall_(v_at - fr.u_eyeAt, world, 0.6 * foliage, gateFalls_(v_at, world) + besideFalls_(v_at, world))) + glowing_, v_air_plant, v_shine_plant)), 1.0);
}

var<private> o: vec4f;

