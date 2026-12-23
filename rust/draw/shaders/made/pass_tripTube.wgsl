// Made from the game's shaders by tools/today/modules.mjs.
//! uses: lattice, made/fire, made/flora, made/inputs, trip

fn main_() {
  let round_: vec2f = normalize(v_round);
  // What a pixel covers of it, along and round: its clouds are read no finer, and drawn out along it by the speed.
  let along: f32 = fwidth(v_far);
  let about: f32 = length(fwidth(v_round));
  let drawn: f32 = max(trp.u_drawnFor, 1.3 * along);
  let on: f32 = v_far + trp.u_gone * trp.u_slow;
  // (The circle they are read on lies aslant in their cube: along its sides it showed four corners.)
  let a: f32 = 0.5;
  let b: f32 = a * trp.u_ribs;
  let across: vec3f = (SLANT_X * round_.x + SLANT_Y * round_.y) * a;
  let lod: f32 = log2(max(0.5, 64.0 * max(a * about, b * drawn / f32(TAPS))));
  var n: vec4f = vec4f(0.0);
  var fine: vec4f = vec4f(0.0);
  for (var k: i32 = 0; k < TAPS; k++) {
    let s: f32 = on + (f32(k) / f32(TAPS - 1) - 0.5) * drawn;
    n += look_u_clouds(across + SLANT_Z * (s * b) + trp.u_shift, lod);
    fine += look_u_clouds(across.yzx * 2.7 + SLANT_Z.zxy * (s * b * 2.1) + trp.u_shift.zxy, lod + 1.2);
  }
  n /= f32(TAPS);
  fine /= f32(TAPS);
  // Near the eye, drawn out by the speed, it is all fine streaks along it: read as such, far finer round it than along it.
  let stretch: f32 = 0.42 / (1.0 + 0.8 * max(0.0, trp.u_drawnFor - 0.3));
  let streaks: vec4f = look_u_clouds(across * 3.0 + SLANT_Z * (on * stretch) + trp.u_shift.yzx, log2(max(0.5, 64.0 * max(3.0 * a * about, stretch * along))));
  let fast: f32 = clamp(smoothstep(6.5, 0.8, v_far) * (0.45 + trp.u_drawnFor), 0.0, 0.85);
  var body: f32 = mix(0.50 * n.x + 0.34 * fine.y + 0.16 * fine.w, 0.46 * n.x + 0.42 * streaks.x + 0.12 * streaks.w, fast);
  // (Hazier near the eye, where it goes by too fast to be seen.)
  var cloud: f32 = smoothstep(mix(0.36, 0.24, fast), mix(0.66, 0.84, fast), body);
  // (No cloud on the light that closes its end: read towards one point, they would cut it in slices.)
  let closed: f32 = smoothstep(0.0, 0.22, v_end);
  cloud = mix(cloud, 0.8, closed);
  // The bands above and below are the same clouds, but drawn out along the way far more than round it: fans from the middle of the view, torn at their edges.
  var fan: f32 = 0.0;
  var rag: f32 = n.z;
  if (trp.u_open > 0.0) {
    let go: f32 = on * 0.085;
    let lodf: f32 = log2(max(0.5, 64.0 * max(1.1 * a * about, 0.24 * along)));
    let big: vec4f = look_u_clouds(across * 1.1 + SLANT_Z * go + trp.u_shift.zyx, lodf);
    let folds: vec4f = look_u_clouds(across.yzx * 2.6 + SLANT_Z.yzx * (go * 2.2) + trp.u_shift, lodf + 1.2);
    let lines: vec4f = look_u_clouds(across.zxy * 6.5 + SLANT_Z.zxy * (go * 2.9) + trp.u_shift.yxz, lodf + 2.5);
    let b2: f32 = 0.56 * big.x + 0.30 * folds.y + 0.14 * lines.w;
    fan = smoothstep(0.42, 0.70, b2);
    body = mix(body, b2, trp.u_open);
    rag = mix(rag, big.z, trp.u_open);
    cloud = mix(cloud, mix(fan, 0.8, closed), trp.u_open);
  }
  // The bands of light: each has a crisp rim far from the eye, torn as the clouds are, and dies away towards it, whichever way it goes (as in the clip).
  let torn: f32 = (rag - 0.5) * 1.5 + (body - 0.5) * mix(2.4, 5.0, fast);
  var rims: f32 = 0.0;
  var tails: f32 = 0.0;
  for (var k: i32 = 0; k < 8; k++) {
    let x: f32 = (v_far - trp.u_bands[k].x + torn) / max(0.05, trp.u_bands[k].y);
    rims += trp.u_bands[k].z * exp(-x * x * select(9.0, 16.0, x > 0.0));
    tails += trp.u_bands[k].z * select(exp(1.45 * x), exp(-x * x * 16.0), x > 0.0);
  }
  // Its mouth: torn as the clouds are, its rim the brightest ring of all.
  let mouth: f32 = trp.u_edge - v_far + torn * 0.5;
  rims += trp.u_rim * 1.5 * exp(-mouth * mouth * 3.0);
  // The light at its end: on its wall from inside; little of it through it, where its last stretch is seen from outside, round a bend, and then none of the
  // end itself: it would be a disc beside the tube.
  let facing: f32 = dot(v_out, normalize(v_rel));
  let end: f32 = trp.u_light * exp(-max(0.0, trp.u_left - v_far) / 2.3) * mix(mix(0.12, 1.0, smoothstep(-0.3, 0.15, facing)) * (0.25 + 0.75 * trp.u_seen), trp.u_seen * trp.u_seen, closed);
  let near: f32 = exp(-max(0.0, v_far) / 9.0);
  var e: f32 = trp.u_glow * (0.22 + 0.78 * near) * (0.04 + 1.1 * cloud * cloud) + (rims * (0.7 + 3.6 * cloud) + tails * (0.05 + 2.3 * cloud * cloud)) * (1.0 - 0.5 * fast);
  // The bands above and below are lit by themselves, all along, a paler blue.
  e = mix(e, 0.6 * e + trp.u_band.y * (0.25 + 0.75 * exp(-max(0.0, v_far) / 14.0)) * (0.02 + 1.25 * cloud * cloud), trp.u_open);
  // (Here and there a deeper blue, as in the clip.)
  var hue: vec3f = mix(vec3f(0.045 + 0.012 * e, 0.45, 1.00), vec3f(0.12, 0.20, 1.05), 0.75 * smoothstep(0.64, 0.80, rag));
  hue = mix(hue, mix(vec3f(0.42, 0.62, 1.0), vec3f(0.38, 0.51, 1.0), smoothstep(0.50, 0.72, rag)), trp.u_open * trp.u_band.z);
  var lit: vec3f = e * hue + end * (0.6 + 3.4 * cloud) * vec3f(0.8, 0.95, 1.0);
  // (The haze it is in, with holes where the night shows.)
  lit += vec3f(0.0, 0.052, 0.034) * smoothstep(0.34, 0.62, n.z) * (1.0 - trp.u_open);
  // Its far part, seen from outside as it winds away: a pale ribbon.
  lit += vec3f(0.0, 0.062, 0.088) * (0.5 + cloud) * smoothstep(14.0, 38.0, v_far) * smoothstep(0.0, 55.0, trp.u_left - v_far) * smoothstep(230.0, 80.0, v_far) * (1.0 - trp.u_open);
  // How much of what is behind it it hides: more where one looks along it.
  var hides: f32 = trp.u_thick * (0.22 + 0.78 * cloud) * (1.0 - 0.4 * smoothstep(20.0, 70.0, v_far));
  hides = mix(1.0 - pow(1.0 - clamp(hides, 0.0, 0.96), clamp(0.6 / max(abs(facing), 0.05), 0.6, 1.8)), 0.96 * trp.u_seen, closed);
  // (None of it right at the eye: it would cut the view.)
  var there: f32 = trp.u_much * smoothstep(0.05, 0.4, length(v_rel));
  // Nothing of it past its mouth; its two sides open, the more so the less cloud there is: their edges are its own.
  there *= smoothstep(-0.5, 0.5, mouth);
  let up: f32 = abs(dot(round_, trp.u_top));
  // (The bands fray out before its end, a light of its own there, not a disc that closes it.)
  there *= mix(1.0, smoothstep(0.02, 0.0, v_end) * smoothstep(0.1, 1.0, (trp.u_left - v_far + torn * 1.5) / min(7.0, 0.6 * trp.u_left)), trp.u_open);
  there *= mix(smoothstep(-0.16, 0.16, up - mix(-0.6, 1.0 - 0.21 * trp.u_band.x, trp.u_open) + (rag - 0.5) * 0.5 + (body - 0.5) * 0.8), 1.0, closed);
  o = vec4f(lit, hides) * there;
}

var<private> o: vec4f;
