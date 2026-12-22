//! uses: grass/grasses, made/blocks, made/cover, made/crowns, made/flora, made/globe, made/ground, made/inputs, made/light, tufts

// A far card's pixels, lit: today's things-cards, as it was made into made/pass_cards. Run by pass/cards.wgsl.

var<private> v_at: vec3f;

fn main_() {
  let pic_: vec4f = lookHere_u_cards(v_card, -0.5);
  if (pic_.w * v_fade < crd.u_cut) {
    discard;
  }
  // (Thinner the higher up its picture: its blades' tips.)
  v_thin_cards = mix(0.33, v_card.y, v_grain);
  let n: vec3f = normalize(v_out);
  // (Its kind's straw and its heads' colour, as its near blades have them: its layer is its kind's 32 and one of them. How much of a texel is
  // heads, its picture's second channel; straw, its third.)
  let kind_: i32 = i32(v_card.z + 0.5) / 32;
  let straw: vec3f = grassRow(kind_, 3).xyz;
  let heads: vec3f = grassRow(kind_, 4).xyz;
  let h_: f32 = pic_.y / pic_.w;
  let s_: f32 = min(pic_.z / pic_.w, 1.0 - h_);
  let far_: vec3f = grassFarStraw(kind_);
  var c: vec3f = mix(v_color * v_seen.x + far_ * v_seen.y, (v_color * (1.0 - h_ - s_) + straw * s_ + heads * h_) * 2.00 * pic_.x / pic_.w, v_grain);
  let off: f32 = length(fr.u_eyeAt - v_at);
  let px: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  let q_: vec3f = qAt(v_at.xz);
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  let facing: f32 = dot(n, fr.u_sunTo);
  // (Level ground lit as it faces the light, as all else: a low sun lights it little, and the eye opens for it, as for the sky. Before, it had the
  // light as it was whatever the sun's height, what was turned to a low sun more of it: docs/real-sky-plan/05 phase 2.)
  let level: f32 = 1.0;
  var t2_: f32;
  if (v_kind_cards == 6) {
    t2_ = min(1.7, max(0.0, facing) / level);
  } else {
    var t1_: f32;
    if (v_kind_cards == 4) {
      t1_ = (0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015)) * min(1.5, 0.75 / max(level, 0.45));
    } else {
      t1_ = (0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012)) * min(1.6, 0.85 / max(level, 0.4));
    }
    t2_ = t1_;
  }
  var lit: f32 = t2_;
  var sky: f32 = select(1.0, 0.92 + 0.14 * n.y, v_kind_cards == 1);
  // (Lit as the ground it stands on, docs/land-up-close-plan/10 R2: the far land's bands by its ground's lie, the blade's own turn softly over them;
  // a little darker at its foot, lighter at its tip, on the whole as its ground.)
  let big_: f32 = dot(normalize(v_ground_cards), fr.u_sunTo);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, 0.050) + 0.3 * tone(big_ - 0.5, 0.050) + 0.55 * (facing - big_)) * min(1.5, 0.75 / max(level, 0.45));
  sky = 0.9 + 0.2 * v_thin_cards;
  // What stands in the way of the light.
  var open_: f32 = openAt(v_at, n);
  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  open_ *= v_shine_cards.w;
  var light: vec3f = fr.u_ambient * sky + fr.u_direct * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  let through: f32 = max(dot(way, fr.u_sunTo), 0.0);
  light += fr.u_direct * open_ * v_thin_cards * 0.75 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  // (The land's by its own colour there, the ground round it as its own: a snowfield's white, a meadow's green. Before, the gate's grass's
  // everywhere, and a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  // (Its light on level ground, as much as it faces the ground: light.ts groundLight. Before, the colour as it is shown, three times what it reflects.)
  light += reflects(c) * (fr.u_direct * max(fr.u_sunTo.y, 0.0) + fr.u_ambient) * (0.5 - 0.5 * n.y) * (0.4 + 0.6 * open_);
  let own_: vec3f = c;
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  if (v_kind_cards == 3) {
    c = stone_cards(v_at, fr.u_eyeAt, reflects(c), n, open_, 1.0);
  } else if (v_kind_cards == 2) {
    c = person(n, -way, fr.u_ambient + fr.u_direct, open_);
  } else {
    c = reflects(c) * light;
  }
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(min(own_, vec3f(1.0))) * lampsOn_1_cards(v_at - fr.u_eyeAt, n, 0.6 * v_thin_cards, gateLight_1(v_at, v_blue, v_orange));
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine_cards.xyz + v_air_cards.xyz);
  o = vec4f(dithered(c), faded(pic_.w));
}

var<private> o: vec4f;

var<private> mapped_: f32 = 0.0;
