// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, trip

fn main_() {
  let d: vec2f = (v_uv * 2.0 - 1.0) * vec2f(trp.u_shape, 1.0) - trp.u_at;
  let r: f32 = length(d) / trp.u_size;
  let turn: f32 = atan2(d.y, d.x);
  let rays: f32 = (pow(abs(cos(2.0 * turn + 0.3)), 60.0) + 0.6 * pow(abs(cos(2.0 * turn + 1.08)), 80.0)) * exp(-r * 0.75);
  let core: f32 = 8.0 * exp(-r * r * 5.0);
  let glow: f32 = 0.8 / (r * r + 0.4) + (0.10 + 0.9 * trp.u_size) * exp(-dot(d, d) / (0.16 + 3.0 * trp.u_size * trp.u_size)) + 1.2 * rays;
  o = vec4f((core * vec3f(0.92, 0.98, 1.0) + glow * vec3f(0.42, 0.68, 1.0)) * trp.u_much, 0.0);
}

var<private> o: vec4f;
