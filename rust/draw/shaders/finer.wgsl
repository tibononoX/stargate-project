//! uses: bound, craters, gullies, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pieces, relief, world

struct Finer {
  // What the finer relief adds to the land's slopes, along the chart's x and z.
  @location(0) slopes: vec2f,
  // How fresh its craters are there.
  @location(1) fresh: f32,
  // How much higher it stands there than its mesh, m (fromHigh.wgsl finerHere).
  @location(2) rise: f32,
}

// The relief too fine for a piece's own points, as a pixel `px` m wide sees it, less what they hold already (today's relief pass). Told: v_way, v_q, v_climate,
// v_shape, v_k, v_north, g_lie.
fn finer_(depth: f32, px: f32) -> Finer {
  ownClimate();
  var out: Finer = Finer(vec2f(0.0), 0.0, 0.0);
  let d_: vec3f = normalize(v_way);
  let over_: f32 = g_lie.z;
  if (world_.craterRule_.x > 0.0 && world_.craterRule_.y < 1e-3) {
    out.fresh = craterFresh(v_q, d_, over_, px) * smoothstep(20.0, 50.0, world_.R_ * angleOf(length(d_.xz), d_.y));
  }
  let spacing: f32 = world_.spacing_ / exp2(depth) * 0.5;
  let e: f32 = max(70.0, px);
  lieAt(d_, over_);
  // (Its height by its mesh's points, twice as far apart as its slopes'.)
  let fadeH: f32 = max(0.0, smoothstep(e, 2.0 * e, 2.0 * spacing) - 0.05) / 0.95;
  if (fadeH > 0.0) {
    byShore_ = hilled(over_);
    gullyUp_ = d_;
    out.rise = fadeH * reliefRise(v_q, g_lie.xy, px, 0.88 * spacing);
  }
  let fade: f32 = max(0.0, smoothstep(e, 2.0 * e, spacing) - 0.05) / 0.95;
  if (fade <= 0.0) { return out; }
  let up: vec2f = g_lie.xy;
  byShore_ = hilled(over_);
  formBy(v_climate.x - fr.u_land.z * over_, v_climate.y, k_.y);
  let ex: vec3f = carried(fr.u_origin[0], fr.u_origin[1], d_) * e;
  let ez: vec3f = carried(fr.u_origin[2], fr.u_origin[1], d_) * e;
  let g: f32 = 0.44 * spacing;
  var hs: array<vec2f, 3> = array<vec2f, 3>(vec2f(0.0), vec2f(0.0), vec2f(0.0));
  gullyUp_ = d_;
  reliefSlopes(v_q, up, px, 3.0 * px, g, g);
  var seen: vec2f = -vec2f(dot(slopeSeen_, ex), dot(slopeSeen_, ez)) / e;
  var held_: vec2f = -vec2f(dot(slopeHeld_, ex), dot(slopeHeld_, ez)) / e;
  cratersOf6(v_q, ex, ez, e, d_, over_, px, g, &hs);
  seen += vec2f(hs[0].x - hs[1].x, hs[0].x - hs[2].x) / e;
  held_ += vec2f(hs[0].y - hs[1].y, hs[0].y - hs[2].y) / e;
  out.slopes = (seen - held_) * fade * (1.0 - 0.850 * v_shape.x);
  return out;
}
