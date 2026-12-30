// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls, falls/lamps, falls/leaves, falls/shade, falls/suns, foot, glowed, made/blocks, made/cover, made/crowns, made/flora, made/globe, made/ground, made/inputs, made/specked, made/strewn, specks, suns_told, stones/seated

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  // (Whether it is a rock; how much light is left in its hollows.)
  var rock_: bool = false;
  var left_: f32 = 1.0;
  var soiled_: f32 = 0.0;
  // (Over some seven pixels wide, by `v_ball.y`, as the model it takes over from; smaller, as it goes, the same ones each frame.)
  if (!select(shownBy(v_shown), shownNow(v_shown), v_ball.y < 0.3)) {
    discard;
  }
  let p_: vec2f = vec2f(2.0 * v_on.x - 1.0, 1.0 - 2.0 * v_on.y);
  let spot_: vec3f = v_right * (p_.x * v_lies.y - p_.y * v_lies.x) + v_up * dot(p_, v_lies);
  let cell_: vec2f = min(floor(v_cell.xy), vec2f(6.0));
  var in_: vec2f = v_cell.xy - cell_;
  // (The three of a cell's four that lie towards the sheet's middle and away from it, up and down there: the other way, near its corners all three were seen from
  // the ground, where what is flat has gone.)
  let from_: vec2f = v_cell.xy - 3.5;
  let turn_: bool = from_.x * from_.y < 0.0;
  if (turn_) {
    in_.x = 1.0 - in_.x;
  }
  var a_: vec2f = vec2f(0.0);
  var b_: vec2f = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), in_.x > in_.y);
  var d_: vec2f = vec2f(1.0);
  if (turn_) {
    a_.x = 1.0 - a_.x;
    b_.x = 1.0 - b_.x;
    d_.x = 1.0 - d_.x;
  }
  var c_: vec4f = vec4f(0.0);
  var n_: vec3f = vec3f(0.0);
  var t_: vec2f = vec2f(0.0);
  take_specks(cell_ + a_, 1.0 - max(in_.x, in_.y), spot_, &c_, &n_, &t_);
  take_specks(cell_ + b_, abs(in_.x - in_.y), spot_, &c_, &n_, &t_);
  take_specks(cell_ + d_, min(in_.x, in_.y), spot_, &c_, &n_, &t_);
  // (A small plant's flowers' heads, told apart in its pictures, how bright and how many: only those open now are there; its colours by its tints alone.)
  let headed_: bool = v_much.y < -8.0;
  var heads_: f32 = 0.0;
  if (headed_) {
    heads_ = v_much.x * c_.x;
    c_ = vec4f(0.0, 0.0, 0.0, max(c_.w - (1.0 - v_much.x) * c_.y, 0.0));
    if (c_.w < 0.01) {
      discard;
    }
  }
  // (A rock's edge no wider than a pixel, its inside whole: as soft as its pictures', three of them mixed, it was a fringe of dots all round it, like legs.
  // As it was where a pixel is wider than a few of their points, and what is left is how much of it is rock.)
  let edged_: f32 = clamp((c_.w - 0.5) / clamp(fwidth(c_.w), 0.05, 1.0) + 0.5, 0.0, 1.0);
  let sharp_: f32 = select(0.0, 1.0 - smoothstep(1.2, 2.4, v_cell.w), rocky(i32(v_cell.z + 0.5)));
  filled_ = mix(c_.w, edged_, sharp_) * v_ball.z;
  // (What creeps, seen along the ground, is thin in its pictures: whole where it is, not a veil of dots over its ground.)
  if (i32(v_cell.z + 0.5) == 63) {
    filled_ = clamp((c_.w - 0.3) / clamp(fwidth(c_.w), 0.12, 1.0) + 0.5, 0.0, 1.0) * v_ball.z;
  }
  var t1_: f32;
  if (sp.u_smooth > 0.5) {
    t1_ = 0.02;
  } else {
    t1_ = max(grain__specks(), 0.02);
  }
  if (filled_ < t1_) {
    discard;
  }
  let kind: i32 = i32(v_cell.z + 0.5);
  // (A flower in its head's light: its stalks' ways, mixed with it, turned it from the sun.)
  v_out = v_to * select(n_, vec3f(0.0, 1.0, 0.0), kind == 14 || kind == 15 || kind == 16 || kind == 21);
  v_at = v_centre + v_to * spot_ * v_ball.x;
  // (What creeps lies flat: its places are where the eye meets its ground, not on a picture standing there, across which the shadows ran as streaks.)
  if (kind == 63) {
    let ray_: vec3f = v_at - fr.u_eyeAt;
    let deep_: f32 = v_ball.x / max(length(ray_), v_ball.x);
    let meets_: f32 = dot(v_centre - fr.u_eyeAt, v_to[1]) / min(dot(ray_, v_to[1]), -1e-3);
    v_at = fr.u_eyeAt + ray_ * clamp(meets_, 1.0 - deep_, 1.0 + deep_);
  }
  v_color = (c_.xyz + 2.0 * (t_.x * v_tintA + select(t_.y, 0.5 * heads_, headed_) * v_tintB)) / c_.w;
  if (rocky(kind)) {
    // (A rock: its stone_specks painted, times its colour here; how much light is left; how ready it is for moss there, its place in the world moved by how it lies.)
    rock_ = true;
    left_ = 2.0 * t_.x / c_.w;
    let up_: vec3f = normalize(v_out);
    let ready_: f32 = 2.4 * t_.y / c_.w - 0.6 + 0.82 * (up_.y - normalize(n_).y);
    // (Its dark skin on what sees the sky, as on its model: rocks/paint.ts.)
    let skin_: vec3f = mix(vec3f(1.0), vec3f(0.62, 0.52, 0.45), v_much.y * smoothstep(-0.2, 0.5, up_.y));
    v_color = mix(2.0 * c_.xyz / c_.w * v_tintA * skin_, 0.86 * v_tintB, 0.95 * mossOn(ready_, v_much.x));
    // (Its ground's dust on it, its ground over its foot, as near: stones/seated, the line's own mean.)
    let of_: i32 = i32(v_soil.w * 0.25);
    let loose_: vec2f = LOOSE_[clamp(of_, 0, 10)];
    // (How high over its ground a place of its picture is, seen from the side alone: from above, what is low in it is its near side, not its foot.)
    let aside_: f32 = 1.0 - smoothstep(0.12, 0.35, dot(normalize(fr.u_eyeAt - v_centre), v_to[1]));
    let over_: f32 = dot(v_at - v_centre, v_to[1]) - (v_soil.w - 4.0 * f32(of_) - 2.0) * v_ball.x;
    let line_: f32 = 0.5 * clamp(v_ball.x * (0.02 + 0.06 * loose_.x), 0.006, 0.06);
    let wide_: f32 = max(0.2 * line_, 1.4 * v_ball.x * exp2(v_cell.w) / 32.0);
    soiled_ = (1.0 - smoothstep(line_ - wide_, line_ + wide_, over_)) * aside_;
    // (Its soil in its low places, as near: foot; from above, its dust alone, the one going into the other.)
    let takes_: Foot_ = stoneFoot_(v_ball.x, loose_, 1.4 * v_ball.x * exp2(v_cell.w) / 32.0);
    let dusted_: vec3f = footed_(v_color, v_soil.xyz, v_at, 9.0, 0.5, up_.y, takes_).xyz;
    v_color = mix(dusted_, footed_(v_color, v_soil.xyz, v_at, over_, 0.5, up_.y, takes_).xyz, aside_) * (1.0 - 0.3 * aside_ * exp(-max(over_ - line_, 0.0) / (0.06 * v_ball.x)));
  }
  // (What is left on the ground: its earth, but for its moss, its ground on its foot, as near (made/pass_plant): how high that climbs by how far its foot is
  // under its middle, over its ground's slope. Seen from the side alone: from above, what is low in its picture is its near side, not its foot.)
  if (!rock_ && v_soil.w > 0.5) {
    let of_: i32 = i32(v_soil.w * 0.25);
    let under_: f32 = -(v_soil.w - 4.0 * f32(of_) - 2.0) * v_ball.x;
    let high_: f32 = clamp(0.17 * max(min(under_ + v_ball.x, 2.0 * under_), 0.01), 0.02, 0.35);
    let from_: vec3f = v_at - v_centre;
    let over_: f32 = dot(from_, v_to[1]) + under_ - dot(v_much, from_.xz);
    if (kind == 23 || kind == 32 || kind == 58) {
      v_color = mix(v_color, earthOf_(v_color, v_soil.xyz), (1.0 - v_snow) * (1.0 - smoothstep(0.1, 0.5, 2.0 * t_.x / c_.w)));
    }
    let foot_: vec3f = footed_(v_color, v_soil.xyz, v_at, over_, 0.5, normalize(v_out).y, Foot_(high_, 0.15 * (1.0 - smoothstep(1.0, 2.2, over_ / high_)), 0.6, 1.4 * v_ball.x * exp2(v_cell.w) / 32.0)).xyz;
    v_color = mix(v_color, foot_, 1.0 - smoothstep(0.12, 0.35, dot(normalize(fr.u_eyeAt - v_centre), v_to[1])));
  }
  // (How much of the sky's light is left there inside a plant, as near; none told, all of it.)
  if (!rock_ && t_.y > 0.004) {
    left_ = keptShade_(min(2.0 * t_.y / c_.w, 1.0));
  }
  v_thin_specks = select(select(0.0, 0.4, kind == 13), 0.6, kind == 0 || kind == 10 || kind == 18);
  let n: vec3f = normalize(v_out);
  var c: vec3f = v_color;
  // (The season's snow on it, as on the ground round it.)
  c = mix(c, fr.u_snow, v_snow * smoothstep(0.2, 0.65, n.y));
  let off: f32 = length(fr.u_eyeAt - v_at);
  let px: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  let q_: vec3f = qAt(v_at.xz);
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  let falls_: Falls_ = fallsHere_();
  let facing: f32 = dot(n, falls_.to);
  // (Level ground lit as it faces the light, as all else: a low sun lights it little, and the eye opens for it, as for the sky. Before, it had the
  // light as it was whatever the sun's height, what was turned to a low sun more of it: docs/real-sky-plan/05 phase 2.)
  let level: f32 = 1.0;
  var t3_: f32;
  if (v_kind_specks == 6) {
    t3_ = min(1.7, max(0.0, facing) / level);
  } else {
    var t2_: f32;
    if (v_kind_specks == 4) {
      t2_ = (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45));
    } else {
      t2_ = (0.55 * smoothstep(-v_ball.y, v_ball.y, facing - 0.02) + 0.45 * smoothstep(-v_ball.y, v_ball.y, facing - 0.42)) * min(1.6, 0.85 / max(level, 0.4));
    }
    t3_ = t2_;
  }
  let lit: f32 = t3_;
  let sky: f32 = select(1.0, 0.92 + 0.14 * n.y, v_kind_specks == 1);
  // What stands in the way of the light.
  var open_: f32 = openAt(v_at + 1.1 * v_ball.x * fr.u_sunTo, n);
  // (From outside it: its picture stands in its middle, in its own shadow.)
  // (Past the sun's maps, among trees: their shade.)
  open_ *= mix(1.0 - 0.75 * v_ball.w, 1.0, sunMapped_);
  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  open_ *= v_shine_specks.w;
  // (Bushes, ferns and rocks in the trees' light, canopy.ts, a rock as their wood; the rest in the land's, its tufts as the grass round them.)
  // (What creeps over the ground, all of it leaves seen from over them, as its model.)
  let as_: bool = v_thin_specks > 0.5 || rock_ || kind == 63;
  var t4_: vec3f;
  if (as_) {
    t4_ = litTree(falls_, reflects(c), n, select(1.0, 0.0, rock_), left_, vec4f(0.0), way, open_);
  } else {
    t4_ = vec3f(0.0);
  }
  let grown_: vec3f = t4_;
  let light: vec3f = plainLit_(falls_, sky, lit, open_, falls_.ground, n.y) + thinLit_(falls_, v_thin_specks, way, open_);
  let own_: vec3f = mix(c, 0.74 * v_soil.xyz, soiled_);
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  var t5_: vec3f;
  if (as_) {
    t5_ = grown_;
  } else {
    t5_ = reflects(c) * light;
  }
  c = t5_;
  if (soiled_ > 0.0) {
    c = mix(c, bankLit_(0.74 * v_soil.xyz, bankWay_(normalize(v_out), vec3f(0.0, 1.0, 0.0), 0.1 * v_ball.x, v_ball.x), open_), soiled_);
  }
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(min(own_, vec3f(1.0))) * (lampsFall_(v_at - fr.u_eyeAt, n, 0.5, gateWaved_(v_at, v_blue, v_orange)) + besideFalls_(v_at + 1.1 * v_ball.x * suns_.besideTo.xyz, n) * select(sky, mix(0.5, 1.0, left_), as_));
  // (What a plant glows by night: sown/far. Its lights apart while they are told apart.)
  if (v_soil.w < -0.5) {
    let g__: vec2f = 24.0 * v_on;
    let spot__: vec2f = floor(g__);
    let own__: f32 = glowHash_(spot__.x + 3.7 * cell_.x, spot__.y + 9.1 * cell_.y);
    let round__: f32 = smoothstep(0.4, 0.05, length(g__ - spot__ - 0.25 - 0.5 * fract(own__ * vec2f(61.0, 173.0))));
    c += v_soil.xyz * mix(1.0, 0.7 + (4.0 + 200.0 * own__) * round__ * step(own__, 0.07), smoothstep(40.0, 110.0, 1.0 / max(fwidth(v_on.x), 1e-4)));
  }
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine_specks.xyz + v_air_specks.xyz);
  o = vec4f(dithered(c), select(partly(filled_), filled_, sharp_ > 0.5));
}

var<private> o: vec4f;

