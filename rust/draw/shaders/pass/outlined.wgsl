//! uses: bound, outlined

// Over the view as it is seen: what of it lies in the thing's own box, by the depth it was drawn with, and a thin line where that ends. Where something well before the thing hides it, no line.

const LINE_ = vec3f(0.90, 0.95, 1.0);
const AS_MUCH_: f32 = 0.6;
// What is nearer than the thing by so much stands before it, m.
const BEFORE_: f32 = 0.25;

// How far ahead of the eye a pixel is, m (piece.wgsl `placed`: 0.05 m over it; the sky, 0).
fn far_(p: vec2i) -> f32 {
  return 0.05 / max(textureLoad(u_onceDepth, clamp(p, vec2i(0), vec2i(outlined.window) - 1), 0), 1e-7);
}
fn within_(p: vec2i, far: f32) -> bool {
  let ray = (vec2f(p) + 0.5 - 0.5 * outlined.window) * outlined.per_px;
  var q = outlined.eye[0].xyz + far * (ray.x * outlined.eye[1].xyz + ray.y * outlined.eye[2].xyz + outlined.eye[3].xyz);
  if (outlined.hi.w > 0.5) {
    q = vec3f(atan2(-q.x, q.z), q.y, length(q.xz));
  }
  q.y -= outlined.lo.w * (q.z - outlined.lo.z);
  return all(q >= outlined.lo.xyz) && all(q <= outlined.hi.xyz);
}

@fragment
fn pixels(@builtin(position) px: vec4f) -> @location(0) vec4f {
  if (any(px.xy < outlined.about_.xy) || any(px.xy > outlined.about_.zw)) {
    discard;
  }
  let p = vec2i(px.xy);
  let far = far_(p);
  let own = within_(p, far);
  // (A pixel apart; two on a window of twice as many.)
  let step_ = max(1, i32(round(outlined.window.y / 1440.0)));
  var inside = 0.0;
  var all_ = 0.0;
  for (var i = -2; i <= 2; i++) {
    for (var j = -2; j <= 2; j++) {
      let at = p + step_ * vec2i(i, j);
      let there = far_(at);
      let its = within_(at, there);
      if (!own && its && far < there - BEFORE_) {
        discard;
      }
      let much = exp(-0.55 * f32(i * i + j * j));
      all_ += much;
      inside += much * select(0.0, 1.0, its || (own && there < far - BEFORE_));
    }
  }
  let share = inside / all_;
  let line = smoothstep(0.35, 0.95, 4.0 * share * (1.0 - share)) * AS_MUCH_ * outlined.much;
  if (line <= 0.0) {
    discard;
  }
  return vec4f(LINE_ * line, line);
}
