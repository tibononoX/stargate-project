// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, made/cover, made/crowns, made/flora, made/globe, made/ground, made/groundPaint, made/inputs, made/light, made/strewn, relief

var<private> v_at: vec3f;

fn main_() {
  // (Whether it is a rock; how much light is left in its hollows.)
  var rock_: bool = false;
  var left_: f32 = 1.0;
  if (!shownBy(v_shown)) {
    discard;
  }
  var n: vec3f = normalize(v_out);
  var c: vec3f = v_color;
  let spotPx_: f32 = length(fwidth(v_spot)) * 0.7;
  let cut_: f32 = rockCut(v_rocky.x, v_spot);
  var ragged_: f32 = 0.0;
  if (v_grows.w > 0.0) {
    rock_ = true;
    left_ = v_rocky.y;
    var bent_: vec3f = n * v_to;
    c = rockPaint(v_spot, &bent_, v_rocky.x, c, v_moss.xyz, vec4f(v_grows.xyz, v_rocky.z), left_, v_grows.w, spotPx_, n.y, dot(n, fr.u_shady), v_spot.y / v_moss.w, cut_);
    n = normalize(v_to * bent_);
    ragged_ = 0.5 * (rockRelief(v_spot, 6.0).x - 0.5);
  }
  let footDx_: vec3f = dpdx(v_at);
  let footDy_: vec3f = dpdy(v_at);
  let footPx_: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  let foot_: f32 = footShare(v_over.x, v_over.y, n.y, (noise_things(v_at.xz * 9.0) + 0.5 * noise_things(v_at.xz * 23.0)) / 1.5 - 0.5);
  if (foot_ > 0.001) {
    var t1_: f32;
    if (fr.u_groundOn > 0.5) {
      t1_ = groundOf(vec2i(i32(v_ground.w + 0.5), 0), vec2f(1.0, 0.0), 0.0, vec3f(v_at.x, 0.0, v_at.z), footDx_, footDy_, vec3f(1.0, 0.0, 0.0), footPx_).x;
    } else {
      t1_ = 1.0;
    }
    let grain_: f32 = t1_;
    c = mix(c, v_ground.xyz * grain_, foot_);
  }
  // (The season's snow on it, as on the ground round it.)
  c = mix(c, fr.u_snow, v_snow * smoothstep(0.2, 0.65, n.y + ragged_));
  let off: f32 = length(fr.u_eyeAt - v_at);
  let px: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  let q_: vec3f = qAt(v_at.xz);
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  let facing: f32 = dot(n, fr.u_sunTo);
  // (Level ground lit as it faces the light, as all else: a low sun lights it little, and the eye opens for it, as for the sky. Before, it had the
  // light as it was whatever the sun's height, what was turned to a low sun more of it: docs/real-sky-plan/05 phase 2.)
  let level: f32 = 1.0;
  var t3_: f32;
  if (v_kind_things == 6) {
    t3_ = min(1.7, max(0.0, facing) / level);
  } else {
    var t2_: f32;
    if (v_kind_things == 4) {
      t2_ = (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45));
    } else {
      t2_ = (0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012)) * min(1.6, 0.85 / max(level, 0.4));
    }
    t3_ = t2_;
  }
  let lit: f32 = t3_;
  let sky: f32 = select(1.0, 0.92 + 0.14 * n.y, v_kind_things == 1);
  // What stands in the way of the light.
  var open_: f32 = openAt(v_at, n);
  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  open_ *= v_shine_things.w;
  // (Bushes, ferns and rocks in the trees' light, canopy.ts, a rock as their wood; the rest in the land's, its tufts as the grass round them.)
  let as_: bool = v_thin_things > 0.5 || rock_;
  var t4_: vec3f;
  if (as_) {
    t4_ = litBy_things(reflects(c), facing, n.y, select(1.0, 0.0, rock_), left_, max(dot(way, fr.u_sunTo), 0.0), open_);
  } else {
    t4_ = vec3f(0.0);
  }
  let grown_: vec3f = t4_;
  var light: vec3f = fr.u_ambient * sky + fr.u_direct * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  let through: f32 = max(dot(way, fr.u_sunTo), 0.0);
  light += fr.u_direct * open_ * v_thin_things * 0.75 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  // (The land's by its own colour there, the ground round it as its own: a snowfield's white, a meadow's green. Before, the gate's grass's
  // everywhere, and a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  // (Its light on level ground, as much as it faces the ground: light.ts groundLight. Before, the colour as it is shown, three times what it reflects.)
  light += fr.u_groundLight * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  let own_: vec3f = c;
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  if (v_kind_things == 3) {
    c = stone_things(v_at, fr.u_eyeAt, reflects(c), n, open_, 1.0);
  } else if (v_kind_things == 2) {
    c = person(n, -way, fr.u_ambient + fr.u_direct, open_);
  } else {
    var t5_: vec3f;
    if (as_) {
      t5_ = grown_;
    } else {
      t5_ = reflects(c) * light;
    }
    c = t5_;
  }
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(min(own_, vec3f(1.0))) * lampsOn_1_things(v_at - fr.u_eyeAt, n, 0.6 * v_thin_things, gateLight_1(v_at, v_blue, v_orange));
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine_things.xyz + v_air_things.xyz);
  o = vec4f(dithered(c), 1.0);
}

var<private> o: vec4f;

var<private> mapped_: f32 = 0.0;
