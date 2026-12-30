// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, made/airFar, made/blocks

fn main_() {
  let at: vec2f = (gl_FragCoord.xy - 0.5) / vec2f(63.0, 15.0);
  let u: f32 = 2.0 * at.x - 1.0;
  let mu: f32 = sign(u) * u * u;
  let high: f32 = max(1e-7, at.y * at.y * fr.u_airs.z);
  let up: vec3f = vec3f(sqrt(max(0.0, 1.0 - mu * mu)), mu, 0.0);
  let from_: vec3f = up * (1.0 + high);
  let e1: vec3f = vec3f(mu, -up.x, 0.0);
  let e2: vec3f = vec3f(0.0, 0.0, 1.0);
  let top: f32 = 1.0 + fr.u_airs.z;
  var sum: vec3f = vec3f(0.0);
  for (var i: i32 = 0; i < 8; i++) {
    for (var j: i32 = 0; j < 8; j++) {
      let u1: f32 = (f32(i) + 0.5) / 8.0;
      let ph: f32 = 6.2831853 * (f32(j) + 0.5) / 8.0;
      let d: vec3f = up * sqrt(1.0 - u1) + sqrt(u1) * (cos(ph) * e1 + sin(ph) * e2);
      let b: f32 = dot(from_, d);
      let end: f32 = max(0.0, -b + sqrt(max(0.0, b * b - dot(from_, from_) + top * top)));
      if (end > 0.0) {
        var through: vec3f;
        var light: vec3f;
        airLight(from_, d, 0.0, end, 16, 1.7, &through, &light);
        sum += light;
      }
    }
  }
  o = vec4f(FAINTS_ * sum * 3.1415927 / 64.0, 1.0);
}

var<private> o: vec4f;
