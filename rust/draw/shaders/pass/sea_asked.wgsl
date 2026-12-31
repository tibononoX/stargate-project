//! uses: seaWaves

// The sea's waves asked at places: for its tests (draw/src/waves.rs `asked`). Each: how far off the eye, m; how wide a pixel is there; 1 on a lake.
@group(3) @binding(164) var<storage, read> seaPlaces_: array<vec4f>;
@group(3) @binding(165) var<storage, read_write> seaSaid_: array<vec4f>;

@compute @workgroup_size(64)
fn asked(@builtin(global_invocation_id) id: vec3u) {
  if (id.x >= arrayLength(&seaPlaces_)) { return; }
  let p: vec4f = seaPlaces_[id.x];
  let s: SeaWaves_ = wavesAt(p.xy, vec3f(0.0, 1.0, 0.0), p.z, 1.0, p.w, 1.0);
  seaSaid_[2u * id.x] = vec4f(s.lean, s.left, s.high);
  seaSaid_[2u * id.x + 1u] = vec4f(s.white, waveMoved_(p.xy, 0.01, p.w, 1e6));
}
