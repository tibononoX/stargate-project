//! uses: holo

// A corner of a ship itself, each of its parts where it is now (`m0` to `m3`: from the part's own frame to the block's; `how`: 1 seen from its side; which ship it is).
@vertex
fn corners(@location(0) at: vec3f, @location(1) out: vec3f, @location(5) m0: vec4f, @location(6) m1: vec4f, @location(7) m2: vec4f, @location(8) m3: vec4f, @location(9) how: vec4f) -> HoloHull {
  let m = mat4x4f(m0, m1, m2, m3);
  let place = m * vec4f(at, 1.0);
  var seen = holo.see * place;
  if (how.x > 0.5) {
    seen = holo.aside * place;
  }
  return HoloHull(seen, place.xyz, (m * vec4f(out, 0.0)).xyz, how.y);
}
