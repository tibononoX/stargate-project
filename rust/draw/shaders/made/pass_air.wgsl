// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls/airs, lattice, made/airFar, made/blocks, made/globe, world

fn main_() {
  let p: vec2i = vec2i(gl_FragCoord.xy);
  let row: i32 = p.y;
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
  let lean_: f32 = select(tableLean(high - y), (select(-1.0, 1.0, (1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y)) >= 0.0) * mix(1.0, 1.7, abs((1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y))))), fr.u_globe.w < 1.5);
  // (Its shade by the way to half a height above: a pixel of the land lies between the two its light is mixed of, the lower one's under the ground. As high as the
  // upper, it lost half the shade of a valley's air, 2026-12-25.)
  landInAir_(vec3f(level * cos(round_), down, level * sin(round_)), min(into, reach_), reach_, tableSteps(), lean_, level * 6.2831853 / 96.0 * vec3f(-sin(round_), 0.0, cos(round_)), 400.0, 4);
  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, reach_), reach_, tableSteps(), lean_, &through, &light);
  o = vec4f(light / max(fr.u_farAir.z, 1e-6), 1.0);
  lets_ = vec4f(through, 1.0);
}

var<private> o: vec4f;
var<private> lets_: vec4f;
