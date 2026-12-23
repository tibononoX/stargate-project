// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

var<private> v_at: vec2f;

fn main_() {
  let r: f32 = dot(v_at, v_at);
  let e: f32 = select(select(exp(-r * 2.6), 0.55 * exp(-r * 4.5) + 1.6 * exp(-r * 160.0), v_kind_tripStar > 0.5), exp(-r * 60.0) + 0.25 * exp(-r * 9.0) + 0.5 * (exp(-v_at.y * v_at.y * 900.0) + exp(-v_at.x * v_at.x * 900.0)) * exp(-r * 6.0), v_kind_tripStar > 1.5);
  // (Nothing at its square's edge.)
  o = vec4f(v_light_tripStar * e * smoothstep(1.0, 0.7, r), 0.0);
}

var<private> o: vec4f;
