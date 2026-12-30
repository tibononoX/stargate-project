//! uses: bound, smoothing, swift, made/blocks

// How much of a sun's light comes through what is laid over the sky before it, a windshield's dirt, moss and frost (ship_glass.wgsl): read once a frame, at the last
// pass's corners. The sky leaves nought in its picture's fourth channel, and what is laid over it as much as it covers.
const CLEARINGS_ = 24;

// `wide`: its disc's radius, radians. Where solid things stand is not asked: those are counted already (draw/src/sunseen.rs).
fn clearTo_(way: vec3f, wide: f32) -> f32 {
  let a = fr.u_way;
  let ahead = dot(way, a[2]) / dot(a[2], a[2]);
  if (ahead <= 1e-3) { return 1.0; }
  let size = vec2f(textureDimensions(u_onceColor));
  let on = vec2f(dot(way, a[0]) / dot(a[0], a[0]), dot(way, a[1]) / dot(a[1], a[1])) / ahead;
  // (Out of the window: by the window's edge that way.)
  let mid = clamp(0.5 + 0.5 * on, vec2f(0.0), vec2f(1.0)) * size;
  // (A little wider than its disc, or each grain that goes by before it shook the whole view's light.)
  let r = max(1.6 * wide * 0.5 * size.y / length(a[1]), 4.0);
  let last = vec2i(size) - 1;
  var sum = 0.0;
  var all = 0.0;
  for (var k = 0; k < CLEARINGS_; k++) {
    let turn = 2.3999632 * f32(k);
    let p = clamp(vec2i(mid + r * sqrt((f32(k) + 0.5) / f32(CLEARINGS_)) * vec2f(cos(turn), sin(turn))), vec2i(0), last);
    if (deep(p, last) > 0.0) { continue; }
    let covers = textureLoad(u_onceColor, p, 0).a;
    sum += select(1.0 - clamp(covers, 0.0, 1.0), 1.0, ridesOf_(covers));
    all += 1.0;
  }
  return select(sum / max(all, 1.0), 1.0, all < 0.5);
}
