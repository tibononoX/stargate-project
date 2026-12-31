//! uses: bound, piece, walls_far

// The paint of the walls of rock as it was laid a frame ago, moved to where its rock is seen now. What was not seen then, or stood where another rock does, is not laid: it is painted
// as it is lit, as if none were kept, till its tile's turn (pass/walls.wgsl). A program of its own, a small one: within the land's own, as large as that is, this alone took 1.5 ms.
// By the eye as it stands, not a hair aside as each frame is drawn: standing still, each point is its own.
// A layer read by the curve through its points round the place, as `before_` reads the picture before (smoothing.wgsl): read plainly, each frame of walking would blur it.
// Not divided by how much of it was read: a point with no paint, behind a plant or past an edge, is nothing in every layer, and its share is read in the third (`z`). Taken as
// paint, as black as nothing is, it left what lies beside it paler at each frame, for its share is under none: pale trails after each plant, in flight.
fn sharp_(k: i32, at: vec2f, size: vec2f) -> vec4f {
  let mid: vec2f = floor(at - 0.5) + 0.5;
  let f: vec2f = at - mid;
  let w0: vec2f = f * (-0.5 + f * (1.0 - 0.5 * f));
  let w1: vec2f = 1.0 + f * f * (-2.5 + 1.5 * f);
  let w2: vec2f = f * (0.5 + f * (2.0 - 1.5 * f));
  let w3: vec2f = f * f * (-0.5 + 0.5 * f);
  let w12: vec2f = w1 + w2;
  let t0: vec2f = (mid - 1.0) / size;
  let t3: vec2f = (mid + 2.0) / size;
  let t12: vec2f = (mid + w2 / w12) / size;
  return textureSampleLevel(u_wallsWere, held, vec2f(t12.x, t0.y), k, 0.0) * (w12.x * w0.y) +
    textureSampleLevel(u_wallsWere, held, vec2f(t0.x, t12.y), k, 0.0) * (w0.x * w12.y) + textureSampleLevel(u_wallsWere, held, t12, k, 0.0) * (w12.x * w12.y) +
    textureSampleLevel(u_wallsWere, held, vec2f(t3.x, t12.y), k, 0.0) * (w3.x * w12.y) + textureSampleLevel(u_wallsWere, held, vec2f(t12.x, t3.y), k, 0.0) * (w12.x * w3.y);
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> Laid {
  let none: Laid = Laid(vec4f(0.0), vec4f(0.0), vec4f(0.0), vec4f(0.0));
  let ahead: f32 = NEAREST_ / max(textureLoad(u_onceDepth, vec2i(at.xy), 0), 1e-30);
  let step_: f32 = fwidth(ahead);
  let size: vec2f = vec2f(textureDimensions(u_wallsWere));
  let was: vec3f = wallWas_(at.xy, ahead, size);
  if (was.z <= 0.0) { return none; }
  let on: vec2f = was.xy;
  // (All four of the points round it laid, and the nearest as far as it should be: what stood before it then was another rock.)
  if (textureSampleLevel(u_wallsWere, held, on / size, 2, 0.0).z < 0.995) { return none; }
  let deep: f32 = aheadOf_(textureLoad(u_wallsWere, vec2i(on), 1, 0).zw);
  if (abs(deep - was.z) > min(1.5 * step_, 0.02 * ahead) + 0.003 * ahead) { return none; }
  let far_: vec2f = aheadTold_(ahead);
  // (Standing still, its own point.)
  if (all(abs(on - at.xy) < vec2f(0.01))) {
    let p: vec2i = vec2i(at.xy);
    return Laid(textureLoad(u_wallsWere, p, 0, 0), vec4f(textureLoad(u_wallsWere, p, 1, 0).xy, far_), textureLoad(u_wallsWere, p, 2, 0), textureLoad(u_wallsWere, p, 3, 0));
  }
  let share: f32 = max(sharp_(2, on, size).z, 0.5);
  let c: vec4f = clamp(sharp_(0, on, size) / share, vec4f(0.0), vec4f(1.0));
  let leans: vec2f = clamp(sharp_(1, on, size).xy / share, vec2f(0.0), vec2f(1.0));
  return Laid(c, vec4f(leans, far_), vec4f(textureSampleLevel(u_wallsWere, held, on / size, 2, 0.0).xy, 1.0, 0.0), textureSampleLevel(u_wallsWere, held, on / size, 3, 0.0));
}
