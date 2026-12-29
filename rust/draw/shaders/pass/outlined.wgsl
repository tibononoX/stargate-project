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
fn point_(k: u32) -> vec2f {
  let two = outlined.line[min(k / 2u, 5u)];
  return select(two.xy, two.zw, k % 2u == 1u);
}
fn ray_(p: vec2i) -> vec2f {
  return (vec2f(p) + 0.5 - 0.5 * outlined.window) * outlined.per_px;
}
// How far off a pixel is held to be: what is seen there; where the thing is flat, its own plane (none before the eye: under 0).
fn held_(p: vec2i) -> f32 {
  if (outlined.points.y < 0.5) {
    return far_(p);
  }
  let ray = ray_(p);
  return -outlined.eye[0].y / (ray.x * outlined.eye[1].y + ray.y * outlined.eye[2].y + outlined.eye[3].y);
}
fn within_(p: vec2i, far: f32) -> bool {
  if (far <= 0.0) {
    return false;
  }
  let ray = ray_(p);
  var q = outlined.eye[0].xyz + far * (ray.x * outlined.eye[1].xyz + ray.y * outlined.eye[2].xyz + outlined.eye[3].xyz);
  if (outlined.hi.w > 0.5) {
    q = vec3f(atan2(-q.x, q.z), q.y, length(q.xz));
  }
  q.y = select(q.y - outlined.lo.w * (q.z - outlined.lo.z), 0.0, outlined.points.y > 0.5);
  // (Less wide the further on: a seat's back towards its head.)
  let less = vec3f(0.0, outlined.points.w * max(0.0, q.z - outlined.points.z), 0.0);
  if (any(q < outlined.lo.xyz + less) || any(q > outlined.hi.xyz - less)) {
    return false;
  }
  // (Within its outline: a way out of it crosses that an odd number of times.)
  let n = u32(outlined.points.x);
  var odd = n == 0u;
  var a = point_(n - 1u);
  for (var k = 0u; k < n; k++) {
    let b = point_(k);
    if ((a.y > q.z) != (b.y > q.z) && q.x < a.x + (b.x - a.x) * (q.z - a.y) / (b.y - a.y)) {
      odd = !odd;
    }
    a = b;
  }
  return odd;
}

@fragment
fn pixels(@builtin(position) px: vec4f) -> @location(0) vec4f {
  if (any(px.xy < outlined.about_.xy) || any(px.xy > outlined.about_.zw)) {
    discard;
  }
  let p = vec2i(px.xy);
  let far = held_(p);
  if (far_(p) < far - BEFORE_) {
    discard;
  }
  let own = within_(p, far);
  // (A pixel apart; two on a window of twice as many.)
  let step_ = max(1, i32(round(outlined.window.y / 1440.0)));
  var inside = 0.0;
  var all_ = 0.0;
  for (var i = -2; i <= 2; i++) {
    for (var j = -2; j <= 2; j++) {
      let at = p + step_ * vec2i(i, j);
      let there = held_(at);
      let its = within_(at, there);
      if (!own && its && outlined.points.y < 0.5 && far < there - BEFORE_) {
        discard;
      }
      let much = exp(-0.55 * f32(i * i + j * j));
      all_ += much;
      inside += much * select(0.0, 1.0, its || (own && outlined.points.y < 0.5 && there < far - BEFORE_));
    }
  }
  let share = inside / all_;
  let line = smoothstep(0.35, 0.95, 4.0 * share * (1.0 - share)) * AS_MUCH_ * outlined.much;
  if (line <= 0.0) {
    discard;
  }
  return vec4f(LINE_ * line, line);
}
