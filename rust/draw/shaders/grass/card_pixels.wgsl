//! uses: falls, falls/lamps, falls/shade, falls/suns, grass/grasses, made/blocks, made/cover, made/crowns, made/flora, made/globe, made/ground, made/inputs, ring_grass, rings, tufts

// A far card's pixels, lit: today's things-cards, as it was made into made/pass_cards. Run by pass/cards.wgsl.

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  softLooks_ = 4;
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
  let off: f32 = length(fr.u_eyeAt - v_at);
  let px: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  // (What it melts into: the ground's own colour from afar right there, where that is kept (as one flies); else its flat one. By the flat one alone the grass
  // drawn from 600 m up was a disc under the eye, redder than the land round it and in patches of its own: the owner saw it, 2026-12-26.)
  var melts_: vec3f = v_color * v_seen.x + far_ * v_seen.y;
  if (v_grain < 1.0) {
    let ground_: vec4f = ringAfar_(v_at.xz, px);
    melts_ = mix(melts_, ground_.xyz, ground_.w);
  }
  var c: vec3f = mix(melts_, (v_color * (1.0 - h_ - s_) + straw * s_ + heads * h_) * 2.00 * pic_.x / pic_.w, v_grain);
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
  // (The sunlit ground lights what is turned to it, by its own colour there: docs/land-up-close-plan/10 R1.)
  let falls_: Falls_ = fallsHere_();
  let light: vec3f = besideFalls_(v_at, n) * sky + plainLit_(falls_, sky, lit, open_, reflects(c) * levelLit_(falls_), n.y) + thinLit_(falls_, v_thin_cards, way, open_);
  let own_: vec3f = c;
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(own_, vec3f(1.0)), 1.0);
    return;
  }
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  c = reflects(c) * light;
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(min(own_, vec3f(1.0))) * lampsFall_(v_at - fr.u_eyeAt, n, 0.6 * v_thin_cards, gateWaved_(v_at, v_blue, v_orange));
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine_cards.xyz + v_air_cards.xyz);
  o = vec4f(dithered(c), faded(pic_.w));
}

var<private> o: vec4f;

