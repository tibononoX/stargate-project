// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

var<private> v_at: vec2f;

fn main_() {
  let e: f32 = v_light_tripStreak * smoothstep(0.0, 0.35, v_at.x) * smoothstep(1.0, 0.7, v_at.x) * (1.0 - v_at.y * v_at.y);
  o = vec4f(vec3f(0.50, 0.86, 1.0) * e, 0.0);
}

var<private> o: vec4f;
