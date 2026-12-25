//! uses: bound, made/blocks, made/flora, sown/kinds, shade_under

// The part of the window the ground under a plant near may be in: round the eight corners of a flat box over its foot; all of it where the eye is by it.
@vertex
fn corners(@builtin(vertex_index) k: u32, @location(4) a_place: vec4f, @location(5) a_how: vec4f, @location(6) a_own: vec4f) -> Under_ {
  let i: i32 = sownOf(sownKind(a_own.x));
  let ball: vec4f = sownKinds.balls[i];
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let now: f32 = warmNow(a_own.z, a_own.w, south);
  let snow: f32 = snowOn(where_ & 31, now, where_ >> 6u);
  let to: mat3x3f = sownLaid(i, a_how.x, sownBlown(a_own.x));
  let middle: vec3f = a_place.xyz + to * ball.xyz * a_place.w;
  let r: f32 = ball.w * a_place.w;
  // (As much of it as its model is drawn: the rest is its other level's, or its picture's far off, too small for its shade to tell.)
  var shown: vec2f = vec2f(0.0, 1.0);
  if (fr.u_focal > 0.0) {
    shown = sownShown(i, a_own.x, 2.0 * r * fr.u_focal / max(length(middle - fr.u_eyeAt), 0.01));
  }
  let chance: f32 = clamp((a_how.y - 0.82) / 0.34, 0.0, 0.999);
  let out = Under_(vec4f(2.0, 2.0, 2.0, 1.0), vec3f(0.0), vec4f(a_place.xyz, r), vec4f(middle.xz, a_how.zw), vec4f(to[0].x, to[0].z, f32(i), shown.y - shown.x));
  if (ball.w <= 0.0 || sownLeft(i) || shown.y <= shown.x || !thereNow(sownAs(i), snow, now, chance) || !sownNow(i, south, a_own.w, now, snow, chance)) {
    return out;
  }
  var lo: vec2f = vec2f(1.0);
  var hi: vec2f = vec2f(-1.0);
  let foot: vec3f = vec3f(middle.x, a_place.y, middle.z) - fr.u_eyeAt;
  for (var c = 0u; c < 8u; c++) {
    let way: vec2f = vec2f(f32(c & 1u), f32((c >> 1u) & 1u)) * 2.0 - 1.0;
    let at: vec4f = dr.u_see * vec4f(foot + vec3f(way.x * r, dot(way * r, a_how.zw) + (f32(c >> 2u) - 0.5) * 2.0 * underHigh_(r), way.y * r), 1.0);
    if (at.w < 0.1) {
      lo = vec2f(-1.0);
      hi = vec2f(1.0);
      break;
    }
    lo = min(lo, at.xy / at.w);
    hi = max(hi, at.xy / at.w);
  }
  if (any(lo >= hi)) {
    return out;
  }
  let on: vec2f = mix(max(lo, vec2f(-1.0)), min(hi, vec2f(1.0)), vec2f(f32(k & 1u), f32(k >> 1u)));
  // (The way there from the eye, a metre ahead of it.)
  let across: vec3f = vec3f(dr.u_see[0].x, dr.u_see[1].x, dr.u_see[2].x);
  let up: vec3f = vec3f(dr.u_see[0].y, dr.u_see[1].y, dr.u_see[2].y);
  let ahead: vec3f = vec3f(dr.u_see[0].w, dr.u_see[1].w, dr.u_see[2].w);
  return Under_(vec4f(on, 0.5, 1.0), ahead + across * on.x / dot(across, across) + up * on.y / dot(up, up), out.foot, out.middle, out.how);
}
