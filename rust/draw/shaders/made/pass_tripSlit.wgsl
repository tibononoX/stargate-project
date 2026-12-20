// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

var<private> v_at: vec2f;

fn main_() {
  let past: f32 = max(0.0, max(-v_at.x, v_at.x - v_long));
  let e: f32 = smoothstep(1.0, 0.45, length(vec2f(past, v_at.y)));
  // (Its head bright, nothing left where it was first: but a dot is whole.)
  o = vec4f(v_light_tripSlit * e * mix(1.0, smoothstep(0.0, 0.5, v_at.x / max(v_long, 1.0)), smoothstep(1.0, 5.0, v_long)), 0.0);
}

var<private> o: vec4f;
