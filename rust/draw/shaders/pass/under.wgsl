//! uses: bound, falls, falls/shade, made/blocks, made/flora, sown/kinds, specks, shade_under

// How much of what is over a place its kind's pictures cover, from the four ways next to straight above; `p` in its ball's own frame, its radius 1.
fn coverOver_(p: vec2f, kind: f32) -> f32 {
  var cover: f32 = 0.0;
  for (var k = 0; k < 4; k++) {
    let cell: vec2f = vec2f(3.0 + f32(k & 1), 3.0 + f32(k >> 1u));
    var right: vec3f;
    var up: vec3f;
    frameOf(wayOf(-1.0 + 2.0 * cell / 7.0), &right, &up);
    let on: vec2f = vec2f(dot(p, right.xz), dot(p, up.xz));
    // (Two sizes smaller than it is kept, eight points across: soft.)
    if (max(abs(on.x), abs(on.y)) < 1.0) {
      cover += 0.25 * look_u_pictures(vec3f((cell + 0.5 + 0.5 * clamp(on, vec2f(-0.875), vec2f(0.875))) / 8.0, kind), 2.0).w;
    }
  }
  return cover;
}

@fragment
fn pixels(in: Under_) -> @location(0) vec4f {
  let near_: f32 = textureLoad(u_onceDepth, vec2i(in.at.xy), 0);
  if (near_ <= 0.0) {
    discard;
  }
  let at: vec3f = fr.u_eyeAt + in.way * (0.05 / near_);
  let r: f32 = in.foot.w;
  let off: vec2f = at.xz - in.middle.xy;
  if (dot(off, off) > r * r) {
    discard;
  }
  let high: f32 = at.y - in.foot.y - dot(in.middle.zw, at.xz - in.foot.xz);
  let on: f32 = (1.0 - smoothstep(0.5, 1.0, abs(high) / underHigh_(r))) * (1.0 - smoothstep(0.7, 1.0, length(off) / r));
  // (Into its own frame: `sownLaid`'s turn, undone.)
  let p: vec2f = vec2f(in.how.x * off.x + in.how.y * off.y, in.how.x * off.y - in.how.y * off.x) / r;
  let cover: f32 = coverOver_(p, in.how.z) * on * in.how.w;
  if (cover < 0.01) {
    discard;
  }
  let falls_: Falls_ = fallsHere_();
  let LUMA: vec3f = vec3f(0.3, 0.59, 0.11);
  let sky: f32 = dot(falls_.ambient, LUMA);
  let sun: f32 = dot(falls_.direct, LUMA) * max(falls_.to.y, 0.0) * openAt(at, vec3f(0.0, 1.0, 0.0));
  return vec4f(0.0, 0.0, 0.0, 0.7 * cover * sky / max(sky + sun, 1e-6));
}
