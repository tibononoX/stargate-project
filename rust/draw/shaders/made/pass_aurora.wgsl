// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/crowns, made/sky

var<private> v_at: vec2f;

fn main_() {
  let seen: vec3f = normalize(fr.u_way * vec3f(v_at, 1.0));
  let d: vec3f = normalize(fr.u_frame * vec3f(seen.x, seen.y, -seen.z));
  let R: f32 = fr.u_aurora_oval.w;
  let act: f32 = fr.u_aurora_state.x;
  let dance: f32 = fr.u_aurora_state.y;
  let k_: f32 = fr.u_aurora_heights.w;
  let top: f32 = fr.u_aurora_heights.z;
  // The layer between its floor and over its tops, less what lies past the ground.
  let outer: vec2f = ball(fr.u_aurora_eye, d, R + top + 80.0 * k_);
  if (outer.x > outer.y || outer.y <= 0.0) {
    discard;
  }
  let inner: vec2f = ball(fr.u_aurora_eye, d, R + fr.u_aurora_heights.x);
  let ground: vec2f = ball(fr.u_aurora_eye, d, R);
  var s1: vec2f = vec2f(max(outer.x, 0.0), outer.y);
  var s2: vec2f = vec2f(1.0, -1.0);
  if (inner.x <= inner.y && inner.y > s1.x) {
    if (inner.x > s1.x) {
      s2 = select(vec2f(inner.y, s1.y), vec2f(1.0, -1.0), ground.x <= ground.y && ground.x > 0.0);
      s1 = vec2f(s1.x, inner.x);
    } else {
      // (The eye under its floor: from where the way leaves it; nothing if it meets the ground first.)
      s1 = select(vec2f(inner.y, s1.y), vec2f(1.0, -1.0), ground.x <= ground.y && ground.y > 0.0 && ground.x < inner.y && ground.x > 0.0);
    }
  }
  // Where along them it comes near its ovals at all (a coarse look: so few of the ways that cross the layer pass by them).
  let east: vec3f = cross(fr.u_aurora_pole, fr.u_aurora_night);
  let reach: f32 = (700.0 + 300.0 * act) / R;
  var from_: f32 = 1e9;
  var to: f32 = -1e9;
  for (var j: i32 = 0; j < 2; j++) {
    let s: vec2f = select(s2, s1, j == 0);
    if (s.x >= s.y) {
      continue;
    }
    for (var i: i32 = 0; i <= 16; i++) {
      let t: f32 = mix(s.x, s.y, f32(i) / 16.0);
      let lat: f32 = ovalAt(normalize(fr.u_aurora_eye + d * t), east).x;
      if (lat > fr.u_aurora_oval.x - reach && lat < fr.u_aurora_oval.y + reach) {
        let half_: f32 = (s.y - s.x) / 16.0;
        from_ = min(from_, max(s.x, t - half_));
        to = max(to, min(s.y, t + half_));
      }
    }
  }
  if (to <= from_) {
    discard;
  }
  let t: f32 = fr.u_aurora_time.x;
  let f: f32 = fr.u_aurora_time.y;
  let rayRun: f32 = f * (0.4 + 0.6 * act);
  let span: f32 = min(to - from_, 5000.0);
  let steps: i32 = clamp(i32(span / 10.0) + 16, 16, fr.u_aurora_steps);
  let whole: f32 = span / f32(steps);
  let jitter: f32 = fract(sin(dot(gl_FragCoord.xy, vec2f(12.9898, 78.233))) * 43758.5453);
  // (Its green per km along a curtain at its brightest: kilorayleighs over its green's thickness, its rays' mean.)
  let greenThick: f32 = (45.0 + 65.0 * act) * k_;
  let redThick: f32 = (65.0 + 110.0 + 170.0 * act) * k_;
  let ringKm: f32 = R * cos(fr.u_aurora_oval.x);
  var light: vec3f = vec3f(0.0);
  // A step that may pass through a curtain is gone through again in five, of the others none: its foot in one line, its rays sharp, as six times the steps have them.
  // (The owner's northern lights, 2026-12-25: their feet were shelves, a step each.)
  var i: i32 = 0;
  var fifth: i32 = -1;
  while (i < steps) {
    let first: bool = fifth < 0;
    let du: f32 = select(whole / 5.0, whole, first);
    let u: f32 = from_ + (f32(i) + select((f32(fifth) + jitter) / 5.0, 0.5, first)) * whole;
    // (The next one: the same step's next fifth, or the next step; a first look that finds a curtain takes it back.)
    let at: i32 = i;
    if (first) {
      i++;
    } else {
      fifth++;
      if (fifth > 4) {
        fifth = -1;
        i++;
      }
    }
    var near: bool = false;
    let p: vec3f = fr.u_aurora_eye + d * u;
    let r: f32 = length(p);
    let w: vec3f = p / r;
    let h: f32 = r - R;
    let ov: vec2f = ovalAt(w, east);
    // (Brighter on its night side, little at noon, where its ring is cut: the discrete arcs are the night's.)
    let side: f32 = (0.15 + 0.85 * (0.5 + 0.5 * cos(ov.y))) * (1.0 - smoothstep(2.6, 3.1, abs(ov.y)));
    if (side <= 0.0) {
      continue;
    }
    let along: f32 = ov.y * ringKm;
    // From the oval's edge towards the pole (km), and the way across the oval there (for how thick a sheet a step sees).
    let rho: f32 = (ov.x - fr.u_aurora_oval.x) * R;
    let poleward: vec3f = normalize(fr.u_aurora_pole * sign(dot(w, fr.u_aurora_pole)) - w * abs(dot(w, fr.u_aurora_pole)) + 1e-6);
    let thick: f32 = 5.0 + 0.8 * du * abs(dot(d, poleward)) + 0.25 * du;
    var here: vec3f = vec3f(0.0);
    for (var k: i32 = 0; k < 3; k++) {
      let kf: f32 = f32(k);
      let r0: f32 = select(select(360.0, 150.0, k == 1), 0.0, k == 0) + 40.0 * sin(t * 0.0025 + kf * 2.0);
      let sweep: f32 = (300.0 + 250.0 * act) * sin(along / 1100.0 + t * 0.003 + kf * 2.4 + fr.u_aurora_state.w);
      if (abs(rho - r0 - sweep) > 560.0) {
        continue;
      }
      let m: f32 = path(along, kf, act, t, f, dance);
      let slope: f32 = (path(along + 2.0, kf, act, t, f, dance) - m) / 2.0;
      let dist: f32 = (rho - r0 - m) / sqrt(1.0 + slope * slope);
      if (first && abs(dist) < 0.5 * whole + 3.0 * (5.0 + 0.21 * whole)) {
        near = true;
        break;
      }
      let sheet: f32 = exp(-(dist * dist) / (thick * thick));
      let glow: f32 = exp(-(dist * dist) / (120.0 * 120.0)) * 0.006;
      if (sheet + glow < 0.002) {
        continue;
      }
      let base: f32 = (100.0 + 9.0 * sin(along / 70.0 + f * 0.02 + kf * 3.0) + 7.0 * turb(along / 30.0 + f * 0.06 + kf * 5.0)) * k_;
      let above: f32 = h - base;
      let ray: f32 = along + above * (0.05 + 0.04 * dance) * turb(along / 400.0 + f * 0.015 + kf * 23.0);
      let feet: f32 = smoothstep(-4.0 * k_, 2.5 * k_, above);
      let ceiling: f32 = 1.0 - smoothstep(top - 80.0 * k_, top + 60.0 * k_, h);
      // (Each part per km of its own column: the green's over its thickness, the red's, the pink border's; how much of each the lines say: u_aurora_main, u_aurora_top, u_aurora_low.)
      let green: f32 = feet * exp(-max(0.0, above) / greenThick) / greenThick;
      let red: f32 = feet * smoothstep(130.0 * k_, 240.0 * k_, h) * exp(-max(0.0, h - 250.0 * k_) / ((110.0 + 170.0 * act) * k_)) * (0.25 + 0.75 * act) / (0.625 * redThick);
      let fringe: f32 = feet * exp(-max(0.0, above) / (7.0 * k_)) * smoothstep(0.3, 0.8, act) / (7.0 * k_);
      var rays: f32 = 0.3 + 0.7 * smoothstep(0.2, 0.9, vnoise(ray / 9.0 + rayRun * 0.3 + kf * 13.0) * 0.65 + vnoise(ray / 3.2 - rayRun * 0.7 + kf * 7.0) * 0.35);
      rays *= 1.0 + 1.4 * pow(vnoise(ray / 34.0 - rayRun * 0.06 + kf * 5.0), 3.0);
      var stretch: f32 = 0.3 + 1.0 * vnoise(along / 380.0 - f * 0.012 + kf * 11.0);
      let cell: f32 = along / 160.0 + kf * 31.0;
      let id0: f32 = floor(cell);
      let blend: f32 = smoothstep(0.25, 0.75, fract(cell));
      let on0: f32 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash(id0 * 1.7)) + 6.2832 * hash(id0 * 3.1)));
      let on1: f32 = smoothstep(-0.7, 0.7, sin(6.2832 * t / (5.0 + 10.0 * hash((id0 + 1.0) * 1.7)) + 6.2832 * hash((id0 + 1.0) * 3.1)));
      stretch *= mix(1.0, 0.3 + 0.9 * mix(on0, on1, blend), smoothstep(0.35, 0.7, act) * (1.0 - dance) * 0.55);
      let weight: f32 = 1.0 / (1.0 + 0.6 * kf);
      let emit: vec3f = fr.u_aurora_main * green + fr.u_aurora_top * red + fr.u_aurora_low * fringe;
      here += emit * ceiling * stretch * weight * (sheet * rays + glow);
    }
    if (near) {
      i = at;
      fifth = 0;
      continue;
    }
    light += here * side * du;
  }
  // (Its green along a curtain's field at its brightest is u_aurora_state.z kilorayleighs: its rays' mean, 0.65, and its stretches', 0.8, taken out.)
  light *= fr.u_aurora_state.z / (0.65 * 0.8);
  if (max(light.x, max(light.y, light.z)) <= 0.0) {
    discard;
  }
  o = vec4f(light, 1.0);
}

var<private> o: vec4f;

fn vnoise(x: f32) -> f32 {
  let i: f32 = floor(x);
  let f: f32 = fract(x);
  let u: f32 = f * f * (3.0 - 2.0 * f);
  return mix(hash(i + fr.u_aurora_state.w), hash(i + 1.0 + fr.u_aurora_state.w), u);
}
