//! uses: bound, rings

// How open each ring's ground is to the sky on the mean, between its own bumps (`ringOpen`): five hundred and twelve of its places, always the same of its picture,
// so that it moves only as the ground kept does, and then by degrees. By layer: that mean, and how wide its points were; then the rings' `points` with it in them,
// copied over theirs (draw/src/rings.rs).
struct Meant { by: array<vec4f, 6>, points: array<vec4f, 6> }
@group(3) @binding(144) var<storage, read_write> ringsMeant: Meant;
var<workgroup> sums: array<vec2f, 64>;

@compute @workgroup_size(64)
fn means(@builtin(workgroup_id) of_: vec3u, @builtin(local_invocation_index) i: u32) {
  let k = i32(of_.x);
  let point = rings.points[k];
  let read = point.x > 0.0 && k <= i32(rings.first.z);
  var sum = vec2f(0.0);
  for (var j = 0u; j < 8u; j++) {
    if (!read) { break; }
    let n = 8u * i + j;
    let cell = vec2f(f32(n % 32u), f32(n / 32u));
    let p = (cell + vec2f(ringChance(cell), ringChance(cell + 64.0))) / vec2f(32.0, 16.0) * RING_SIDE_ * point.x;
    let depth = 0.25 * textureSampleLevel(u_ringShape, turned, ringUv(k, p), ringLayer_(k), 0.0).w;
    let shaded = ringShaded_(depth);
    if (shaded > 0.0) { sum += shaded * vec2f(ringOpened_(k, p, ringReach_(k, depth)), 1.0); }
  }
  sums[i] = sum;
  workgroupBarrier();
  if (i != 0u) { return; }
  var all = vec2f(0.0);
  for (var j = 0u; j < 64u; j++) { all += sums[j]; }
  if (!read) {
    ringsMeant.points[k] = vec4f(point.xy, 0.0, 0.0);
    return;
  }
  let now = select(1.0, all.x / max(all.y, 1e-6), all.y > 1.0);
  let layer = u32(point.y);
  let was = ringsMeant.by[layer];
  let mean = select(now, mix(was.x, now, 0.1), was.y == point.x);
  ringsMeant.by[layer] = vec4f(mean, point.x, 0.0, 0.0);
  ringsMeant.points[k] = vec4f(point.xy, mean, 0.0);
}
