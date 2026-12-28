// The air's steps along a ray, as the eye leaves the air (plan, part 11, B6: one air from outside to inside). Today's game leans them towards the eye
// inside the air (1.7) and towards the far end outside it (-1.7), and changes from the one to the other in a frame as the eye crosses the air's top: the
// whole picture changes tone there (the flight that tells pops: all of it, by 12 of 255, at 107 km over world 3000). Here the lean goes from the one to
// the other through even steps as the eye rises from a quarter of the air's height to its top: under that it is today's, outside the air too.
// Run by modules.mjs on what it writes; by itself on what is written: node tools/today/lean.mjs
import { readFileSync, readdirSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';

const leanOf = (high) => {
  const s = `(1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, ${high}))`;
  return `(select(-1.0, 1.0, ${s} >= 0.0) * mix(1.0, 1.7, abs(${s})))`;
};
// And, from high up (part 11, A2 and A3; world/rules/fromHigh.wgsl, behind a switch): the planet's ground from afar keeps the bare rock of the steep
// sides a wide pixel no longer shows, and the shade its slopes throw on one another under a low star.
// The covers there are, a bit each, and how much there is of one: for what is summed over those a place has, one or two at nearly every one.
const ALL = [...Array(32).keys()];
const THERE = `// How much there is of a cover.
fn coverShare(cover: i32) -> f32 {
  switch (cover) {
${ALL.map((k) => `    case ${k}: { return cw${k}_; }`).join('\n')}
    default: { return 0.0; }
  }
}
// The covers there are, a bit each.
fn coversThere() -> u32 {
  return ${ALL.map((k) => `select(0u, ${2 ** k}u, cw${k}_ > 0.0)`).join(' | ')};
}
// Their tones by their shares, north or south, one cover after another of those there are.
var<private> tonesNow_: array<vec3f, 3>;
fn tonesHere(north: f32) {
  tonesNow_ = array<vec3f, 3>();
  var left: u32 = coversThere();
  while (left != 0u) {
    let cover: i32 = i32(firstTrailingBit(left));
    left &= left - 1u;
    let w: f32 = coverShare(cover);
    tonesNow_[0] += w * toneOf(north, cover, 0);
    tonesNow_[1] += w * toneOf(north, cover, 1);
    tonesNow_[2] += w * toneOf(north, cover, 2);
  }
}

`;
const HIGH = [
  ['made/relief, made/turf, made/wetGround, relief, world', 'made/relief, made/turf, made/wetGround, relief, world, fromHigh'],
  ['  let steep: f32 = smoothstep(-0.02, 0.02, steepOver(n.y, landHigh_));', '  let steep: f32 = max(smoothstep(-0.02, 0.02, steepOver(n.y, landHigh_)), hiddenSteep(m.w * fr.u_land.y, landHigh_, px));'],
  ['  var lit: f32 = max(0.0, 0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.18) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.5)) * 0.75;',
   '  var lit: f32 = max(0.0, 0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.18) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.5)) * 0.75 * hiddenShade(m.w * fr.u_land.y, from_.y, px);'],
  // (And its haze and dust by place, B2: the far air's steps read the climate where they are.)
  ['    let n: vec4f = densities(high);\n    let sg: vec3f = fr.u_gasScatters * n.x;', '    let n: vec4f = placedDensities(at, high);\n    let sg: vec3f = fr.u_gasScatters * n.x;'],
  // (Its covers' borders as wide as its heights within a pixel, A4; its snow's, ice's and bare rock's edges ragged at every distance; its ice in
  // tongues down its valleys and in floes on its sea.)
  ['  let field: f32 = mix(choiceAt(q, px), 0.0, lost_);', '  let field: f32 = mix(choiceAt(q, px), 0.0, lost_) + farField(d, px);'],
  ['field, mix(0.002 + 0.6 * px / 1500.0, 0.4, lost_), above_);', 'field, farBorders(mix(0.002 + 0.6 * px / 1500.0, 0.4, lost_), px, m.w * fr.u_land.y), above_);'],
  ['lost(px, 230.0)) - 0.5);\n  // (Its lines', 'lost(px, 230.0)) - 0.5) + farRough(d, px);\n  // (Its lines'],
  ['90.0 * lost(px, 900.0)));', '90.0 * lost(px, 900.0))) + farRoughLost(px);'],
  ['  c = mix(c, fr.u_snow, ice);\n', '  ice = iceTongues(ice, summer, w.y, m.w * fr.u_land.y, sea);\n  c = mix(c, fr.u_snow, ice);\n'],
  // (And the near land's the same, 9b b: its covers' borders and its lines, what grows and lies by them; the near ground's pixels told
  // their way from the planet's middle first.)
  ['coversHere(q_, v_at.y, mesh, px);', 'coversHere(q_, v_at.y, mesh, px, normalize(v_way));'],
  ['fn coversHere(q: vec3f, high: f32, n: vec3f, px: f32) {\n', 'fn coversHere(q: vec3f, high: f32, n: vec3f, px: f32, way: vec3f) {\n  nearWay_ = way;\n'],
  ['  let field: f32 = choiceAt(q, px);\n', '  let field: f32 = choiceAt(q, px) + farField(nearWay_, 0.0);\n'],
  ['  let s: f32 = 0.6 * (fwidth(field) + fwidth(summer) / 1.5) + 0.002;\n', '  let ends_: f32 = field + coverEnds(v_at.xz, px);\n  let s: f32 = 0.6 * (fwidth(ends_) + fwidth(summer) / 1.5) + 0.002 + endsWide(px);\n'],
  ['own_.z, 0.0, field, s, above_);', 'own_.z, 0.0, ends_, s, above_);'],
  ['\n  let rough: f32 = 260.0 * (lookAt_(15, LOOK15_, q, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q, 46) - 0.5);',
   '\n  let rough: f32 = 260.0 * (lookAt_(15, LOOK15_, q, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q, 46) - 0.5) + farRough(nearWay_, 0.0);'],
  ['  let field: f32 = choiceAt(q, 0.0);\n  wetLow_ = select(-water0.x', '  let field: f32 = choiceAt(q, 0.0) + farField(d, 0.0);\n  wetLow_ = select(-water0.x'],
  ['\n    let rough: f32 = 260.0 * (lookAt_(15, LOOK15_, q, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q, 46) - 0.5);',
   '\n    let rough: f32 = 260.0 * (lookAt_(15, LOOK15_, q, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q, 46) - 0.5) + farRough(d, 0.0);'],
  // (The season's snow and what lies by it take that raggedness as the far land's snow does, colder where it is high: the covers' field is warmer
  // there, so it goes the other way round in them, 2026-12-22. The grass's tufts end where the ground's lines do too: that is in ours since the grass
  // moved out of what is made, draw/shaders/grass/tuft.wgsl.)
  ['  seasonC_ = warm + half_ * mix(-fr.u_season, fr.u_season, north) + 1.5 * field;\n  fieldC_ = field;',
   '  let snowField_: f32 = field - 2.0 * farField(nearWay_, 0.0);\n  seasonC_ = warm + half_ * mix(-fr.u_season, fr.u_season, north) + 1.5 * snowField_;\n  fieldC_ = snowField_;'],
  ['(warm + 1.5 * field - -64.0)', '(warm + 1.5 * (field - 2.0 * farField(d, 0.0)) - -64.0)'],
  // (And its ice near the same: the same floes at the same places.)
  ['  let ice: f32 = max(smoothstep(2.0, -1.0, own_.x - fr.u_land.z * high - sooner), smoothstep(-1.0, 1.0, (-1.0 - (seasonC_ - 1.5 * fieldC_) + sooner) / 0.3));\n', '  let ice: f32 = iceNear(max(smoothstep(2.0, -1.0, own_.x - fr.u_land.z * high - sooner), smoothstep(-1.0, 1.0, (-1.0 - (seasonC_ - 1.5 * fieldC_) + sooner) / 0.3)), own_.x - fr.u_land.z * high, seasonC_ - 1.5 * fieldC_, deep, high + w.x - fr.u_land.x, q, px);\n'],
  ['  var floes: f32 = smoothstep(2.0, -1.0, summer - sooner);', '  var floes: f32 = floesBy(smoothstep(2.0, -1.0, summer - sooner), (0.5 - (summer - sooner)) / 1.5, d, q, px);'],
  ['  floes = max(floes, 0.97 * smoothstep(-1.0, 1.0, (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge));',
   '  floes = max(floes, 0.97 * floesBy(smoothstep(-1.0, 1.0, (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge), (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge, d, q, px));'],
  // (Its water, A5: the lakes its map's levels leave out, their share of a pixel; its sea's depths within a pixel; the star's glint by the wind.)
  ['  *w = look_u_water(q, 0.0);\n  let off', '  *w = look_u_water(q, 0.0);\n  pondsOnMap(w);\n  let off'],
  ['    *w = mix((*w), look_u_tiles(st3 + vec3f(0.0, 0.0, 128.0), 0.0), k);\n  }', '    *w = mix((*w), look_u_tiles(st3 + vec3f(0.0, 0.0, 128.0), 0.0), k);\n    pondShare_ = mix(pondShare_, pondBase_ * pondsLeft(size), k);\n  }'],
  // (Its ground baked from afar, h: today's surface.ts's coasts, lakes and lines, mixed by the land's rise within a texel and a texel wide.)
  ['(high - surface) / (0.2 + px * mix(0.005, 0.05, min(1.0, 2.0 * m.w)))', '(high - surface) / shoreWide(0.2 + px * mix(0.005, 0.05, min(1.0, 2.0 * m.w)), px, m.w * fr.u_land.y, hilled(m.x))'],
  ['(m.x - w.x) / (1.0 + 0.01 * px)', '(m.x - w.x) / lakeWide(1.0 + 0.01 * px, px, m.w * fr.u_land.y)'],
  ['0.03 + 0.12 * m.w)', 'linesRise(0.03 + 0.12 * m.w, px, m.w * fr.u_land.y))'],
  ['0.006 * rough) / (0.1 + 0.004 * soft)', '0.006 * rough) / linesWide(0.1 + 0.004 * soft)'],
  ['0.005 * rough) / (0.1 + 0.004 * soft)', '0.005 * rough) / linesWide(0.1 + 0.004 * soft)'],
  ['let edge: f32 = 0.3 + 0.004 * soft;', 'let edge: f32 = linesWide(0.3 + 0.004 * soft);'],
  // (Its map's finer levels read smoothly from afar, k.)
  ['    m = mix(m, look_u_tiles(st3, 0.0), k);', '    m = mix(m, tileRead(st3), k);'],
  ['    *w = mix((*w), look_u_tiles(st3 + vec3f(0.0, 0.0, 128.0), 0.0), k);', '    *w = mix((*w), tileRead(st3 + vec3f(0.0, 0.0, 128.0)), k);'],
  ['  var water: vec3f = seaAt(under);', '  var water: vec3f = seaBy(under, px, m.w * fr.u_land.y, lakes, d);'],
  ['  return vec4f(mix(c, still, sea), (sea + river) * (1.0 - floes));',
   '  let ponds_: f32 = pondsFar(sea + river);\n  canopyFar_ *= 1.0 - ponds_;\n  return vec4f(mix(mix(c, mix(seaAt(-4.0), fr.u_snow, floes), ponds_), still, sea), (sea + river + ponds_) * (1.0 - floes));'],
  ['sun.y * (6.1 * pow(max(shine, 1e-4), 90.0) + 56.8 * pow(max(shine, 1e-4), 900.0));', 'sun.y * glintBy(6.1 * pow(max(shine, 1e-4), 90.0) + 56.8 * pow(max(shine, 1e-4), 900.0), shine, d, px, look.y, sun.y);'],
  // (Its far air's picture in finer steps where the air is thickest, B5; pass_air alone has its call so indented.)
  ['\n  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, 8, ',
   '\n  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, tableSteps(), select(tableLean(high - y), '],
  [', &through, &light);\n  o = vec4f(select(light', ', fr.u_globe.w < 1.5), &through, &light);\n  o = vec4f(select(light'],
  // (Its land's own shadow, plan 13's step 4: its picture reaches as far as one sees, its points as much wider.)
  ['  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;',
   '  // (Read some three quarters of a point of its picture off the ground, 30 m where it reaches 40 km: its points are as wide as its height asks.)\n  let off: f32 = 0.00075 / length(vec3f(fr.u_landSee[0].x, fr.u_landSee[1].x, fr.u_landSee[2].x));\n  let q: vec3f = (fr.u_landSee * vec4f(rel + n * off, 1.0)).xyz * 0.5 + 0.5;'],
  // (Haze by place, B2, along the ways of that picture; the sky's light, its picture and the eye's metering take the share everywhere alone.)
  ['\n  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, tableSteps(),',
   '\n  airPlaced_ = true;\n  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, tableSteps(),'],
  // (One air from outside to inside, B6: the near air, while one flies, the far air's sum.)
  ['//! uses: made/air, made/blocks, made/light, made/sky, world\n', '//! uses: fromHigh, made/air, made/airFar, made/blocks, made/light, made/sky, world\n'],
  ['  let clear: vec3f = (fr.u_hazeGas * thick.x + fr.u_hazeDust * thick.y + fr.u_hazeHaze * thick.z) * off + max(0.0, off - 220.0) * low / 4200.0;\n  let weather: vec2f = mistAlong(off, h1 - h0);\n  let all_: vec3f = clear + weather.x + weather.y;\n  *through = exp(-all_);',
   '  let lowMist_: f32 = max(0.0, off - 220.0) * low / 4200.0;\n  let clear: vec3f = (fr.u_hazeGas * thick.x + fr.u_hazeDust * thick.y + fr.u_hazeHaze * thick.z) * off + lowMist_;\n  let weather: vec2f = mistAlong(off, h1 - h0);\n  let all_: vec3f = clear + weather.x + weather.y;\n  *through = exp(-all_);'],
  ['  return vec4f(own * (1.0 - (*through)) + glareAt(',
   '  var own_: vec3f = own * (1.0 - (*through));\n  airWhole(at, way, off, weather, lowMist_, behind, through, &own_);\n  return vec4f(own_ + glareAt('],
  // (And from outside the air, each pixel of the land its own way through it: the picture is too coarse once the planet is small.)
  ['      airTo(way, off, v_at.y, &through, &inAir);', '      airToSeen(way, off, v_at.y, &through, &inAir);'],
  // (Haze by place, B2, near too: on foot, the low haze and the dust where the eye is.)
  ['fr.u_hazeHaze * thick.z) * off + lowMist_;', 'fr.u_hazeHaze * thick.z + nearPlaced(h0, h1, thick.y)) * off + lowMist_;'],
  // (No haze over the land for now, the owner, 2026-12-22: nor its low mist, fromHigh.wgsl `hazeOnLand`.)
  ['  let lowMist_: f32 = max(0.0, off - 220.0) * low / 4200.0;\n', '  let lowMist_: f32 = max(0.0, off - 220.0) * low / 4200.0 * hazeOnLand();\n'],
  // (Real glaciers, 9b o, world/rules/glaciers.wgsl: the land's valleys worn into troughs under its glaciers and their ice over them, near and far
  // the same land, the ground one walks on; the far land's tongues by the same rule. Without world_.glaciers_, today's land and A4's tongues.)
  ['//! uses: bound, kit, made/blocks, made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends, made/rivers, made/sky, relief, sums, world\n',
   '//! uses: bound, glaciers, kit, made/blocks, made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends, made/rivers, made/sky, relief, sums, world\n'],
  ['  lastShape = shapeFrom(sum / 6.0, low);\n', '  lastShape = shapeFrom(sum / 6.0, low);\n  glacierDeep_ = sum / 6.0;\n'],
  ['  h += cratersOf(own, d, lastMap.x, g) * smoothstep(20.0, 50.0, gate);\n',
   '  h += cratersOf(own, d, lastMap.x, g) * smoothstep(20.0, 50.0, gate);\n  h = glacierTrough(water, h, lastMap, year.x, px, gate, fr.u_high);\n'],
  ['  seaHere_ = water.a.x > -0.5;\n  h = wet.x;\n', '  seaHere_ = water.a.x > -0.5;\n  h = glacierOn(wet.x);\n'],
  ['  ice = mix(ice, smoothstep(-1.0, 1.0, (world_.kit_.z - summer) / 1.5), isDry());\n',
   '  ice = mix(ice, smoothstep(-1.0, 1.0, (world_.kit_.z - summer) / 1.5), isDry());\n  ice = glacierTongues(ice, summer, w.y, m.w * fr.u_land.y, sea, rain, px);\n'],
  // (Banks, reefs and tidal flats, 9b p, world/rules/shallows.wgsl: new sea floor in warm shallow seas, near and far the same; the far reefs, narrower
  // than a pixel, by their share of it. Without world_.shallows_, today's sea floor.)
  ['//! uses: bound, glaciers, kit, made/blocks, made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends, made/rivers, made/sky, relief, sums, world\n',
   '//! uses: bound, glaciers, kit, made/blocks, made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends, made/rivers, made/sky, relief, shallows, sums, world\n'],
  ['  glacierDeep_ = sum / 6.0;\n', '  glacierDeep_ = sum / 6.0;\n  shallowsLow_ = low;\n'],
  ['  h = glacierTrough(water, h, lastMap, year.x, px, gate, fr.u_high);\n',
   '  h = glacierTrough(water, h, lastMap, year.x, px, gate, fr.u_high);\n  h = shallowsOver(water, h, lastMap, year.x, d, gate, fr.u_high);\n'],
  ['  let under: f32 = mix(high - surface, m.x - w.x, lakes);\n',
   '  let under: f32 = shallowsUnder(mix(high - surface, m.x - w.x, lakes), m, k, w, d, lakes);\n'],
  ['  var water: vec3f = seaBy(under, px, m.w * fr.u_land.y, lakes, d);\n',
   '  var water: vec3f = seaBy(under, px, m.w * fr.u_land.y, lakes, d);\n  water = shallowsFar(water, m, k, w, d, px, lakes);\n'],
  // (9b, k's rest: the far land's borders graded over a pixel or two, as the near land's: what its covers' field, its height and its roughness change
  // across a pixel, told where the near land works them out at every pixel, before the far land's branch (fromHigh.wgsl farCoverWide, farRoughWide, farSteepWide).)
  ['  let s: f32 = 0.6 * (fwidth(field) + fwidth(summer) / 1.5) + 0.002;\n', '  let s: f32 = 0.6 * (fwidth(field) + fwidth(summer) / 1.5) + 0.002;\n  farCoverWide(field);\n'],
  ['  lines_ = linesAt(q, v_at.y, n);\n}', '  lines_ = linesAt(q, v_at.y, n);\n  farRoughWide(q);\n}'],
  ['+ farRough(d, px);\n  // (Its lines', '+ farRough(d, px);\n  farLinesBy(px);\n  // (Its lines'],
  ['  n = g_n;\n  let mapRead: bool = false;\n  var d_: vec3f = vec3f(0.0, 1.0, 0.0);\n  var m_', '  n = g_n;\n  farSteepWide(n);\n  let mapRead: bool = false;\n  var d_: vec3f = vec3f(0.0, 1.0, 0.0);\n  var m_'],
  ['max(smoothstep(-0.02, 0.02, steepOver(n.y, landHigh_)), hiddenSteep(', 'max(farSteep(steepOver(n.y, landHigh_)), hiddenSteep('],
  ['farBorders(mix(0.002 + 0.6 * px / 1500.0, 0.4, lost_), px, m.w * fr.u_land.y)', 'farBordersBy(farBorders(mix(0.002 + 0.6 * px / 1500.0, 0.4, lost_), px, m.w * fr.u_land.y), px, warm, k.y)'],
  // (9b, l: the land's colour before the air, as it is lit, for the measure of its detail by size: desk --before-air, --scales; the frame's u_albedo -1.)
  ['  let lin_: vec3f = c;\n', '  let lin_: vec3f = c;\n  if (fr.u_albedo < -0.5) {\n    o = vec4f(asSeen(c), 1.0);\n    return;\n  }\n'],
  // (9b, l: the ground's middle sizes, a mosaic of 1 to 16 km over its open ground, its rock and its snow, near and far: fromHigh.wgsl farMosaic.)
  ['    c *= 1.0 + 0.50 * craterFresh_;\n  }\n', '    c *= 1.0 + 0.50 * craterFresh_;\n    c = farMosaic(c, nearWay_, px, max(wood, woods_g));\n  }\n'],
  ['  let ponds_: f32 = pondsFar(sea + river);\n', '  c = farMosaic(c, d, px, woods);\n  let ponds_: f32 = pondsFar(sea + river);\n'],
  // (9b, t: the sea's colour by its depth and what lies under it, its floor seen through clear water to some 10 to 20 m, near and far the same:
  // world/rules/seaDepth.wgsl. Without the switch, today's seaBy and shallowsFar.)
  ['made/wetGround, relief, world, fromHigh\n', 'made/wetGround, relief, world, fromHigh, seaDepth\n'],
  ['  var water: vec3f = seaBy(under, px, m.w * fr.u_land.y, lakes, d);\n  water = shallowsFar(water, m, k, w, d, px, lakes);\n',
   '  var water: vec3f = seaSeen(mix(high - surface, m.x - w.x, lakes), under, px, m, k, w, d, lakes);\n'],
  // (9b, s: the land lit by its own form at every size a pixel shows: once a pixel is wide, the bands by the level ground's facing, all of its form lit
  // as the finer is, 1.1 a unit of facing, near and far alike: fromHigh.wgsl bandsOver.)
  ['  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, 0.050) + 0.3 * tone(big_ - 0.5, 0.050) + 1.10 * (facing - big_))',
   '  let bands_: f32 = bandsOver(big_, from_.y, px);\n  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, bands_) + 0.3 * tone(bands_ - 0.18, 0.050) + 0.3 * tone(bands_ - 0.5, 0.050) + 1.10 * (facing - bands_))'],
  ['  var lit: f32 = max(0.0, 0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.18) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.5)) * 0.75 * hiddenShade(',
   '  let bands_: f32 = bandsOver(facing, from_.y, px);\n  var lit: f32 = max(0.0, 0.5 * smoothstep(-0.1, 0.9, bands_) + 0.3 * smoothstep(-0.05, 0.05, bands_ - 0.18) + 0.3 * smoothstep(-0.05, 0.05, bands_ - 0.5) + 1.10 * (facing - bands_)) * 0.75 * hiddenShade('],
  // (9b, s: the near land's covers and lines by the land as the pixel sees it, where its mesh is coarser: fromHigh.wgsl finerHere. Its land told where G is read.)
  ['  g_lie = vec3f(unpack2x16float(c.z), kz_.y);\n', '  g_lie = vec3f(unpack2x16float(c.z), kz_.y);\n  finerLie_ = g_lie;\n  finerOn_ = true;\n'],
  ['coversHere(q_, v_at.y, mesh, px, normalize(v_way));', 'finerHere(v_q, px, mesh, n);\n  coversHere(q_, v_at.y + finerRise_, finerN_, px, normalize(v_way));'],
  ['  lines_ = linesAt(q, v_at.y, n);\n', '  lines_ = linesAt(q, v_at.y + finerRise_, select(n, finerN_, finerOn_));\n'],
  // (9b, u: the ground's tone tied to the land, read at the planet's point where its covers are worked out, near and far: fromHigh.wgsl landToneAt.)
  ['  nearWay_ = way;\n', '  nearWay_ = way;\n  toneQ_ = q;\n'],
  ['  let lost_: f32 = smoothstep(600.0, 2000.0, px);\n', '  let lost_: f32 = smoothstep(600.0, 2000.0, px);\n  toneQ_ = q;\n'],
  // (9b, y: the far air's picture summed down to each of its heights. Its distances begin at the eye's height over its highest layer, so that a low
  // layer's nearest are nearer than straight down to it: their sums ended so far over it, without its lowest and haziest kilometres, and the land
  // under the eye was read from them: the sea there a dark disc as wide as the eye was high, which went over the coasts as one came down.)
  ['\n  airPlaced_ = true;\n  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, tableSteps(),',
   '\n  airPlaced_ = true;\n  let reach_: f32 = select(off, max(off, y - high), fr.u_globe.w >= 1.5) / world_.R_;\n  airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, reach_), reach_, tableSteps(),'],
  // (9b, y: the far land's coast drawn live as wide as its land rises across half a pixel, by its slope: fromHigh.wgsl shoreWide.)
  ['m.w * fr.u_land.y, hilled(m.x))), 1.0 - smoothstep(', 'm.w * fr.u_land.y, hilled(m.x), n.y)), 1.0 - smoothstep('],
  // (9b, q: a lake district's smallest lakes drawn near, the land's own (world/rules/meres.wgsl): their district's share and kind read with the map's
  // water, each found by its lattice in landAt, its hills calmed round it, its ground and its water laid in; where a piece is too coarse to hold them,
  // their share of the near land's paint, as the far land's (world/rules/meresPaint.wgsl). Without world_.meres_, today's land and paint.)
  ['//! uses: bound, glaciers, kit, made/blocks, made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends, made/rivers, made/sky, relief, shallows, sums, world\n',
   '//! uses: bound, glaciers, kit, made/blocks, made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends, made/rivers, made/sky, meres, relief, shallows, sums, world\n'],
  ['//! uses: bound, kit, lattice, made/blocks, made/crowns, made/globe, made/groundPaint, made/pieces, made/rivers, made/turf, sums, world\n',
   '//! uses: bound, kit, lattice, made/blocks, made/crowns, made/globe, made/groundPaint, made/pieces, made/rivers, made/turf, meres, sums, world\n'],
  ['  var w: Water_ = noWater();\n  met_ = false;\n', '  var w: Water_ = noWater();\n  met_ = false;\n  meresCleared(rivers);\n'],
  ['      calm += by * (v.z - 64.0 * floor(v.z / 64.0)) / 63.0;\n    }\n', '      calm += by * (v.z - 64.0 * floor(v.z / 64.0)) / 63.0;\n    }\n    meresRead(rivers, b, o, by, v.z);\n'],
  ['  shallowsLow_ = low;\n', '  shallowsLow_ = low;\n  mereAt(d, own, water, px, level, gate);\n'],
  ['  let hills: vec2f = hilly(floored(relief, lastShape.x), mean_, lowOf(mean_, up.y), banks);\n', '  let hills: vec2f = mereHills(hilly(floored(relief, lastShape.x), mean_, lowOf(mean_, up.y), banks));\n'],
  ['  var h: f32 = banks.x + shored(over, midHere(own, g) * banks.y, hills.x, hills.y);\n',
   '  var h: f32 = banks.x + shored(over, midHere(own, g) * banks.y, hills.x, hills.y);\n  h = mereGround(h);\n  let mereBy_: f32 = mereShore(h);\n'],
  ['  h += bumped(over) * banks.w * even_', '  h += bumped(over) * mereBy_ * banks.w * even_'],
  ['* clamp(over / 2.0, 0.0, 1.0) * banks.w * smoothstep(20.0, 50.0, gate);\n', '* clamp(over / 2.0, 0.0, 1.0) * mereBy_ * banks.w * smoothstep(20.0, 50.0, gate);\n'],
  ['  let wet: vec4f = waterOn(water, h, lies, px, fr.u_high);\n', '  let wet: vec4f = mereWet(waterOn(mereWater(water), h, lies, px, fr.u_high));\n'],
  ['//! uses: made/blocks, made/cover, made/crowns, made/ground, made/inputs, made/look, made/pieces, made/wetGround\n',
   '//! uses: made/blocks, made/cover, made/crowns, made/ground, made/inputs, made/look, made/pieces, made/wetGround, meresPaint\n'],
  ['    lit = mix(lit, dryLit_, max(waterK_, filmK_));\n  }\n', '    lit = mix(lit, dryLit_, max(waterK_, filmK_));\n  }\n  if (waterKept()) {\n    c = meresOver(c, v_at.y, world_.spacing_ / exp2(v_depth));\n    lit = mix(lit, dryLit_, meresK_);\n  }\n'],
  // (9b, y: the land baked for afar, read by the far land at its pixel's size where its pages hold it: farPages.wgsl farGround.)
  ['  grazes_ = clamp(dot(n, look), 0.0, 1.0);\n  let g: vec4f = groundAt(d, q, high, n, px, home, m, w);\n',
   '  grazes_ = clamp(dot(n, look), 0.0, 1.0);\n  let g: vec4f = farGround(d, q, high, n, px, home, m, w);\n'],
  // (rust-plan/13, step 2: its pages keep what lies there and what stands there apart, each lit as itself; its woods in their own trees' colours there
  // too, worked out by the bake alone: farPages.wgsl pageLit, farCrowns.)
  ['  var c: vec3f = among(open, select(leaf, crown_, crownedBy_ > 0.0), woods);\n',
   '  farCrowns(warm, field, north);\n  var c: vec3f = among(open, select(leaf, crown_, crownedBy_ > 0.0), woods);\n'],
  ['    light = mix(light, crownLit_, canopyFar_);\n  }\n  var c: vec3f = reflects(g.xyz) * light;\n',
   '    light = mix(light, crownLit_, canopyFar_);\n  }\n  var c: vec3f = pageLit(reflects(g.xyz) * light, ambient, direct, lit, n, look, from_, open_);\n'],
  // (And the far land's rules no more drawn live on land: the near land's there, or its pages: farPages.wgsl farShare.)
  ['  let planet: f32 = max(max(1.0 - home, (1.0 - step(fr.u_land.x + 0.5, v_at.y)) * (1.0 - sealess_)), smoothstep(300.0, 3000.0, px));\n',
   '  let planet: f32 = farShare(home, (1.0 - step(fr.u_land.x + 0.5, v_at.y)) * (1.0 - sealess_), px, normalize(v_way));\n'],
  // (Its tracts: the jungle's rule told where it is, bamboo.wgsl.)
  ['jungleOf(u, f32(h3 >> 24u) / 256.0, warm, wets)', 'jungleOf(u, f32(h3 >> 24u) / 256.0, warm, wets, q)'],
  // (A mild wood's cloud forest has a mountain's bamboo too: treePlaces.wgsl cloudTreeOf.)
  ['select(16u, 17u, u / cloud < 0.8)', 'cloudTreeOf(u / cloud, q)'],
  // (A world's mushrooms in rings, the plant maker's slice 4: treePlaces.wgsl ringed_.)
  ['      t3_ = mayBe(q, wood, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0);\n',
   '      t3_ = ringed_(mayBe(q, wood, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0), c, (vec2f(in_) + 0.5) / 256.0);\n'],
  ['!site_ && mayBe(q, 1.0, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0) < 0)',
   '!site_ && ringed_(mayBe(q, 1.0, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0), c, (vec2f(in_) + 0.5) / 256.0) < 0)'],
  // (A world's own stones, the plant maker's slice 5: stonePlaces.wgsl.)
  ['fr.u_what > 0 && !site_ && ringed_(mayBe(q, 1.0, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0), c, (vec2f(in_) + 0.5) / 256.0) < 0)',
   'fr.u_what > 0 && !stoneMay_(site_ || ringed_(mayBe(q, 1.0, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0), c, (vec2f(in_) + 0.5) / 256.0) >= 0, drawOf(h, 12u), !site_, q, thingUp_))'],
  ['        if (lastWater.z > 0.3 || lastWater.w > 0.45) {\n          return;',
   '        if (lastWater.z > 0.3 || !stoneStill_(lastWater.w)) {\n          return;'],
  ['    kind_ = t3_;\n    if (kind_ < 0) {\n      return;',
   '    kind_ = t3_;\n    if (kind_ < 0 && !stoneStill_(water0.w)) {\n      return;'],
  ['  let wet_: bool = top >= 24 && top <= 29;\n',
   '  let wet_: bool = top >= 24 && top <= 29;\n  if (fr.u_what > 0) {\n    stonyBy(upBig_, steepOver(upBig_, y), shape0.y, 0.0);\n    kind_ = stoneHere_(kind_, top, c, (vec2f(in_) + 0.5) / 256.0, vec2f(upBig_, abs(dot(normalize(cross(own3[1] - own3[0], own3[2] - own3[0])), d))), water0.w, seaOver_);\n    if (kind_ < 0) {\n      return;\n    }\n  }\n'],
  ['wet_ && fr.u_what == 2 && kind_ != 11;',
   'wet_ && fr.u_what == 2 && kind_ != 11 && !isStone_(kind_);'],
  ['fr.u_what > 1 && salt0 > 0.14 && kind_ != 11)',
   'fr.u_what > 1 && salt0 > 0.14 && kind_ != 11 && !isStone_(kind_))'],
  ['    if (kind_ == 1 || kind_ == 11) {\n      let broken',
   '    if (!isStone_(kind_) && (kind_ == 1 || kind_ == 11)) {\n      let broken'],
  ['made/wetGround, sums, treePlaces, world\n\nfn main_() {\n  o = vec4u(0u);\n  let c: vec2i = fr.u_first',
   'made/wetGround, soils, stonePlaces, sums, treePlaces, world\n\nfn main_() {\n  o = vec4u(0u);\n  let c: vec2i = fr.u_first'],
  // (A bog's heather its world's own low bush there, the plant maker's slice 6: bushPlaces.wgsl.)
  ['      t8_ = low_;\n', '      t8_ = bushWet_(low_, top);\n'],
  // (And its small plants its own, none where it has none, a salt flat's rim's too, slice 7: herbPlaces.wgsl.)
  ['      t8_ = bushWet_(low_, top);\n', '      t8_ = herbOf_(bushWet_(low_, top), top);\n'],
  ['        t7_ = 36;\n', '        t7_ = herbOf_(36, 28);\n'],
  ['      t9_ = 1.0 - rock;\n', '      t9_ = select(1.0 - rock, 0.0, kind_ < 0);\n'],
  // (Its six numbers more: rocks too, far off by their pictures.)
  ['fn rocky(kind: i32) -> bool {\n  return (kind >= 1 && kind <= 8) || (kind >= 11 && kind <= 12);', 'fn rocky(kind: i32) -> bool {\n  return (kind >= 1 && kind <= 8) || (kind >= 11 && kind <= 12) || (kind >= 50 && kind <= 55);'],
  // (Their skins, near and in their pictures: fungi.wgsl.)
  ['fn paintedFlora_plant(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n',
   'fn paintedFlora_plant(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 46) {\n    return fungusPaint(uv, colour, k);\n  }\n'],
  ['fn paintedFlora_sprigged(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n',
   'fn paintedFlora_sprigged(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 46) {\n    return fungusPaint(uv, colour, k);\n  }\n'],
  ['//! uses: made/blocks, made/flora, made/globe, made/groundPaint, made/strewn, painted\n', '//! uses: fungi, made/blocks, made/flora, made/globe, made/groundPaint, made/strewn, painted\n'],
  // (A bamboo's culms, the plant maker's slice 3: painted by culms.wgsl, near and in their pictures.)
  ['fn paintedFlora(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n',
   'fn paintedFlora(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 59) {\n    return culmPaint(uv, at, colour, tr.u_bark, tr.u_barkA, tr.u_barkB, tr.u_barkC, n);\n  }\n  if (mat == 56 && tr.u_barkC.w < 0.0) {\n    return culmTwig(at, tr.u_bark);\n  }\n'],
  ['fn paintedFlora_bake(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n',
   'fn paintedFlora_bake(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 59) {\n    return culmPaint(uv, at, colour, tr.u_bark, tr.u_barkA, tr.u_barkB, tr.u_barkC, n);\n  }\n  if (mat == 56 && tr.u_barkC.w < 0.0) {\n    return culmTwig(at, tr.u_bark);\n  }\n'],
  ['//! uses: afar, bound, dhd, horizon, made/air, made/airNear, made/blocks,', '//! uses: afar, bound, culms, dhd, horizon, made/air, made/airNear, made/blocks,'],
  // (rust-plan/13, step 5: a group's light is its trees', not its leader's, and its pictures change each at its own angle; a thinned wood's trees shaded by
  // their place among those left.)
  ['  let view_: i32 = i32(clamp(toward.y, 0.0, 1.0) * 3.0 + 0.5);\n',
   '  // (The next height\'s picture taken by each at its own angle, a little apart, not by all along one ring under the eye.)\n  let view_: i32 = i32(clamp(clamp(toward.y, 0.0, 1.0) * 3.0 + 0.6 * (fract(own.y * 23.3) - 0.5), 0.0, 3.0) + 0.5);\n'],
  ['    right = normalize(cross(vec3f(0.0, 1.0, 0.0), select(d, vec3f(0.0, 0.0, 1.0), length(d.xz) < 1e-3)));\n',
   '    // (From straight above too, by the eye\'s way over the ground, as its picture lies on the screen.)\n    right = vec3f(h_.y, 0.0, -h_.x);\n'],
  ['  let line: f32 = ((fa.u_pool[kind].z - sphere.y) * size - shadeUnder(a_ground.xyz, a_how.w, own.z)) / r;\n',
   '  // (How deep its neighbours\' shade begins is by its own chance: by its place among those left where they thin out, or those left, the lowest chances, stand\n  // all in the shade. A group\'s many trees: the share of them the sun reaches.)\n  var line: f32 = ((fa.u_pool[kind].z - sphere.y) * size - shadeUnder(a_ground.xyz, a_how.w, min(own.z * standsFor(far_), 1.0))) / r;\n  if (group_ >= 0) {\n    // (Over every chance: shadeUnder\'s own law, at three heights of a crown 9 m deep, its trees\' mean.)\n    let up_: f32 = max(steepOn(a_ground.xyz, fr.u_sunTo), 1e-3);\n    let deep_: vec3f = vec3f(0.9, 0.55, 0.2) * 9.0 / up_ - 4.0;\n    let its_: vec3f = exp(-max(deep_, vec3f(0.0)) / max(7.7 / max(a_how.w, 0.02) - 4.0, 0.1));\n    line = 2.5 * (its_.x + its_.y + its_.z) / 3.0 - 1.5;\n  }\n'],
  ['  v_tone = 1.0 / bright_;\n',
   '  v_tone = 1.0 / bright_;\n  // (A group\'s picture has the brightest of its trees\' tops in front, more so the higher the eye: its light held to its trees\' own when each is drawn alone.)\n  if (group_ >= 0) {\n    v_tone *= select(0.96, 0.87, view_ == 3);\n  }\n'],
  ['  let lit: f32 = smoothstep(-0.15, 0.15, f.y * flat_ + (2.0 * s.z - 1.0) * high - (f32(v_light.w & 255u) / 255.0 * 2.5 - 1.5));\n',
   '  let line_: f32 = f32(v_light.w & 255u) / 255.0;\n  let lit: f32 = select(smoothstep(-0.15, 0.15, f.y * flat_ + (2.0 * s.z - 1.0) * high - (line_ * 2.5 - 1.5)), line_, grouped);\n'],
  // (What is drawn from afar lit by the light over its woods, whose floor's shade it has itself: under a jungle, all floor, a page's crowns had it twice.)
  ['    c = farColours(c, n, px, home, way, open_, planet);', '    c = farColours(c, n, px, home, way, openOver_, planet);'],
  ['litGround(d_, v_q, h, n, px, home, m_, w_, -way, open_), planet);', 'litGround(d_, v_q, h, n, px, home, m_, w_, -way, openOver_), planet);'],
  // (Its bare ground's materials' own colours on the whole, where the ground at one's feet is drawn no more: fromHigh.wgsl bareTint.)
  ['  let open: vec3f = among(among(meadow_, soilC_, soil_), fr.u_floor, floor_);\n',
   '  let bare_: vec3f = soilC_ * select(bareTint(soilC_, stone_, bared_, saltK_, own_.y), vec3f(1.0), fr.u_groundOn > 0.5 && px < 2.58);\n  let open: vec3f = among(among(meadow_, bare_, soil_), fr.u_floor, floor_);\n'],
  ['  let soil: vec3f = mix(tonesOf(32, 2), tonesOf(0, 2), north);\n',
   '  let soil0_: vec3f = mix(tonesOf(32, 2), tonesOf(0, 2), north);\n  let soil: vec3f = soil0_ * bareTint(soil0_, fr.u_rock * 0.98, 0.0, 0.0, rain);\n'],
  // (Its sea and its lakes under their waves: world/rules/sea.wgsl; where the eye stands in their square, and their time.)
  ['  u_levelSeen: vec4f,\n', '  u_levelSeen: vec4f,\n  u_seaWaves: vec4f,\n'],
  ['made/turf, made/wetGround, relief, world, fromHigh, seaDepth\n', 'made/turf, made/wetGround, relief, sea, world, fromHigh, seaDepth\n'],
  ['  // The star in the sea: its light off the water as off a mirror a little rough (Blinn',
   '  if (fr.u_globe.w >= 1.5) {\n    return select(c, seaWaved(c, g.w, d, look, from_, px, step(3.0, high - fr.u_land.x), ambient, direct * open_), g.w > 0.0);\n  }\n  // The star in the sea: its light off the water as off a mirror a little rough (Blinn'],
  ['  if (waterK_ + filmK_ > 0.0 && from_.y > 0.0) {\n    let half_: vec3f = normalize(look_ + from_);\n',
   '  let open0_: f32 = select(0.0, waterK_ * (1.0 - min(iceK_, 1.0)) * (1.0 - filmK_) * (1.0 - planet), fr.u_globe.w >= 1.5);\n  if (open0_ > 0.0) {\n    c = seaWaved(c, open0_, normalize(v_way), look_, from_, px, 1.0, landAmbient_, landDirect_ * open_);\n  }\n  if (filmK_ + waterK_ * step(open0_, 0.0) > 0.0 && from_.y > 0.0) {\n    let half_: vec3f = normalize(look_ + from_);\n'],
  // (Under its sea the near land's pieces stand at its surface, the map's height is its floor's: its warmth by its own height there, as the far land's, or the
  // squares round one lay frozen over a deep sea, 26 degrees colder than its surface at 4 km deep.)
  ['    landHigh_ = v_at.y;\n', '    landHigh_ = farHigh(v_at.y, h, world_.spacing_ / exp2(v_depth));\n'],
  // (Its gullies told the way up there: world/rules/gullies.wgsl.)
  ['  formBy(lastMap.y, lastMap.z, year.y);\n', '  formBy(lastMap.y, lastMap.z, year.y);\n  gullyUp_ = d;\n'],
  ['      reliefSlopes(v_q, up, px, 3.0 * px, g, g);\n', '      gullyUp_ = d_;\n      reliefSlopes(v_q, up, px, 3.0 * px, g, g);\n'],
  ['    var h: f32 = reliefAt(v_q, vec2f(m_.w', '    gullyUp_ = d_;\n    var h: f32 = reliefAt(v_q, vec2f(m_.w'],
  ['made/fire, made/foot, made/globe, made/inputs, made/relief, made/riverBends,', 'made/fire, made/foot, gullies, made/globe, made/inputs, made/relief, made/riverBends,'],
  // (Its covers' borders ragged down to a stride, and stones where soil cannot hold: world/rules/soils.wgsl.)
  ['uses: kit, made/blocks, made/fire, made/inputs, made/look, made/wetGround, sums, world\n', 'uses: kit, made/blocks, made/fire, made/inputs, made/look, made/wetGround, soils, sums, world\n'],
  ['0.15 * fine - 0.5), -1.0, 1.0);', '0.15 * fine - 0.5) + raggedAt(q, px), -1.0, 1.0);'],
  ['  farCoverWide(field);\n', '  farCoverWide(field);\n  stonyBy(n.y, steepOver(n.y, high), v_shape.y, fwidth(n.y));\n'],
  ['  soil_ = mix(soilOf(tops_, px), 1.0, max(bared_, mudK_));', '  soil_ = mix(soilOf(tops_, px), 1.0, max(max(bared_, mudK_), 0.8 * stony_));'],
  ['    gGrav = mix(gGrav, 1.0, bared_ * (1.0 - saltK_));\n    gHum *= 1.0 - bared_;\n', '    gGrav = mix(gGrav, 1.0, max(bared_ * (1.0 - saltK_), stony_));\n    gHum *= 1.0 - max(bared_, stony_);\n'],
  ['    gCrust *= 1.0 - bared_ * (1.0 - saltK_);\n', '    gCrust *= 1.0 - max(bared_ * (1.0 - saltK_), stony_);\n'],
  ['  let soil: vec3f = soil0_ * bareTint(', '  stonyBy(n.y, steepOver(n.y, landHigh_), 0.0, farSteepW_);\n  let soil: vec3f = soil0_ * bareTint('],
  ['cw25_ + cw27_ + cw30_;\n  floor_ = floorShare(stood_ * wooded, bareSoil);', 'cw25_ + cw27_ + cw30_;\n  bareSoil = mix(bareSoil, 1.0, 0.8 * stony_);\n  floor_ = floorShare(stood_ * wooded, bareSoil);'],
  ['  let bareSoil: f32 = cw3_', '  var bareSoil: f32 = cw3_'],
  // (And its patches of humus, gravel and crust: one crumbling of their edges for the three.)
  ['    gHum *= mix(0.456, smoothstep(0.42, 0.62, same(v_at.xz / 6.5, 91))', '    let gCrumb: f32 = crumbled(v_at.xz, px);\n    gHum *= mix(0.456, smoothstep(0.42, 0.62, same(v_at.xz / 6.5, 91) + gCrumb)'],
  ['smoothstep(0.38, 0.60, same(v_at.xz / 8.0, 92))', 'smoothstep(0.38, 0.60, same(v_at.xz / 8.0, 92) + gCrumb)'],
  ['smoothstep(0.35, 0.58, same(v_at.xz / 9.5, 93))', 'smoothstep(0.35, 0.58, same(v_at.xz / 9.5, 93) + gCrumb)'],
  // (And its ground wet and silted by its water, higher than its shore's edge.)
  ['    gMud = max(gMud, gMarsh * (1.0 - gSteep) * (gEarth + gHum));\n', '    gMud = max(gMud, gMarsh * (1.0 - gSteep) * (gEarth + gHum));\n    let gSeep: f32 = seepAt(pieceWater_.x, 0.5 * dDeep_) * (1.0 - gSnow) * (1.0 - saltK_);\n    gMud = max(gMud, 0.7 * gSeep * gSeep * (1.0 - gSteep) * (gEarth + gHum));\n'],
  ['clamp(gRainy * gSoaks * (0.20 + (1.0 - 0.20) * gLow)', 'clamp(max(gRainy, gSeep) * gSoaks * (0.20 + (1.0 - 0.20) * gLow)'],
  // (What lies on the ground too small to be a thing: its small stones, sunk in its soil and standing out by its relief in depth, and its moss: littered.wgsl.)
  ['0.7 * gSeep * gSeep * (1.0 - gSteep) * (gEarth + gHum));\n    // (The two strongest', '0.7 * gSeep * gSeep * (1.0 - gSteep) * (gEarth + gHum));\n    littered(gBareE * gGrav, gRock, gSnow + gMud + gGround * gBare * gSand + saltK_ + waterK_, px);\n    let gMoss: f32 = mossed(v_at.xz, own_.y, gBareE * gHum, gGround * gLitter, stony_ * gOpen, px) * (1.0 - gSnow);\n    // (The two strongest'],
  ['      let gAmp: f32 = min(gDeep * (gaS * G_DEPTH[gA] + gbS * G_DEPTH[gB]), 0.50', '      let gSole: f32 = gaS * G_DEPTH[gA] + gbS * G_DEPTH[gB];\n      let gAmp: f32 = min(gDeep * (gSole + litterTop_), 0.50'],
  ['        var h: f32 = gaS * hA + gbS * hB;\n', '        var h: f32 = litterOver(gaS * hA + gbS * hB, gSole, o);\n'],
  ['    let gT: vec4f = groundOf(', '    let gLie: vec4f = litterLaid(gAt.xz, px);\n    c = mix(mix(c, meadow_ * vec3f(0.80, 0.96, 0.60), gMoss), mix(c, stone_, 0.8) * mix(0.55, 1.0, gLie.y), gLie.x);\n    var gT: vec4f = groundOf('],
  ['gPlanes, px);\n    // (Each size faded', 'gPlanes, px);\n    gT = mix(gT, vec4f(0.5 + 0.5 * gT.x, gLie.z, 0.0, gLie.w), gLie.x);\n    // (Each size faded'],
  ['    ring1 = vec4f(0.5 + 0.25 * gT.y, 0.5 + 0.25 * gT.w, rH, 4.0 * (rA * G_DEPTH[gA] + rB * G_DEPTH[gB]));', '    let rSole: f32 = rA * G_DEPTH[gA] + rB * G_DEPTH[gB];\n    ring1 = vec4f(0.5 + 0.25 * gT.y, 0.5 + 0.25 * gT.w, litterOver(rH, rSole, v_at.xz), 4.0 * (rSole + litterTop_));'],
  // (Its covers where it has water, though a ring holds its ground: its season's warmth and its wet ground's share are what its water is drawn by; without
  // them each lake and river within some 100 m of the eye lay under ice, the season's warmth nought, 2026-12-23.)
  // (All its covers over all its water were 3.5 ms a frame at a river's bank, 2560 by 1440: only as deep as they reach. What reads its season takes its field's
  // ragged edge off again: none is given.)
  ['  if (ring_ < 0) {\n    finerHere(', '  // (Where a ring holds its ground, its water still asks for its season\'s warmth, which says whether it and its meres are frozen; and for its covers, where\n  // wet ground\'s reach under water (cover.wgsl deep_): some 0.3 m of a river, 2 m of still water, and of any in cool rainy country, where peat stains it.)\n  let dDeep_: f32 = fwidth(pieceWater_.x);\n  var asks_: bool = ring_ < 0;\n  if (!asks_ && waterKept()) {\n    north_ = smoothstep(-0.05, 0.05, v_north.z);\n    fieldC_ = 0.0;\n    let warm_: f32 = shiftedBy(own_.x - fr.u_land.z * v_at.y, own_.y, v_shape.x, v_shape.y, v_shape.z, sunnyOf(mesh)).x - own_.w;\n    seasonC_ = warm_ + own_.w * mix(-fr.u_season, fr.u_season, north_);\n    let reach_: f32 = select(0.37 + 0.6 * dDeep_, 1.95, pieceWater_.y < 0.0118 || warm_ < 15.5);\n    asks_ = pieceWater_.x < reach_ && (pieceWater_.x > -0.5 * dDeep_ - 1e-3 || pieceWater_.y > 0.0236);\n  }\n  if (asks_) {\n    finerHere('],
  ['How fast its depth changes taken where every pixel takes it.)\n  let dDeep_: f32 = fwidth(pieceWater_.x);\n', 'How fast its depth changes taken above, where every pixel takes it.)\n', 'var asks_'],
  // (Its crevices see less of the sky (N4, rings.wgsl); its wet ground gives the sky and the star back over its colour, not as more light on it (N6,
  // sea.wgsl); at the water's edge it is darker still.)
  ['  let dryLit_: f32 = lit;\n', '  let dryLit_: f32 = lit;\n  var wetGround_: f32 = 0.0;\n  var wetN_: vec3f = n;\n', 'gWet'],
  ['    lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, n), fr.u_sunTo), 0.0), 24.0) * (1.0 - gShadow);\n', '    if (fr.u_globe.w >= 1.5) {\n      wetGround_ = gWet * (1.0 - gShadow);\n      wetN_ = normalize(n - kLean);\n      sky *= ringOpen(ring_, gAt, kDepth, px);\n    } else {\n      lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, n), fr.u_sunTo), 0.0), 24.0) * (1.0 - gShadow);\n    }\n'],
  ['    lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, gN), fr.u_sunTo), 0.0), 24.0) * (1.0 - gShadow);\n', '    if (fr.u_globe.w >= 1.5) {\n      wetGround_ = gWet * (1.0 - gShadow);\n      wetN_ = normalize(gN - gT.yzw);\n    } else {\n      lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, gN), fr.u_sunTo), 0.0), 24.0) * (1.0 - gShadow);\n    }\n'],
  ['    c *= mix(vec3f(1.0), vec3f(0.76, 0.76, 0.8), gWet);\n', '    c *= mix(vec3f(1.0), vec3f(0.76, 0.76, 0.8), gWet) * (1.0 - 0.22 * gSeep * gSoaks);\n'],
  ['  // (The star in its water, as in the sea: globeGlsl.ts litGround.)\n', '  if (wetGround_ > 0.0) {\n    c += (1.0 - planet) * (1.0 - max(waterK_, filmK_)) * (1.0 - canopy_) * wetShine(wetGround_, wetN_, look_, from_, landAmbient_ * sky, landDirect_ * open_);\n  }\n  // (The star in its water, as in the sea: globeGlsl.ts litGround.)\n', 'var wetGround_'],
  // (Its rock's two tones too: each edge of a 190 m noise was a cut line, round patches on every bare height.)
  ['q + vec3f(0.0, v_at.y * 2.4, 0.0), 47) - 0.5, 0.03)', 'q + vec3f(0.0, v_at.y * 2.4, 0.0), 47) - 0.5 + 1.2 * ragged_, select(0.03, 0.16, fr.u_globe.w >= 1.5))'],
  ['//! uses: afar, bound, culms, dhd, horizon, made/air,', '//! uses: afar, bound, culms, dhd, fungi, horizon, made/air,'],
  // (A world's own bushes' sprays and bark, the plant maker's slice 6: shrubs.wgsl. The plants' pixels knew neither.)
  ['fn leafy_plant(m: i32) -> bool {\n  return m == 12 ', 'fn leafy_plant(m: i32) -> bool {\n  return m == 55 || m == 12 '],
  ['  if (smallLeaves(m)) {\n    return leafOf_plant(m, uv) < 0;', '  if (m == 55) {\n    return offSpray_(uv);\n  }\n  if (smallLeaves(m)) {\n    return leafOf_plant(m, uv) < 0;'],
  ['fn leafy_plantshade(m: i32) -> bool {\n  return m == 12 ', 'fn leafy_plantshade(m: i32) -> bool {\n  return m == 55 || m == 12 '],
  ['  if (smallLeaves(m)) {\n    return leafOf_plantshade(m, uv) < 0;', '  if (m == 55) {\n    return offSprayShade_(uv);\n  }\n  if (smallLeaves(m)) {\n    return leafOf_plantshade(m, uv) < 0;'],
  ['fn leafy_sprigged(m: i32) -> bool {\n  return m == 12 ', 'fn leafy_sprigged(m: i32) -> bool {\n  return m == 55 || m == 12 '],
  ['  if (smallLeaves(m)) {\n    return leafOf_sprigged(m, uv) < 0;', '  if (m == 55) {\n    return offSpray_(uv);\n  }\n  if (smallLeaves(m)) {\n    return leafOf_sprigged(m, uv) < 0;'],
  ['fn paintedFlora_plant(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 46) {\n    return fungusPaint(uv, colour, k);\n  }\n', 'fn paintedFlora_plant(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 46) {\n    return fungusPaint(uv, colour, k);\n  }\n  if (mat == 56) {\n    return grownBark(at, colour, sun, n);\n  }\n  if (mat == 55) {\n    *foliage = 1.0;\n    let tone: f32 = sprayTone_(uv);\n    if (tone < 0.0) {\n      return colour * -tone;\n    }\n    return year_plant(colour * tone, uv, k, is);\n  }\n'],
  ['fn paintedFlora_sprigged(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 46) {\n    return fungusPaint(uv, colour, k);\n  }\n', 'fn paintedFlora_sprigged(mat: i32, uv: vec2f, at: vec3f, colour: vec3f, sun: vec3f, n: ptr<function, vec3f>, foliage: ptr<function, f32>, k: f32, is: i32) -> vec3f {\n  *foliage = 0.0;\n  if (mat == 46) {\n    return fungusPaint(uv, colour, k);\n  }\n  if (mat == 56) {\n    return grownBark_bake(at, colour, sun, n);\n  }\n  if (mat == 55) {\n    *foliage = 1.0;\n    let tone: f32 = sprayTone_(uv);\n    if (tone < 0.0) {\n      return colour * -tone;\n    }\n    return year_sprigged(colour * tone, uv, k, is);\n  }\n'],
  ['made/groundPaint, made/inputs, made/lamps, made/light, made/sky, ship, trip, world', 'made/groundPaint, made/inputs, made/lamps, made/light, made/sky, ship, shrubs, trip, world'],
  ['//! uses: fungi, made/blocks, made/flora, made/globe, made/groundPaint, made/strewn, painted\n', '//! uses: fungi, made/blocks, made/flora, made/globe, made/groundPaint, made/strewn, painted, shrubs\n'],
  // (A world's own small plants' fronds, heads, whorls and stems, slice 7: herbs.wgsl.)
  ['fn head(m: i32) -> bool {\n  return m == 40 || m == 41 || m == 42 || m == 43;', 'fn head(m: i32) -> bool {\n  return m == 40 || m == 41 || m == 42 || m == 43 || m == 61;'],
  ['fn leafy_plant(m: i32) -> bool {\n  return m == 55 || m == 12', 'fn leafy_plant(m: i32) -> bool {\n  return m == 60 || m == 62 || m == 63 || m == 55 || m == 12'],
  ['fn cutFlora_plant(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (head(m))', 'fn cutFlora_plant(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (m >= 69) {\n    return offCholla_(m, uv, v_k_plant);\n  }\n  if (m >= 60) {\n    return offHerb_(m, uv, is);\n  }\n  if (head(m))'],
  ['fn leafy_plantshade(m: i32) -> bool {\n  return m == 55 || m == 12', 'fn leafy_plantshade(m: i32) -> bool {\n  return m == 60 || m == 62 || m == 63 || m == 55 || m == 12'],
  ['fn cutFlora_plantshade(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (head(m))', 'fn cutFlora_plantshade(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (m >= 69) {\n    return offChollaShade_(m, uv, v_k_plantshade);\n  }\n  if (m >= 60) {\n    return offHerb_(m, uv, is);\n  }\n  if (head(m))'],
  ['fn leafy_sprigged(m: i32) -> bool {\n  return m == 55 || m == 12', 'fn leafy_sprigged(m: i32) -> bool {\n  return m == 60 || m == 62 || m == 63 || m == 55 || m == 12'],
  ['fn cutFlora_sprigged(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (head(m))', 'fn cutFlora_sprigged(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (m >= 69) {\n    return offCholla_(m, uv, v_k_sprigged);\n  }\n  if (m >= 60) {\n    return offHerb_(m, uv, is);\n  }\n  if (head(m))'],
  ['    return year_plant(colour * tone, uv, k, is);\n  }\n', '    return year_plant(colour * tone, uv, k, is);\n  }\n  if (mat >= 72) {\n    return leftPaint_(mat, uv, at, colour, *n, foliage);\n  }\n  if (mat >= 69) {\n    return chollaPaint_(mat, uv, colour, k, foliage);\n  }\n  if (mat >= 60) {\n    *foliage = 1.0;\n    return herbHead_(mat, uv, year_plant(herbTone_(mat, uv, colour), uv, k, is), is);\n  }\n'],
  ['    return year_sprigged(colour * tone, uv, k, is);\n  }\n', '    return year_sprigged(colour * tone, uv, k, is);\n  }\n  if (mat >= 72) {\n    return leftPaint_(mat, uv, at, colour, *n, foliage);\n  }\n  if (mat >= 69) {\n    return chollaPaint_(mat, uv, colour, k, foliage);\n  }\n  if (mat >= 60) {\n    *foliage = 1.0;\n    return herbHead_(mat, uv, year_sprigged(herbTone_(mat, uv, colour), uv, k, is), is);\n  }\n'],
  ['made/groundPaint, made/inputs, made/lamps, made/light, made/sky, ship, shrubs, trip, world', 'made/groundPaint, made/inputs, made/lamps, made/light, made/sky, ship, shrubs, herbs, trip, world'],
  ['made/strewn, painted, shrubs\n', 'made/strewn, painted, shrubs, herbs\n'],
  ['smoothstep(0.6, 0.68, vn3_plant(at * 55.0 + 3.1)) * min(1.0, tr.u_blooms[v_h].w * 2.0)', 'herbDots_(at) * min(1.0, tr.u_blooms[v_h].w * 2.0)'],
  ['smoothstep(0.6, 0.68, vn3_sprigged(at * 55.0 + 3.1)) * min(1.0, pn.u_bloom.w * 2.0)', 'herbDots_(at) * min(1.0, pn.u_bloom.w * 2.0)'],
  ['  if (mat == 33) {\n    let q: vec3f = at * 4.0;', '  if (mat == 33) {\n    let q: vec3f = at * 9.0;'],
  // (What climbs a tree and hangs from it, slice 8: climbers.wgsl.)
  ['made/light, made/sky, ship, shrubs, herbs, trip, world', 'made/light, made/sky, ship, shrubs, herbs, climbers, trip, world'],
  ['fn cutFlora(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (head(m))', 'fn cutFlora(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (m >= 64) {\n    return climbCut_(m, uv, v_k_trees, tr.u_shares[v_h].x);\n  }\n  if (head(m))'],
  ['fn cutFlora_bake(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (head(m))', 'fn cutFlora_bake(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (m >= 64) {\n    return climbCutFar_(m, uv, v_k_bake, tr.u_shares[v_h].x);\n  }\n  if (head(m))'],
  ['fn cutFlora_shady(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (head(m))', 'fn cutFlora_shady(m: i32, uv: vec2f, is: i32) -> bool {\n  if (is < 0) {\n    return true;\n  }\n  if (m >= 64) {\n    return climbCut_(m, uv, v_k_shady, tr.u_shares[v_h].x);\n  }\n  if (head(m))'],
  ['  if (mat == 18 || mat == 19) {\n    *foliage = 1.0;\n    return year_trees(', '  if (mat >= 64) {\n    return climbPaint_(mat, uv, colour, k, year_trees(vec3f(1.0), uv, k, is), foliage);\n  }\n  if (mat == 18 || mat == 19) {\n    *foliage = 1.0;\n    return year_trees('],
  ['  if (mat == 18 || mat == 19) {\n    *foliage = 1.0;\n    return year_bake(', '  if (mat >= 64) {\n    return climbPaint_(mat, uv, colour, k, year_bake(vec3f(1.0), uv, k, is), foliage);\n  }\n  if (mat == 18 || mat == 19) {\n    *foliage = 1.0;\n    return year_bake('],
  // (A mossy mound's moss is a leaf's: in its world's own colour, as its plants are.)
  ['    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3_plant(', '    *foliage = 1.0;\n    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3_plant('],
  ['    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3_sprigged(', '    *foliage = 1.0;\n    return mix(tr.u_bark * 0.85, vec3f(0.26, 0.38, 0.13) * (0.75 + 0.5 * vn3_sprigged('],
  // (A cholla's joints, their coat of spines and their fruit: chollas.wgsl, asked above before the small plants'.)
  ['made/sky, ship, shrubs, herbs, climbers, trip, world', 'made/sky, ship, shrubs, herbs, climbers, chollas, trip, world'],
  ['made/strewn, painted, shrubs, herbs\n', 'made/strewn, painted, shrubs, herbs, chollas\n'],
  // (What is left on a world's ground, its dead wood and its earth: remains.wgsl, asked before the chollas'.)
  ['made/sky, ship, shrubs, herbs, climbers, chollas, trip, world', 'made/sky, ship, shrubs, herbs, climbers, chollas, remains, trip, world'],
  ['made/strewn, painted, shrubs, herbs, chollas\n', 'made/strewn, painted, shrubs, herbs, chollas, remains\n'],
  // The eye under water: the land by its bed (the owner, 2026-12-23: "no collision with it, so that underwater land can be seen too").
  ['fn waterKept() -> bool {\n  return isDry() < 0.5;\n}\n', 'fn waterKept() -> bool {\n  return isDry() < 0.5;\n}\n\n// Whether the eye is under water (`u_seaWaves.w`: how deep, m, 0 over it): the land is then drawn by its bed, no water over it (pass/smooth.wgsl has it seen\n// through the water), as deep as DEEPEST_ at the most (`Under::DEEPEST`, the same: a point keeps its water\'s depth no deeper than 256 m).\nconst DEEPEST_: f32 = 250.0;\nfn drowned() -> bool {\n  return fr.u_seaWaves.w > 0.0;\n}\n', 'fn waterKept()'],
  ['  let rel: vec3f = a_from.xyz + world_.R_ * off + select(max(h, fr.u_terrain.y), h, h < fr.u_terrain.y - dips - 0.01) * d;\n', '  if (drowned() && waterKept()) {\n    h -= bedUnder(slot, v_slots, v_abk);\n  }\n  let rel: vec3f = a_from.xyz + world_.R_ * off + select(max(h, fr.u_terrain.y), h, h < fr.u_terrain.y - dips - 0.01 || drowned()) * d;\n'],
  ['// A point\'s two rivers, the first at its place, the second beside it (riverPixels.ts secondAt)', '// How deep the water is over a place of a piece (its points twice as fine as its mesh\'s), m, none under 0.\nfn deepOn(slot: i32, t: vec2f) -> f32 {\n  let kept: vec4f = pieceWater_;\n  _ = slopesAt(slot, t);\n  let deep: f32 = clamp(pieceWater_.x, 0.0, DEEPEST_);\n  pieceWater_ = kept;\n  return deep;\n}\n\n// The same on a piece as it is drawn, as far as it has turned into its parent its parent\'s (slots, abk: v_slots, v_abk).\nfn bedUnder(slot: i32, slots: vec4i, abk: vec3f) -> f32 {\n  let own: f32 = deepOn(slot, 2.0 * abk.xy);\n  if (slots.y < 0 || abk.z <= 0.0) {\n    return own;\n  }\n  return mix(own, deepOn(slots.y, vec2f(slots.zw) * 32.0 + abk.xy), abk.z);\n}\n\n// A point\'s two rivers, the first at its place, the second beside it (riverPixels.ts secondAt)'],
  ['    let d: vec3f = normalize(v_way);\n    let e1: vec3f = normalize(v_along - d * dot(d, v_along));\n    let e2: vec3f = cross(d, e1);\n    let back_: mat3x3f = transpose(fr.u_origin);\n    n = normalize(back_ * carried(s.x * e1', '    let d: vec3f = normalize(v_way);\n    let e1: vec3f = normalize(v_along - d * dot(d, v_along));\n    let e2: vec3f = cross(d, e1);\n    // (The eye under water: the bed\'s own slopes, its water\'s level surface less how its depth changes. A piece\'s second way goes against e2.)\n    if (drowned() && pieceWater_.x > 0.0) {\n      let t: vec2f = 2.0 * v_abk.xy;\n      let lo: vec2f = max(t - 1.0, vec2f(0.0));\n      let hi: vec2f = min(t + 1.0, vec2f(64.0));\n      let apart: vec2f = (hi - lo) * 0.5 * world_.spacing_ / exp2(v_depth + v_abk.z);\n      let falls: vec2f = vec2f(deepOn(v_slots.x, vec2f(hi.x, t.y)) - deepOn(v_slots.x, vec2f(lo.x, t.y)), deepOn(v_slots.x, vec2f(t.x, lo.y)) - deepOn(v_slots.x, vec2f(t.x, hi.y))) / apart;\n      let bed: vec3f = normalize(vec3f(s.xy / sqrt(max(1e-4, 1.0 - dot(s.xy, s.xy))) + falls, 1.0));\n      s = vec4f(bed.xy, bed.xy);\n    }\n    let back_: mat3x3f = transpose(fr.u_origin);\n    n = normalize(back_ * carried(s.x * e1'],
  ['  bared_ = max(max(saltK_, gravelK_), max(shore, waterK_));\n  let gravel:', '  bared_ = max(max(saltK_, gravelK_), max(shore, waterK_));\n  // (The eye under it: its bed alone, not darkened as what is wet in the air is; the water between is pass/smooth.wgsl\'s.)\n  if (drowned()) {\n    dampK_ *= step(w.x, 0.0);\n    waterK_ = 0.0;\n    filmK_ = 0.0;\n  }\n  let gravel:'],
  ['(1.0 - step(fr.u_land.x + 0.5, v_at.y)) * (1.0 - sealess_), px, normalize(v_way));', '(1.0 - step(fr.u_land.x + 0.5, v_at.y)) * (1.0 - sealess_) * f32(!drowned()), px, normalize(v_way));'],
  // (Its sea by itself: world/rules/openSea.wgsl, which a tile of open sea is drawn by alone; and what lights it, for both.)
  ['relief, sea, world, fromHigh, seaDepth\n', 'relief, sea, world, fromHigh, seaDepth, openSea\n'],
  ['  let under: f32 = shallowsUnder(mix(high - surface, m.x - w.x, lakes), m, k, w, d, lakes);\n  var water: vec3f = seaSeen(mix(high - surface, m.x - w.x, lakes), under, px, m, k, w, d, lakes);\n  water = mix(water, vec3f(0.2, 0.46, 0.48), 0.7 * salt);\n',
   '  let seaHas_: vec4f = seaLies(mix(high - surface, m.x - w.x, lakes), summer, now, country, edge, lakes, salt, px, m, k, w, d, q);\n'],
  ['warmth over water is its surface\'s: never colder for its depth), its shallows a little sooner.\n  let river: f32 = clamp(w.y, 0.0, 1.0) * (1.0 - sea);\n  let sooner: f32 = 1.5 * smoothstep(-300.0, 0.0, under) - 3.0 * (country - 0.5);\n  var floes: f32 = floesBy(smoothstep(2.0, -1.0, summer - sooner), (0.5 - (summer - sooner)) / 1.5, d, q, px);\n  // (And its winter\'s, where it is cold enough now: the sea\'s salt water later than a lake\'s.)\n  floes = max(floes, 0.97 * floesBy(smoothstep(-1.0, 1.0, (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge), (-1.0 - now + sooner - 2.2 * (1.0 - lakes)) / edge, d, q, px));\n  let still: vec3f = mix(water, fr.u_snow, floes);\n',
   'warmth over water is its surface\'s: never colder for its depth), its shallows a little sooner.\n  let river: f32 = clamp(w.y, 0.0, 1.0) * (1.0 - sea);\n  let floes: f32 = seaHas_.w;\n  let still: vec3f = mix(seaHas_.xyz, fr.u_snow, floes);\n'],
  ['  let g: vec4f = farGround(d, q, high, n, px, home, m, w);\n  if (fr.u_albedo > 0.5) {\n    return g.xyz;\n  }\n',
   '  return litBy(farGround(d, q, high, n, px, home, m, w), d, high, n, px, look, m, open_);\n}\n\n// What is told of the ground or the sea there (g: its colour, how much of it is open water), lit: look, the way to the eye as its ground has its axes.\nfn litBy(g: vec4f, d: vec3f, high: f32, n_in: vec3f, px: f32, look: vec3f, m: vec4f, open_: f32) -> vec3f {\n  var n = n_in;\n  if (fr.u_albedo > 0.5) {\n    return g.xyz;\n  }\n'],
  ['moundsNear(v_at.xz).x <= 0) {\n    ring_ = ringFor(v_at.xz, kNarrow);', 'moundsNear(v_at.xz).x <= 0 && !(drowned() && pieceWater_.x > 0.0)) {\n    ring_ = ringFor(v_at.xz, kNarrow);'],
  // (Where a ring holds the ground, of its covers only its season, its snow and its wet ground's are asked: near its water, all their tones were mixed for nothing.)
  ['fn coversHere(',
   '// Whether the tones of its covers, their woods and their stands are asked too: not where a ring holds its ground.\nvar<private> tonesToo_: bool = true;\n// Whether rock or snow hides all of its covers there.\nvar<private> bareAll_: bool = false;\n\nfn coversHere('],
  ['  // (One cover a spot but at its borders: that one\'s tones alone; one hemisphere\'s but near the equator.)\n  var top: i32 = 0;',
   '  if (tonesToo_) {\n  bareAll_ = max(max(lines_.x, lines_.y), max(cw0_, cw1_)) >= 1.0;\n  // (One cover a spot but at its borders: that one\'s tones alone; one hemisphere\'s but near the equator.)\n  var top: i32 = 0;'],
  ['  firsC_ = firShare(warm, field);\n',
   '  firsC_ = firShare(warm, field);\n  }\n'],
  ['    finerHere(v_q, px, mesh, n);\n',
   '    tonesToo_ = ring_ < 0 || off > fr.u_nearGround.x;\n    finerHere(v_q, px, mesh, n);\n'],
  // (What a pixel's near ground asks of its place several times over, worked out once: soils.wgsl `told_`. Its tone, where a ring holds its ground, was laid on a
  // colour the ring's then took the place of.)
  ['fn choiceAt(q: vec3f, px: f32) -> f32 {\n', 'fn choiceAt(q: vec3f, px: f32) -> f32 {\n  if (told_) {\n    return toldChoice_;\n  }\n'],
  ['  let field: f32 = choiceAt(q, px) + farField(nearWay_, 0.0);\n',
   '  told_ = false;\n  toldRough_ = roughOf(nearWay_);\n  toldChoice_ = choiceAt(q, px);\n  told_ = true;\n  lines_ = linesAt(q, high, n);\n  let field: f32 = toldChoice_ + farField(nearWay_, 0.0);\n'],
  ['    c = farMosaic(c, nearWay_, px, max(wood, woods_g));\n', '    if (ring_ < 0) {\n      c = farMosaic(c, nearWay_, px, max(wood, woods_g));\n    }\n', 'var<private> ring_: i32'],
  // (How much higher the land stands than its mesh, read from its page through G, its way north told by one number in place of two.)
  ['  v_north = vec3f(unpack2x16float(d.y), zs.x);\n',
   '  let ns: vec2f = unpack2x16float(d.y);\n  v_north = vec3f(northFrom_(ns.x), zs.x);\n  finerKept_ = ns.y;\n'],
  // (And what cannot show there is not worked out: treetops where no wood stands and no tundra lies, or once a pixel is as wide as they are; its woods where
  // it has none; its meadow's and its rock's patches once lost in a pixel; the patches of a bare ground it has none of; what its water wets, far from any.)
  ['  tops_ = lookAt_(11, LOOK11_, q, 41) * 0.6 + lookAt_(12, LOOK12_, q, 42) * 0.4;\n',
   '  if (px < 9.0 && (cw2_ > 0.0 || (woodedC_ > 0.0 && !bareAll_))) {\n    tops_ = lookAt_(11, LOOK11_, q, 41) * 0.6 + lookAt_(12, LOOK12_, q, 42) * 0.4;\n  } else {\n    tops_ = 0.5;\n  }\n'],
  ['  meadow_ = mix(grassC_ * vec3f(0.8, 0.9, 0.78), grassAt(grassC_, mix(lookAt_(14, LOOK14_, q, 44), 0.5, fades(px, 47.0))), 0.5);\n',
   '  var dry_: f32 = 0.5;\n  if (fades(px, 47.0) < 1.0) {\n    dry_ = mix(lookAt_(14, LOOK14_, q, 44), 0.5, fades(px, 47.0));\n  }\n  meadow_ = mix(grassC_ * vec3f(0.8, 0.9, 0.78), grassAt(grassC_, dry_), 0.5);\n'],
  ['  standsC_ = woodsBy(q, px, 0.03, standC_);\n',
   '  if (woodedC_ > 0.0) {\n    standsC_ = woodsBy(q, px, 0.03, standC_);\n  } else {\n    standsC_ = 0.0;\n  }\n'],
  ['  crownsC_ = max(0.0, woodedC_ - crownsLess(wets, mix(lookAt_(35, LOOK35_, q, 2091), 0.5, fades(px, 700.0)))) * crownsGrown(grown_);\n',
   '  if (woodedC_ > 0.0) {\n    crownsC_ = max(0.0, woodedC_ - crownsLess(wets, mix(lookAt_(35, LOOK35_, q, 2091), 0.5, fades(px, 700.0)))) * crownsGrown(grown_);\n  } else {\n    crownsC_ = 0.0;\n  }\n'],
  ['  let groves: f32 = lookAt_(13, LOOK13_, q, 43);\n  let small: f32 = 1.0 - smoothstep(12.0, 50.0, px);\n',
   '  // (Their stands\' kind, read where they show.)\n  let small: f32 = 1.0 - smoothstep(12.0, 50.0, px);\n'],
  ['  var c: vec3f = among(open, crownsHere(firsC_, groves, small) * lumps, woods);\n',
   '  var c: vec3f = open;\n  if (woods > 0.0) {\n    c = among(open, crownsHere(firsC_, lookAt_(13, LOOK13_, q, 43), small) * lumps, woods);\n  }\n'],
  ['    gHum *= mix(0.456, smoothstep(0.42, 0.62, same(v_at.xz / 6.5, 91) + gCrumb), 1.0 - smoothstep(0.271, 0.542, px));\n',
   '    if (gHum > 0.0) {\n      gHum *= mix(0.456, smoothstep(0.42, 0.62, same(v_at.xz / 6.5, 91) + gCrumb), 1.0 - smoothstep(0.271, 0.542, px));\n    }\n'],
  ['    gGrav *= mix(0.504, smoothstep(0.38, 0.60, same(v_at.xz / 8.0, 92) + gCrumb), 1.0 - smoothstep(0.333, 0.667, px));\n',
   '    if (gGrav > 0.0) {\n      gGrav *= mix(0.504, smoothstep(0.38, 0.60, same(v_at.xz / 8.0, 92) + gCrumb), 1.0 - smoothstep(0.333, 0.667, px));\n    }\n'],
  ['    gCrust *= mix(0.544, smoothstep(0.35, 0.58, same(v_at.xz / 9.5, 93) + gCrumb), 1.0 - smoothstep(0.396, 0.792, px));\n',
   '    if (gCrust > 0.0) {\n      gCrust *= mix(0.544, smoothstep(0.35, 0.58, same(v_at.xz / 9.5, 93) + gCrumb), 1.0 - smoothstep(0.396, 0.792, px));\n    }\n'],
  ['    let gCrumb: f32 = crumbled(v_at.xz, px);\n',
   '    var gCrumb: f32 = 0.0;\n    if (gHum + gGrav + gCrust > 0.0) {\n      gCrumb = crumbled(v_at.xz, px);\n    }\n'],
  ['  if (w.x <= -59.0 && w.y <= 0.0 && w.z == 0.0 && stones <= 0.0) {\n    return;\n  }\n  let n: f32 = mix(0.6',
   '  if (w.x <= -59.0 && w.y <= 0.0 && w.z == 0.0 && stones <= 0.0) {\n    return;\n  }\n  // (Over 2.3 m above its water, no river in its pixel, no salt and no gravel: nothing below but its loess.)\n  if (w.x < -2.3 - 0.5 * dD && w.y <= 0.023622047244094488 && w.z <= 0.1 && stones < 0.02 && !drowned()) {\n    soilC_ = mix(soilC_, vec3f(0.720, 0.640, 0.440), 0.5 * clamp(-w.z, 0.0, 1.0));\n    grassC_ = mix(grassC_, vec3f(0.720, 0.640, 0.440), 0.4 * clamp(-w.z, 0.0, 1.0));\n    return;\n  }\n  let n: f32 = mix(0.6'],
  // (Its colours under snow that hides them all are not worked out: its lines first, which say so; its grass and its rock only where some of them shows.)
  ['// off: how far it is, m; px: a pixel there, m. (Its patches of grass and its rock\'s bands lost into their mean as they grow too small to see.)\nfn basesAt(q: vec3f, n: vec3f, off: f32, px: f32) {\n  if (px < 9.0 && (cw2_ > 0.0 || (woodedC_ > 0.0 && !bareAll_))) {\n    tops_ = lookAt_(11, LOOK11_, q, 41) * 0.6 + lookAt_(12, LOOK12_, q, 42) * 0.4;\n  } else {\n    tops_ = 0.5;\n  }\n  var dry_: f32 = 0.5;\n  if (fades(px, 47.0) < 1.0) {\n    dry_ = mix(lookAt_(14, LOOK14_, q, 44), 0.5, fades(px, 47.0));\n  }\n  meadow_ = mix(grassC_ * vec3f(0.8, 0.9, 0.78), grassAt(grassC_, dry_), 0.5);\n  // (How its woods stand there, read once for its grass and its crowns.)\n  if (woodedC_ > 0.0) {\n    standsC_ = woodsBy(q, px, 0.03, standC_);\n  } else {\n    standsC_ = 0.0;\n  }\n  // (Under its grass, where its tufts are drawn no more: as they melt into the same, grassCards.ts cardVs.)\n  let gone_: f32 = smoothstep(0.5 * fr.u_grassReach, max(0.95 * fr.u_grassReach, 1.0), off);\n  if (gone_ > 0.0) {\n    meadow_ = mix(meadow_, grassed(meadow_, crownUp_, summerOwn(v_at.y), standsC_ * woodedC_), gone_);\n  }\n  stone_ = fr.u_rock * (0.9 + 0.16 * mix(tone(lookAt_(17, LOOK17_, q + vec3f(0.0, v_at.y * 2.4, 0.0), 47) - 0.5 + 1.2 * ragged_, select(0.03, 0.16, fr.u_globe.w >= 1.5)), 0.5, fades(px, 190.0)));\n  soil_ = mix(soilOf(tops_, px), 1.0, max(max(bared_, mudK_), 0.8 * stony_));\n  lines_ = linesAt(q, v_at.y + finerRise_, select(n, finerN_, finerOn_));\n',
   '// Whether snow hides all of its ground there, its grass and its rock with it.\nvar<private> hid_: bool = false;\n\n// off: how far it is, m; px: a pixel there, m. (Its patches of grass and its rock\'s bands lost into their mean as they grow too small to see.)\nfn basesAt(q: vec3f, n: vec3f, off: f32, px: f32) {\n  if (px < 9.0 && (cw2_ > 0.0 || (woodedC_ > 0.0 && !bareAll_))) {\n    tops_ = lookAt_(11, LOOK11_, q, 41) * 0.6 + lookAt_(12, LOOK12_, q, 42) * 0.4;\n  } else {\n    tops_ = 0.5;\n  }\n  // (How its woods stand there, read once for its grass and its crowns.)\n  if (woodedC_ > 0.0) {\n    standsC_ = woodsBy(q, px, 0.03, standC_);\n  } else {\n    standsC_ = 0.0;\n  }\n  hid_ = lines_.y >= 1.0 || (lines_.x <= 0.0 && (cw0_ >= 1.0 || (snowNow_ >= 1.0 && (crownsC_ <= 0.0 || (off > fr.u_nearGround.y && standsC_ <= 0.0)))));\n  bareAll_ = bareAll_ || hid_;\n  meadow_ = grassC_;\n  stone_ = fr.u_rock;\n  if (!bareAll_) {\n    var dry_: f32 = 0.5;\n    if (fades(px, 47.0) < 1.0) {\n      dry_ = mix(lookAt_(14, LOOK14_, q, 44), 0.5, fades(px, 47.0));\n    }\n    meadow_ = mix(grassC_ * vec3f(0.8, 0.9, 0.78), grassAt(grassC_, dry_), 0.5);\n    // (Under its grass, where its tufts are drawn no more: as they melt into the same, grassCards.ts cardVs.)\n    let gone_: f32 = smoothstep(0.5 * fr.u_grassReach, max(0.95 * fr.u_grassReach, 1.0), off);\n    if (gone_ > 0.0) {\n      meadow_ = mix(meadow_, grassed(meadow_, crownUp_, summerOwn(v_at.y), standsC_ * woodedC_), gone_);\n    }\n  }\n  if (!hid_) {\n    stone_ = fr.u_rock * (0.9 + 0.16 * mix(tone(lookAt_(17, LOOK17_, q + vec3f(0.0, v_at.y * 2.4, 0.0), 47) - 0.5 + 1.2 * ragged_, select(0.03, 0.16, fr.u_globe.w >= 1.5)), 0.5, fades(px, 190.0)));\n  }\n  soil_ = mix(soilOf(tops_, px), 1.0, max(max(bared_, mudK_), 0.8 * stony_));\n'],
  ['  if (woods > 0.0) {\n    c = among(open, crownsHere(',
   '  if (woods > 0.0 && !bareAll_) {\n    c = among(open, crownsHere('],
  // (Snow covers the fallen leaves: the owner, 2026-12-23, "let the snow cover the leaves", ticket 98. They showed through it at 6 %.)
  ['(1.0 - 0.06 * b.x * step(0.6, b.y));\n', '(1.0 - select(0.0, 0.06, fr.u_globe.w < 1.5) * b.x * step(0.6, b.y));\n', 'let snow: vec3f = fr.u_snow'],
  // (Steep ground read from the rings too, up to 45 degrees, where its walls' textures weigh as much as its top's (groundPlanes): past 35 it was painted anew
  // every frame, three quarters of it on foot on a snow slope (15.5 ms of 19 at 2560x1440, 4.1 so). Its bumps lean up and down there as well, kept where its
  // colour had how wet it is a second time; level ground's bumps are read as they were. Scree and bare rock
  // too, their bumps over 9 cm deep: painted anew, a faint double of each stone showed, their walls' textures in place while their top's was shifted by its depth;
  // read from the rings, none, and softer cracks (the owner, 2026-12-24: "Use the new version").)
  // (And round its rocks, all but where a lip may be met: rings.wgsl.)
  ['length(kGate - vec2f(-4.10, 4.60)) > 1.3 && moundsNear(v_at.xz).x <= 0', 'length(kGate - vec2f(-4.10, 4.60)) > 1.3 && !lipMet(v_at.xz, off)'],
  ['groundPlanes(mesh).x > 0.9 && length(kGate) > 3.4', 'kTop > 0.5 && length(kGate) > 3.4'],
  ['  let kGate: vec2f = v_at.xz - fr.u_gateAt;\n', '  let kGate: vec2f = v_at.xz - fr.u_gateAt;\n  let kTop: f32 = groundPlanes(mesh).x;\n'],
  ['    // (Their bumps: the light as on its finer slopes, R2.)\n    let gFacing: f32 = dot(normalize(n - vec3f(4.0 * (kShape.x - 0.5), 0.0, 4.0 * (kShape.y - 0.5))), fr.u_sunTo);\n',
   '    let kLean: vec3f = 4.0 * vec3f(kShape.x - 0.5, select(kColour.w - 0.5, 0.0, kTop > 0.9), kShape.y - 0.5);\n    // (Their bumps: the light as on its finer slopes, R2.)\n    let gFacing: f32 = dot(normalize(n - kLean), fr.u_sunTo);\n'],
  ['ring0 = vec4f(sqrt(clamp(0.5 * c, vec3f(0.0), vec3f(1.0))), gWet);', 'ring0 = vec4f(sqrt(clamp(0.5 * c, vec3f(0.0), vec3f(1.0))), 0.5 + 0.25 * gT.z);'],
  ['ring0 = vec4f(sqrt(clamp(0.5 * c, vec3f(0.0), vec3f(1.0))), 0.0);', 'ring0 = vec4f(sqrt(clamp(0.5 * c, vec3f(0.0), vec3f(1.0))), 0.5);'],
  ['its colour (the root of half of it) and how wet; how its bumps tilt it (x and z, by four, about a half)', 'its colour (the root of half of it) and how its bumps tilt it up; how they tilt it along (x and z), by four, about a half'],
  // (The glade before a gate in a wood is painted as any gap in one: world/rules/glade.wgsl; docs/rust-plan/29, GP4.)
  ['//! uses: made/blocks, made/inputs, made/look\n\n// The woods, one pattern', '//! uses: glade, made/blocks, made/inputs, made/look\n\n// The woods, one pattern'],
  ['vec2f(0.0, 4.0))) * woodsBy(q, 0.0, 0.11, m);', 'vec2f(0.0, 4.0))) * outOfGlade_(p - fr.u_gateAt) * woodsBy(q, 0.0, 0.11, m);'],
  ['standsC_ = woodsBy(q, px, 0.03, standC_);', 'standsC_ = woodsBy(q, px, 0.03, standC_) * outOfGlade_(v_at.xz - fr.u_gateAt);'],
  ['//! uses: badlands, fires, grassSeen,', '//! uses: badlands, fires, glade, grassSeen,'],
  // (Past the near ground a tile's program has none of it: feet.wgsl, no_feet.wgsl. What it holds of its rings, its colours and its depth was carried unused by all
  // the land beyond, 0.75 ms of 8.2 from 200 m up and 1.4 of 11.1 from 400 m at 2560x1440.)
  ['//! uses: rings, bound, craters,', '//! uses: rings, bound, feet, craters,'],
  ['  if (fr.u_groundOn > 0.5 && off < fr.u_nearGround.x && kTop > 0.5', '  if (atFeet() && fr.u_groundOn > 0.5 && off < fr.u_nearGround.x && kTop > 0.5', 'feet, craters'],
  ['    if (ring_ < 0 && off < fr.u_nearGround.y) {\n', '    if (atFeet() && ring_ < 0 && off < fr.u_nearGround.y) {\n', 'feet, craters'],
  ['    if (off > fr.u_nearGround.x) {\n      let far_: f32 = smoothstep(fr.u_nearGround.x, fr.u_nearGround.y, off);\n', '    if (!atFeet() || off > fr.u_nearGround.x) {\n      let far_: f32 = pastFeet(off);\n', 'feet, craters'],
  ['    let gNear: f32 = select(0.0, 1.0 - smoothstep(fr.u_nearGround.x, fr.u_nearGround.y, off), off < fr.u_nearGround.y);\n', '    let gNear: f32 = 1.0 - pastFeet(off);\n', 'feet, craters'],
  ['    if (gDeep > 0.0 && gPlanes.x > 0.5 && gDown > 0.05) {\n', '    if (atFeet() && gDeep > 0.0 && gPlanes.x > 0.5 && gDown > 0.05) {\n', 'feet, craters'],
  ['  let ground_: f32 = 1.0 - smoothstep(fr.u_nearGround.y, fr.u_nearGround.y * 1.25, off);\n', '  let ground_: f32 = select(0.0, 1.0 - smoothstep(fr.u_nearGround.y, fr.u_nearGround.y * 1.25, off), atFeet());\n', 'feet, craters'],
  // (The near air is not worked out where the land is seen through the far air alone, from 4.5 km up: 0.6 ms of 9.7 from 12 km.)
  ['  let v_air: vec4f = airAt(v_at, way, off, home, &through_);\n  let v_shine', '  var v_air: vec4f = vec4f(0.0);\n  if (fr.u_globe.x < 1.0) {\n    v_air = airAt(v_at, way, off, home, &through_);\n  }\n  let v_shine'],
  ['  c = asSeen(c * v_shine.xyz + v_air.xyz);\n  if (fr.u_globe.x > 0.0) {', '  if (fr.u_globe.x < 1.0) {\n    c = asSeen(c * v_shine.xyz + v_air.xyz);\n  }\n  if (fr.u_globe.x > 0.0) {'],
  // (No size of its woods is worked out that is lost in its pixel.)
  ['  return mix(lookAt_(0, LOOK0_, q, 90), 0.5, fades(px, 420.0)) * 0.6 + mix(lookAt_(1, LOOK1_, q, 91), 0.5, fades(px, 150.0)) * 0.4;\n',
   '  let ka: f32 = fades(px, 420.0);\n  let kb: f32 = fades(px, 150.0);\n  var a: f32 = 0.5;\n  var b: f32 = 0.5;\n  if (ka < 1.0) {\n    a = mix(lookAt_(0, LOOK0_, q, 90), 0.5, ka);\n  }\n  if (kb < 1.0) {\n    b = mix(lookAt_(1, LOOK1_, q, 91), 0.5, kb);\n  }\n  return a * 0.6 + b * 0.4;\n'],
  ['    let close: f32 = lookAt_(2, LOOK2_, q, 5) * 0.75 + mix(lookAt_(3, LOOK3_, q, 6), 0.5, fades(px, 15.0)) * 0.25;\n    let share: f32 = mix(smoothstep(t - soft, t + soft, close), 1.0 - smoothstep(0.14, 0.86, t), fades(px, 38.0));\n',
   '    let k38: f32 = fades(px, 38.0);\n    var share: f32 = 1.0 - smoothstep(0.14, 0.86, t);\n    if (k38 < 1.0) {\n      let k15: f32 = fades(px, 15.0);\n      var low: f32 = 0.5;\n      if (k15 < 1.0) {\n        low = mix(lookAt_(3, LOOK3_, q, 6), 0.5, k15);\n      }\n      share = mix(smoothstep(t - soft, t + soft, lookAt_(2, LOOK2_, q, 5) * 0.75 + low * 0.25), share, k38);\n    }\n'],
  ['    let g: f32 = mix(0.5 * lookAt_(2, LOOK2_, q, 5) + 0.5 * lookAt_(3, LOOK3_, q, 6), 0.6 * lookAt_(3, LOOK3_, q, 6) + 0.4 * lookAt_(11, LOOK11_, q, 41), m.y);\n    closed = mix(1.0 - smoothstep(m.z - 0.02, m.z + 0.02, g), smoothstep(0.17, 0.83, m.z), fades(px, 20.0));\n',
   '    let k20: f32 = fades(px, 20.0);\n    closed = smoothstep(0.17, 0.83, m.z);\n    if (k20 < 1.0) {\n      let low: f32 = lookAt_(3, LOOK3_, q, 6);\n      var g: f32 = 0.0;\n      if (m.y < 1.0) {\n        g = 0.5 * lookAt_(2, LOOK2_, q, 5) + 0.5 * low;\n      }\n      if (m.y > 0.0) {\n        g = mix(g, 0.6 * low + 0.4 * lookAt_(11, LOOK11_, q, 41), m.y);\n      }\n      closed = mix(1.0 - smoothstep(m.z - 0.02, m.z + 0.02, g), closed, k20);\n    }\n'],
  // (The planet as it is from afar, and its sea, asked of the module `planet` as the far land does: a near tile with none of it (programs.txt, `planet=no_planet`)
  // held all of it still, never run, and the card kept its places for it through the whole program: 1.3 ms of 5.6 on foot, 3 of 10 from 400 m up.)
  ['  if (planet > 0.0) {\n    if (!mapRead) {\n      d_ = normalize(v_way);\n      m_ = mapAt(d_, &w_);\n    }\n    gullyUp_ = d_;\n    var h: f32 = reliefAt(v_q, vec2f(m_.w * fr.u_land.y, ruggedAt(d_, m_)), px);\n    // (Its coasts finer than the mesh.)\n    h += overAt(d_, v_at.xz, m_, px);\n    landHigh_ = farHigh(v_at.y, h, world_.spacing_ / exp2(v_depth));\n    // (Its light the same as the near land\'s (starLitAt): only which land\'s colours and relief are drawn changes, no disc.)\n    c = mix(c, litGround(d_, v_q, h, n, px, home, m_, w_, -way, openOver_), planet);\n  }\n',
   '  if (planet > 0.0) {\n    c = farColours(c, n, px, home, way, openOver_, planet);\n  }\n', 'let kTop: f32 = groundPlanes(mesh).x;'],
  // (And the air before it from high up read from the far air's picture, as the far land's is: summed at each pixel instead, in eight steps, it took 2.8 ms of
  // 8 from 500 to 700 m up, where it is a few hundredths of what is seen.)
  ['    airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, 8, (select(-1.0, 1.0, (1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y)) >= 0.0) * mix(1.0, 1.7, abs((1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y))))), &through, &inAir);\n',
   '    if (fr.u_farAir.w > 0.5) {\n      airToSeen(way, off, v_at.y, &through, &inAir);\n    } else {\n      airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, 8, (select(-1.0, 1.0, (1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y)) >= 0.0) * mix(1.0, 1.7, abs((1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y))))), &through, &inAir);\n    }\n', 'let kTop: f32 = groundPlanes(mesh).x;'],
  // (The two rivers of the four points round a pixel left as they are kept, each unpacked where it is read: all of them unpacked at once, a hundred numbers were
  // held for each pixel within 220 m of a river: 0.1 to 0.26 ms of the 1.6 to 3.5 of the land's shape.)
  ['struct Four_ { u: array<vec4f, 2>, W: array<vec4f, 2>, t: array<vec4f, 2>, id: array<vec4u, 2>, runs: array<vec4u, 2>, lies: vec2f, at: vec2f }\n',
   '// Four points\' two rivers each as their slots are kept (slotPacked), told apart where one is read: unpacked all at once they were a hundred numbers held\n// for each pixel of the land, near a river or not.\nstruct Four_ { a: vec4u, b: vec4u, rest: vec4u, at: vec2f }\n', 'struct Four_ {'],
  ['fn fourAt(slot: i32, g_in: vec2f) -> Four_ {\n  var g = g_in;\n  var q: Four_;\n  g = clamp(g, vec2f(0.0), vec2f(32.0));\n  let i: vec2i = min(vec2i(g), vec2i(31));\n  q.at = g - vec2f(i);\n  let p0: vec3u = riversAt(slot, i);\n  let p1: vec3u = riversAt(slot, i + vec2i(1, 0));\n  let p2: vec3u = riversAt(slot, i + vec2i(0, 1));\n  let p3: vec3u = riversAt(slot, i + 1);\n  let a: vec4u = vec4u(p0.x, p1.x, p2.x, p3.x);\n  let b: vec4u = vec4u(p0.y, p1.y, p2.y, p3.y);\n  let rest: vec4u = vec4u(p0.z, p1.z, p2.z, p3.z) >> vec4u(u32(14));\n  for (var k: i32 = 0; k < 2; k++) {\n    let v: vec4u = select(b, a, k == 0);\n    q.W[k] = 0.25 * exp(vec4f((v >> vec4u(u32(11))) & vec4u(63u)) * 0.13808753568587606);\n    q.u[k] = sinh((vec4f(v & vec4u(2047u)) - 1024.0) * 0.008785138647396846) * q.W[k];\n    q.t[k] = (vec4f((v >> vec4u(u32(20))) & vec4u(7u)) - 3.0) / 3.0;\n    q.id[k] = ((v >> vec4u(u32(17))) & vec4u(7u)) | ((select(rest >> vec4u(u32(2)), rest, k == 0) & vec4u(3u)) << vec4u(u32(3)));\n    q.runs[k] = v >> vec4u(u32(30));\n  }\n  q.lies = vec2f(between_(vec4f((a >> vec4u(u32(23))) & vec4u(127u)), q.at), between_(vec4f((b >> vec4u(u32(23))) & vec4u(127u)), q.at)) / 63.0 - 1.0;\n  return q;\n}\n',
   'fn fourAt(slot: i32, g_in: vec2f) -> Four_ {\n  let g: vec2f = clamp(g_in, vec2f(0.0), vec2f(32.0));\n  let i: vec2i = min(vec2i(g), vec2i(31));\n  let p0: vec3u = riversAt(slot, i);\n  let p1: vec3u = riversAt(slot, i + vec2i(1, 0));\n  let p2: vec3u = riversAt(slot, i + vec2i(0, 1));\n  let p3: vec3u = riversAt(slot, i + 1);\n  return Four_(vec4u(p0.x, p1.x, p2.x, p3.x), vec4u(p0.y, p1.y, p2.y, p3.y), vec4u(p0.z, p1.z, p2.z, p3.z) >> vec4u(14u), g - vec2f(i));\n}\n\n// Whose they are: a point\'s first, its second.\nfn idsOf(v: vec4u, rest: vec4u) -> vec4u {\n  return ((v >> vec4u(17u)) & vec4u(7u)) | ((rest & vec4u(3u)) << vec4u(3u));\n}\n\nfn wideOf(v: vec4u) -> vec4f {\n  return 0.25 * exp(vec4f((v >> vec4u(11u)) & vec4u(63u)) * 0.13808753568587606);\n}\n\nfn offsOf(v: vec4u, W: vec4f) -> vec4f {\n  return sinh((vec4f(v & vec4u(2047u)) - 1024.0) * 0.008785138647396846) * W;\n}\n\nfn liesOf(q: Four_) -> vec2f {\n  return vec2f(between_(vec4f((q.a >> vec4u(23u)) & vec4u(127u)), q.at), between_(vec4f((q.b >> vec4u(23u)) & vec4u(127u)), q.at)) / 63.0 - 1.0;\n}\n', 'struct Four_ {'],
  ['fn riverIn(q: Four_, id: u32, off: f32, j: i32, apart: f32) -> River_ {\n  let a: vec4f = vec4f((q.id[0] == vec4u(id)));\n  let b: vec4f = vec4f((q.id[1] == vec4u(id))) * (1.0 - a);\n  var u: vec4f = a * q.u[0] + b * q.u[1];\n  var W: vec4f = a * q.W[0] + b * q.W[1];\n  var t: vec4f = a * q.t[0] + b * q.t[1];\n  let from_: vec4f = apart',
   'fn riverIn(q: Four_, id: u32, off: f32, j: i32, apart: f32) -> River_ {\n  if (id == 0u) {\n    return River_(vec4f(1e7, 0.0, 0.0, 0.0), 0.0, 0.0);\n  }\n  let first: vec4<bool> = idsOf(q.a, q.rest) == vec4u(id);\n  let has: vec4f = vec4f(first | (idsOf(q.b, q.rest >> vec4u(2u)) == vec4u(id)));\n  let v: vec4u = select(q.b, q.a, first);\n  let W0: vec4f = wideOf(v);\n  var u: vec4f = has * offsOf(v, W0);\n  var W: vec4f = has * W0;\n  var t: vec4f = has * ((vec4f((v >> vec4u(20u)) & vec4u(7u)) - 3.0) / 3.0);\n  let from_: vec4f = apart', 'struct Four_ {'],
  ['  let k: vec4f = (a + b) * step(',
   '  let k: vec4f = has * step(', 'struct Four_ {'],
  ['  if (id == 0u || n < 0.5) {',
   '  if (n < 0.5) {', 'struct Four_ {'],
  ['  let id0: u32 = q.id[0][j];\n  let id1: u32 = q.id[1][j];\n  if (id0 + id1 == 0u) {\n    return;\n  }\n  var one: River_ = riverIn(q, id0, q.u[0][j], j, apart);\n  var two: River_ = riverIn(q, select(id1, 0u, id1 == id0), q.u[1][j], j, apart);\n  var lies: vec2f = q.lies;\n',
   '  let mine: vec2u = vec2u(q.a[j], q.b[j]);\n  let id0: u32 = idsOf(q.a, q.rest)[j];\n  let id1: u32 = idsOf(q.b, q.rest >> vec4u(2u))[j];\n  if (id0 + id1 == 0u) {\n    return;\n  }\n  let offs: vec4f = offsOf(mine.xyxy, wideOf(mine.xyxy));\n  var one: River_ = riverIn(q, id0, offs.x, j, apart);\n  var two: River_ = riverIn(q, select(id1, 0u, id1 == id0), offs.y, j, apart);\n  var lies: vec2f = liesOf(q);\n', 'struct Four_ {'],
  ['    lies = mix(lies, p.lies, k);\n',
   '    lies = mix(lies, liesOf(p), k);\n', 'struct Four_ {'],
  ['    let runs: u32 = q.runs[i][j];\n',
   '    let runs: u32 = select(mine.y, mine.x, i == 0) >> 30u;\n', 'struct Four_ {'],
  // (The far planet's covers' tones, of those there are: each of the 32 read three times for either half of the planet, 0.1 ms of 5 from 12 km up.)
  ["\n// A cover's tone now (0 its plants, 1 its canopy, 2 its soil), north (h 0) or south (h 1).\n", `\n${THERE}// A cover's tone now (0 its plants, 1 its canopy, 2 its soil), north (h 0) or south (h 1).\n`],
  ['  let grass: vec3f = mix(tonesOf(32, 0), tonesOf(0, 0), north);\n  let leaf: vec3f = mix(tonesOf(32, 1), tonesOf(0, 1), north);\n  let soil0_: vec3f = mix(tonesOf(32, 2), tonesOf(0, 2), north);\n',
   '  tonesHere(north);\n  let grass: vec3f = tonesNow_[0];\n  let leaf: vec3f = tonesNow_[1];\n  let soil0_: vec3f = tonesNow_[2];\n'],
  // (The far air's picture: its light and what it lets through drawn at once, a layer each: draw/shaders/pass/air.wgsl.)
  ['  let lets: bool = p.y >= 1280;\n  let row: i32 = select(p.y, p.y - 1280, lets);\n', '  let row: i32 = p.y;\n'],
  ['  o = vec4f(select(light / max(fr.u_farAir.z, 1e-6), through, lets), 1.0);\n}\n\nvar<private> o: vec4f;\n',
   '  o = vec4f(light / max(fr.u_farAir.z, 1e-6), 1.0);\n  lets_ = vec4f(through, 1.0);\n}\n\nvar<private> o: vec4f;\nvar<private> lets_: vec4f;\n'],
  ['  let at0: vec2f = vec2f(round_, (h0 * 64.0 + k) / 2560.0);\n  let at1: vec2f = at0 + vec2f(0.0, 64.0 / 2560.0);\n  *light = fr.u_farAir.z * mix(look_u_farAirs(at0, 0.0).xyz, look_u_farAirs(at1, 0.0).xyz, h - h0);\n  *through = mix(look_u_farAirs(at0 + vec2f(0.0, 0.5), 0.0).xyz, look_u_farAirs(at1 + vec2f(0.0, 0.5), 0.0).xyz, h - h0);\n',
   '  let at0: vec2f = vec2f(round_, (h0 * 64.0 + k) / 1280.0);\n  let at1: vec2f = at0 + vec2f(0.0, 64.0 / 1280.0);\n  *light = fr.u_farAir.z * mix(look_u_farAirs(at0, 0).xyz, look_u_farAirs(at1, 0).xyz, h - h0);\n  *through = mix(look_u_farAirs(at0, 1).xyz, look_u_farAirs(at1, 1).xyz, h - h0);\n'],
];
// The crowns of a place's covers seen from afar, one cover after another of those there are: today's writes each of the eleven out, and the card held its places
// for all of them (0.2 ms from 12 km up, 0.15 over wooded slopes). The same sums.
const CROWNS = `// How much there is of a cover that has crowns, by their order in their tables; past them, of those that have the broad woods' (cover.ts).
fn crownShare(k: i32) -> f32 {
  switch (k) {
    case 0: { return cw3_; }
    case 1: { return cw4_; }
    case 2: { return cw7_; }
    case 3: { return cw8_; }
    case 4: { return cw20_; }
    case 5: { return cw21_; }
    case 6: { return cw22_; }
    case 7: { return cw23_; }
    case 8: { return cw25_; }
    case 9: { return cw29_; }
    default: { return cw16_ + cw24_ + cw26_ + cw27_ + cw31_; }
  }
}
fn crownsHere(firs: f32, groves: f32, fine: f32) -> vec3f {
  var tree: vec3f = vec3f(0.0);
  var bloom: vec3f = vec3f(0.0);
  var all_: f32 = 0.0;
  var fir: f32 = 0.0;
  var blooms: f32 = 0.0;
  // (One cover after another of those there are, a bit each: one or two at nearly every place.)
  var left: u32 = select(0u, 1u, cw3_ > 0.0) | select(0u, 2u, cw4_ > 0.0) | select(0u, 4u, cw7_ > 0.0) | select(0u, 8u, cw8_ > 0.0) | select(0u, 16u, cw20_ > 0.0)
    | select(0u, 32u, cw21_ > 0.0) | select(0u, 64u, cw22_ > 0.0) | select(0u, 128u, cw23_ > 0.0) | select(0u, 256u, cw25_ > 0.0) | select(0u, 512u, cw29_ > 0.0)
    | select(0u, 1024u, cw16_ + cw24_ + cw26_ + cw27_ + cw31_ > 0.0);
  while (left != 0u) {
    let k: i32 = i32(firstTrailingBit(left));
    left &= left - 1u;
    let w: f32 = crownShare(k);
    let cover: i32 = select(k, 1, k == 10);
    let s: f32 = select(firsBy(select(clamp(firs, 0.04, 0.96), 0.9, cover == 0), groves, fine), fr.u_coverFirs[cover].x, cover > 1);
    let b_: vec3f = coverCrown(cover, 0);
    let c_: vec3f = coverCrown(cover, 1);
    tree += w * ((1.0 - s) * b_ * b_ + s * c_ * c_);
    fir += w * s;
    all_ += w;
    if (k < 10) {
      let b: vec4f = coverBloom(cover);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  crownedBy_ = all_;
  all_ = max(all_, 1e-4);
  firs_ = fir / all_;
  // (Their light's mean, as among's: summed as their squares.)
  crown_ = tree / all_;
  crown_ = sqrt(mix(crown_, bloom / max(blooms, 1e-4), blooms / all_));
  return crown_;
}
`;
export const leant = (text) =>
  HIGH.reduce((t, [was, now, only]) => (t.includes(now) || (only && !t.includes(only)) ? t : t.replace(was, now)), text)
    // (The ball a way down ends on lies 100 m under the gate's ground: an eye lower than that met it nowhere, its ways went on through the planet, and
    // the air under its horizon was read ten times too bright (2.0 for 0.2, world 66 at -48.40, -8.22). As far under the eye there; over the gate, as it was.)
    .replaceAll(', world_.globeUnder_)', ', world_.globeUnder_ + min(fr.u_globe.y, 0.0))')
    .replaceAll('select(-1.7, 1.7, fr.u_globe.y < fr.u_airs.z)', leanOf('fr.u_globe.y'))
    .replaceAll('select(-1.7, 1.7, length(o) - 1.0 < fr.u_airs.z)', leanOf('(length(o) - 1.0)'))
    .replaceAll('select(-1.7, 1.7, inside)', leanOf('(length(o) - 1.0)'))
    .replace(/fn crownsHere\([^]*?\n\}\n/, (was) => (was.includes('let some: f32') ? CROWNS : was))
    // (How far each pixel of the land is, a layer of its own, and what found its edges by it: read by nobody since those are smoothed over the frames
    // (2026-12-20), and 0.6 to 0.9 ms of each frame to write at 2560x1440.)
    .replace('  gw = bitcast<u32>(gl_FragCoord.w);\n', '')
    .replace('\nvar<private> gw: u32;\n', '')
    .replace(/var<private> top_: vec2i;\n[^]*?(?=\/\/ \(Its footprint)/, '')
    .replace(/const RING1: [^]*?(?=\/\/ How dense its rings are)/, '')
    // (The gate's water stirred by whatever is in it, by a touch's own waves: draw/shaders/stirred.wgsl; the owner, 2026-12-25.)
    .replace('//! uses: horizon, made/blocks, made/crowns, made/flora\n\nfn main_() {\n  let p: vec2f = v_p_horizon;', '//! uses: horizon, made/blocks, made/crowns, made/flora, stirred\n\nfn main_() {\n  let p: vec2f = v_p_horizon;')
    .replace('let touch: vec4f = touchedAt(p, &raised);', 'let touch: vec4f = touchedAt(p, &raised) + stirredAt_(p);')
    // (The stars that stream out of the slit go out one after another as they become fewer, not all of them fainter: the owner, 2026-12-25.)
    .replace('trp.u_stream * smoothstep(0.0, 0.5, trp.u_since - 3.0) * 0.6', 'smoothstep(0.7 * h2.x, 0.7 * h2.x + 0.3, trp.u_stream) * smoothstep(0.0, 0.5, trp.u_since - 3.0) * 0.6');

if (process.argv[1] && resolve(process.argv[1]) === resolve(import.meta.filename)) {
  const root = resolve(import.meta.dirname, '../..');
  let changed = 0;
  for (const dir of [join(root, 'draw/shaders/made'), join(root, 'world/rules/made')])
    for (const f of readdirSync(dir).filter((f) => f.endsWith('.wgsl'))) {
      const was = readFileSync(join(dir, f), 'utf8');
      const now = leant(was);
      if (now !== was) {
        writeFileSync(join(dir, f), now);
        changed++;
      }
    }
  console.log(`${changed} files changed`);
}
