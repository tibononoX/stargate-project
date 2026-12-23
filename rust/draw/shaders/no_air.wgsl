//! uses: made/sky

// In the place of made/airNear and made/airFar, on a world without any: the eye's own glare is left.
fn airAt(at: vec3f, way: vec3f, off: f32, mist: f32, through: ptr<function, vec3f>) -> vec4f {
  *through = vec3f(1.0);
  return vec4f(glareAt(vec3f(way.x, way.y, -way.z)), 0.0);
}
fn airTo(way: vec3f, off: f32, high: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  *through = vec3f(1.0);
  *light = vec3f(0.0);
}
fn airLight(o: vec3f, d: vec3f, t0: f32, t1: f32, steps: i32, lean: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  *through = vec3f(1.0);
  *light = vec3f(0.0);
}
