//! uses: holo, holo_land

// A corner of its ground: 64 by 64 pieces as far as it is drawn, each corner as high as the land is there.
@vertex
fn corners(@builtin(vertex_index) v: u32) -> HoloFlat {
  let piece = v / 6u;
  let k = v % 6u;
  let c = vec2f(f32(piece % 64u), f32(piece / 64u)) + vec2f(select(0.0, 1.0, k == 1u || k == 2u || k == 4u), select(0.0, 1.0, k == 2u || k == 4u || k == 5u));
  let q = (c / 32.0 - 1.0) * holo.reach.xy;
  let place = vec3f(q.x, holoLift_(holoLand_(q).rise), q.y);
  return HoloFlat(holo.see * vec4f(place, 1.0), place, vec4f(0.0));
}
