//! uses: bound, gullies, made/globe, made/inputs, openSea, relief

// The land as the planet is seen from afar, or its sea: over the near land's colours, so much of it.
fn farColours(c: vec3f, n: vec3f, px: f32, home: f32, way: vec3f, open_: f32, much: f32) -> vec3f {
  let d = normalize(v_way);
  var w: vec4f;
  mapWide_ = px;
  let m = mapAt(d, &w);
  gullyUp_ = d;
  var h = reliefAt(v_q, vec2f(m.w * fr.u_land.y, ruggedAt(d, m)), px) + overAt(d, v_at.xz, m, px);
  h = craterFloor_(h, v_at.y, pieceWater_.x, world_.spacing_ / exp2(v_depth), m);
  h = floorHere_(h, v_at.y, pieceWater_.x, length(v_rel));
  landHigh_ = farHigh(v_at.y, h, world_.spacing_ / exp2(v_depth));
  return mix(c, litGround(d, v_q, h, n, px, home, m, w, -way, open_), much);
}
