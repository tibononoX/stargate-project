// Made from the game's shaders by tools/today/modules.mjs.
//! uses: apart, bound, craters, falls, falls/lamps, falls/shade, falls/suns, fires, ground/lake_flat, ice, kit, made/airFar, made/airNear, made/blocks, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/inputs, made/look, made/nearWaterPaint, made/pieces, planet, rockWalls, shed, slabsSeen, world

var<private> v_at: vec3f;

fn main_() {
  fromG();
  var n: vec3f = normalize(v_out);
  var c: vec3f = v_color;
  let off: f32 = length(v_rel);
  let px: f32 = max(g_L * 0.7, 0.0005);
  // (A pixel there as wide as it is straight across, however slanted what it lies on: rockWalls.wgsl `rockWall_`. Its way changes from a pixel to the next, taken before any branch.)
  let across_: f32 = 0.7 * off * length(fwidth(v_rel / max(off, 1e-6)));
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  let q_: vec3f = v_q;
  ownClimate();
  // (What the land is, rock or soil by how steep: by its mesh's slopes, as it was; the finer ones light it only.)
  let mesh: vec3f = n;
  // (Its slopes' normal, G's.)
  n = g_n;
  farSteepWide(n);
  let mapRead: bool = false;
  var d_: vec3f = vec3f(0.0, 1.0, 0.0);
  var m_: vec4f = vec4f(0.0);
  var w_: vec4f = vec4f(0.0);
  var t1_: f32;
  iceHigh_ = v_at.y;
  if (waterKept()) {
    iceRead(own_.y, n);
    own_.x += iceEdge_(v_q, v_at.xz, px, own_.x - fr.u_land.z * v_at.y);
    t1_ = sealess(pieceWater_.w);
  } else {
    iceFalls_ = iceSteep_(n);
    t1_ = 0.0;
  }
  sealess_ = t1_;
  wallHere_ = rockTold_(v_at.xz, px, across_, n);
  if (wallHere_ <= 0.0) {
    wallHere_ = slabSeen_(v_q, normalize(v_way), px);
  }
  // (Its covers after its slopes, by its big forms' (mesh): the same seen from any distance, docs/land-up-close-plan/10 R1.)
  // (A world without water's high ground and plains told by its ground under its craters: cover.ts craterUnder_, as land.ts craterHeight.)
  if (isDry() > 0.5 && world_.craterRule_.x > 0.0) {
    // (Only where its height is near the one that parts its high ground from its plains: cover.ts craterNear.)
    if (craterNear(v_at.y - fr.u_land.x)) {
      let dc_: vec3f = normalize(v_way);
      var wc_: vec4f;
      craterUnder_ = cratersOf2(v_q, dc_, mapAt(dc_, &wc_).x, px, px, 3, false).x * smoothstep(20.0, 50.0, world_.R_ * angleOf(length(dc_.xz), dc_.y));
    }
    // (Its fresh craters' ground bright, an airless world's alone: relief.ts craterFresh, rule 2.11. Both as its pieces keep them, made once each
    // (terrain.ts CRATERS_KEPT_GLSL); from 3 km up worked out here, the smallest, a few pixels there, finer than its pieces keep them.)
    if (world_.craterRule_.y < 1e-3) {
      let dc_: vec3f = normalize(v_way);
      var wc_: vec4f;
      let far_: vec4u = fetch_u_onceN(vec2i(gl_FragCoord.xy), 0);
      craterFresh_ = bitcast<f32>(select(fetch_u_g(vec3i(vec2i(gl_FragCoord.xy), 1), 0).y, far_.y, far_.x != 0u));
    }
  }
  finerHere(v_q, px, mesh, n);
  coversHere(q_, v_at.y + finerRise_, finerN_, px, normalize(v_way));
  // (Its ground by its lakes, its rivers and its salt: nearWaterPaint.ts. How fast its depth changes taken where every pixel takes it.)
  let dDeep_: f32 = waterStep_();
  if (waterKept()) {
    groundByWater(q_, px, dDeep_, mesh.y);
  }
  if (burns()) {
    groundByFire(px);
  }
  let way: vec3f = normalize(v_rel);
  // (Its light here, at its own height and its own star's height: the same as the planet's far off, globeGlsl.ts starLitAt.)
  var falls_: Falls_ = fallsAt_(normalize(v_way), v_at.y);
  let from_: vec3f = falls_.to;
  // (The way to the eye there, as its ground has its axes.)
  let look_: vec3f = carried(fr.u_eyeTurn * -way, normalize(v_way), fr.u_chart[1]) * fr.u_chart;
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
  let bands_: f32 = bandsOver(big_, from_.y, px);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, bands_) + 0.3 * tone(bands_ - 0.18, 0.050) + 0.3 * tone(bands_ - 0.5, 0.050) + 1.10 * (facing - max(bands_, 0.0))) * min(1.5, 0.75 / max(level, 0.45));
  // (An airless world from high up lit as its dust is, as the ball the other pages draw of it (globeGlsl.ts dustLit, docs/real-sky-plan/11 phase 5).)
  if (fr.u_dust.z > 0.0) {
    lit = mix(lit, dustLit(big_, dot(mesh, look_), acos(clamp(dot(from_, look_), -1.0, 1.0))), fr.u_dust.z);
  }
  var sky: f32 = select(1.0, 0.92 + 0.14 * n.y, v_kind == 1);
  // (How closed the crowns are over it, with the new light: `underCrowns_`.)
  var under_: f32 = 0.0;
  // (The ground: its fine colours near, the far land's beyond, their mean the same (R1), by its big forms' normal (mesh).)
  {
    let nrm: vec3f = mesh;
    crownUp_ = clamp(look_.y, 0.0, 1.0);
    basesAt(q_, nrm, grassOff_(off), px);
    let wood: f32 = 0.0;
    if (off > fr.u_nearGround.x) {
      let far_: f32 = smoothstep(fr.u_nearGround.x, fr.u_nearGround.y, off);
      c = mix(c, farLand(q_, off, clamp(dot(nrm, look_), 0.0, 1.0)), far_);
      canopy_ *= far_;
      floor_ *= far_;
    }
    under_ = shutOver_(v_at.xz, 0.0, 0.0, floor_);
    // (Its fresh craters' ground, as bright as it is young: relief.ts craterFresh.)
    c *= 1.0 + 0.50 * craterFresh_;
    c = farMosaic(c, nearWay_, px, max(wood, woods_g));
  }
  let dryLit_: f32 = lit;
  // (Its water over it, level: nearWaterPaint.ts.)
  if (waterKept() && waterK_ + dampK_ + filmK_ > 0.0) {
    c = waterOver(c, q_, v_at.xz, v_at.y, px);
    c = lakeIce_(c, v_at.xz, v_rel, px);
    lit = lakeLit_(mix(lit, dryLit_, max(waterK_ * (1.0 - sunk_), filmK_)), lakeK_ * lakeSnow_, from_, px);
  }
  if (waterKept()) {
    c = meresOver(c, v_at.y, world_.spacing_ / exp2(v_depth));
    lit = mix(lit, dryLit_, meresK_);
  }
  // (Its lava, its ash, its springs: firePaint.ts.)
  if (burns() && (fireYears_ < 1e8 || fireAsh_ > 0.0 || fireField_ > -20.0 || fireMolten_ > -90.0)) {
    c = fireOver(c, px);
  }
  // What stands in the way of the light.
  var open_: f32 = wideOpen_(v_at, max(floor_, canopy_));
  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  var hills_: f32 = 1.0;
  if (waterKept() && !drowned() && sealess_ <= 0.0 && v_at.y < fr.u_land.x + 0.5) {
    hills_ = seaOpen(v_rel, normalize(normalize(v_way) * fr.u_eyeFrame));
  } else {
    hills_ = landFaced_(v_rel + iceOver_(normalize(v_rel)), n, normalize(v_way));
  }
  iceHills_ = hills_;
  hills_ *= iceSunned_();
  open_ *= hills_;
  let under: Falls_ = underCrowns_(falls_, under_, hills_);
  // (Its woods' floor in their shade, where no map of the sun's has it.)
  let openOver_: f32 = open_;
  if (floor_ > 0.0) {
    open_ *= 1.0 - shadeOnFloor(crownsC_, dot(mesh, from_));
  }
  // (The sunlit ground round it lights what is turned to it, by its own colour there: a snowfield's white, a meadow's green. Before, the gate's grass's everywhere, and
  // a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  var light: vec3f = plainLit_(under, sky, lit, open_, reflects(c) * levelLit_(falls_), n.y) + besideLand_(v_at, n) * (sky * (1.0 - 0.75 * under_));
  // (Its woods their trees' light, what they shade of one another where no map of the sun's has it: nothing changes where they end.)
  if (canopy_ > 0.0) {
    crownLit_ = crownLight(falls_, -look_, openOver_ * crownsLit(mesh, min(1.0, crownsC_), look_, from_));
    light = mix(light, crownLit_, canopy_);
  }
  light = iceDark_(light);
  let own_: vec3f = c;
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  c = reflects(c) * light;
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
  let planet: f32 = farShare(home, seaShare_(v_at.y, pieceWater_.x, length(v_rel)) * (1.0 - sealess_) * f32(!drowned()), px, normalize(v_way));
  if (planet > 0.0) {
    c = farColours(c, n, px, home, way, openOver_, planet);
  }
  if (fr.u_albedo > 0.5) {
    o = vec4f(c, 1.0);
    return;
  }
  c += (1.0 - planet) * iceGlow_(falls_, n, look_);
  // (The star in its water, as in the sea: globeGlsl.ts litGround.)
  // (And a salt flat's film of still water, as much of the sky as its slant gives back: its light all round, no air being dead calm.)
  if (lakeK_ > 0.0) {
    c = lakeShone_(c, look_, falls_.ambient, planet);
  }
  if (filmK_ > 0.0) {
    c = mix(c, under.ambient, filmK_ * (1.0 - planet) * (0.12 + 0.8 * pow(1.0 - clamp(-way.y, 0.0, 1.0), 5.0)));
  }
  // (Its water drawn apart from it: its top's, pass/water.wgsl.)
  let seen_: f32 = waterK_ * f32(sunk_ <= 0.0);
  let open0_: f32 = select(0.0, seen_ * (1.0 - min(iceK_, 1.0)) * (1.0 - filmK_) * (1.0 - planet), fr.u_globe.w >= 1.5);
  if (open0_ > 0.0) {
    c = seaWaved(c, open0_, normalize(v_way), look_, from_, px, 1.0, under.ambient, falls_.direct * open_);
  }
  if (filmK_ + seen_ * step(open0_, 0.0) > 0.0 && from_.y > 0.0) {
    let half_: vec3f = normalize(look_ + from_);
    let shine: f32 = max(half_.y, 1e-4);
    let reflected: f32 = 0.02 + 0.98 * pow(1.0 - clamp(dot(look_, half_), 0.0, 1.0), 5.0);
    c += max(seen_ * (1.0 - min(iceK_, 1.0)), filmK_) * (1.0 - planet) * reflected * open_ * falls_.direct * from_.y * (6.1 * pow(shine, 90.0) + 56.8 * pow(shine, 900.0));
  }
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(min(own_, vec3f(1.0))) * (lampsBare_(v_rel, n, 0.0, gateFalls_(v_at, n)) + lavaMore_(v_rel, n, fireFalls_));
  // (What is molten, as bright as it is; what it lights: firePaint.ts.)
  c += fireGlow_ * (1.0 - planet);
  // (The mist of its valleys is the gate country's, not the sea's.)
  var through_: vec3f;
  var v_air: vec4f = vec4f(0.0);
  if (fr.u_globe.x < 1.0) {
    v_air = airAt(v_at, way, off, home, &through_);
  }
  let v_shine: vec4f = vec4f(through_, 1.0);
  let lin_: vec3f = c;
  if (fr.u_albedo < -0.5) {
    o = vec4f(asSeen(c), 1.0);
    return;
  }
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  if (fr.u_globe.x < 1.0) {
    c = asSeen(c * v_shine.xyz + v_air.xyz);
  }
  if (fr.u_globe.x > 0.0) {
    var through: vec3f;
    var inAir: vec3f;
    let to: vec3f = fr.u_frame * way;
    // (From where the way comes into the air, from above it: from orbit, all of its steps in the air.)
    let into: f32 = max(0.0, meets(fr.u_frame[1], to, fr.u_airs.z).x);
    if (fr.u_farAir.w > 0.5) {
      airToSeen(way, off, v_at.y, &through, &inAir);
    } else {
      airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), to, min(into, off / world_.R_), off / world_.R_, 8, (select(-1.0, 1.0, (1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y)) >= 0.0) * mix(1.0, 1.7, abs((1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y))))), &through, &inAir);
    }
    // (The land as it is lit, what the air lets through of its light and what it adds, through the eye's curve at once: docs/real-sky-plan/05 phase 3.
    // Before, its colour seen through the air greyed, the air's light laid over as a screen.)
    // (The gate's light and the flashlight's in it, before its curve as the star's.)
    c = mix(c, asSeen(lin_ * through + fr.u_globe.z * inAir), fr.u_globe.x);
  }
  if (fr.u_tintLevels > 0.0) {
    c = mix(c, painted(clamp(abs(fract(v_depth / 6.0 + vec3f(0.0, 2.0, 1.0) / 3.0) * 6.0 - 3.0) - 1.0, vec3f(0.0), vec3f(0.98))), 0.5);
  }
  o = vec4f(dithered(c), 1.0);
}

var<private> o: vec4f;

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
  if (waterKept()) {
    flowRead_(a.w, b.y, b.zw);
    if (!flows_(b.y)) { sunkRead_(a.w); }
  }
  pieceForm_ = formOf_(b.zw);
  let kz_: vec2f = unpack2x16float(c.y);
  v_k = vec3f(unpack2x16float(c.x), kz_.x);
  g_lie = vec3f(unpack2x16float(c.z), kz_.y);
  finerLie_ = g_lie;
  finerOn_ = true;
  v_out = octTo(c.w);
  g_n = octTo(select(d.x, fetch_u_onceN(p, 0).x, fetch_u_onceN(p, 0).x != 0u));
  let zs: vec2f = unpack2x16float(d.z);
  let ns: vec2f = unpack2x16float(d.y);
  v_north = vec3f(northFrom_(ns.x), zs.x);
  finerKept_ = ns.y;
  if (waterKept()) {
    cutRead_(b.y, ns.y);
  }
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


// The far land's colour: woods, with the tops of their trees, and meadows; higher, bare rock, then snow where it can lie: as its place's climate has them
// so high (land.ts woodedAt, its trees).
fn farLand(q: vec3f, off: f32, up: f32) -> vec3f {
  let p: vec2f = v_at.xz;
  let px: f32 = max(g_L, 0.01);
  // (Their tops: lumps, lost as they get too small to see.)
  let tops: f32 = tops_;
  // (Their stands' kind, read where they show.)
  let small: f32 = 1.0 - smoothstep(12.0, 50.0, px);
  let lumps: f32 = 0.85 + 0.3 * mix(0.5, tone(tops - 0.5, 0.03), 1.0 - smoothstep(2.0, 9.0, px));
  let stone: vec3f = stone_;
  // (By its covers there, their tones now: cover.ts. The woods as the near land and the planet have them, turf.ts woodsAt, where its cover is woods.)
  // (Where its trees are drawn, their floor between them, as the ground at one's feet has it: forest.ts crownsShown, floorShare.)
  let stood_: f32 = standsC_;
  let woods: f32 = crownsShown(stood_ * crownsC_, up, off);
  woods_g = woods;
  floor_ = floorShare(stood_ * crownsC_, soil_) * tideOpen_();
  let bare_: vec3f = soilC_ * mix(vec3f(1.0), bareTint(soilC_, stone_, bared_, saltK_, own_.y), select(1.0, paintedFar_(px), fr.u_groundOn > 0.5));
  let open: vec3f = peated_(among(among(meadow_, bare_, soil_), floorNow_(leafC_, firsC_, north_), floor_));
  // (Its trees' own colour, all their crowns together, as they are seen from there: canopy.ts; they stand on it as far as they are drawn.)
  crownNorth_ = north_;
  var c: vec3f = open;
  if (woods > 0.0 && !bareAll_) {
    c = among(open, crownsHere(firsC_, lookAt_(13, LOOK13_, q, 43), small) * lumps, woods);
  }
  c = mix(c, stone, cw1_);
  var ice: vec3f = fr.u_snow;
  if (max(cw0_, lines_.y) > 0.0) {
    ice = iceSeen_(q, p, v_out.xz / max(v_out.y, 0.1), px, stone, snowNow_);
    c = mix(c, ice, cw0_);
  }
  // (Snow lying in its cold season, where its warmth now is under freezing: less of it seen on its woods' canopy.)
  let lies_: f32 = snowNow_ * (1.0 - iceWalled_) * mix(1.0, 0.55, woods);
  c = mix(c, fr.u_snow * 0.97, lies_);
  canopy_ = woods * (1.0 - cw1_) * (1.0 - cw0_) * (1.0 - lies_) * (1.0 - lines_.x) * (1.0 - lines_.y);
  c = mix(c, stone, lines_.x);
  return mix(c, ice, lines_.y);
}
