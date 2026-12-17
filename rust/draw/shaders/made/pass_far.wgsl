// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, craters, fires, kit, made/airFar, made/airNear, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/lamps, made/light, made/look, made/nearWaterPaint, made/pieces, made/rivers, relief, world

var<private> v_at: vec3f;

// Its slopes' places (terrain.ts SLOPES): its slot, its parent's (-1: none), where it lies in its parent; its grid point and how far it has turned
// into its parent; its grid's way along (the gate's land's frame: its slopes' frame, terrain.ts slopeFrame).
var<private> v_slots: vec4i;

fn main_() {
  var n: vec3f = normalize(v_out);
  var c: vec3f = v_color;
  let off: f32 = length(v_rel);
  let px: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  let q_: vec3f = v_q;
  fireMask_ = v_fires;
  ownClimate();
  // (What the land is, rock or soil by how steep: by its mesh's slopes, as it was; the finer ones light it only.)
  var mesh: vec3f = n;
  // (Its patch's slopes, kept at twice its mesh's resolution, as far as it has turned into its parent its parent's: docs/PLANET_TERRAIN_PLAN.md
  // phase 7, terrain.ts patchSlopes and slopeOf.)
  // (How far along its piece a pixel goes: its rivers' width in it. Taken before any branch.)
  let ab_: vec4f = vec4f(dpdx(v_abk.xy), dpdy(v_abk.xy));
  if (v_slots.x >= 0) {
    var s: vec4f = slopesAt(v_slots.x, 2.0 * v_abk.xy);
    if (v_slots.y >= 0 && v_abk.z > 0.0) {
      let craters: vec2f = pieceCraters_;
      let water: vec4f = pieceWater_;
      s = mix(s, slopesAt(v_slots.y, vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z);
      pieceCraters_ = mix(craters, pieceCraters_, v_abk.z);
      pieceWater_ = mix(water, pieceWater_, v_abk.z);
    }
    if (riversBy_) {
      riversOver(v_slots.x, v_abk.xy, select(-1, v_slots.y, v_abk.z > 0.0), 0.5 * (vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z, ab_.xy, ab_.zw, world_.spacing_ / exp2(v_depth));
    }
    let d: vec3f = normalize(v_way);
    let e1: vec3f = normalize(v_along - d * dot(d, v_along));
    let e2: vec3f = cross(d, e1);
    let back_: mat3x3f = transpose(fr.u_origin);
    n = normalize(back_ * carried(s.x * e1 + s.y * e2 + sqrt(max(0.0, 1.0 - dot(s.xy, s.xy))) * d, d, fr.u_origin[1]));
    mesh = normalize(back_ * carried(s.z * e1 + s.w * e2 + sqrt(max(0.0, 1.0 - dot(s.zw, s.zw))) * d, d, fr.u_origin[1]));
  }
  var mapRead: bool = false;
  var d_: vec3f = vec3f(0.0, 1.0, 0.0);
  var m_: vec4f = vec4f(0.0);
  var w_: vec4f = vec4f(0.0);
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
      mapRead = true;
      m_ = mapAt(d_, &w_);
      let up: vec2f = vec2f(m_.w * fr.u_land.y, ruggedAt(d_, m_));
      let over_: f32 = m_.x;
      // (Its crests as its climate rounds them, as its mesh has them: relief.ts FORMED.)
      formBy(m_.y, m_.z, k_.y);
      // (Along the chart's x and z there.)
      let ex: vec3f = carried(fr.u_origin[0], fr.u_origin[1], d_) * e;
      let ez: vec3f = carried(fr.u_origin[2], fr.u_origin[1], d_) * e;
      let g: f32 = 0.44 * spacing;
      // (As the pixel sees it and as its mesh has it, its lattices read once for both: relief.ts reliefSlopes.)
      var hs: array<vec2f, 3> = array<vec2f, 3>(vec2f(0.0), vec2f(0.0), vec2f(0.0));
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
  var t1_: f32;
  if (waterKept()) {
    t1_ = sealess(pieceWater_.w);
  } else {
    t1_ = 0.0;
  }
  sealess_ = t1_;
  // (Its covers after its slopes, by its big forms' (mesh): the same seen from any distance, docs/land-up-close-plan/10 R1.)
  // (A world without water's high ground and plains told by its ground under its craters: cover.ts craterUnder_, as land.ts craterHeight.)
  if (isDry() > 0.5 && world_.craterRule_.x > 0.0) {
    // (Only where its height is near the one that parts its high ground from its plains: cover.ts craterNear.)
    if (craterNear(v_at.y - fr.u_land.x)) {
      craterUnder_ = pieceCraters_.x;
    }
    // (Its fresh craters' ground bright, an airless world's alone: relief.ts craterFresh, rule 2.11. Both as its pieces keep them, made once each
    // (terrain.ts CRATERS_KEPT_GLSL); from 3 km up worked out here, the smallest, a few pixels there, finer than its pieces keep them.)
    craterFresh_ = pieceCraters_.y;
  }
  coversHere(q_, v_at.y, mesh, px);
  // (Its ground by its lakes, its rivers and its salt: nearWaterPaint.ts. How fast its depth changes taken where every pixel takes it.)
  let dDeep_: f32 = fwidth(pieceWater_.x);
  if (waterKept()) {
    groundByWater(q_, px, dDeep_, mesh.y);
  }
  if (burns()) {
    groundByFire(px);
  }
  let way: vec3f = normalize(v_rel);
  // (Its light here, at its own height and its own star's height: the same as the planet's far off, globeGlsl.ts starLitAt.)
  var from_: vec3f;
  var t2_: vec3f;
  var t3_: vec3f;
  starLitAt(normalize(v_way), v_at.y, &t2_, &t3_, &from_);
  landDirect_ = t2_;
  landAmbient_ = t3_;
  // (The way to the eye there, as its ground has its axes.)
  let look_: vec3f = carried(fr.u_eyeTurn * -way, normalize(v_way), fr.u_chart[1]) * fr.u_chart;
  landGround_ = fr.u_around * (landDirect_ * max(from_.y, 0.0) + landAmbient_);
  let facing: f32 = dot(n, from_);
  // (Level ground lit as it faces the light, as all else: a low sun lights it little, and the eye opens for it, as for the sky. Before, it had the
  // light as it was whatever the sun's height, what was turned to a low sun more of it: docs/real-sky-plan/05 phase 2.)
  let level: f32 = 1.0;
  var t5_: f32;
  if (v_kind == 6) {
    t5_ = min(1.7, max(0.0, facing) / level);
  } else {
    var t4_: f32;
    if (v_kind == 4) {
      t4_ = (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45));
    } else {
      t4_ = (0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012)) * min(1.6, 0.85 / max(level, 0.4));
    }
    t5_ = t4_;
  }
  var lit: f32 = t5_;
  // (One light at every distance, docs/land-up-close-plan/10-one-ground-at-every-distance.md R2: its big forms (mesh, terrain.ts BIG_FORMS) in the far
  // land's bands, what is finer (its slopes near, the relief a pixel sees far) softly over them, as steep as the bands are on the whole: nothing
  // switches as one nears it. Before, the ground within some 300 m had a light of its own, plain, crossfaded into the bands. Its shadows the
  // sun's maps' near and its own far, its sky dimmed under the trees near: ground_, as before.)
  let ground_: f32 = 1.0 - smoothstep(fr.u_nearGround.y, fr.u_nearGround.y * 1.25, off);
  // (By its star's way there, not the eye's: on a small moon 400 km off it stands 12 degrees higher or lower, and the country round the eye was lit past the
  // day's edge, a bright disc on the land: seen flying down to one, 2026-12-15.)
  let big_: f32 = dot(mesh, from_);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, 0.050) + 0.3 * tone(big_ - 0.5, 0.050) + 1.10 * (facing - big_)) * min(1.5, 0.75 / max(level, 0.45));
  // (An airless world from high up lit as its dust is, as the ball the other pages draw of it (globeGlsl.ts dustLit, docs/real-sky-plan/11 phase 5).)
  if (fr.u_dust.z > 0.0) {
    lit = mix(lit, dustLit(big_, dot(mesh, look_), acos(clamp(dot(from_, look_), -1.0, 1.0))), fr.u_dust.z);
  }
  var sky: f32 = select(1.0, 0.92 + 0.14 * n.y, v_kind == 1);
  // (The ground: its fine colours near, the far land's beyond, their mean the same (R1), by its big forms' normal (mesh).)
  {
    let nrm: vec3f = mesh;
    crownUp_ = clamp(look_.y, 0.0, 1.0);
    basesAt(q_, nrm, off, px);
    let wood: f32 = 0.0;
    if (off > fr.u_nearGround.x) {
      let far_: f32 = smoothstep(fr.u_nearGround.x, fr.u_nearGround.y, off);
      c = mix(c, farLand(q_, off, clamp(dot(nrm, look_), 0.0, 1.0)), far_);
      canopy_ *= far_;
      floor_ *= far_;
    }
    sky *= 1.0 - 0.28 * wood;
    // (Its fresh craters' ground, as bright as it is young: relief.ts craterFresh.)
    c *= 1.0 + 0.50 * craterFresh_;
  }
  let dryLit_: f32 = lit;
  // (Its water over it, level: nearWaterPaint.ts.)
  if (waterKept() && waterK_ + dampK_ + filmK_ > 0.0) {
    c = waterOver(c, q_, v_at.y, px);
    lit = mix(lit, dryLit_, max(waterK_, filmK_));
  }
  // (Its lava, its ash, its springs: firePaint.ts.)
  if (burns() && (fireYears_ < 1e8 || fireAsh_ > 0.0 || fireField_ > -20.0 || fireMolten_ > -90.0)) {
    c = fireOver(c, px);
  }
  // What stands in the way of the light.
  var open_: f32 = 1.0;
  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  open_ *= landOpen(v_rel, n);
  // (Its woods' floor in their shade, where no map of the sun's has it.)
  let openOver_: f32 = open_;
  if (floor_ > 0.0) {
    open_ *= 1.0 - shadeOnFloor(crownsC_, dot(mesh, from_)) * (1.0 - select(0.0, ground_ * mapped_, ground_ > 0.0));
  }
  var light: vec3f = landAmbient_ * sky + landDirect_ * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  var through: f32 = max(dot(way, fr.u_sunTo), 0.0);
  light += landDirect_ * open_ * v_thin * 0.75 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  // (The land's by its own colour there, the ground round it as its own: a snowfield's white, a meadow's green. Before, the gate's grass's
  // everywhere, and a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  // (Its light on level ground, as much as it faces the ground: light.ts groundLight. Before, the colour as it is shown, three times what it reflects.)
  light += reflects(c) * (landDirect_ * max(from_.y, 0.0) + landAmbient_) * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  // (Its woods their trees' light, what they shade of one another where no map of the sun's has it: nothing changes where they end.)
  if (canopy_ > 0.0) {
    crownLit_ = crownLight(-look_, from_, openOver_ * mix(crownsLit(mesh, min(1.0, crownsC_), look_, from_), 1.0, select(0.0, ground_ * mapped_, ground_ > 0.0)));
    light = mix(light, crownLit_, canopy_);
  }
  let own_: vec3f = c;
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  if (v_kind == 3) {
    c = stone(v_at, fr.u_eyeAt, reflects(c), n, open_, 1.0);
  } else if (v_kind == 2) {
    c = person(n, -way, fr.u_ambient + fr.u_direct, open_);
  } else {
    c = reflects(c) * light;
  }
  if (fr.u_albedo > 0.5) {
    c = own_;
  }
  // Elsewhere on the planet, and from high up: its own seas and climates (globeGlsl.ts), as the sky's shader has them beyond.
  // (By where it is, never by how high the eye is: docs/PLANET_TERRAIN_PLAN.md phase 4. Its sea, wherever it is.)
  // (The near land's country round where the chart is centred, the gate's near it: one walks in it wherever one is, docs/PLANET_TERRAIN_PLAN.md phase 6.)
  let middle_: vec3f = fr.u_origin[1];
  let home: f32 = 1.0 - smoothstep(210000.0, 400000.0, world_.R_ * angleOf(length(cross(normalize(v_way), middle_)), dot(normalize(v_way), middle_)));
  // (From high up, where a pixel is some hundreds of metres, the planet's own colours, lit as the near land is: no disc of the gate's country seen from space.)
  // (Under its sea's level: its sea, but in a hollow that does not reach.)
  let planet: f32 = max(max(1.0 - home, (1.0 - step(fr.u_land.x + 0.5, v_at.y)) * (1.0 - sealess_)), smoothstep(300.0, 3000.0, px));
  if (planet > 0.0) {
    if (!mapRead) {
      d_ = normalize(v_way);
      m_ = mapAt(d_, &w_);
    }
    var h: f32 = reliefAt(v_q, vec2f(m_.w * fr.u_land.y, ruggedAt(d_, m_)), px);
    // (Its coasts finer than the mesh.)
    h += overAt(d_, v_at.xz, m_, px);
    landHigh_ = v_at.y;
    // (Its light the same as the near land's (starLitAt): only which land's colours and relief are drawn changes, no disc.)
    c = mix(c, litGround(d_, v_q, h, n, px, home, m_, w_, -way, open_), planet);
  }
  if (fr.u_albedo > 0.5) {
    o = vec4f(c, 1.0);
    return;
  }
  // (The star in its water, as in the sea: globeGlsl.ts litGround.)
  // (And a salt flat's film of still water, as much of the sky as its slant gives back: its light all round, no air being dead calm.)
  if (filmK_ > 0.0) {
    c = mix(c, landAmbient_, filmK_ * (1.0 - planet) * (0.12 + 0.8 * pow(1.0 - clamp(-way.y, 0.0, 1.0), 5.0)));
  }
  if (waterK_ + filmK_ > 0.0 && from_.y > 0.0) {
    let half_: vec3f = normalize(look_ + from_);
    let shine: f32 = max(half_.y, 1e-4);
    let reflected: f32 = 0.02 + 0.98 * pow(1.0 - max(dot(look_, half_), 0.0), 5.0);
    c += max(waterK_ * (1.0 - min(iceK_, 1.0)), filmK_) * (1.0 - planet) * reflected * open_ * landDirect_ * from_.y * (6.1 * pow(shine, 90.0) + 56.8 * pow(shine, 900.0));
  }
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(min(own_, vec3f(1.0))) * lampsOn_2(v_at, v_rel, n, 0.6 * v_thin);
  // (What is molten, as bright as it is; what it lights: firePaint.ts.)
  c += fireGlow_ * (1.0 - planet);
  // (The mist of its valleys is the gate country's, not the sea's.)
  var through_: vec3f;
  let v_air: vec4f = airAt(v_at, way, off, home, &through_);
  let v_shine: vec4f = vec4f(through_, 1.0);
  let lin_: vec3f = c;
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine.xyz + v_air.xyz);
  if (fr.u_globe.x > 0.0) {
    var through: vec3f;
    var inAir: vec3f;
    let to: vec3f = fr.u_frame * way;
    // (From where the way comes into the air, from above it: from orbit, all of its steps in the air.)
    let into: f32 = max(0.0, meets(fr.u_frame[1], to, fr.u_airs.z).x);
    airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, 8, select(-1.7, 1.7, fr.u_globe.y < fr.u_airs.z), &through, &inAir);
    // (The land as it is lit, what the air lets through of its light and what it adds, through the eye's curve at once: docs/real-sky-plan/05 phase 3.
    // Before, its colour seen through the air greyed, the air's light laid over as a screen.)
    // (The gate's light and the flashlight's in it, before its curve as the star's.)
    c = mix(c, asSeen(lin_ * through + fr.u_globe.z * inAir), fr.u_globe.x);
  }
  if (fr.u_tintLevels > 0.0) {
    c = mix(c, clamp(abs(fract(v_depth / 6.0 + vec3f(0.0, 2.0, 1.0) / 3.0) * 6.0 - 3.0) - 1.0, vec3f(0.0), vec3f(1.0)), 0.5);
  }
  if (fr.u_gridShown > 0.0 && v_slots.x >= 0) {
    let g_: vec2f = abs(fract(v_abk.xy + 0.5) - 0.5) / max(fwidth(v_abk.xy), vec2f(1e-6));
    let e_: vec2f = min(v_abk.xy, 32.0 - v_abk.xy) / max(fwidth(v_abk.xy), vec2f(1e-6));
    c = mix(c, vec3f(0.02), 0.45 * (1.0 - clamp(min(g_.x, g_.y), 0.0, 1.0)));
    c = mix(c, vec3f(0.9, 0.2, 0.1), 1.0 - clamp(min(e_.x, e_.y) - 0.5, 0.0, 1.0));
  }
  o = vec4f(dithered(c), 1.0);
}

var<private> o: vec4f;

var<private> mapped_: f32 = 0.0;

// The far land's colour: woods, with the tops of their trees, and meadows; higher, bare rock, then snow where it can lie: as its place's climate has them
// so high (land.ts woodedAt, its trees).
fn farLand(q: vec3f, off: f32, up: f32) -> vec3f {
  let p: vec2f = v_at.xz;
  let px: f32 = max(length(fwidth(p)), 0.01);
  // (Their tops: lumps, lost as they get too small to see.)
  let tops: f32 = tops_;
  let groves: f32 = lookAt_(13, LOOK13_, q, 43);
  let small: f32 = 1.0 - smoothstep(12.0, 50.0, px);
  let lumps: f32 = 0.85 + 0.3 * mix(0.5, tone(tops - 0.5, 0.03), 1.0 - smoothstep(2.0, 9.0, px));
  let stone: vec3f = stone_;
  // (By its covers there, their tones now: cover.ts. The woods as the near land and the planet have them, turf.ts woodsAt, where its cover is woods.)
  // (Where its trees are drawn, their floor between them, as the ground at one's feet has it: forest.ts crownsShown, floorShare.)
  let stood_: f32 = standsC_;
  let woods: f32 = crownsShown(stood_ * crownsC_, up, off);
  woods_g = woods;
  floor_ = floorShare(stood_ * crownsC_, soil_);
  let open: vec3f = among(among(meadow_, soilC_, soil_), fr.u_floor, floor_);
  // (Its trees' own colour, all their crowns together, as they are seen from there: canopy.ts; they stand on it as far as they are drawn.)
  crownNorth_ = north_;
  var c: vec3f = among(open, crownsHere(firsC_, groves, small, leafC_) * lumps, woods);
  c = mix(c, stone, cw1_);
  c = mix(c, fr.u_snow, cw0_);
  // (Snow lying in its cold season, where its warmth now is under freezing: less of it seen on its woods' canopy.)
  let lies_: f32 = snowNow_ * mix(1.0, 0.55, woods);
  c = mix(c, fr.u_snow * 0.97, lies_);
  canopy_ = woods * (1.0 - cw1_) * (1.0 - cw0_) * (1.0 - lies_) * (1.0 - lines_.x) * (1.0 - lines_.y);
  c = mix(c, stone, lines_.x);
  return mix(c, fr.u_snow, lines_.y);
}
