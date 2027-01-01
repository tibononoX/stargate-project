// Made from made/pass_near and made/pass_colour by tools/today/nearPacked.mjs: the near land coloured from what `pack` laid, its ground read from
// the rings it is kept in where there is one. Its finer
// slopes are those `pack` read from its pages; its squares are whole ones (those that cross an edge are drawn by their triangles still), so how fast
// its ground's place changes from a pixel to the next is told rightly.
//! uses: apart, bound, craters, falls, falls/lamps, falls/shade, falls/suns, feet, fires, flow, ground/ice_flat, ground/ice_tones, ground/lake_flat, ground/leaves_laid, ground/looks, ground/met, ground/stones_laid, ground/tones, ice, kit, ledges, made/airFar, made/airNear, made/blocks, made/bulges, made/cover, made/crowns, made/fire, made/firePaint, made/globe, made/ground, made/groundPaint, made/inputs, made/look, made/nearWaterPaint, made/pieces, made/relief, made/rivers, made/turf, mirrored, mossed, planet, relief, ring_grass, rings, rockWalls, shed, slabsSeen, stains, walls, world

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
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
  // (Its sea's whole: nothing of its near ground is asked, all of it was thrown away for the planet's colour below, over a bank 27 ms a frame.)
  let kSea_: bool = seaWhole_();
  // (The paint of a wall of rock, if it is laid: walls.wgsl.)
  let kWall: WallPaint_ = wallPaint_(vec2i(gl_FragCoord.xy));
  if (kWall.there) {
    wallHere_ = 1.0;
  } else if (!kSea_) {
    wallHere_ = rockTold_(v_at.xz, px, across_, n);
  }
  // (Its covers after its slopes, by its big forms' (mesh): the same seen from any distance, docs/land-up-close-plan/10 R1.)
  if (isDry() > 0.5 && world_.craterRule_.x > 0.0) {
    // (Its fresh craters' ground bright, an airless world's alone: relief.ts craterFresh, rule 2.11. Both as its pieces keep them, made once each
    // (terrain.ts CRATERS_KEPT_GLSL); from 3 km up worked out here, the smallest, a few pixels there, finer than its pieces keep them.)
    if (world_.craterRule_.y < 1e-3) {
      let dc_: vec3f = normalize(v_way);
      var wc_: vec4f;
      let far_: vec4u = fetch_u_onceN(vec2i(gl_FragCoord.xy), 0);
      craterFresh_ = bitcast<f32>(select(fetch_u_g(vec3i(vec2i(gl_FragCoord.xy), 1), 0).y, far_.y, far_.x != 0u));
    }
  }
  // (Kept: where a ring holds the place, on ground that does not stand too steep to be seen from above (KEPT_LEANS_), nor is a wall of rock. Its
  // covers are in what is kept: they are worked out only where no ring is read.)
  let gdx: vec3f = dpdx(v_at);
  let gdy: vec3f = dpdy(v_at);
  kdx_ = gdx.xz;
  kdy_ = gdy.xz;
  let kNarrow: f32 = abs(kdx_.x * kdy_.y - kdx_.y * kdy_.x) / max(max(length(kdx_), length(kdy_)), 1e-6);
  // (How fine its colours are where they are worked out here: as the ring that would hold them has them, chosen by a pixel's narrow way, so that no circle shows
  // round the gate where the one gives way to the other. Never under an eighth of its long way: a third of a patch, the finest of them left there.)
  let kFine: f32 = max(0.7 * kNarrow, 0.125 * px);
  let kGate: vec2f = v_at.xz - fr.u_gateAt;
  let kFacing: vec3f = paintFacing_(mesh, n);
  let kTop: f32 = groundPlanes(kFacing).x;
  // (Round the gate's legs and the DHD's feet their berm stands on what is kept, round a rock its lip, met on the way down as where the ground is worked out.
  // Worked out there too, as it was, those few square metres cost 10 ms of a frame to whoever stood at the DHD: 2026-12-25.)
  let kBerm: bool = bermMet(v_at.xz, off);
  // (And as far as one flies, while a pixel shows its paint (`paintedFar_`), from a wide ring: but under trees, whose crowns hide their floor by how one looks at it; a few hide
  // next to none, the one way of having it going into the other by chance.)
  let kShows: bool = px < PAINTED_ * (0.46 + 0.09 * ringChance(0.5 * v_at.xz));
  var kWide_: i32 = -1;
  if (!kSea_ && fr.u_groundOn > 0.5 && (off < fr.u_nearGround.x || kShows) && kFacing.y > KEPT_LEANS_ && iceDown_ < 0.3 && wallHere_ < 0.25 && !(drowned() && pieceWater_.x > 0.0)) {
    ring_ = ringFor(v_at.xz, kNarrow);
    if (ring_ >= 0 && off >= fr.u_nearGround.x) {
      kWide_ = ringWideFrom_(ring_);
      if (kWide_ < 0 || ringMore(kWide_, v_at.xz).y > 0.04 + 0.08 * ringChance(2.0 * v_at.xz)) {
        ring_ = -1;
      }
    }
  }
  // (The rings hold the ash and the rock fire laid (ring_paint.wgsl), not what glows, laid over it below (`meltOver_`), nor its springs: worked out there, by a live
  // volcano alone. While they held none of it, every pixel under a fall of ash was worked out anew each frame, 27 frames a second there for 90; then every one of a river of lava, 19 for 69: 2026-12-28.)
  // (Rock still bare in any climate (fireShares).)
  var kRock_: bool = false;
  if (ring_ >= 0 && burns()) {
    fireAt(v_q, px);
    if (fireField_ > -20.0) {
      ring_ = -1;
      kWide_ = -1;
    } else if (fireYears_ < 27.0 && fireEdge_ > 0.0) {
      // (No film of water on it.)
      kRock_ = true;
      cw30_ = 1.0;
    }
  }
  // (Bare rock is in what a ring keeps, its cracks and all, but for its slopes, which `pack` lays: worked out here only where none is read. Worked out at every pixel of it, and all of
  // that ground painted anew, it was 9 ms of a frame of 1440 lines from 90 m up: 2027-01-01.)
  if (ring_ < 0 && !kSea_ && !kWall.there && wallHere_ <= 0.0) {
    wallHere_ = slabSeen_(v_q, normalize(v_way), px);
  }
  // (Where a ring holds its ground, its water still asks for its season's warmth, which says whether it and its meres are frozen; and for its covers, where
  // wet ground's reach under water (cover.wgsl deep_): some 0.3 m of a river, 2 m of still water, and of any in cool rainy country, where peat stains it; and where
  // a bog may be, whose pools no ring holds: they went as one came near. A river's own number is three of 127 where none of it is in the pixel, 0.023622: at
  // "over 0.0236" all the country round a river asked, the gate's too, 0.4 to 2.4 ms a frame for nothing, 2026-12-26.)
  let dDeep_: f32 = waterStep_();
  let kLips: bool = ring_ >= 0 && lipMet(v_at.xz, off);
  // (Under three metres of water none of its ground shows, its bed or its ice's: neither its covers nor its colours are asked there, a lake's own alone.)
  // (Seen through where its water is drawn apart from it: down to where a twentieth of its green comes back.)
  let hidden_: bool = kSea_ || (waterKept() && !drowned() && !burns() && pieceWater_.x > 3.0 + 9.0 * sunk_ + dDeep_ && (mesh.y > 0.94 || sunk_ > 0.0));
  // (Its pass goes no further where no wall is, nor where one is not kept: under water, in ice, or so near that its paint is stepped into by how one looks at it.)
  if (WALLS_ONLY_ && (wallHere_ < 0.25 || hidden_ || drowned() || px >= PAINTED_ || fr.u_groundOn <= 0.5 || iceDown_ >= 0.3 || iceKeeps_() || (kTop > 0.5 && off < fr.u_parallax))) {
    return;
  }
  // (What is painted elsewhere already, in a ring or on a wall, is not worked out here.)
  let paints_: bool = ring_ < 0 && !hidden_ && !kWall.there;
  var asks_: bool = paints_;
  if (!asks_ && waterKept() && !kSea_) {
    north_ = smoothstep(-0.05, 0.05, v_north.z);
    fieldC_ = 0.0;
    let climate_: vec2f = shiftedBy(own_.x - fr.u_land.z * v_at.y, own_.y, v_shape.x, v_shape.y, v_shape.z, sunnyOf(mesh));
    let warm_: f32 = climate_.x - own_.w;
    seasonC_ = warm_ + own_.w * mix(-fr.u_season, fr.u_season, north_);
    let reach_: f32 = select(0.37 + 0.6 * dDeep_, 1.95, pieceWater_.y < 0.0118 || warm_ < 15.5);
    // (No pool nor bog on such rock: only what water stands over it is asked, 3 ms of a frame beside a river of lava.)
    let kNone_: bool = kRock_ && pieceWater_.x < -0.5 * dDeep_ - 1e-3;
    asks_ = !kNone_ && pieceWater_.x < reach_ && (pieceWater_.x > -0.5 * dDeep_ - 1e-3 || pieceWater_.y > 0.0237);
    // (Within its pools' outlines alone (`groundByWater`); none under its snow, that lies from a degree or so under nothing, its edge 3 either way.)
    if (!asks_ && !kNone_ && seasonC_ > -4.5 && (pieceForm_.x > 0.01 || bogMay_(climate_.x, climate_.y, own_.w, own_.z, v_shape.x, mesh.y, select(1000.0, -pieceWater_.x, pieceWater_.y < 0.0118)))) {
      asks_ = poolOf(lookAt_(13, LOOK13_, q_, 43), lookAt_(11, LOOK11_, q_, 41), 0.0) > 0.0;
    }
  }
  if (asks_) {
    tonesToo_ = ring_ < 0;
    // (No bog on bare rock: as its points tell it, its edge not torn, for the water on what a ring holds alone.)
    if (ring_ >= 0) {
      wallHere_ = max(wallHere_, smoothstep(0.4, 0.6, pieceSlab_));
    }
    finerHere(v_q, px, mesh, n);
    // (A world without water's high ground and plains told by its ground under its craters: cover.ts craterUnder_, as land.ts craterHeight. For its covers alone: worked out
    // where a ring holds them too, it was thrown away, at every pixel of an airless world's ground. Only where its height is near the one that parts the two: craterNear.)
    if (isDry() > 0.5 && world_.craterRule_.x > 0.0 && craterNear(v_at.y - fr.u_land.x)) {
      let dc_: vec3f = normalize(v_way);
      var wc_: vec4f;
      craterUnder_ = cratersOf2(v_q, dc_, mapAt(dc_, &wc_).x, px, px, 3, false).x * smoothstep(20.0, 50.0, world_.R_ * angleOf(length(dc_.xz), dc_.y));
    }
  coversHere(q_, v_at.y + finerRise_, finerN_, px, normalize(v_way));
  }
  // (Its ground by its lakes, its rivers and its salt: nearWaterPaint.ts. How fast its depth changes taken above, where every pixel takes it.)
  if (waterKept() && !kSea_) {
    groundByWater(q_, px, dDeep_, mesh.y);
  }
  if (burns() && !kSea_) {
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
  let ground_: f32 = select(0.0, 1.0 - smoothstep(fr.u_nearGround.y, fr.u_nearGround.y * 1.25, off), atFeet());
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
  // (The same in either light, for what its wet ground mirrors: `woodsMirrored_`.)
  var shut_: f32 = 0.0;
  var wood_: f32 = 0.0;
  // (The ground: its fine colours near, the far land's beyond, their mean the same (R1), by its big forms' normal (mesh).)
  let farBy_: f32 = pastFeet(off);
  {
    let nrm: vec3f = mesh;
    crownUp_ = clamp(look_.y, 0.0, 1.0);
    if (paints_) {
      basesAt(q_, nrm, grassOff_(off), px);
    }
    var wood: f32 = 0.0;
    if (ring_ >= 0) {
      wood = ringMore(ring_, v_at.xz).y;
    }
    if (kWall.there) {
      wood = kWall.wood;
    }
    if (paints_ && farBy_ < 1.0) {
      c = nearGround(q_, v_at.xz, 1.0 - nrm.y, px, kFine, lines_, &wood);
    }
    if (paints_ && farBy_ > 0.0) {
      c = mix(c, farLand(q_, off, clamp(dot(nrm, look_), 0.0, 1.0)), farBy_);
      canopy_ *= farBy_;
      floor_ *= farBy_;
    }
    wood_ = wood;
    // (Past his feet, the floor between the trees that are drawn: `farLand`.)
    shut_ = shutOver_(v_at.xz, wood, 1.0 - pastFeet(off), floor_);
    under_ = shut_;
    // (Its fresh craters' ground, as bright as it is young: relief.ts craterFresh.)
    c *= 1.0 + 0.50 * craterFresh_;
    if (paints_) {
      c = farMosaic(c, nearWay_, px, max(wood, woods_g));
    }
  }
  let dryLit_: f32 = lit;
  var wetGround_: f32 = 0.0;
  var wetN_: vec3f = n;
  if (hidden_) {
    // (Its water's own, below, over a bed of a middling grey: the hundredth of it that still shows.)
    c = vec3f(0.35, 0.33, 0.28);
  } else if (kWall.there) {
    // (Lit as below, where it is painted here.)
    c = kWall.c;
    let gFacing: f32 = dot(normalize(n - kWall.leans), from_);
    lit = max(0.0, lit + 1.10 * (gFacing - facing) * min(1.5, 0.75 / max(level, 0.45)));
    if (fr.u_globe.w >= 1.5) {
      wetGround_ = kWall.wet;
      wetN_ = normalize(n - kWall.leans);
    } else {
      lit += 0.30 * kWall.wet * kWall.wet * pow(max(dot(reflect(way, n), fr.u_sunTo), 0.0), 24.0);
    }
  } else if (ring_ >= 0) {
    // Its depth, stepped through the height it is kept with: as below, one reading a step.
    var gAt: vec2f = v_at.xz;
    var gN: vec3f = n;
    // (What stands on it there: the gate's berm, the rocks' lips, gone where the list of them ends.)
    var gLips: vec4i = vec4i(0);
    if (kLips) {
      gLips = moundsNear(v_at.xz);
    }
    let gLipsNear_: f32 = clamp(2.0 * stonesNear(off), 0.0, 1.0);
    // (Its highest there, m; none, and it is the kept relief alone.)
    let gStood: f32 = max(select(0.0, bermTop_(), kBerm), lipTop_(gLips) * gLipsNear_);
    var gHollow: f32 = 0.0;
    var gShadow: f32 = 0.0;
    let gDeep: f32 = select(0.0, 1.0 - smoothstep(0.6 * fr.u_parallax, fr.u_parallax, off), fr.u_parallax > 0.0) * smoothstep(0.35, 0.65, kTop);
    let gDown: f32 = -dot(way, n);
    let kWide: bool = ringWide_(ring_);
    var kDepth: f32 = select(0.25 * ringShape(ring_, v_at.xz, kdx_, kdy_).w, 0.0, kWide);
    if (atFeet() && gDeep > 0.0 && gDown > 0.05 && kDepth + gStood > 0.0) {
      let gAlong: vec2f = way.xz / gDown;
      let kSeen: vec2f = v_at.xz + gAlong * min(gDeep * kDepth, 0.50 / max(length(gAlong), 1e-4));
      let kSun: vec2f = fr.u_sunTo.xz / max(dot(fr.u_sunTo, n), 0.05);
      let kPast: i32 = ringPast_(ring_, kSeen, kSeen + kSun * min(gDeep * (kDepth + gStood), 0.50 / max(length(kSun), 1e-4)));
      if (kPast != ring_) {
        ring_ = kPast;
        kDepth = 0.25 * ringShape(ring_, v_at.xz, kdx_, kdy_).w;
      }
      let gAmp: f32 = min(gDeep * kDepth, 0.50 / max(length(gAlong), 1e-4));
      let gScale: f32 = gAmp / max(kDepth, 1e-5);
      let gTop: f32 = min(gDeep * gStood, 0.50 / max(length(gAlong), 1e-4));
      let gSpan: f32 = gAmp + gTop;
      let gSteps: i32 = min(i32(mix(14.0, 6.0, gDown)), 2 + i32(length(gAlong) * gSpan / px));
      let gStep: f32 = gSpan / f32(gSteps);
      let gSunUp: f32 = dot(fr.u_sunTo, n);
      let gSunAlong: vec2f = fr.u_sunTo.xz / max(gSunUp, 0.05);
      let gLong: f32 = min(gSpan, 0.50 / max(length(gSunAlong), 1e-4));
      let gSun: i32 = select(0, min(6, 1 + i32(length(gSunAlong) * gLong / px)), gSunUp > 0.05);
      let gRise: f32 = gLong / f32(max(gSun, 1));
      var gWas: f32 = 0.0;
      var gHit: f32 = gAmp;
      var gI: i32 = 0;
      var gLooking: bool = true;
      for (var j: i32 = 0; j <= gSteps + gSun + fr.u_zero; j++) {
        let t: f32 = select(-gHit + f32(j - gI) * gRise, f32(gI) * gStep - gTop, gLooking);
        let o: vec2f = select(gAt + gSunAlong * (f32(j - gI) * gRise), v_at.xz + gAlong * t, gLooking);
        var up: f32 = 0.0;
        if (gTop > 0.0) {
          up = gDeep * stoodAt_(o, kBerm, gLips, gLipsNear_);
        }
        let surface: f32 = up - min(gScale * ringDown(ring_, o), gAmp) * lowBy_(o, gLips, gLipsNear_);
        if (gLooking) {
          let gap: f32 = t + surface;
          if (gap >= 0.0 || gI == gSteps) {
            gHit = select(select(t - gStep * gap / (gap - gWas), t, gI == 0), gAmp, gap < 0.0);
            gAt = v_at.xz + gAlong * gHit;
            gLooking = false;
            if (gSun == 0) {
              break;
            }
          } else {
            gWas = gap;
            gI++;
          }
        } else {
          gShadow = max(gShadow, clamp((surface - t) / max(0.25 * gSpan, 1e-4), 0.0, 1.0));
        }
      }
      gHollow = select(0.0, max(0.0, gHit) / gAmp, gAmp > 0.0);
      gShadow *= gDeep;
      // (What stands up there lit by its slopes.)
      if (gTop > 0.0) {
        let u0: f32 = stoodAt_(gAt, kBerm, gLips, gLipsNear_);
        let u1: vec2f = vec2f(stoodAt_(gAt + vec2f(0.02, 0.0), kBerm, gLips, gLipsNear_), stoodAt_(gAt + vec2f(0.0, 0.02), kBerm, gLips, gLipsNear_));
        gN = normalize(n - gDeep * vec3f(u1.x - u0, 0.0, u1.y - u0) / 0.02);
      }
    }
    // (All from afar, the wide ring alone.)
    if (farBy_ >= 1.0) {
      ring_ = kWide_;
    }
    var kColour: vec4f = ringColour(ring_, gAt, kdx_, kdy_);
    var kShape: vec4f = ringShape(ring_, gAt, kdx_, kdy_);
    c = 2.0 * kColour.xyz * kColour.xyz * (1.0 - 0.15 * gHollow * gDeep);
    if (farBy_ > 0.0 && kWide_ >= 0) {
      if (ring_ == kWide_) {
        c = mix(c, ringFar_(kColour, kShape, grassGone_(grassOff_(off))), farBy_);
      } else {
        c = mix(c, ringFar_(ringColour(kWide_, gAt, kdx_, kdy_), ringShape(kWide_, gAt, kdx_, kdy_), grassGone_(grassOff_(off))), farBy_);
      }
    }
    if (kWide || ring_ == kWide_) {
      kColour.w = 0.5;
      kShape = vec4f(0.5);
    }
    // (Shut in against the stones near; sand's ripples dead there: laid flat, as kept as the rest. Painted anew for it, that ground was up to 2.8 ms of a stony
    // desert's frame, 2026-12-26.)
    var kFlat_: f32 = 1.0;
    if (kLips) {
      let kBy_: vec2f = stonesBy(gAt) * stonesNear(off);
      c *= 1.0 - 0.3 * kBy_.x;
      kFlat_ = 1.0 - 0.85 * sandBy_(gAt, gLips) * stonesNear(off);
    }
    var gWet: f32 = ringMore(ring_, gAt).x;
    if (iceKeeps_()) {
      iceKept_(ringMoreSeen(ring_, gAt, kdx_, kdy_).x);
      gWet = iceGloss_(0.0, px);
    }
    let kLean: vec3f = 4.0 * kFlat_ * vec3f(kShape.x - 0.5, select(kColour.w - 0.5, 0.0, kTop > 0.9), kShape.y - 0.5);
    // (Their bumps: the light as on its finer slopes, R2.)
    let gFacing: f32 = dot(normalize(gN - kLean), from_);
    lit = max(0.0, lit + 1.10 * (gFacing - facing) * min(1.5, 0.75 / max(level, 0.45)));
    lit *= 1.0 - 0.85 * gShadow;
    if (fr.u_globe.w >= 1.5) {
      wetGround_ = gWet * (1.0 - gShadow);
      wetN_ = normalize(gN - kLean);
      // (Its bed's hollows shut no sky from the water over them.)
      sky *= mix(ringOpen(ring_, gAt, kDepth, px), 1.0, waterK_);
    } else {
      lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, gN), fr.u_sunTo), 0.0), 24.0) * (1.0 - gShadow);
    }
  } else if (fr.u_groundOn > 0.5 && px < PAINTED_) {
    let gFarOwn: vec3f = c;
    let gNear: f32 = 1.0 - farBy_;
    // (In the order its colours are laid, farLand: its cover's rock, its cover's snow and the season's, then its lines, the bare rock's over the
    // snow. The snow's first, as it was, a plateau of bare rock had the snow's texture, 2026-12-12.)
    let gSnow: f32 = mix((1.0 - (1.0 - cw0_) * (1.0 - snowNow_)) * (1.0 - lines_.x), 1.0, lines_.y);
    let gRock: f32 = mix(cw1_ * (1.0 - cw0_) * (1.0 - snowNow_), 1.0, lines_.x) * (1.0 - lines_.y);
    let gOpen: f32 = max(0.0, 1.0 - gSnow - gRock);
    let gCanopy: f32 = (1.0 - gNear) * woods_g * gOpen;
    let gGround: f32 = gOpen - gCanopy;
    // (Sand on a desert, its sand seas' dunes and a beach.)
    let gSand: f32 = select(0.0, clamp((cw9_ + cw15_ + cw16_) / soil_, 0.0, 1.0) * (1.0 - bared_), soil_ > 0.001);
    // (No grass's where its cover grows none: its near ground's had ignored it, and a desert was blotched like a meadow, 2026-12-12, then dunes, beaches and
    // every other bare ground (the owner, 2026-12-15: "do it for living worlds too"). Their share of its ground but its rock and its ice, apart above.)
    // (Its grass over its litter where its colour has it so (nearGround: grass wherever it is grown over a half, whatever wood stands over it). Its litter's weight
    // there under a colour that was all grass, a thin wood's ground came out half as bright again up close, 2026-12-16.)
    let gOver: f32 = smoothstep(0.3, 0.55, grown_g);
    let gGrass: f32 = mix(1.0 - soil_, grown_g * (1.0 - under_g * (1.0 - gOver)), gNear) * (1.0 - clamp((cw9_ + cw10_ + cw11_ + cw12_ + cw13_ + cw14_ + cw15_ + cw16_ + cw17_ + cw18_ + cw30_) / max(1.0 - cw0_ - cw1_, 0.001), 0.0, 1.0));
    // (Wet ground's mud under its reeds and its trees, where a wood's has its litter: wetGround.ts.)
    let gMarsh: f32 = clamp(cw24_ + cw25_ + cw27_ + cw28_ + 0.4 * cw26_, 0.0, 1.0);
    let gLitter: f32 = gNear * under_g * (1.0 - gOver) * (1.0 - 0.85 * gMarsh);
    let gBare: f32 = max(0.0, 1.0 - gGrass - gLitter);
    let gSteep: f32 = smoothstep(0.25, 0.45, 1.0 - mesh.y);
    // (Its bare ground by its covers, docs/land-up-close-plan/16 phase 4: dark humus where things rot (a jungle's, a taiga's, a wood's, a moor's), gravel on
    // steppes and highlands, a crust on dry ground, the rest earth; mud on its flat ground where its climate is wet.)
    let gBareE: f32 = gGround * gBare * (1.0 - gSand);
    var gHum: f32 = clamp(cw8_ + 0.5 * cw3_ + 0.5 * cw4_ + 0.6 * cw20_ + 0.4 * cw2_ + cw19_ + cw22_ + cw23_ + cw26_, 0.0, 1.0);
    var gGrav: f32 = clamp(0.5 * cw6_ + 0.6 * cw21_ + cw10_ + cw11_ + cw13_ + 0.6 * cw18_ + 0.6 * cw17_ + 0.5 * cw12_ + cw30_ + 0.5 * cw31_, 0.0, 1.0);
    var gCrust: f32 = clamp(cw9_ + cw14_ + 0.4 * cw18_ + 0.4 * cw17_ + 0.3 * cw7_, 0.0, 1.0);
    // (Each in patches some metres wide, soft at their edges, never everywhere at once. Their colour fades into their mean as a patch gets small on the screen, below: never their
    // shares, of which the strongest alone is seen. A patch sinking to its mean went all at once where another kind overtook it: a hard line between two greys, 600 m off, ticket 173.)
    let gPlain_: vec3f = c;
    var gCrumb: f32 = 0.0;
    if (gHum + gGrav + gCrust > 0.0) {
      gCrumb = crumbled(v_at.xz, px);
    }
    if (gHum > 0.0) {
      gHum *= smoothstep(0.42, 0.62, same(v_at.xz / 6.5, 91) + gCrumb);
    }
    if (gGrav > 0.0) {
      gGrav *= smoothstep(0.38, 0.60, same(v_at.xz / 8.0, 92) + gCrumb);
    }
    if (gCrust > 0.0) {
      gCrust *= smoothstep(0.35, 0.58, same(v_at.xz / 9.5, 93) + gCrumb);
    }
    let gKinds: f32 = max(1.0, gHum + gGrav + gCrust);
    gHum /= gKinds;
    gGrav /= gKinds;
    gCrust /= gKinds;
    // (Its salt's crust, its shores' and its rivers' gravel: nearWaterPaint.ts.)
    gCrust = mix(gCrust, 1.0, saltK_);
    gGrav = mix(gGrav, 1.0, max(bared_ * (1.0 - saltK_), stony_));
    gHum *= 1.0 - max(bared_, stony_);
    gGrav *= 1.0 - saltK_;
    gCrust *= 1.0 - max(bared_ * (1.0 - saltK_), stony_);
    let gEarth: f32 = max(0.0, 1.0 - gHum - gGrav - gCrust);
    // (How wet its climate is, by its rain, m a year: the wet look and its mud by it, WET.)
    let gRainy: f32 = smoothstep(1.10, 3.00, own_.y) * (1.0 - gSnow);
    var gMud: f32 = 0.35 * gRainy * (1.0 - gSteep) * (gEarth + gHum);
    gMud = max(gMud, gMarsh * (1.0 - gSteep) * (gEarth + gHum));
    let gSeep: f32 = seepAt(pieceWater_.x, 0.5 * dDeep_) * (1.0 - gSnow) * (1.0 - saltK_);
    gMud = max(gMud, 0.7 * gSeep * gSeep * (1.0 - gSteep) * (gEarth + gHum));
    // (Its sea's floor, which the waves lay bare: sand and stones, a mangrove's too.)
    gMud *= 1.0 - bedBare_;
    // (Its small stones: hardly one in the grass and the litter, which hide them; none in mud, in water, on salt: ground/stones_laid.wgsl.)
    laidYear_ = vec2f(own_.x - fr.u_land.z * v_at.y, own_.y);
    stonesTold_(q_, v_at.xz, normalize(v_way), min(mesh.y, n.y), (1.0 - 0.85 * gGround * (gGrass + gLitter)) * (1.0 - clamp(gMud + waterK_ * (1.0 - bedBare_) + saltK_, 0.0, 1.0)), gSnow, bared_ * (1.0 - saltK_), overSea(v_at.y + finerRise_ - fr.u_land.x, sealess_), px);
    let gMoss: f32 = mossed(v_at.xz, own_.y, gBareE * gHum, gGround * gLitter, stony_ * gOpen, px) * (1.0 - gSnow);
    // (Each kind of its ground in two or three looks, by the place: ground/looks.wgsl.)
    if (gGround + gRock + gSnow > 0.01) {
      looksBy_(q_, px, PlaceOf_(clamp(standsC_ * crownsC_, 0.0, 1.0), clamp(0.6 * gRainy + gMarsh + gSeep, 0.0, 1.0), gRainy, stony_, saltK_, cw0_ * (1.0 - snowNow_), 1.0 - mesh.y, summerOwn(v_at.y)));
    }
    // (The two strongest, in groundPaint.ts MATERIALS' order; each chosen, not indexed: no array a GPU would keep out of its registers.)
    var gKa: i32 = 0;
    var gKb: i32 = 0;
    var gWa: f32 = -1.0;
    var gWb: f32 = -1.0;
    var gWc: f32 = 0.0;
    var gKc: i32 = 0;
    let gAll: bool = gRock >= 1.0;
    if (gAll) {
      gKa = select(4, 3, gSteep >= 0.5);
      gKb = 7 - gKa;
      gWa = max(gSteep, 1.0 - gSteep);
      gWb = 1.0 - gWa;
    }
    for (var k: i32 = select(0, KINDS_, gAll); k < KINDS_; k++) {
      // (Snow, and past the eleventh the three ices: ground/ice_tones.wgsl.)
      let w: f32 = select(select(select(select(select(select(select(select(select(select(select(gBareE * gMud, gBareE * gCrust, k == 9), gBareE * gGrav, k == 8), gBareE * gHum * (1.0 - gMud), k == 7), gGround * gBare * gSand, k == 6), 0.0, k == 5), gRock * (1.0 - gSteep), k == 4), gRock * gSteep, k == 3), gGround * gLitter, k == 2), gBareE * gEarth * (1.0 - gMud), k == 1), gGround * gGrass, k == 0), iceShare_(k, gSnow), k == 5 || k > 10);
      if (w > gWa) {
        gKc = select(gKc, gKb, gWb > gWc);
        gWc = max(gWc, gWb);
        gWb = gWa;
        gKb = gKa;
        gWa = w;
        gKa = k;
      } else if (w > gWb) {
        gKc = select(gKc, gKb, gWb > gWc);
        gWc = max(gWc, gWb);
        gWb = w;
        gKb = k;
      } else {
        gKc = select(gKc, k, w > gWc);
        gWc = max(gWc, w);
      }
    }
    // (Then which looks of theirs: ground/looks.wgsl.)
    let gThree: vec3i = vec3i(gKa, gKb, gKc);
    let gStrong: vec3f = max(vec3f(gWa, gWb, gWc), vec3f(0.0));
    let gPair: Pair_ = pairOf_(gKa, gKb, twoOf_(gWa, gWb, gWc), v_at.xz, px);
    let gA: i32 = gPair.a;
    let gB: i32 = gPair.b;
    gWa = gPair.by.x;
    gWb = gPair.by.y;
    gKb = kindOfLook_(gB);
    let gPlanes: vec3f = select(groundPlanes(paintFacing_(mesh, n)), vec3f(1.0, 0.0, 0.0), ledge_);
    // (Its relief in depth near, docs/land-up-close-plan/16 phases 2 and 3: its two materials' heights (groundPaint.ts DEPTHS, their smallest size) under its
    // surface, and over it what stands up from the ground near (the berm round the gate's legs and the DHD, bulges.ts; the lips round the rocks, mounds.ts),
    // followed along the view from as high as those reach till the view meets them, where its textures are read: stones, grit and ripples standing out
    // where they are painted, the berm and the lips over the ground, hiding what lies behind them as one moves (parallax), the slopes of what stands up lit
    // as such. Within u_parallax m (detail.ts parallax), on its ground's plane alone; no farther sideways than PARALLAX.side at a grazing view; its hollows
    // a little darker. Never the mesh moved: "pure displacement should be avoided as it tanks framerate", the owner, 2026-12-13.)
    var gAt: vec3f = v_at;
    var gN: vec3f = n;
    // (Its two materials' heights where the view met them, by the parallax; else read there, where they meet.)
    var gHa: f32 = -1.0;
    var gHb: f32 = -1.0;
    var gHollow: f32 = 0.0;
    var gShadow: f32 = 0.0;
    let gDeep: f32 = select(0.0, 1.0 - smoothstep(0.6 * fr.u_parallax, fr.u_parallax, off), fr.u_parallax > 0.0);
    let gDown: f32 = -dot(way, n);
    if (atFeet() && gDeep > 0.0 && gPlanes.x > 0.5 && !ledge_ && gDown > 0.05) {
      var gbS: f32 = gWb * smoothstep(0.20, 0.40, gWb);
      let gaS: f32 = gWa / max(gWa + gbS, 1e-6);
      gbS = 1.0 - gaS;
      let gAlong: vec2f = way.xz / gDown;
      let gSole: f32 = gaS * G_DEPTH[gA] + gbS * G_DEPTH[gB];
      let gAmp: f32 = min(gDeep * (gSole + laidTop_), 0.50 / max(length(gAlong), 1e-4));
      // (How high what stands up may be round here: the berm's highest on this world (its block's numbers), a lip's; none, and it is as before.)
      let gGate: vec2f = v_at.xz - fr.u_gateAt;
      let gBerm: bool = length(gGate) < 3.31 || length(gGate - vec2f(-4.10, 4.60)) < 1.19;
      let gLips: vec4i = moundsNear(v_at.xz);
      // (Gone where the list of them ends: by their own fading alone they were cut along its last cells.)
      let gLipsNear_: f32 = clamp(2.0 * stonesNear(off), 0.0, 1.0);
      var gTop: f32 = max(select(0.0, bermTop_(), gBerm), lipTop_(gLips) * gLipsNear_);
      gTop = min(gDeep * gTop, 0.50 / max(length(gAlong), 1e-4));
      // (The view's steps, fewer the more it looks down (shorter there); then the sun's from where the view met the relief, back up through it: what stands
      // between takes the sun from it, the sky's light left, the shade of the Witness-like look (docs/LOOK_RULES.md). Both in one loop, one reading of the
      // relief: a shader's call is copied where it is written, and the land's program is compiled at every load.)
      // (And none finer than the pixels it moves what is seen by: two or three steps where that is two.)
      let gSteps: i32 = min(i32(mix(14.0, 6.0, gDown)), 2 + i32(length(gAlong) * (gAmp + gTop) / px));
      let gSpan: f32 = gAmp + gTop;
      let gStep: f32 = gSpan / f32(gSteps);
      let gSunUp: f32 = dot(fr.u_sunTo, n);
      let gSunAlong: vec2f = fr.u_sunTo.xz / max(gSunUp, 0.05);
      let gLong: f32 = min(gSpan, 0.50 / max(length(gSunAlong), 1e-4));
      let gSun: i32 = select(0, min(6, 1 + i32(length(gSunAlong) * gLong / px)), gSunUp > 0.05);
      let gRise: f32 = gLong / f32(max(gSun, 1));
      var gWas: f32 = 0.0;
      var gHit: f32 = gAmp;
      var gI: i32 = 0;
      var gLooking: bool = true;
      for (var j: i32 = 0; j <= gSteps + gSun + fr.u_zero; j++) {
        let t: f32 = select(-gHit + f32(j - gI) * gRise, f32(gI) * gStep - gTop, gLooking);
        var o: vec2f = select(gAt.xz + gSunAlong * (f32(j - gI) * gRise), v_at.xz + gAlong * t, gLooking);
        let hA: f32 = groundHeight(gA, o, px);
        var t6_: f32;
        if (gbS > 0.0) {
          t6_ = groundHeight(gB, o, px);
        } else {
          t6_ = hA;
        }
        let hB: f32 = t6_;
        var h: f32 = laidGround_(gaS * hA + gbS * hB, gSole);
        if (gLooking) {
          gHa = hA;
          gHb = hB;
        }
        var t8_: f32;
        if (gTop > 0.0) {
          var t7_: f32;
          if (gBerm) {
            t7_ = bulgeAt(o - fr.u_gateAt);
          } else {
            t7_ = 0.0;
          }
          t8_ = gDeep * max(t7_, gLipsNear_ * moundAt(o, gLips));
        } else {
          t8_ = 0.0;
        }
        let up: f32 = t8_;
        // (How high the relief stands there over the ground's surface, m.)
        let surface: f32 = up - gAmp * (1.0 - h) * lowBy_(o, gLips, gLipsNear_);
        if (gLooking) {
          let gap: f32 = t + surface;
          if (gap >= 0.0 || gI == gSteps) {
            gHit = select(select(t - gStep * gap / (gap - gWas), t, gI == 0), gAmp, gap < 0.0);
            let t9_: vec2f = v_at.xz + gAlong * gHit;
            gAt.x = t9_.x;
            gAt.z = t9_.y;
            gLooking = false;
            if (gSun == 0) {
              break;
            }
          } else {
            gWas = gap;
            gI++;
          }
        } else {
          // (Over the sun's line there by so much of the relief's height: so much of the sun taken, softly.)
          gShadow = max(gShadow, clamp((surface - t) / max(0.25 * gSpan, 1e-4), 0.0, 1.0));
        }
      }
      gHollow = select(0.0, max(0.0, gHit) / gAmp, gAmp > 0.0);
      gShadow *= gDeep;
      // (What stands up there lit by its slopes.)
      if (gTop > 0.0) {
        let q: vec2f = gAt.xz;
        var t10_: f32;
        if (gBerm) {
          t10_ = bulgeAt(q - fr.u_gateAt);
        } else {
          t10_ = 0.0;
        }
        let u0: f32 = max(t10_, gLipsNear_ * moundAt(q, gLips));
        var t11_: f32;
        if (gBerm) {
          t11_ = bulgeAt(q + vec2f(0.02, 0.0) - fr.u_gateAt);
        } else {
          t11_ = 0.0;
        }
        var t12_: f32;
        if (gBerm) {
          t12_ = bulgeAt(q + vec2f(0.0, 0.02) - fr.u_gateAt);
        } else {
          t12_ = 0.0;
        }
        let du: vec2f = vec2f(max(t11_, gLipsNear_ * moundAt(q + vec2f(0.02, 0.0), gLips)) - u0, max(t12_, gLipsNear_ * moundAt(q + vec2f(0.0, 0.02), gLips)) - u0) / 0.02;
        gN = normalize(n - gDeep * vec3f(du.x, 0.0, du.y));
      }
    }
    // (Where its two materials meet, the higher of them shows, by their heights there and their shares (height blending, BLEND): sand between the stones,
    // soil between the grass's clumps, never a blur of both. Their colours so, its own detail kept: the ratio of the blend by heights to the plain one.)
    let gOne: f32 = oneFar_(px);
    if (gHa < 0.0 && gWb > 0.01 && gOne < 1.0) {
      let on_: vec2f = metOn_(v_at, gPlanes);
      gHa = groundHeight(gA, on_, px);
      gHb = groundHeight(gB, on_, px);
    }
    let gLin: f32 = gWa / max(gWa + max(gWb, 0.0), 1e-5);
    var gBy: f32 = gLin;
    let gMeets: f32 = metFar_(px);
    if (gMeets < 1.0) {
      var gOver: vec2f = vec2f(gLin, 1.0);
      if (gOne < 1.0 && gWb > 0.01 && gHa >= 0.0) {
        gOver = overBy_(gA, gB, gHa, gHb, gLin, px);
      }
      gBy = mix(gOver.x, gLin, gOne);
      if (gStrong.y > 0.01) {
        c *= mix(mix(gOver.y, 1.0, gOne) * metBy_(gKa, gKb, gBy, gThree, gStrong), vec3f(1.0), gMeets);
      }
    }
    // (Its bare ground's own colour: humus darker, gravel greyer, a crust paler, mud darker.)
    c *= mix(select(select(select(select(vec3f(1.0), vec3f(0.74, 0.72, 0.7), gKb == 10), mix(vec3f(1.1, 1.08, 1.04), vec3f(1.0), saltK_), gKb == 9), mix(vec3f(1.0), stone_ / max(soilC_, vec3f(0.02)), stoneIn_() * (1.0 - bared_)), gKb == 8), vec3f(0.76, 0.73, 0.7), gKb == 7), select(select(select(select(vec3f(1.0), vec3f(0.74, 0.72, 0.7), gKa == 10), mix(vec3f(1.1, 1.08, 1.04), vec3f(1.0), saltK_), gKa == 9), mix(vec3f(1.0), stone_ / max(soilC_, vec3f(0.02)), stoneIn_() * (1.0 - bared_)), gKa == 8), vec3f(0.76, 0.73, 0.7), gKa == 7), gBy);
    c = mix(c, meadow_ * vec3f(0.80, 0.96, 0.60), gMoss);
    var gT: vec4f = groundOf(vec2i(gA, gB), vec2f(mix(gBy, 1.0, gOne), select(0.0, (1.0 - gBy) * (1.0 - gOne), gWb > 0.01)) * (gWa + max(gWb, 0.0)), gCanopy + 0.0001, gAt, gdx, gdy, gPlanes, kFine);
    // (Round the stones near, its wind's ripples die down, sand alone; made/bulges `stonesBy`, gone before the lips told end. Round the gate's legs and the
    // DHD's feet the same.)
    let gStones: vec2f = max(stonesBy(gAt.xz) * stonesNear(off), gateBy_(gAt.xz - fr.u_gateAt));
    gT = mix(gT, vec4f(1.0, 0.0, 0.0, 0.0), 0.85 * gStones.y * (gBy * f32(gKa == 6) + (1.0 - gBy) * f32(gKb == 6)));
    // (Each size faded into its mean by GROUND_GLSL before GROUND_PX: nothing ends at a line.)
    if (gKa == 0 || gKb == 0) {
      swardHere_(soilC_, summerOwn(v_at.y));
    }
    // (A wall of rock is cut in blocks: its face between them smooth, hardly any of the small stones its paint is laid in.)
    let gWhole: vec3f = c;
    c = groundToned_(c, stone_, gT.x, gA, gB, mix(gBy, 1.0, gOne), (gWa + gWb) / (gWa + gWb + max(gCanopy, 0.0) + 0.0001), gAt, gPlanes, kFine) * (1.0 - 0.15 * gHollow * gDeep);
    // (Bare rock underfoot nearly none of them: it looked a bed of gravel.)
    c = mix(c, gWhole, select(0.45, 0.88, pieceSlab_ > 0.0) * wallHere_);
    gT = vec4f(gT.x, gT.yzw * (1.0 - select(0.5, 0.85, pieceSlab_ > 0.0) * wallHere_));
    stonesLaid_(&c, &gT, gAt.xz, gdx.xz, gdy.xz, gA, gB, gBy, kFine);
    leavesLaid_(&c, &gT, gAt.xz, gdx.xz, gdy.xz, gNear * (1.0 - gSnow) * (1.0 - clamp(waterK_ + saltK_, 0.0, 1.0)) * smoothstep(0.70, 0.86, min(mesh.y, n.y)), kFine);
    // (Shut in where it meets them: a little darker against them.)
    c *= 1.0 - 0.3 * gStones.x;
    // (Its tone and warmth over a few sizes, broad and soft: ground's own patches, stains.wgsl.)
    c = broadly_(c, v_at.xz, gKa, gKb, gBy, kFine);
    let gKeep: f32 = 1.0 - smoothstep(1.29, 2.58, px);
    // (Wetter ground darker, its hollows first, by its climate's rain and its material (WET: mud, humus and earth the most, snow none), a soft glint of
    // the sun on the wettest.)
    let gSoaks: f32 = select(select(select(0.7, 0.4, gKa == 3 || gKa == 4 || gKa == 6 || gKa == 8), 0.0, gKa == 5 || gKa > 10), 1.0, gKa == 10 || gKa == 7 || gKa == 1);
    let gLow: f32 = select(0.5, 1.0 - smoothstep(0.25, 0.6, mix(gHb, gHa, gBy)), gHa >= 0.0);
    let gWet: f32 = clamp(max(gRainy, gSeep) * gSoaks * (0.20 + (1.0 - 0.20) * gLow) + gMud * (1.0 - gBy * f32(gKa != 10)), 0.0, 1.0) * gKeep;
    c *= mix(vec3f(1.0), vec3f(0.76, 0.76, 0.8), gWet) * (1.0 - 0.22 * gSeep * gSoaks);
    // (Its bare ground's kinds into their mean, the far land's own (`bareTint`), their paint's light and dark kept: over by the pixel they are told one by one under.)
    let gFar_: f32 = smoothstep(0.30, 1.80, px) * clamp(gBareE, 0.0, 1.0);
    if (gFar_ > 0.0) {
      c = mix(c, gPlain_ * gT.x * bareTint(soilC_, stone_, bared_, saltK_, own_.y), gFar_);
    }
    // (Lost into the colour it has from farther off, not at a line: fromHigh.wgsl `paintedFar_`.)
    c = mix(c, gFarOwn, paintedFar_(px));
    if (WALLS_ONLY_) {
      // (Under trees not: their floor and their crowns are more than its paint.)
      if (canopy_ + floor_ < 0.02) {
        wallKeep_(c, gT.yzw, iceGloss_(gWet, px), wood_);
      }
      return;
    }
    // (Their bumps: the light as on its finer slopes, R2.)
    let gFacing: f32 = dot(normalize(gN - gT.yzw), from_);
    lit = max(0.0, lit + 1.10 * (gFacing - facing) * min(1.5, 0.75 / max(level, 0.45)));
    lit *= 1.0 - 0.85 * gShadow;
    if (fr.u_globe.w >= 1.5) {
      wetGround_ = iceGloss_(gWet, px) * (1.0 - gShadow);
      wetN_ = normalize(gN - gT.yzw);
    } else {
      lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, gN), fr.u_sunTo), 0.0), 24.0) * (1.0 - gShadow);
    }
  }
  c = iceDeep_(c, v_at.xz, v_rel, px);
  // (Its water over it, level: nearWaterPaint.ts.)
  if (waterKept() && waterK_ + dampK_ + filmK_ > 0.0) {
    c = waterOver(c, q_, v_at.xz, v_at.y, px);
    c = lakeIce_(c, v_at.xz, v_rel, px);
    lit = lakeLit_(mix(lit, dryLit_, max(waterK_ * (1.0 - sunk_), filmK_)), lakeK_ * lakeSnow_, from_, px);
  }
  if (waterKept() && !kSea_) {
    c = meresOver(c, v_at.y, world_.spacing_ / exp2(v_depth));
    lit = mix(lit, dryLit_, meresK_);
  }
  // (Its lava, its ash, its springs: firePaint.ts.)
  if (ring_ < 0 && burns() && !kSea_ && (fireYears_ < 1e8 || fireAsh_ > 0.0 || fireField_ > -20.0 || fireMolten_ > -90.0)) {
    c = fireOver(c, px);
  }
  if (ring_ >= 0 && burns()) {
    meltOver_(px);
    moltenLights_(c);
  }
  // What stands in the way of the light.
  var t13_: f32 = 1.0;
  var held_: f32 = max(floor_, canopy_);
  if (ground_ > 0.0) {
    t13_ = mix(1.0, openAt(v_at + iceOver_(normalize(v_rel)), n), ground_);
    held_ = max(held_, ground_ * sunMapped_);
  }
  // (Farther, what stands in the open out to where it is small.)
  var open_: f32 = t13_ * wideOpen_(v_at + iceOver_(normalize(v_rel)), held_);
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
    open_ *= 1.0 - shadeOnFloor(crownsC_, dot(mesh, from_)) * (1.0 - select(0.0, ground_ * sunMapped_, ground_ > 0.0));
  }
  // (The sunlit ground round it lights what is turned to it, by its own colour there: a snowfield's white, a meadow's green. Before, the gate's grass's everywhere, and
  // a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  var light: vec3f = plainLit_(under, sky, lit, open_, reflects(c) * levelLit_(falls_), n.y) + besideLand_(v_at, n) * (sky * (1.0 - 0.75 * under_));
  // (Its woods their trees' light, what they shade of one another where no map of the sun's has it: nothing changes where they end.)
  if (canopy_ > 0.0) {
    crownLit_ = crownLight(falls_, -look_, openOver_ * mix(crownsLit(mesh, min(1.0, crownsC_), look_, from_), 1.0, select(0.0, ground_ * sunMapped_, ground_ > 0.0)));
    light = mix(light, crownLit_, canopy_);
  }
  if (!hidden_) {
    light = iceDark_(light);
  }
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
  if (!hidden_) {
    c += (1.0 - planet) * iceGlow_(falls_, n, look_);
  }
  c += (1.0 - planet) * (iceGlint_(v_at.xz, look_, from_, under.ambient * sky, falls_.direct * open_, px) + lakeGlint_(v_at.xz, look_, from_, falls_.direct * open_, px));
  if (wetGround_ > 0.0) {
    let over_: vec3f = woodsMirrored_(falls_, shut_, wetN_, look_, skyRough_(reflect(-look_, wetN_), falls_.ambient) * sky, hills_);
    // (None on a young flow: its rain runs into its pits; the soil's sheen it lies on shone through its rock in pale flecks, 2026-12-27.)
    c += (1.0 - planet) * (1.0 - max(waterK_, filmK_)) * (1.0 - canopy_) * (1.0 - max(0.0, cw30_ - burntAsh_)) * wetShine(wetGround_ * iceDull_(px), wetN_, look_, from_, over_, falls_.direct * open_);
  }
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

// Whether a pixel is its planet's sea and nothing else (`farShare`, whole there): a quarter of a metre of water or more over it, under the sea's level, and no lamp falls on it, whose
// light its bed gives back.
fn seaWhole_() -> bool {
  if (!waterKept() || drowned() || sealess_ > 0.0 || pieceWater_.x < seaFrom_() || v_at.y >= fr.u_land.x + 0.5 || gate_.lavaOn_.x > 0.0) {
    return false;
  }
  if (torch_.torchAt_.w > 0.0 && distance(v_rel, torch_.torchAt_.xyz) < torch_.torchTo_.w) {
    return false;
  }
  if (gate_.gateOn_.x >= 0.5 && length(v_at) <= gateReach_()) {
    return false;
  }
  return gate_.lampsBy_.w < 0.5 || any(abs((v_at.xz - gate_.lampsBy_.xy) * gate_.lampsBy_.z - 12.0) > vec2f(12.0));
}

// The ring its ground is read from, none: -1; a pixel's steps on the chart, m.
var<private> ring_: i32 = -1;

var<private> kdx_: vec2f;

var<private> kdy_: vec2f;

// Whether it is a ledge of a wall of rock: its paint laid as seen from above.
var<private> ledge_: bool = false;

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
  ledge_ = (d.x & 1u) != 0u && fetch_u_onceN(p, 0).x == 0u;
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
  let px: f32 = max(length(fwidth(p)), 0.01);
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
