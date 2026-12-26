//! uses: weather_seen

// The weather's map asked at places: for its tests. A way and how much ground a pixel holds, km; its low, middle, high clouds and towers, then its fall.
@group(3) @binding(141) var<storage, read> weatherWays_: array<vec4f>;
@group(3) @binding(142) var<storage, read_write> weatherTold_: array<array<vec4f, 2>>;

@compute @workgroup_size(64)
fn asked(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&weatherWays_)) { return; }
  let p: vec4f = weatherWays_[id.x];
  let s: Weathered_ = weatherSeen(p.xyz, p.w);
  weatherTold_[id.x] = array<vec4f, 2>(vec4f(s.pictures[0].x, s.pictures[1].x, s.pictures[1].z, s.pictures[2].x), vec4f(s.pictures[2].zw, s.pictures[5].xy));
}
