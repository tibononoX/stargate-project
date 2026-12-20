// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora

fn main_() {
  let p: vec2f = v_p_horizonPhase;
  let phase: f32 = phaseAt(p);
  let v: f32 = clamp((phase + 5.0) / 20.0, 0.0, 1.0) * 255.0;
  let hi: f32 = floor(v);
  o = vec4f(hi / 255.0, v - hi, 0.0, 1.0);
}

var<private> o: vec4f;
