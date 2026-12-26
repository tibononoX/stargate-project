//! uses: bound, shafts, suns, smoothing, made/globe

// The bright sky round the sun in the view (its brightness, nearer the sun the more), spread from each point toward the sun, at a quarter of the size, as the
// air scatters the light that comes through the gaps (light scattering in screen space: Mitchell, GPU Gems 3, ch. 13). Today's numbers (SHAFTS): 32 steps
// over 0.9 of the way; bright from 0.8 to 0.96 of white; its own light falling by e every 16 degrees from it, the whole every 18.
// Out of the scene's light: what counts as bright is what the screen is given of it (by its light, the orange sky of a low sun would count as much as a white one).
@group(3) @binding(1) var u_smoothed: texture_2d<f32>;

const STEPS_: i32 = 32;
fn bright_(x: vec3f) -> f32 { return smoothstep(0.8, 0.96, dot(encoded(curved(x)), vec3f(0.2126, 0.7152, 0.0722))); }
// How far from the sun, degrees.
fn offSun_(p: vec2f) -> f32 { return degrees(length((p - shafts.sun) * vec2f(shafts.aspect, 1.0)) / shafts.per_rad); }

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let uv = at.xy / ceil(shafts.window / 4.0);
  let to = (shafts.sun - uv) * 0.9;
  let size = vec2f(textureDimensions(u_smoothed));
  // (Each point's steps started a little apart from its neighbours': no bands.)
  let jitter = fract(52.9829189 * fract(dot(at.xy, vec2f(0.06711056, 0.00583715))));
  var sum = 0.0;
  for (var i = 0; i < STEPS_; i++) {
    let p = uv + to * ((f32(i) + jitter) / f32(STEPS_));
    let inside = step(0.0, p.x) * step(p.x, 1.0) * step(0.0, p.y) * step(p.y, 1.0);
    var x = unevened(textureSampleLevel(u_smoothed, held, p, 0.0).rgb);
    // (Under water, what is left of it there: the last pass alone lays the sea over the view.)
    if (fr.u_seaWaves.w > 0.0) { x = throughWater(x, deep(vec2i(p * size), vec2i(size) - 1), 2.0 * p - 1.0); }
    sum += inside * offPool_(p) * bright_(whitened_(x)) * exp(-offSun_(p) / 16.0);
  }
  return vec4f(sum / f32(STEPS_) * exp(-offSun_(uv) / 18.0), 0.0, 0.0, 1.0);
}
