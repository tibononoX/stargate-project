// Made from the game's shaders by tools/today/modules.mjs.
//! uses: clothes, falls, falls/lamps, falls/shade, falls/suns, falls/teltak, made/blocks, made/cover, made/crowns, made/flora, made/globe, made/ground, made/inputs, ship

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  if (prs.u_there < 1.0) {
    let at_: vec2i = vec2i(gl_FragCoord.xy);
    let mixed: i32 = at_.x ^ at_.y;
    if ((f32(((((mixed & 1) << 3u) | ((at_.y & 1) << 2u)) | (mixed & 2)) | ((at_.y & 2) >> 1u)) + 0.5) / 16.0 >= prs.u_there) {
      discard;
    }
  }
  let worn_: Clothes_ = clothesHere_(normalize(v_out));
  let n: vec3f = worn_.n;
  var c: vec3f = v_color;
  let way: vec3f = normalize(v_at - fr.u_eyeAt);
  // (In the jumper, what comes in to him there, and its lamps.)
  let aboard_: bool = prs.u_there > 1.5;
  // (The Tel'tak's: u_there 3.)
  let golden_in_: bool = prs.u_there > 2.5;
  // What stands in the way of the light.
  var open_: f32 = 1.0;
  if (!aboard_) {
    open_ = openAt(v_at, n);
    // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
    open_ *= v_shine_person.w;
  }
  if (fr.u_albedo > 0.5) {
    o = vec4f(min(c, vec3f(1.0)), 1.0);
    return;
  }
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  var l: Falls_ = fallsHere_();
  var its_: vec3f = vec3f(0.0);
  if (golden_in_) {
    l = fallsTeltak_(v_at, n, v_shine_person.w, &its_);
  } else if (aboard_) {
    l = fallsAboard_(v_at, n, v_shine_person.w, &its_);
  }
  var beside_: vec3f = vec3f(0.0);
  if (!aboard_) {
    // (In a cave, no more of the sky's light and of the sun's than comes in to him.)
    // (As its walls are, by its floor in the sun as well: `cave.wgsl`.)
    let sees_: f32 = pow(1.0 - prs.u_from.x, 0.85);
    l = Falls_(l.to, l.direct * (1.0 - prs.u_from.y), (l.ambient + l.direct * (0.13 * max(l.to.y, 0.0) * prs.u_from.x)) * sees_, l.ground * sees_);
    beside_ = besideFalls_(v_at, n);
  }
  let bare_: vec3f = person_person(l, n, -way, open_);
  c = select(bare_, clothesLit_(worn_, l, -way, open_), worn_.is_);
  let own_: vec3f = select(reflects(mix(v_paint_person.xyz, v_color, tone(v_paint_person.w - 0.5, 0.002))), worn_.own * mix(1.0, worn_.open, 0.7), worn_.is_);
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += own_ * (lampsFall_(v_at - fr.u_eyeAt, n, 0.0, gateFalls_(v_at, n)) + its_ + beside_);
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine_person.xyz + v_air_person.xyz);
  o = vec4f(dithered(c), 1.0);
}

var<private> o: vec4f;

