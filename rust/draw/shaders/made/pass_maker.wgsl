// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, craters, forms, made/blocks, made/globe, made/pieces, made/sky, world

fn main_() {
  if (step_ == 2) {
    // (Its slopes, and its big forms' slopes: the land's light in bands by those, R2.)
    let t: vec2i = vec2i(gl_FragCoord.xy) - fr.u_making;
    // (And its craters', pass 1's: terrain.ts CRATERS_KEPT_GLSL.)
    var craters: vec2f = bitcast<vec2f>(fetch_u_fineHeights(t + 1, 0).zw);
    // (Or its water, pass 1's as it is: WATER_KEPT_GLSL.)
    // (Its rivers, at its mesh's own points alone, the second where secondAt has it.)
    var river: u32 = 0u;
    if (waterKept()) {
      let p: vec2i = t / 2;
      let e: vec2i = t & vec2i(1);
      if (all(e == vec2i(0))) {
        river = fetch_u_fineRivers(t + 1, 0).x;
      } else if (e.y == 0) {
        river = fetch_u_fineRivers(2 * p + 1, 0).y;
      } else if (e.x == 1 && p.y < 2 && (p.y == 0 || p.x == 0)) {
        river = fetch_u_fineRivers(vec2i(64, 2 * (p.x + 32 * p.y)) + 1, 0).y;
      }
    }
    var t2_: u32;
    var form_: u32 = 0u;
    if (waterKept()) {
      t2_ = fetch_u_fineHeights(t + 1, 0).z;
      form_ = fetch_u_fineHeights(t + 1, 0).w;
    } else {
      var t1_: u32;
      if (cratersKept()) {
        t1_ = cratersPacked(craters.x, craters.y);
      } else {
        t1_ = 0u;
      }
      t2_ = t1_;
    }
    o = vec4u(slopeAt(t, false), slopeAt(t, true) | form_, t2_, river);
    return;
  }
  // Pass 1: its point as finely as half its spacing has it (the next depth's), then, where that is under BIG_FORMS, as a mesh so far apart holds
  // it (its big forms, R2; the gate's own ground as fine as the first). Pass 0: its point, then its parent's: the same point, or the two it lies
  // between, along an edge or the main diagonal. (Every height at one call of landAt, in a loop the compiler can't unroll: its relief compiled
  // once, ZERO_ONCE. Five calls had been five copies of it, some 11 s of Windows' compiler; with the big forms' a sixth, 26 s, 2026-12-11.)
  let fine: bool = step_ == 1;
  let t: vec2i = vec2i(gl_FragCoord.xy) - fr.u_making - select(1, 1, fine);
  let ab: vec2f = select(vec2f(t), vec2f(t) * 0.5, fine);
  rivers_ = vec4u(0u);
  let odd: vec2i = t & vec2i(1);
  let e: vec2f = vec2f(odd);
  let spacing: f32 = select(fr.u_spacing.x, 0.5 * fr.u_spacing.x, fine);
  let count: i32 = select(select(1, select(3, 2, all(odd == vec2i(0))), fr.u_depth.x > 0), select(1, 2, spacing < 70.0), fine);
  var hs: array<f32, 3>;
  var map0: vec4f = vec4f(0.0);
  var shape0: vec3f = vec3f(0.0);
  var water0: vec4f = vec4f(0.0);
  var rivers0: vec3u = vec3u(0u);
  var cut0: u32 = 0u;
  var form0: u32 = 0u;
  for (var i: i32 = 0; i < 3 + fr.u_zero; i++) {
    if (i >= count) {
      break;
    }
    let at: vec2f = select(select(ab + e, ab - e, i == 1), ab, fine || i == 0 || all(odd == vec2i(0)));
    let px: f32 = select(select(fr.u_spacing.y, 70.0, fine), spacing, i == 0);
    let x: vec3f = stepOf(at);
    hs[i] = landAt(normalize(fr.u_middle + x), x, at, px, select(fr.u_depth.z, fr.u_depth.y, i == 0 || fine), select(px, spacing, i == 0 || fine));
    if (i == 0) {
      map0 = lastMap;
      shape0 = lastShape;
      water0 = vec4f(lastWater.xyz, select(-1.0 - mapGravel_, mapGravel_, seaHere_));
      rivers0 = lastRivers;
      form0 = formKept_();
      if (iceLip_ && lastWater.x < -60.02) {
        cut0 = cutPacked_(select(iceCutTo_, iceCutBy_, all(odd == vec2i(0))));
      }
    }
  }
  if (fine && waterKept()) {
    o = vec4u(bitcast<u32>(hs[0]), bitcast<u32>(select(hs[0], hs[1], count > 1)), waterOfPiece_(water0) | rivers0.z | cut0, form0);
    rivers_ = vec4u(rivers0.xy, 0u, 0u);
    return;
  }
  if (fine) {
    // (A dry world's craters there, none round the gate: how high its widest lie, cover.ts craterUnder_; on an airless one how fresh they are, relief.ts
    // craterFresh. terrain.ts CRATERS_KEPT_GLSL.)
    var craters: vec2f = vec2f(0.0);
    if (cratersKept()) {
      let x: vec3f = stepOf(ab);
      let d: vec3f = normalize(fr.u_middle + x);
      craters.x = cratersOf2(stepTo(x), d, map0.x, spacing, spacing, 3, false).x;
      if (world_.craterRule_.y < 1e-3) {
        craters.y = craterFresh(stepTo(x), d, map0.x, spacing);
      }
      craters *= smoothstep(20.0, 50.0, world_.R_ * angleOf(length(d.xz), d.y));
    }
    o = vec4u(bitcast<u32>(hs[0]), bitcast<u32>(select(hs[0], hs[1], count > 1)), bitcast<vec2u>(craters));
    return;
  }
  for (var i: i32 = 0; i < 3; i++) {
    hs[i] += level_();
  }
  let own: f32 = hs[0];
  var t4_: f32;
  if (count == 1) {
    t4_ = own;
  } else {
    var t3_: f32;
    if (count == 2) {
      t3_ = hs[1];
    } else {
      t3_ = chordHeight(stepOf(ab), stepOf(ab - e), hs[1], stepOf(ab + e), hs[2]);
    }
    t4_ = t3_;
  }
  let target_: f32 = t4_;
  // (Its climate, docs/LAND_UP_CLOSE_PLAN.md phase 1: its warmth brought to the sea's level, its rain; each pixel takes its own warmth by its height. And
  // where it lies.)
  o = vec4u(bitcast<u32>(own), bitcast<u32>(target_), keptOf(map0.y + fr.u_land.z * map0.x, map0.z, shape0));
}

var<private> o: vec4u;
