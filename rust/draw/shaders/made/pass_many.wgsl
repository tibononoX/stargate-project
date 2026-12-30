// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, lowSun, made/blocks, made/globe

fn main_() {
  let at: vec2f = (gl_FragCoord.xy - 0.5) / vec2f(63.0, 31.0);
  // (Its columns as `manyTimes` reads them.)
  let v_: f32 = 2.0 * at.x - 1.0;
  let mu: f32 = 0.9 * v_ * abs(v_) + 0.1 * v_;
  let high: f32 = max(1e-7, at.y * fr.u_airs.z);
  // With the sun low, in its true colours: the rim's own sum of it, by the four (docs/rust-plan/15-the-new-light, part 12).
  let low_: f32 = rimLow_(mu);
  let true_: vec3f = rimColour_(rimMany_(sqrt(at.y), mu));
  if (low_ >= 1.0) {
    o = vec4f(FAINTS_ * true_, 1.0);
    return;
  }
  let sun: vec3f = vec3f(sqrt(max(0.0, 1.0 - mu * mu)), mu, 0.0);
  let from_: vec3f = vec3f(0.0, 1.0 + high, 0.0);
  var second: vec3f = vec3f(0.0);
  var back: vec3f = vec3f(0.0);
  for (var i: i32 = 0; i < 8; i++) {
    for (var j: i32 = 0; j < 8; j++) {
      let th: f32 = 6.2831853 * (f32(i) + 0.5) / 8.0;
      let ph: f32 = acos(1.0 - 2.0 * (f32(j) + 0.5) / 8.0);
      let d: vec3f = vec3f(sin(ph) * cos(th), cos(ph), sin(ph) * sin(th));
      let b: f32 = dot(from_, d);
      let r2: f32 = dot(from_, from_);
      let sg: f32 = b * b - r2 + 1.0;
      let ground: bool = sg >= 0.0 && b < 0.0;
      let st: f32 = b * b - r2 + (1.0 + fr.u_airs.z) * (1.0 + fr.u_airs.z);
      // (Both roots kept real: Direct3D may work out the side it does not take, and a NaN there would spread.)
      let end: f32 = max(0.0, select(-b + sqrt(max(st, 0.0)), -b - sqrt(max(sg, 0.0)), ground));
      let dt: f32 = end / 20.0;
      var thr: vec3f = vec3f(1.0);
      var light: vec3f = vec3f(0.0);
      var sends: vec3f = vec3f(0.0);
      for (var k: i32 = 0; k < 20; k++) {
        let p: vec3f = from_ + d * (f32(k) + 0.5) * dt;
        let r: f32 = length(p);
        let h: f32 = max(0.0, r - 1.0);
        let n: vec4f = densities(h);
        let scatter: vec3f = fr.u_gasScatters * n.x + fr.u_dustScatters * n.y + fr.u_hazeScatters * n.z;
        let ext: vec3f = takesAt(n);
        let w: vec3f = within(ext * dt) * dt;
        light += thr * sunThrough(h, dot(p, sun) / r) * scatter * 0.0795775 * w;
        sends += thr * scatter * w;
        thr *= exp(-ext * dt);
      }
      if (ground) {
        let g: vec3f = normalize(from_ + d * end);
        let lit: f32 = dot(g, sun);
        light += thr * sunThrough(0.0, lit) * max(0.0, lit) * 0.25 / 3.1415927;
      }
      second += light / 64.0;
      back += sends / 64.0;
    }
  }
  o = vec4f(FAINTS_ * mix(second / (1.0 - min(back, vec3f(0.95))), true_, low_), 1.0);
}

var<private> o: vec4f;
