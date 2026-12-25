//! uses: bound, falls, made/blocks, made/inputs, rings

// How closed the wood is that still water or ice at `p` gives back, looking up the way `to`: what stands at eight places along that way while it is still under the
// trees' tops, 14 m up, by how much of a wood the widest ring keeps there. None past what the ring holds, coming in over 25 m. The places a little aside and along by
// pixel and by frame, which the smoothing over frames blends: in fixed ones the woods' edges, sharp as they are kept, were drawn across a river as lines.
fn woodsBeyond_(p: vec2f, to: vec3f) -> f32 {
  if (rings.points[5].x <= 0.0) {
    return 0.0;
  }
  let flat_: f32 = max(length(to.xz), 1e-3);
  let far_: vec2f = to.xz / flat_ * clamp(14.0 * flat_ / max(to.y, 1e-3), 8.0, 90.0);
  let by_: f32 = fract(52.9829189 * fract(dot(gl_FragCoord.xy, vec2f(0.06711056, 0.00583715))) + fr.u_light.y);
  var clear_: f32 = 1.0;
  for (var i: i32 = 0; i < 8; i++) {
    let on_: f32 = (f32(i) + by_) / 8.0;
    let at: vec2f = p + on_ * (far_ + (fract(by_ * 7.0 + 0.38 * f32(i)) - 0.5) * 0.5 * vec2f(-far_.y, far_.x));
    let in_: vec2f = min(at - rings.held[5].xy, rings.held[5].zw - at);
    let held_: f32 = smoothstep(1.0, 26.0, min(in_.x, in_.y));
    if (held_ > 0.0) {
      clear_ *= 1.0 - 0.4 * held_ * shutOver_(at, ringMore(5, at).y, 1.0, 0.0);
    }
  }
  return 1.0 - clear_;
}
