//! uses: bound, falls, made/blocks, rings

// How closed the wood is that still water or ice at `p` gives back, looking up the way `to`: the closest of four places along that way while it is still under the
// trees' tops, 14 m up, by how much of a wood the widest ring keeps there; the last ones by less, those tops being uneven. None past what the ring holds, coming in
// over 25 m. (One place alone, halfway, drew the banks' own shapes on a river.)
fn woodsBeyond_(p: vec2f, to: vec3f) -> f32 {
  if (rings.points[5].x <= 0.0) {
    return 0.0;
  }
  let flat_: f32 = max(length(to.xz), 1e-3);
  let far_: vec2f = to.xz / flat_ * clamp(14.0 * flat_ / max(to.y, 1e-3), 8.0, 90.0);
  var shut_: f32 = 0.0;
  for (var i: i32 = 1; i <= 4; i++) {
    let at: vec2f = p + far_ * (0.25 * f32(i));
    let in_: vec2f = min(at - rings.held[5].xy, rings.held[5].zw - at);
    let held_: f32 = smoothstep(1.0, 26.0, min(in_.x, in_.y)) * min(1.0, 1.6 - 0.3 * f32(i));
    if (held_ > 0.0) {
      shut_ = max(shut_, held_ * shutOver_(at, ringMore(5, at).y, 1.0, 0.0));
    }
  }
  return shut_;
}
