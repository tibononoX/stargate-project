// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, creepPlaces, forms, herbPlaces, kit, made/blocks, made/cover, made/crowns, made/fire, made/globe, made/inputs, made/look, made/pieces, made/sky, made/treeStands, made/turf, made/wetGround, soils, stonePlaces, sums, treePlaces, world

fn main_() {
  o = vec4u(0u);
  let c: vec2i = fr.u_first + vec2i(gl_FragCoord.xy);
  if (min(c.x, c.y) < 0 || max(c.x, c.y) >= fr.u_cells) {
    return;
  }
  var t1_: u32;
  if (fr.u_what == 0) {
    t1_ = cellHash(c);
  } else {
    t1_ = thingHash(c);
  }
  let h: u32 = t1_;
  let h0: u32 = drawOf(h, 0u);
  let h2: u32 = drawOf(h, 2u);
  let h3: u32 = drawOf(h, 3u);
  var in_: vec2u = vec2u(h0, h0 >> 8u) & vec2u(255u);
  // (A savanna's termite mound where its square's is, in that place in its cell: treePlaces.ts MOUNDS, thingPlaces.ts lainIn.)
  var site_: bool = false;
  if (fr.u_what == 1) {
    let s: vec2i = moundOf_(c / 11);
    if (all(((s >> vec2u(u32(8))) == c))) {
      in_ = vec2u(s & vec2i(255));
      site_ = true;
    }
  }
  let e: vec2f = (vec2f(c - fr.u_tile) + (vec2f(in_) + 0.5) / 256.0) * fr.u_side;
  let q: vec3f = stepTo(stepIn(e));
  thingUp_ = normalize(fr.u_middle + stepIn(e));
  var kind_: i32 = -1;
  // (What lies there: none where none would be in full woods, before its land is read; which, once it is known how its trees stand: thingPlaces.ts.)
  // (What creeps there is told of each cell first, whatever else may lie in it: `creepsHere_` reads it. Asked last, after an `||`, it was the cell before's.)
  let creeps: bool = creepAt_(q);
  let blooms: bool = fieldMayBe_(q);
  if (fr.u_what > 0 && !stoneMay_(site_ || ringed_(mayBe(q, 1.0, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0), c, (vec2f(in_) + 0.5) / 256.0) >= 0 || creeps || blooms, drawOf(h, 12u), !site_, q, thingUp_)) {
    return;
  }
  // (What lies there, on the finest land's triangle under it, the one walked on: its three corners, how much of each. A tree: its own place alone.)
  var in3: array<vec2f, 3>;
  in3[2] = e;
  in3[1] = in3[2];
  in3[0] = in3[1];
  var share3: vec3f = vec3f(1.0, 0.0, 0.0);
  if (fr.u_what > 0) {
    let g: vec2f = fr.u_inLeaf + onPlane(e) * 3145728.0;
    let low: vec2f = floor(g);
    let w: vec2f = g - low;
    let under: bool = w.x >= w.y;
    share3 = select(vec3f(1.0 - w.y, w.y - w.x, w.x), vec3f(1.0 - w.x, w.x - w.y, w.y), under);
    in3[0] = offPlane((low - fr.u_inLeaf) * 3.178914388020833e-7);
    in3[1] = offPlane((low + select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), under) - fr.u_inLeaf) * 3.178914388020833e-7);
    in3[2] = offPlane((low + 1.0 - fr.u_inLeaf) * 3.178914388020833e-7);
  }
  // Its foot's height (land.ts heightAt), then its big forms' a cell either way along each of its face's ways (land.ts bigHeight): how the land lies there.
  // (At one call of landAt, in a loop the compiler keeps: terrainGlsl.ts MAKER_FS.)
  var y: f32 = 0.0;
  let d: vec3f = normalize(fr.u_middle + stepIn(e));
  var own3: array<vec3f, 3>;
  own3[2] = vec3f(0.0);
  own3[1] = own3[2];
  own3[0] = own3[1];
  var map0: vec4f = vec4f(0.0);
  var shape0: vec3f = vec3f(0.0);
  var salt0: f32 = 0.0;
  var water0: vec4f = vec4f(0.0);
  var surface0: f32 = 0.0;
  var tides_: bool = false;
  var deep3: f32 = 0.0;
  var sea0: bool = true;
  var da: vec3f = vec3f(0.0);
  var db: vec3f = vec3f(0.0);
  var falls_: vec2f = vec2f(0.0);
  // (Its heights from its middle's own, level_(), as a piece's are: small numbers.)
  for (var i: i32 = 0; i < select(5, 7, fr.u_what > 0) + fr.u_zero; i++) {
    // (The first, and for what lies there the last two, on its own ground; the other four its big forms'.)
    let at3: i32 = select(i - 4, 0, i == 0);
    let own_: bool = i == 0 || i > 4;
    let by: vec2f = select(e + select(vec2f(0.0, select(-1.0, 1.0, i == 3)), vec2f(select(-1.0, 1.0, i == 1), 0.0), i < 3), in3[at3], own_);
    let x: vec3f = stepIn(by);
    let d_: vec3f = normalize(fr.u_middle + x);
    var y_: f32 = landAt(d_, x, 16.0 + by * 0.38095238095238093, select(70.0, 0.0, own_), fr.u_level, 0.0);
    // (Under its water, its bed, what stands there stands on: landAt has its water's top.)
    if (own_) {
      y_ -= max(0.0, lastWater.x);
    }
    let p: vec3f = stepTo(x) * (1.0 + level_() / world_.R_) + y_ * d_;
    let bed_: f32 = y_ - select(0.0, max(0.0, lastWater.x), seaHere_);
    if (own_) {
      y += share3[at3] * y_;
      deep3 += share3[at3] * lastWater.x;
      own3[at3] = p;
      if (i == 0) {
        // (What a glacier's ice tells there is how far across it, no salt.)
        stoneAcross_ = lastWater.z;
        lastWater.z = select(lastWater.z, 0.0, lastWater.x < -60.0);
        map0 = lastMap;
        shape0 = lastShape;
        formGiven_(formLow_, formHigh_);
        salt0 = lastWater.z;
        sea0 = seaHere_;
        // (None on their salt and their gravel: nearWater.ts barredBy; nor in its lakes and its rivers, but a wet cover's, below.)
        water0 = lastWater;
        surface0 = y_ + lastWater.x;
        tides_ = seasOwn(-lastWater.x, y_ + level_() - fr.u_land.x);
        if (lastWater.z > 0.3 || !stoneStill_(lastWater.w)) {
          return;
        }
      }
    } else if (i < 3) {
      da += select(-p, p, i == 1);
      falls_.x += select(-bed_, bed_, i == 1);
    } else {
      db += select(-p, p, i == 3);
      falls_.y += select(-bed_, bed_, i == 3);
    }
  }
  y += level_();
  // (How high over its own water, its sea's apart; over its sea: land.ts sharesAt, wetGround.ts.)
  water0.x = deep3;
  let sunk_: f32 = select(water0.x, -60.0, tides_);
  let seaOver_: f32 = select(1e6, y - fr.u_land.x, sea0);
  var n: vec3f = normalize(cross(da, db));
  n *= sign(dot(n, d));
  // Its cover there (land.ts sharesAt, glTrial.ts coversHere): its climate so high, moved by where it lies and how its slope faces.
  let pole: vec3f = poleOf();
  let lat: f32 = dot(pole, d);
  let north: f32 = northBy(lat);
  let sunny: f32 = -sign(north) * smoothstep(0.05, 0.3, abs(north)) * dot(n, normalize(pole - d * lat));
  let k: vec3f = look_u_climate(asideOf(fr.u_toMap * d), 0.0).xyz;
  let lapse: f32 = fr.u_land.z;
  let summer_: f32 = map0.y + lapse * (map0.x + fr.u_land.x) + k.x - lapse * y;
  let sr: vec2f = shiftedBy(summer_, map0.z, shape0.x, shape0.y, shape0.z, sunny);
  let warm: f32 = sr.x - k.x;
  winterHere_ = select(100.0, warm - k.x, wintry_());
  var wets: f32 = sr.y / max(0.02, 0.02 * warm + k.y);
  let growing: f32 = growingWarmth(warm, k.x);
  let field: f32 = choiceAt(q, 0.0) + farField(d, 0.0);
  wetLow_ = select(-water0.x, 1000.0, tides_ || water0.x <= -60.0 || water0.z > 0.05);
  // (A river's water, no lake's: land.ts still, terrainGlsl.ts lastWater.)
  wetRun_ = step(0.011811023622047244, water0.y);
  let upBig_: f32 = dot(n, d);
  wetTan_ = sqrt(max(0.0, 1.0 - upBig_ * upBig_)) / max(upBig_, 1e-3);
  wetFloor_ = shape0.x;
  wetBed_ = length(falls_ / max(vec2f(length(da), length(db)), vec2f(1e-3)));
  var t2_: f32;
  if (abs(overSea(y - fr.u_land.x, select(1.0, 0.0, sea0))) < 2.4 && wetTan_ < 0.06) {
    t2_ = tideOf(lookAt_(20, LOOK20_, q, 97), wetLow_);
  } else {
    t2_ = 0.0;
  }
  wetTide_ = t2_;
  coverWeights(sr.x, warm, warm - k.x, wets, growing, dryOf(sr.y, k.z), k.y, 0.0, field, 0.0, overSea(y - fr.u_land.x, select(1.0, 0.0, sea0)));
  // (Its lava, its ash over them; nothing that lies in a hot springs' field nor on molten rock: fire.ts.)
  fireAt(stepTo(stepIn(e)), 0.0);
  fired(warm, wets, field, overSea(y - fr.u_land.x, select(1.0, 0.0, sea0)));
  if (fr.u_what > 0 && (fireField_ > 0.0 || fireMolten_ > 0.0)) {
    return;
  }
  // Its woods' pattern there, as its covers' trees stand where it lies (land.ts woodBy, cover.ts standHere; treePlaces.ts standing).
  let stood_: vec3f = standHere(shape0.x, shape0.y, sunny);
  var wood: f32 = woodsBy(q, 0.0, 0.11, stood_);
  if (fr.u_what == 0) {
    wood *= 2.0 - wood;
  } else {
    var t3_: i32;
    if (site_) {
      t3_ = 23;
    } else {
      t3_ = ringed_(mayBe(q, wood, f32(h2 & 65535u) / 65536.0, f32(h3 & 255u) / 256.0), c, (vec2f(in_) + 0.5) / 256.0);
    }
    kind_ = t3_;
    // (By its own place's water: its last corner's was read since.)
    lastWater = water0;
    if (kind_ < 0 && creeps_ <= 0.0 && !fieldMay_ && !stoneStill_(water0.w)) {
      return;
    }
  }
  // How many of its trees grow there, how big (land.ts woodedAt): none on rock too steep for soil.
  let grown: f32 = grownIn(growing, 0.0, wets, field);
  wets = wateredBy(wets, watered());
  let over: f32 = steepOver(dot(n, d), y);
  // (A savanna's trees off its fires' patches; a desert's cacti where its world has them: cover.ts CACTI, FIRE, forms.ts. land.ts woodedAt: the same.)
  let burntTrees: f32 = 0.4 * cw31_;
  // (Past the trees' limit, some 6.4 °C of growing season, no beach and no bog has one either.)
  let polar_: f32 = select(0.0, 1.0 - smoothstep(5.4, 7.4, growing), wintry_());
  var share: f32 = (1.0 * cw3_ + 1.0 * cw4_ + 0.25 * cw7_ + 1.0 * cw8_ + 0.1 * cw16_ + 1.0 * cw20_ + 0.35 * cw21_ + 0.02 * cw22_ + 1.0 * cw23_ + 0.5 * cw24_ + 0.7 * cw25_ + 0.12 * cw26_ + 1.0 * cw27_ + 0.6 * cw29_ + 0.4 * cw31_ - cw7_ * 0.25 * (1.0 - select(1.0, beltTrees_(), savannaBy_ > 0.0) * unburnt_(lookAt_(35, LOOK35_, q, 2091))) + select(0.0, 0.25 * cw9_ * columnKept_(winterHere_), (world_.forms_ & 32) != 0) - cw16_ * 0.1 * max(isBare(), polar_) - cw26_ * 0.12 * polar_ + cw19_ * 0.12 * smoothstep(5.0, 8.0, warm) - cw24_ * 0.5 * (1.0 - wetTrees(24, wetLow_)) - cw25_ * 0.7 * (1.0 - wetTrees(25, wetLow_)) - cw20_ * 0.5 * gumsBy(wets)) * (1.0 - smoothstep(-0.01, 0.01, over)) * mix(0.2, 1.0, grown);
  // (On lava and ash none where no wood would stand, nor where nothing grows; by hot springs dead ones alone: land.ts woodedAt.)
  share += (burntAsh_ * 0.12 * min(1.0 - isBare(), grown) - burntTrees * max(isBare(), 1.0 - grown)) * (1.0 - smoothstep(-0.01, 0.01, over)) * mix(0.2, 1.0, grown);
  share *= select(max(bedless_(), 0.35), bedless_(), fr.u_what == 0);
  let spring_: bool = fireField_ > -14.0;
  if (spring_) {
    share = select(share * 0.14, 0.0, firePool_ > -4.0 || fireField_ > 30.0);
  }
  var top: i32 = 0;
  var most: f32 = cw0_;
  if (cw1_ > most) {
    most = cw1_;
    top = 1;
  }
  if (cw2_ > most) {
    most = cw2_;
    top = 2;
  }
  if (cw3_ > most) {
    most = cw3_;
    top = 3;
  }
  if (cw4_ > most) {
    most = cw4_;
    top = 4;
  }
  if (cw5_ > most) {
    most = cw5_;
    top = 5;
  }
  if (cw6_ > most) {
    most = cw6_;
    top = 6;
  }
  if (cw7_ > most) {
    most = cw7_;
    top = 7;
  }
  if (cw8_ > most) {
    most = cw8_;
    top = 8;
  }
  if (cw9_ > most) {
    most = cw9_;
    top = 9;
  }
  if (cw10_ > most) {
    most = cw10_;
    top = 10;
  }
  if (cw11_ > most) {
    most = cw11_;
    top = 11;
  }
  if (cw12_ > most) {
    most = cw12_;
    top = 12;
  }
  if (cw13_ > most) {
    most = cw13_;
    top = 13;
  }
  if (cw14_ > most) {
    most = cw14_;
    top = 14;
  }
  if (cw15_ > most) {
    most = cw15_;
    top = 15;
  }
  if (cw16_ > most) {
    most = cw16_;
    top = 16;
  }
  if (cw17_ > most) {
    most = cw17_;
    top = 17;
  }
  if (cw18_ > most) {
    most = cw18_;
    top = 18;
  }
  if (cw19_ > most) {
    most = cw19_;
    top = 19;
  }
  if (cw20_ > most) {
    most = cw20_;
    top = 20;
  }
  if (cw21_ > most) {
    most = cw21_;
    top = 21;
  }
  if (cw22_ > most) {
    most = cw22_;
    top = 22;
  }
  if (cw23_ > most) {
    most = cw23_;
    top = 23;
  }
  if (cw24_ > most) {
    most = cw24_;
    top = 24;
  }
  if (cw25_ > most) {
    most = cw25_;
    top = 25;
  }
  if (cw26_ > most) {
    most = cw26_;
    top = 26;
  }
  if (cw27_ > most) {
    most = cw27_;
    top = 27;
  }
  if (cw28_ > most) {
    most = cw28_;
    top = 28;
  }
  if (cw29_ > most) {
    most = cw29_;
    top = 29;
  }
  if (cw30_ > most) {
    most = cw30_;
    top = 30;
  }
  if (cw31_ > most) {
    most = cw31_;
    top = 31;
  }
  // (On dry land, but what stands in a wet cover's water: treePlaces.ts grownIn, thingPlaces.ts lainIn.)
  let wet_: bool = top >= 24 && top <= 29;
  if (fr.u_what > 0) {
    stonyBy(upBig_, steepOver(upBig_, y), shape0.y, 0.0);
    stoneYear_ = vec2f(summer_, map0.z);
    kind_ = stoneHere_(kind_, top, c, (vec2f(in_) + 0.5) / 256.0, vec2f(upBig_, abs(dot(normalize(cross(own3[1] - own3[0], own3[2] - own3[0])), d))), water0.w, seaOver_);
    kind_ = creepsHere_(kind_, top, f32(drawOf(h, 13u) >> 8u) / 16777216.0);
    kind_ = fieldHere_(kind_, top, q, f32(drawOf(h, 14u) >> 8u) / 16777216.0);
    if (kind_ < 0) {
      return;
    }
  }
  var low_: i32 = -1;
  if (fr.u_what == 0) {
    if (!treeStands(top, sunk_, seaOver_, 1.0, -0.4)) {
      return;
    }
  } else {
    let tide_: bool = top == 27 || top == 28;
    let grownLow_: bool = wet_ && fr.u_what == 2 && kind_ != 11 && kind_ != CREEPER_ && !isStone_(kind_);
    if (!select(seaOver_ >= 0.5 && sunk_ <= select(-0.4, 0.5, top == 25 && kind_ == 9), tide_ || seaOver_ >= 0.5 || sunk_ > -60.0, grownLow_)) {
      return;
    }
    if (grownLow_) {
      var t4_: f32;
      if (top == 26) {
        t4_ = poolOf(lookAt_(13, LOOK13_, q, 43), lookAt_(11, LOOK11_, q, 41), wetTan_);
      } else {
        t4_ = 0.0;
      }
      low_ = wetKind(top, select(wetLow_, seaOver_, tide_), f32((h3 >> 8u) & 255u) / 256.0, water0.y <= 0.0, warm - k.x > 18.0, t4_);
      low_ = kneesIn_(low_, top, wetLow_, f32((h3 >> 8u) & 255u) / 256.0);
      if (low_ < 0) {
        return;
      }
    }
  }
  // (A savanna's on its clumps, crowding its mounds' thickets or off their bare tops: treePlaces.ts MOUNDS; its thorns the same, keptAt.)
  let savanna_: bool = top == 7 && fr.u_what < 2;
  var t5_: f32;
  if (savanna_) {
    t5_ = moundNear_(c, (vec2f(in_) + 0.5) / 256.0);
  } else {
    t5_ = 1e9;
  }
  let near_: f32 = t5_;
  var t6_: f32;
  if (savanna_) {
    t6_ = clumpOf_(q);
  } else {
    t6_ = 1.0;
  }
  let clump_: f32 = t6_;
  var kept: f32 = share;
  if (fr.u_what == 0 && savanna_) {
    if ((world_.forms_ & 64) == 0 && near_ < 1.5) {
      return;
    }
    kept *= clump_ * select(1.0, 4.0, (world_.forms_ & 64) != 0 && near_ < 2.0);
  }
  let at: vec2u = (vec2u(c & vec2i(255)) << vec2u(u32(8))) | in_;
  let south: u32 = select(0u, 1u, f32((h3 >> 16u) & 255u) / 256.0 >= smoothstep(-0.05, 0.05, north));
  if (fr.u_what > 0) {
    // What lies there (thingPlaces.ts lainIn): none on the bare rock over the trees, ragged as the land is painted (glTrial.ts linesAt), but stones.
    let rough: f32 = 260.0 * (lookAt_(15, LOOK15_, q, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q, 46) - 0.5) + farRough(d, 0.0);
    let rock: f32 = select(smoothstep(-12.0 * lapse, 12.0 * lapse, 3.0 - summer_ + lapse * rough), 1.0, over > 0.0);
    let grows: f32 = smoothstep(0.35, 1.3, wets) * smoothstep(3.0, 7.0, sr.x) * (1.0 - rock);
    let wooded: f32 = wood * share;
    var n3: vec3f = normalize(cross(own3[1] - own3[0], own3[2] - own3[0]));
    n3 *= sign(dot(n3, d));
    let up: vec2f = vec2f(dot(n3, d), dot(n, d));
    let steep: vec2f = sqrt(max(vec2f(0.0), 1.0 - up * up)) / up;
    // (A salt flat's rim, its glasswort's alone among what is small: nearWater.ts RIM.)
    let bushes_: bool = kind_ == 0 && low_ < 0;
    var t8_: i32;
    if (low_ >= 0) {
      t8_ = herbOf_(bushWet_(low_, top), top);
    } else {
      var t7_: i32;
      if (fr.u_what > 1 && salt0 > 0.14 && kind_ != 11 && !isStone_(kind_)) {
        t7_ = herbOf_(36, 28);
      } else {
        t7_ = ofCover(kind_, top, f32((h3 >> 8u) & 255u) / 256.0);
      }
      t8_ = t7_;
    }
    kind_ = t8_;
    var t9_: f32;
    if (low_ >= 0) {
      t9_ = select(1.0 - rock, 0.0, kind_ < 0);
    } else {
      t9_ = keptAt(kind_, q, wooded, share, grows, steep.x, steep.y, top, sr.x, rock, wets, near_, clump_);
    }
    var chance_: f32 = f32(h2 >> 16u) / 65536.0;
    if (chance_ >= t9_ && bushes_) {
      // (Its bush does not stand there: what had its place before may.)
      chance_ = (chance_ - t9_) / (1.0 - t9_);
      kind_ = afterBush_(kind_, top, f32((h3 >> 8u) & 255u) / 256.0);
      t9_ = keptAt(kind_, q, wooded, share, grows, steep.x, steep.y, top, sr.x, rock, wets, near_, clump_);
    }
    if (chance_ >= t9_) {
      return;
    }
    if (low_ == 37) {
      y = max(y, surface0 + level_());
    }
    // (Right under a wall of ice the larger of its blocks, heaps half of them over 3 m: under one 30 m high the rest were specks.)
    let nth_: f32 = f32((h0 >> 16u) & 255u) / 255.0;
    let fewer_: f32 = (1.0 - nth_) * (1.0 - nth_) * (1.0 - nth_);
    // (Between the heaps, the small cells' too, 0.4 to 1.7 m, most of them small: under 0.6 m they were crumbs on bare snow.)
    let footed_: f32 = smoothstep(0.0, 0.35, stoneNears_);
    let least_: f32 = select(0.0, footed_ * mix(0.09, 0.57, nth_ * nth_), stoneLand_ == 3 && fr.u_what == 2);
    let size_: f32 = bushHeld_(kind_, bushSpread_(kind_, clamp(max(least_, sizeIn(kind_, select(nth_, mix(nth_, 1.0 - fewer_ * fewer_, footed_), stoneLand_ == 3), grows)), 0.0, 1.0)), sr.x);
    // (Which of its world's rocks or stones it is: as it broke, or worn round; thingPlaces.ts brokenAt, formOf.)
    if (!isStone_(kind_) && (kind_ == 1 || kind_ == 11)) {
      let broken: f32 = min(0.92, 0.12 + 0.55 * (1.0 - smoothstep(0.0, 9.0, warm)) + 0.2 * (1.0 - smoothstep(0.15, 0.5, wets)) + 0.3 * rock + 0.35 * smoothstep(0.2, 0.6, steep.y));
      let fresh: bool = f32((h3 >> 8u) & 255u) / 256.0 < broken;
      if (kind_ == 11) {
        kind_ = select(kind_, 12, fresh);
      } else {
        kind_ += select(0, 4, fresh) + i32((h3 & 255u) >> 6u);
        if (kind_ == 8 && size_ < 0.16) {
          kind_ = 5;
        }
      }
    }
    let mean: u32 = u32(clamp(floor((warm + 1.5 * (field - 2.0 * farField(d, 0.0)) - -64.0) * 8.0 + 0.5), 0.0, 1023.0));
    let half_: u32 = u32(clamp(floor(k.x * 8.0 + 0.5), 0.0, 255.0));
    // (3: on its ground, in a field of flowers: world/src/strewn.rs closes it.)
    let lies: u32 = select(select(select(0u, 3u, inField_ && fr.u_what == 2), 1u, rock > 0.5), 2u, -1.0 - summer_ + lapse * (0.7 * rough - 900.0 * max(0.0, 0.78 - up.y)) > 0.0);
    o = vec4u(at.x | (at.y << 16u), bitcast<u32>(y), ((((u32(floor(127.0 * size_ + 0.5)) | (u32(kind_) << 7u)) | (u32(top) << 13u)) | (south << 18u)) | (mean << 19u)) | ((half_ & 7u) << 29u), ((((1u | ((half_ >> 3u) << 1u)) | (lies << 6u)) | (climbOf(da - d * (dot(da, n3) / up.x), d) << 8u)) | (climbOf(db - d * (dot(db, n3) / up.x), d) << 16u)) | (u32(255.0 * min(1.0, wooded) + 0.5) << 24u));
    return;
  }
  // Its stand, its mothers (treeStands.ts): how many grow there, how old, of what kind; a taiga's patch of one age, by its last fire, but a few it spared (treePlaces.ts grownIn: the same).
  let h6: u32 = drawOf(h, 6u);
  let aside: u32 = drawOf(h, 9u);
  let apart: bool = apartOf_(top) > 0.5;
  let taiga_: bool = top == 3;
  let jungle_: bool = top == 8;
  let all_: bool = spring_ || top == 30;
  let off_: vec2f = (vec2f(in_) + 0.5) / 256.0;
  let kin: vec2f = kinAt(apart, c, off_);
  var t10_: i32;
  if (taiga_) {
    t10_ = burnOf_(lookAt_(35, LOOK35_, q, 2091));
  } else {
    t10_ = -1;
  }
  let burn: i32 = t10_;
  var t11_: i32;
  if (burn >= 0) {
    t11_ = select(burn, 2, burn == 0 && byteOf(h6, 16) < 0.05);
  } else {
    t11_ = stageAt(apart, c, off_, aside);
  }
  let stage: i32 = t11_;
  var t13_: f32;
  if (taiga_) {
    t13_ = select(0.9, 0.5, burn == 0);
  } else {
    var t12_: f32;
    if (top == 4) {
      t12_ = clamp(firShare(warm, field), 0.04, 0.96);
    } else {
      t12_ = 0.0;
    }
    t13_ = t12_;
  }
  let firs: f32 = t13_;
  var t14_: f32;
  if (top == 4) {
    t14_ = below_(vec2f(2.0, 3.0), sr.x - warm) * smoothstep(8.0, 10.0, warm) * smoothstep(700.0, 1100.0, y - fr.u_land.x);
  } else {
    t14_ = 0.0;
  }
  let cloud: f32 = t14_;
  let roof_: bool = f32(h2 & 65535u) / 65536.0 < wood && f32(h2 >> 16u) / 65536.0 < kept * select(1.4, 1.8, apart) * mix(1.0, kin.x, select(0.65, 0.8, apart)) * select(1.0, 1.4, stage == 0);
  let thick_: f32 = mix(1.0, kin.x, select(0.9, 0.95, apart)) * kept * wood;
  let under_: f32 = select(3.0, 1.2, apart);
  let gaps_: f32 = select(0.5, 0.08, apart);
  let chance_: f32 = f32(h6 & 65535u) / 65536.0;
  let low_may: bool = !all_ && chance_ < max(under_, gaps_) * thick_;
  if (!roof_ && !low_may) {
    return;
  }
  // Four kinds it could be, each by one number (its stand's, its mother's, its own): two for the roof, the one that does best in its stand's age; two under it.
  let share_: vec2f = select(select(vec2f(0.32, 0.3), vec2f(0.15, 0.4), apart), vec2f(0.08, 0.12), jungle_);
  let own_: f32 = byteOf(h3, 0);
  var most_: f32 = -1.0;
  var mostUnder_: f32 = -1.0;
  var roofKind: i32 = -1;
  var underKind: i32 = -1;
  for (var n: i32 = 0; n < 4 + fr.u_zero; n++) {
    if (select(!low_may, !roof_, n < 2)) {
      continue;
    }
    var t19_: f32;
    if (n == 0) {
      var t16_: f32;
      if (own_ < share_.x) {
        t16_ = smoothstep(0.03, 0.97, lookAt_(13, LOOK13_, q, 43));
      } else {
        var t15_: f32;
        if (own_ < share_.x + share_.y && kin.y >= 0.0) {
          t15_ = kin.y;
        } else {
          t15_ = byteOf(h3, 8);
        }
        t16_ = t15_;
      }
      t19_ = t16_;
    } else {
      var t18_: f32;
      if (n == 2) {
        var t17_: f32;
        if (own_ < 0.5 && kin.y >= 0.0) {
          t17_ = kin.y;
        } else {
          t17_ = byteOf(h3, 8);
        }
        t18_ = t17_;
      } else {
        t18_ = byteOf(h6, 24);
      }
      t19_ = t18_;
    }
    let u: f32 = t19_;
    let r: f32 = (u - cloud) / (1.0 - cloud);
    var t32_: u32;
    if (top == 7) {
      t32_ = savannaOf(u, wets, winterHere_);
    } else {
      var t31_: u32;
      if (top == 9) {
        t31_ = 12u;
      } else {
        var t30_: u32;
        if (jungle_) {
          t30_ = jungleOf(u, f32(h3 >> 24u) / 256.0, warm, wets, q);
        } else {
          var t29_: u32;
          if (top == 16) {
            t29_ = select(5u, 15u, u < smoothstep(17.0, 20.0, warm) * smoothstep(2.0, 6.0, winterHere_));
          } else {
            var t28_: u32;
            if (top == 19) {
              t28_ = 19u;
            } else {
              var t27_: u32;
              if (top == 20) {
                t27_ = evergreenOf(u, wets, shape0.x);
              } else {
                var t26_: u32;
                if (top == 21) {
                  t26_ = mediterraneanOf(u, shape0.x, shape0.y, y - fr.u_land.x, winterHere_);
                } else {
                  var t25_: u32;
                  if (top == 22) {
                    t25_ = select(select(24u, 3u, u < 0.7), 8u, u < 0.4);
                  } else {
                    var t24_: u32;
                    if (top == 23) {
                      t24_ = rainforestOf(u, winterHere_);
                    } else {
                      var t23_: u32;
                      if (top == 30 || top == 31) {
                        t23_ = select(select(3u, 5u, warm > 4.0 && u < 0.4 && (world_.forms_ & 4) != 0), 10u, warm > 15.0);
                      } else {
                        var t22_: u32;
                        if (wet_) {
                          t22_ = wetTreeOf(top, u, warm, warm - k.x);
                        } else {
                          var t21_: u32;
                          if (u < cloud) {
                            t21_ = cloudTreeOf(u / cloud, q);
                          } else {
                            var t20_: u32;
                            if (r < firs) {
                              t20_ = coniferOf(r / firs, warm, wets, grown, shape0.y);
                            } else {
                              t20_ = broadleafOf((r - firs) / (1.0 - firs), warm, share);
                            }
                            t21_ = t20_;
                          }
                          t22_ = t21_;
                        }
                        t23_ = t22_;
                      }
                      t24_ = t23_;
                    }
                    t25_ = t24_;
                  }
                  t26_ = t25_;
                }
                t27_ = t26_;
              }
              t28_ = t27_;
            }
            t29_ = t28_;
          }
          t30_ = t29_;
        }
        t31_ = t30_;
      }
      t32_ = t31_;
    }
    let k: i32 = i32(t32_);
    let does: vec4f = world_.treeOwn_[k];
    if (n < 2) {
      let worth: f32 = select(select(select(f32(1 - n), does.y, stage == 2), does.z, stage == 0), -1.0, byteOf(aside, 4) >= fract(0.5 * does.w) * 2.0);
      if (worth > most_) {
        most_ = worth;
        roofKind = k;
      }
    } else {
      let worth: f32 = select(does.y, does.z, apart);
      if (worth > mostUnder_) {
        mostUnder_ = worth;
        underKind = k;
      }
    }
  }
  var lower: u32 = 0u;
  if (underKind >= 0) {
    lower = select(0u, 4u, chance_ < under_ * (0.3 + 0.7 * world_.treeOwn_[underKind].y) * thick_) | select(0u, 8u, chance_ < gaps_ * thick_);
  }
  if (roofKind < 0 && lower == 0u) {
    return;
  }
  let kind: i32 = select(underKind, roofKind, roofKind >= 0);
  // (Its age by its stand's, more young at an edge; its height by where it lies: treePlaces.ts HEIGHTS. A heath's trees, a bog's, a rainforest's hemlocks, young.)
  let heath_: bool = top == 22;
  let rainforest_: bool = top == 23;
  let sick_: bool = top == 26;
  let t0: f32 = f32(h0 >> 24u) / 256.0;
  let elders: vec2f = select(world_.treeElders_[kind >> 1u].zw, world_.treeElders_[kind >> 1u].xy, (kind & 1) == 0);
  let young_: u32 = lowAge(h2);
  var t35_: u32;
  if (roofKind < 0) {
    t35_ = young_;
  } else {
    var t34_: u32;
    if (all_ && kind != 12 && kind != 18) {
      t34_ = select(5u, 6u, t0 < 0.3);
    } else {
      var t33_: u32;
      if (heath_ || sick_ || (rainforest_ && kind == 0)) {
        t33_ = select(1u, 0u, t0 < 0.5);
      } else {
        t33_ = ageAt(stage, t0, edgesBy(q, stood_), f32(drawOf(h, 5u) >> 8u) / 16777216.0, elders.x, elders.y);
      }
      t34_ = t33_;
    }
    t35_ = t34_;
  }
  let age: u32 = t35_;
  var grows_: f32 = 0.75 + 0.45 * f32((h0 >> 16u) & 255u) / 255.0;
  if (roofKind < 0) {
    grows_ = lowSize(h2, young_);
  } else if (age == 4u || age == 6u) {
    grows_ = 0.9 + 0.25 * (grows_ - 0.75);
  }
  let tall: f32 = (1.0 + 0.12 * shape0.x - 0.15 * shape0.y) * select(select(1.0, 1.08, burn == 2), 0.5, burn == 0);
  let its_: f32 = mix(0.35, 1.0, grown) * tall * select(select(1.0, 0.42, sick_), 0.6, heath_);
  let size: f32 = grows_ * its_;
  // (One of the roof's: what grows there in its place, if it finds no room: treeStands.ts LOWER.)
  var t36_: u32;
  if (roofKind >= 0 && lower != 0u) {
    t36_ = (u32(underKind) << 20u) | (min(127u, u32(floor(lowSize(h2, young_) * its_ / 0.01 + 0.5))) << 25u);
  } else {
    t36_ = 0u;
  }
  let else_: u32 = t36_;
  if (roofKind < 0) {
    lower |= 2u;
  }
  // (Whose groups it is drawn in, far off; by the equator, either half's seasons by its own chance.)
  let groves: u32 = select(select(select(select(select(select(select(select(0u, 5u, top == 21), 4u, top == 20), 3u, top == 8), 2u, top == 7), 1u, top == 4), 3u, wet_), 1u, heath_ || rainforest_ || (wet_ && (kind < 13 || kind == 27))), 3u, kind >= 13 && kind < 20);
  // (Its snow in four bits: two of their own, the two lowest of its wood's thickness.)
  let snow_: u32 = snowTold_(warm + 1.5 * (field - 2.0 * farField(d, 0.0)), k.x, drawOf(at.x | (at.y << 16u), 1u));
  let round_: u32 = u32(255.0 * min(1.0, wood * share) + 0.5);
  o = vec4u(at.x | (at.y << 16u), bitcast<u32>(y), (((min(127u, u32(floor(size / 0.01 + 0.5))) | ((u32(kind) * 7u + age) << 7u)) | (groves << 16u)) | (south << 19u)) | else_, (((1u | lower) | (u32(3.0 * treeCold_(kind) + 0.5) << 4u) | ((snow_ >> 2u) << 6u) | (climbOf(da, d) << 8u)) | (climbOf(db, d) << 16u)) | (select(round_, (round_ & 252u) | (snow_ & 3u), wintry_()) << 24u));
}

var<private> o: vec4u;
