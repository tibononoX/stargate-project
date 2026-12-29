//! uses: bound, carries, falls/lamps, grass/grasses, made/blocks, made/flora, made/inputs, pressed, tufts

// A far card's corners: today's things-cards, as it was made into made/pass_cards_corners. Run by pass/cards_corners.wgsl.

const PI_: f32 = 3.14159265;

var<private> v_at: vec3f;

fn main_() {
  let to: vec3f = fr.u_eyeAt - a_tuftRoot.xyz;
  let off: f32 = length(to);
  let flat_: f32 = length(to.xz);
  // (Turned its own way, up to an eighth of a turn from facing the eye: all of them square to it stood in rings round it, plain to see from above: the owner,
  // 2026-12-25. It keeps its way as one goes past, till it would be seen too much from its side: then it comes round from the other.)
  let off_: f32 = a_form.y - atan2(to.z, to.x);
  let way_: f32 = off_ - PI_ * round(off_ / PI_);
  let turn: f32 = select(way_, sign(way_) * 0.5 * PI_ - way_, abs(way_) > 0.25 * PI_);
  let facing_: vec2f = to.xz / max(flat_, 0.01);
  let h_: vec2f = vec2f(facing_.x * cos(turn) - facing_.y * sin(turn), facing_.x * sin(turn) + facing_.y * cos(turn));
  let side: vec3f = vec3f(h_.y, 0.0, -h_.x);
  let own: f32 = fract(a_form.z * 7.7);
  v_fade = comes(flat_, crd.u_ring.x, crd.u_ring.y, own) * (1.0 - comes(flat_, crd.u_ring.z, crd.u_ring.w, own)) * (1.0 - smoothstep(0.75 * fr.u_grassReach, fr.u_grassReach, off));
  // (As low as a ship over it leaves it, or one that lay there: pressed.wgsl.)
  let grows: f32 = a_form.x * 1.35;
  let tall: f32 = pressedHere_(a_tuftRoot.xyz, grows, true).high;
  let share: f32 = tall / max(grows, 1e-3);
  // (A tenth wider than its share: so turned, that much less of it is seen on the mean.)
  let across: f32 = a_corner.x * 0.55 * a_tuftRoot.w * min(1.0, a_tone.w * 2.0);
  // (The patch it stands for: from its foot, in front, back over its ground to its tips as high as the grass. Twice as wide and as deep a ring farther:
  // as much of the ground under grass at any distance, on a slope that faces the eye too. Upright, as they first were, a hillside 200 m off showed
  // three quarters of its ground: the owner saw it thin out, 2026-12-12. And back from an eye above it, as blades lean: never seen from their edge.)
  let above: f32 = clamp(to.y / max(off, 0.01), 0.0, 1.0);
  let deep: f32 = crd.u_deep * a_tone.w + 0.7 * above * a_form.x * share;
  v_ground_cards = normalize(vec3f(a_lie.x, sqrt(max(0.04, 1.0 - dot(a_lie.xy, a_lie.xy))), a_lie.y));
  let flat2: vec2f = side.xz * across - h_ * deep * (a_corner.y - 0.5);
  let foot: vec3f = a_tuftRoot.xyz + vec3f(flat2.x, -0.01 - dot(v_ground_cards.xz, flat2) / v_ground_cards.y, flat2.y);
  // (The gusts cross it as they cross the blades: its top leans.)
  let front: f32 = fract(a_form.w - fr.u_wind.w * 0.16);
  let gust: f32 = smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front);
  let lean: vec2f = fr.u_wind.xy * fr.u_wind.z * (0.25 + gust + 0.08 * sin(fr.u_wind.w * 5.0 + a_form.z * 40.0));
  v_at = foot + a_corner.y * tall * vec3f(lean.x, 1.0 - 0.22 * min(1.6, dot(lean, lean)), lean.y);
  v_out = normalize(v_ground_cards + 0.25 * vec3f(cos(a_form.y), 0.0, sin(a_form.y)));
  // (Its grass's own pictures, their straw and seed heads in them, blade by blade (glTrial.ts); its straw on the whole for far off.)
  let kind: i32 = i32(a_lie.w + 0.5);
  v_color = a_tone.xyz;
  v_seen = seenBy_(kind, above);
  // (Melting into its flat colour over the last half of how far they are drawn, as its ground takes it on (glTrial.ts basesAt): no line where they end.)
  // (From above as much by how high the eye is, as its ground: made/ground `grassOff_`; the same as it from some 445 m up, and drawn no more.)
  v_grain = 1.0 - smoothstep(0.5, 0.95, max(off, 1.6 * to.y) / fr.u_grassReach);
  v_fade *= 1.0 - smoothstep(0.96, 1.06, 1.6 * to.y / fr.u_grassReach);
  // (Its picture has a foot of 0.74 and a tip of 1.22 painted in it: what its sward makes of that, over it.)
  v_color *= mix(1.0, swardLit_(a_form.x * share, a_tone.w, a_corner.y) / mix(0.74, 1.22, a_corner.y), v_grain);
  v_card = vec3f(0.5 + 0.5 * a_corner.x * select(1.0, -1.0, fract(a_form.z * 29.3) < 0.5), a_corner.y, f32(kind * 32) + crd.u_picture + floor(fract(a_form.z * 13.7) * 8.0));
  let with_: Carries_ = carries_(v_at);
  v_air_cards = with_.air;
  v_shine_cards = with_.shine;
  // (Blades stand: they turn a side to the gate.)
  var t1_: vec3f;
  var t2_: vec3f;
  gateOn(v_at, normalize(v_out - 0.5 * vec3f(v_at.x, 0.0, v_at.z) / max(length(v_at.xz), 0.5)), &t1_, &t2_);
  v_blue = t1_;
  v_orange = t2_;
  // (None of it there: left out.)
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(v_at, 1.0), v_fade > 0.0);
}

var<private> a_corner: vec2f;

// Its tuft (TUFT_FEEDBACK).
var<private> a_tuftRoot: vec4f;

var<private> a_form: vec4f;

var<private> a_tone: vec4f;

var<private> a_lie: vec4f;
