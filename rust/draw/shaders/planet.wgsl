//! uses: bound, far_alone, farPages, gullies, made/globe, made/inputs, made/pieces, open_here, relief, world

// The land as the planet is seen from afar, or its sea: over the near land's colours, so much of it.
fn farColours(c: vec3f, n: vec3f, px: f32, home: f32, way: vec3f, open_: f32, much: f32) -> vec3f {
  let d = normalize(v_way);
  var w: vec4f;
  mapWide_ = px;
  let m = mapAt(d, &w);
  gullyUp_ = d;
  let h = reliefAt(v_q, vec2f(m.w * fr.u_land.y, ruggedAt(d, m)), px) + overAt(d, v_at.xz, m, px);
  landHigh_ = farHigh(v_at.y, h, world_.spacing_ / exp2(v_depth));
  return mix(c, litGround(d, v_q, h, n, px, home, m, w, -way, open_), much);
}
// Whether this pixel, and the three drawn with it (what changes across them is read from one to the next), are open sea alone or held whole by their pages: so a tile of
// a shore works out its land where its land is seen, no more (2.4 ms of 11 from 12 km up over a coast went on it, 2560 by 1440, 2026-12-27).
fn farAlone_() -> bool {
  let p = vec2i(gl_FragCoord.xy);
  let wide = bitcast<f32>(fetch_u_g(vec3i(p, 0), 0).w);
  let way = normalize(v_way);
  var alone = plainHere() && openSeaHere_(waterFrom(fetch_u_g(vec3i(p, 1), 0).y), wide, v_q, way, v_at.y);
  if (!alone && plainHere()) {
    var page: Page_;
    alone = bakedGround(way, &page) >= 0.9995;
  }
  var none = select(1.0, 0.0, alone);
  none += abs(dpdxFine(none));
  none += abs(dpdyFine(none));
  return none == 0.0;
}
