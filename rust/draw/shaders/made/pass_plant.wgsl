// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/flora, made/globe, made/light

var<private> v_at: vec3f;

fn main_() {
  let is_: i32 = yearOf_plant(v_mat, v_k_plant);
  if (cutFlora_plant(v_mat, v_uv, is_)) {
    discard;
  }
  if (!shownBy(v_how.zw)) {
    discard;
  }
  // (The first of its two passes in the view: its depth alone, so that the second lights each pixel once, the nearest leaf's: Forest.draw.)
  if (isEarly_()) {
    o = vec4f(0.0);
    return;
  }
  var n: vec3f = normalize(v_normal);
  var foliage: f32;
  var col: vec3f = paintedFlora_plant(v_mat, v_uv, v_local, v_colour, spin(fr.u_sunTo, -v_how.x), &n, &foliage, v_k_plant, is_) * v_how.y;
  col *= mix(vec3f(1.0), v_leaf, foliage);
  let ao: f32 = crownShade(v_local, foliage);
  let world: vec3f = normalize(spin(n, v_how.x));
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  let open_: f32 = openAt(v_at, world) * v_shine_plant.w;
  // (The place's lamps, lamps.ts: his flashlight, the gate's light; through the leaves a little, less of it inside the crown.)
  // (What it reflects, lit by the star and the sky through the air, through the eye's curve: docs/real-sky-plan/05 phase 2.)
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(col, vec3f(1.0)), 1.0);
    return;
  }
  o = vec4f(dithered(aired(litTree_plant(reflects(col), world, foliage, ao, way, open_) + reflects(col) * ao * lampsOn_2_plant(v_at, v_at - fr.u_eyeAt, world, 0.6 * foliage), v_air_plant, v_shine_plant)), 1.0);
}

var<private> o: vec4f;

var<private> mapped_: f32 = 0.0;
