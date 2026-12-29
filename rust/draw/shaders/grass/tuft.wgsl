//! uses: grass/grasses, fields, fieldsSeen, fromHigh, landTone, made/blocks, made/flora, made/globe, made/groundPaint, made/inputs, made/look, made/turf, pressing, soils, tufts

// A tuft's numbers worked out, near on its patch or far on its card (`tf.u_far`): today's `TUFT_VS`, as it was made into made/pass_tufts_corners.
// Run by pass/tufts.wgsl.

fn main_() {
  var p: vec2f;
  var y: f32;
  var wider: f32;
  var turn: f32;
  var order: f32;
  var chance: f32;
  var n: vec3f;
  var cover: vec2f;
  var in_: vec2f = vec2f(0.5);
  if (tf.u_far > 0.5) {
    p = a_far0.xy;
    y = a_far0.z;
    wider = a_far0.w;
    n = normalize(vec3f(-a_far1.x, 1.0, -a_far1.y));
    cover = a_far1.zw;
    // (By where it is, the chart moving or not: look.ts u_unrolled.)
    let h: f32 = one(vec2i(floor((p + fr.u_unrolled) * 3.0)), 77);
    turn = 6.283 * h;
    order = 0.0;
    chance = fract(h * 43.7);
  } else {
    // (The ground under it, as its triangles lie: land.ts groundAt, each square of their grid cut along its main diagonal.)
    let toGrid: mat2x2f = mat2x2f(a_toGrid.xy, a_toGrid.zw);
    let g: vec2f = a_g0.xy + toGrid * a_tuft.xy;
    let c: vec2i = clamp(vec2i(floor(g)), vec2i(0), vec2i(4));
    let f: vec2f = g - vec2f(c);
    var h: array<f32, 38> = array<f32, 38>(a_g0.z, a_g0.w, a_g1.x, a_g1.y, a_g1.z, a_g1.w, a_g2.x, a_g2.y, a_g2.z, a_g2.w, a_g3.x, a_g3.y, a_g3.z, a_g3.w, a_g4.x, a_g4.y, a_g4.z, a_g4.w, a_g5.x, a_g5.y, a_g5.z, a_g5.w, a_g6.x, a_g6.y, a_g6.z, a_g6.w, a_g7.x, a_g7.y, a_g7.z, a_g7.w, a_g8.x, a_g8.y, a_g8.z, a_g8.w, a_g9.x, a_g9.y, a_g9.z, a_g9.w);
    let k: i32 = c.y * 6 + c.x;
    let h00: f32 = h[k];
    let h10: f32 = h[k + 1];
    let h01: f32 = h[k + 6];
    let h11: f32 = h[k + 7];
    let rise: vec2f = select(vec2f(h11 - h01, h01 - h00), vec2f(h10 - h00, h11 - h10), f.x >= f.y);
    y = h00 + rise.x * f.x + rise.y * f.y;
    let slope: vec2f = transpose(toGrid) * rise;
    n = normalize(vec3f(-slope.x, 1.0, -slope.y));
    p = a_patch.xy + a_tuft.xy;
    wider = a_patch.z;
    cover = a_g9.zw;
    in_ = a_tuft.xy / 4.0;
    // (Each patch's tufts its own: turned and chosen by where the patch is.)
    let h_: f32 = one(vec2i(floor((a_patch.xy + fr.u_unrolled) / 4.0 + 0.5)), 78);
    turn = a_tuft.z + 6.283 * h_;
    order = a_tuft.w;
    chance = fract(a_tuft.w * 97.3 + h_ * 11.3 + a_tuft.z);
  }
  let q_: vec3f = qAt(p);
  var turf: vec4f = turfAt(q_, p);
  // (Its cover (land.ts packCovers): the first of its square's two where that one's share, read between its corners, is over a half, its border as the
  // ground has it, a tuft here and there over it.)
  var tone_: vec3f = fr.u_grass;
  var kind: i32 = -1;
  var low_: f32 = 0.0;
  var grassy: f32 = grassyHere(y);
  {
    let c_: vec2i = vec2i(cover);
    let of_: vec4f = vec4f(f32((c_.x >> 14u) & 31), f32((c_.x >> 19u) & 31), f32((c_.y >> 8u) & 31), f32((c_.y >> 13u) & 31)) / 31.0;
    let first: f32 = mix(mix(of_.x, of_.y, in_.x), mix(of_.z, of_.w, in_.x), in_.y) + 0.2 * (fract(chance * 13.7) - 0.5);
    let is_: i32 = select((c_.x >> 5u) & 31, c_.x & 31, first > 0.5);
    tone_ = plantsOf(is_, f32((c_.x >> 10u) & 15) / 15.0);
    grassy = grassyOf(is_);
    // (Its woods where its cover is woods, standing as its trees do (biomeKit.ts stand), as nearGround has them: its grass grown back elsewhere.)
    let wild: f32 = turf.y;
    turf.y = woodAt_1(q_, p, standOf_(is_)) * woodedOf(is_) * f32(c_.y & 255) / 255.0;
    turf.x *= (1.0 - 0.8 * turf.y) / max(1.0 - 0.8 * wild, 0.2);
    // (Low in a field of flowers: fields.wgsl; its colour theirs from farther than they are drawn.)
    let ground_: i32 = fieldGround_(is_);
    low_ = fieldAt_(q_, ground_) * (1.0 - turf.y);
    fieldShares_ = select(vec4f(0.0), vec4f(vec4i(0, 1, 2, 3) == vec4i(ground_)), ground_ >= 0);
    fieldTuft_ = true;
    kind = grassKindOf(is_, turf.y, summerHere(y), smoothstep(0.2, 0.8, same((p + fr.u_unrolled) * 0.3, 84)), chance);
    tone_ *= select(vec3f(1.0), grassRow(kind, 2).xyz, kind >= 0);
  }
  // (As thick as its kind grows (its world's, in patches some 3 m across, its tint on its cover's tone), in its bunches; none where none grows.)
  let k0: vec4f = grassRow(kind, 0);
  var shown: f32 = select(0.0, smoothstep(0.0, 0.25, turf.x * grassy * 1.2 * k0.y - 0.12 - 0.85 * chance), kind >= 0);
  shown *= mix(1.0, smoothstep(0.4, 0.6, same((p + fr.u_unrolled) * 3.3, 79)), k0.z);
  var there: f32 = 1.0;
  var fade: f32 = 1.0;
  if (tf.u_far < 0.5) {
    // (Near, how much of it is there so far off, this frame: all of a patch's tufts to 5 m, a quarter at 20 m (draw/src/grass.rs TUFTS), each a little narrower
    // where they stand thick, giving way to the cards, or, none farther, gone by the end of how far they are drawn. The cards: grassCards.ts cardVs.)
    let off: f32 = length(vec3f(p.x, y, p.y) - fr.u_eyeAt);
    let share_: f32 = clamp(5.0 / off, 0.025, 1.0);
    there = clamp(20.0 / off, 0.1, 1.0) / mix(0.85, 1.0, smoothstep(5.0, 20.0, off));
    fade = smoothstep(0.0, 0.12, 1.12 - order / share_) * (1.0 - smoothstep(0.75 * fr.u_grassReach, fr.u_grassReach, off)) * (1.0 - comes(length(p - fr.u_eyeAt.xz), 22.40, 32.0, fract(chance * 7.7)));
    // (Nor right under an eye so high, the cards come in there in their place: desk's meadowed.rs OVER.)
    fade *= 1.0 - smoothstep(45.0, 70.0, fr.u_eyeAt.y - y);
  }
  shown = select(shownOnGround(shown, q_, y, n), 0.0, overMouth_(p, select(0.1, 0.4 * wider, tf.u_far > 0.5)));
  let own: vec3f = toneOnGround(tone_, q_, vec3f(p.x, y, p.y), n, vec3f(wider, chance, turf.w));
  // (The gust crossing it: where its front is, in its own phase.)
  let gust: f32 = dot(p + fr.u_unrolled, fr.u_wind.xy) * 0.045 + 0.35 * lookAt_(22, LOOK22_, q_, 36);
  // (As dense to the eye the farther, their blades wider; a card's scale, its own. 64 more to its kind: one of those near the feet alone, no seed stems. 128 more: a ship may be over it, or was.)
  t_root = vec4f(p.x, y, p.y, wider / there);
  t_form = vec4f(lowIn_((0.09 + 0.25 * turf.z) * k0.x / 0.32, low_) * shown, turn, chance, gust);
  t_tone = vec4f(own, shown);
  t_lie = vec4f(n.xz, fade, f32(max(kind, 0) + select(0, 64, order > 0.25) + select(0, 128, tf.u_far < 0.5 && nearPress_(vec3f(p.x, y, p.y)))));
}

// Whether a place, or one so near it, is over a cave's mouth, where the land is open.
fn overMouth_(p: vec2f, near: f32) -> bool {
  for (var k: i32 = 0; k < 4; k++) {
    let g = &trodden.gaps[k];
    if ((*g).at.w <= 0.0) { continue; }
    let rel: vec2f = p - (*g).at.xy;
    let along: f32 = (dot(rel, (*g).way.zw) - (*g).at.z) / (*g).at.w;
    if (along < 0.0 || along > 15.0) { continue; }
    let i: i32 = min(i32(along), 14);
    let sides: vec2f = mix(gapSides_(k, i), gapSides_(k, i + 1), along - f32(i));
    let x: f32 = dot(rel, (*g).way.xy);
    if (x > sides.x - near && x < sides.y + near) { return true; }
  }
  return false;
}
fn gapSides_(k: i32, i: i32) -> vec2f {
  let two: vec4f = trodden.gaps[k].sides[i / 2];
  return select(two.xy, two.zw, i % 2 == 1);
}

// How tall a tuft is, `low` of the way into a field of flowers: no taller there than 12 cm, whatever grass it is, or they were lost in it.
fn lowIn_(high: f32, low: f32) -> f32 { return mix(high, min(high, 0.12), low); }

// A tuft's colour, its kind's own tone_ there: at_ its root, n its ground's normal, own_ how wide, its chance, its ground's dry patches (turf.w). (Out of main_, to keep it under 100 lines.)
fn toneOnGround(tone_: vec3f, q_: vec3f, at_: vec3f, n: vec3f, own_: vec3f) -> vec3f {
  let p: vec2f = at_.xz;
  let y: f32 = at_.y;
  let wider: f32 = own_.x;
  let chance: f32 = own_.y;
  // (Its colour the ground's there: its meadow's, its dry patches' (nearGround), the tone of its textures under its root; each tuft a little its own.)
  var own: vec3f = mix(tone_ * vec3f(0.8, 0.9, 0.78), grassAt(tone_, lookAt_(14, LOOK14_, q_, 44)), 0.5) * mix(vec3f(0.78, 0.93, 0.8), vec3f(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, own_.z)) / vec3f(0.93, 0.985, 0.875);
  // (As wide as it stands for: a card's whole patch, metres of it farther off.)
  let size: f32 = select(0.06, wider, tf.u_far > 0.5);
  if (fr.u_groundOn > 0.5) {
    own *= groundOf(vec2i(0, 0), vec2f(1.0, 0.0), 0.0, vec3f(p.x, y, p.y), vec3f(size, 0.0, 0.0), vec3f(0.0, 0.0, size), groundPlanes(n), size).x;
  }
  // (Its ground's patches of marsh and of straw, seen from high up, are its own too: landTone.wgsl. Its meadow's alone: where another ground lies, no grass stands.)
  toneQ_ = q_;
  toneKinds_ = vec4f(1.0, 0.0, 0.0, 0.0);
  toneFar_ = true;
  own = farMosaic(own, normalize(world_.R_ * fr.u_eyeAxes[1] + q_), max(size, 0.0012 * length(p - fr.u_eyeAt.xz)), 0.0);
  // (A card less so the more tufts it has, theirs in its picture: as much whatever their size, each had shown as a block from above.)
  own *= 1.0 + 0.16 * select(1.0, min(1.0, 1.5 / wider), tf.u_far > 0.5) * (fract(chance * 5.7) - 0.5);
  return own;
}

// What its ground leaves shown of a tuft so shown, there (q_, y m high), its ground's normal n: none on bare rock nor snow, nor under the season's
// snow, nor by the sea's edge. (Out of main_, as it was, to keep it under 100 lines.)
fn shownOnGround(shown_: f32, q_: vec3f, y: f32, n: vec3f) -> f32 {
  var shown: f32 = shown_;
  // (None on bare rock or snow: the ground's own lines there, glTrial.ts linesAt; docs/LAND_UP_CLOSE_PLAN.md phase 1.)
  let rough_: f32 = 260.0 * (lookAt_(15, LOOK15_, q_, 45) - 0.5) + 120.0 * (lookAt_(16, LOOK16_, q_, 46) - 0.5) + farRough(normalize(fr.u_up + q_ / world_.R_), 0.0);
  let over_: f32 = steepOver(n.y, y);
  let bare_: f32 = max(smoothstep(-12.0 * fr.u_here.z, 12.0 * fr.u_here.z, 3.0 - summerHere(y + rough_) - lowland_(y + rough_)), smoothstep(-0.01, 0.01, over_));
  // (Few on a stony slope, as its ground is painted there: soils.wgsl; asked only where a slope could be one.)
  if (over_ > -0.2 && n.y < 0.99) {
    let border_: f32 = raggedAt(q_, 0.0);
    stonyBy(n.y, over_, 0.0, 0.0);
    shown *= 1.0 - stony_;
  }
  shown *= (1.0 - bare_) * (1.0 - smoothstep(-14.0 * fr.u_here.z, 14.0 * fr.u_here.z, -1.0 - summerHere(y + 0.7 * rough_ - 900.0 * max(0.0, 0.78 - n.y))));
  // (Nor under the season's snow: its summer less how much colder it is now, glTrial.ts seasonDrop, as the ground's, cover.ts.)
  // (Its edge where the ground has it, made/ground.wgsl `snowNow_`: by the same patches, asked only where they could tell. Told by its warmth alone, grass stood all
  // over a plain's snow in dark specks, 2026-12-26.)
  var snowed_: f32 = -1.0 - (summerHere(y) - fr.u_drop);
  if (shown > 0.0 && abs(snowed_) < 6.0) {
    let edge_: f32 = raggedAt(q_, 0.0);
    let choice_: f32 = clamp(2.4 * (0.55 * lookAt_(23, LOOK23_, q_, 2093) + 0.3 * lookAt_(24, LOOK24_, q_, 2093) - 0.425) + edge_, -1.0, 1.0);
    snowed_ += 5.0 * ragged_ - 1.5 * (choice_ - farField(normalize(fr.u_up + q_ / world_.R_), 0.0));
  }
  shown *= 1.0 - smoothstep(-1.0, 0.2, snowed_);
  // (Nor by the sea's edge. Well under its level, its squares are bare already where that stands, land.ts coversAt; else a hollow lower than it.)
  shown *= select(smoothstep(0.2, 1.0, y - fr.u_sea), 1.0, y < fr.u_sea - 0.6);
  return shown;
}

var<private> a_tuft: vec4f;

var<private> a_patch: vec4f;

var<private> a_toGrid: vec4f;

var<private> a_g0: vec4f;

var<private> a_g1: vec4f;

var<private> a_g2: vec4f;

var<private> a_g3: vec4f;

var<private> a_g4: vec4f;

var<private> a_g5: vec4f;

var<private> a_g6: vec4f;

var<private> a_g7: vec4f;

var<private> a_g8: vec4f;

var<private> a_g9: vec4f;

var<private> a_far0: vec4f;

var<private> a_far1: vec4f;
