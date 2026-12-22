// Made from the game's shaders by tools/today/modules.mjs.
//! uses: lattice, made/airFar, made/blocks, made/globe, world

fn main_() {
  let p: vec2i = vec2i(gl_FragCoord.xy);
  let lets: bool = p.y >= 1280;
  let row: i32 = select(p.y, p.y - 1280, lets);
  let round_: f32 = (f32(p.x) + 0.5) / 96.0 * 6.2831853;
  let off: f32 = exp2(mix(fr.u_farAir.x, fr.u_farAir.y, f32(row % 64) / 63.0));
  let high: f32 = -3000.0 + 800.0 * f32(row / 64);
  // (The way to a point so far and so high, by the triangle of it, the eye and the planet's middle; one too near to be so low: straight down.)
  let y: f32 = fr.u_globe.y * world_.R_;
  var down: f32 = ((high - y) * (2.0 * world_.R_ + high + y) - off * off) / (2.0 * (world_.R_ + y) * off);
  down = clamp(down, -1.0, 1.0);
  let level: f32 = sqrt(max(0.0, 1.0 - down * down));
  let to: vec3f = fr.u_frame * vec3f(level * cos(round_), down, level * sin(round_));
  var through: vec3f;
  var light: vec3f;
  let into: f32 = max(0.0, meets(fr.u_frame[1], to, fr.u_airs.z).x);
  airPlaced_ = true;
  let reach_: f32 = select(off, max(off, y - high), fr.u_globe.w >= 1.5) / world_.R_;
  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, reach_), reach_, tableSteps(), select(tableLean(high - y), (select(-1.0, 1.0, (1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y)) >= 0.0) * mix(1.0, 1.7, abs((1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y))))), fr.u_globe.w < 1.5), &through, &light);
  o = vec4f(select(light / max(fr.u_farAir.z, 1e-6), through, lets), 1.0);
}

var<private> o: vec4f;
