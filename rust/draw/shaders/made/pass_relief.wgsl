// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, craters, made/blocks, made/crowns, made/globe, made/ground, made/inputs, made/pieces, relief, world

var<private> v_at: vec3f;

// Its slopes' places (terrain.ts SLOPES): its slot, its parent's (-1: none), where it lies in its parent; its grid point and how far it has turned
// into its parent; its grid's way along (the gate's land's frame: its slopes' frame, terrain.ts slopeFrame).
const v_slots: vec4i = vec4i(0);

fn main_() {
  fromG();
  var n: vec3f = normalize(v_out);
  ownClimate();
  let px: f32 = max(g_L * 0.7, 0.0005);
  // (What the land is, rock or soil by how steep: by its mesh's slopes, as it was; the finer ones light it only.)
  let mesh: vec3f = n;
  // (Its slopes' normal, G's.)
  n = g_n;
  let mapRead: bool = false;
  var d_: vec3f = vec3f(0.0, 1.0, 0.0);
  let m_: vec4f = vec4f(0.0);
  let w_: vec4f = vec4f(0.0);
  {
    // (How finely its slopes are kept here, m: its mesh's spacing by its depth, less as far as it has turned into its parent, and half that, its
    // slopes at twice its resolution.)
    let spacing: f32 = world_.spacing_ / exp2(v_depth) * select(1.0, 0.5, v_slots.x >= 0);
    let e: f32 = max(70.0, px);
    // (Faded in as its mesh is coarser than e, from a twentieth: under it, too faint to be seen, its reads not made at all. From 10 km up the
    // nearest pieces' slopes are 77 m apart, faded in at a thirtieth: their six reads had been half the land's time there, 2026-12-11.)
    let fade: f32 = max(0.0, smoothstep(e, 2.0 * e, spacing) - 0.05) / 0.95;
    if (fade > 0.0 && fr.u_finer > 0.5) {
      d_ = normalize(v_way);
      // (As its corners read its map, its warmth its climate's at the sea's level, cooler as high as the map has it.)
      let up: vec2f = g_lie.xy;
      byShore_ = hilled(g_lie.z);
      let over_: f32 = g_lie.z;
      lieAt(d_, over_);
      formBy(v_climate.x - fr.u_land.z * over_, v_climate.y, k_.y);
      // (Along the chart's x and z there.)
      let ex: vec3f = carried(fr.u_origin[0], fr.u_origin[1], d_) * e;
      let ez: vec3f = carried(fr.u_origin[2], fr.u_origin[1], d_) * e;
      let g: f32 = 0.44 * spacing;
      // (As the pixel sees it and as its mesh has it, its lattices read once for both: relief.ts reliefSlopes.)
      var hs: array<vec2f, 3> = array<vec2f, 3>(vec2f(0.0), vec2f(0.0), vec2f(0.0));
      gullyUp_ = d_;
      reliefSlopes(v_q, up, px, 3.0 * px, g, g);
      var seen: vec2f = -vec2f(dot(slopeSeen_, ex), dot(slopeSeen_, ez)) / e;
      var held: vec2f = -vec2f(dot(slopeHeld_, ex), dot(slopeHeld_, ez)) / e;
      // (Its craters with it, as the pixel and its mesh see them.)
      cratersOf6(v_q, ex, ez, e, d_, over_, px, g, &hs);
      let h0: vec2f = hs[0];
      let hx: vec2f = hs[1];
      let hz: vec2f = hs[2];
      seen += vec2f(h0.x - hx.x, h0.x - hz.x) / e;
      held += vec2f(h0.y - hx.y, h0.y - hz.y) / e;
      // (Kept as smooth as its land on a valley's floor: relief.ts floored, docs/LAND_UP_CLOSE_PLAN.md phase 2.)
      n = normalize(n + vec3f(seen.x - held.x, 0.0, seen.y - held.y) * fade * (1.0 - 0.850 * v_shape.x));
    }
  }
  o = octOf(n);
}

var<private> o: u32;

fn fromG() {
  let p: vec2i = vec2i(gl_FragCoord.xy);
  let a: vec4u = fetch_u_g(vec3i(p, 0), 0);
  let b: vec4u = fetch_u_g(vec3i(p, 1), 0);
  let c: vec4u = fetch_u_g(vec3i(p, 2), 0);
  let d: vec4u = fetch_u_g(vec3i(p, 3), 0);
  v_q = bitcast<vec3f>(a.xyz);
  g_L = bitcast<f32>(a.w);
  let h: f32 = bitcast<f32>(b.x);
  if (waterKept()) {
    pieceWater_ = waterFrom(b.y);
  }
  v_climate = bitcast<vec2f>(b.zw);
  let kz_: vec2f = unpack2x16float(c.y);
  v_k = vec3f(unpack2x16float(c.x), kz_.x);
  g_lie = vec3f(unpack2x16float(c.z), kz_.y);
  finerLie_ = g_lie;
  finerOn_ = true;
  v_out = octTo(c.w);
  g_n = octTo(d.x);
  let zs: vec2f = unpack2x16float(d.z);
  let ns: vec2f = unpack2x16float(d.y);
  v_north = vec3f(northFrom_(ns.x), zs.x);
  finerKept_ = ns.y;
  let ld: vec2f = unpack2x16float(d.w);
  v_depth = ld.y;
  v_shape = vec3f(max(ld.x, 0.0), max(-ld.x, 0.0), zs.y);
  v_way = fr.u_up + v_q / world_.R_;
  let o_: vec3f = transpose(fr.u_origin) * v_way;
  let r_: f32 = length(o_.xz);
  var t1_: vec2f;
  if (r_ < 1e-9) {
    t1_ = vec2f(0.0);
  } else {
    t1_ = o_.xz / r_ * angleOf(r_, o_.y) * world_.R_;
  }
  let chart_: vec2f = t1_;
  let p_: vec2f = mix(fr.u_eyeAt.xz + (v_q * fr.u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  v_at = vec3f(p_.x, h, p_.y);
  // (From the eye to the ground itself: its sea's surface, not how far under it a coarse piece's points lie (terrainGlsl.ts DIPS); and on the sphere, not on
  // its triangle, which sags under it between its points, by some hundreds of metres from space: their grid showed in the air before the sea.)
  let bent: f32 = (2.0 * dot(fr.u_up, v_q) + dot(v_q, v_q) / world_.R_) / world_.R_;
  let long_: f32 = sqrt(1.0 + bent);
  let dips_: f32 = 0.01 * max(0.0, 2.0 * world_.spacing_ / exp2(v_depth) - 20.0);
  v_rel = (v_q - fr.u_lift + (select(max(h, fr.u_land.x), h, h < fr.u_land.x - dips_ - 0.01) - world_.R_ * bent / (long_ * (1.0 + long_))) * v_way) * fr.u_eyeFrame;
  v_color = vec3f(0.0);
}
