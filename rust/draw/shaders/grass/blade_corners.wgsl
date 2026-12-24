//! uses: bound, grass/grasses, made/blocks, made/flora, made/inputs, made/lamps

// A blade's corners: today's things-blades, as it was made into made/pass_blades_corners. Run by pass/blades_corners.wgsl.

var<private> v_at: vec3f;

fn main_() {
  // (None of it there, or gone so far off: left out before anything else is worked out for it. Most of a patch's farther tufts, and all of those a bare place has none of.)
  if (a_tone.w <= 0.0 || a_lie.z <= 0.0) {
    gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
    return;
  }
  let w_: f32 = fract(a_form.z + a_blade.z * 0.618 + a_blade.w);
  let c_: f32 = cos(a_form.y);
  let s_: f32 = sin(a_form.y);
  let p: vec2f = a_tuftRoot.xz + vec2f(a_root.x * c_ - a_root.y * s_, a_root.x * s_ + a_root.y * c_);
  let y: f32 = a_tuftRoot.y;
  let turn: f32 = a_form.y + a_root.z;
  let to: vec2f = vec2f(cos(turn), sin(turn));
  // (Its kind's, of its world's (grasses.wgsl `grassRow`): so many of its blades seed stems, taller and thin, so many dead.)
  let kind: i32 = i32(a_lie.w + 0.5);
  let k0: vec4f = grassRow(kind, 0);
  let k1: vec4f = grassRow(kind, 1);
  let stem: bool = fract(w_ * 13.37) < k1.y;
  let dead: bool = fract(w_ * 17.71) < k1.z;
  // (A bent blade's last triangle, its foot marked by its up + 1 (blades): a seed stem's head, a panicle widest at its foot on its last 30 %,
  // over a thin stalk.)
  var head: bool = a_blade.y > 1.01;
  var up: f32 = a_blade.y - select(0.0, 1.0, head);
  if (stem && up > 0.5 && up < 0.6) {
    up = 0.7;
  }
  // (A plain blade's (its corners' feet at 1.15 each side) seed stem its head alone, as high and as wide as a bent one's: its stalk under a pixel there.
  // Drawn whole as a plain blade, its tip alone pale, its heads were lost between the near blades and the cards: the owner saw a green band, 2026-12-14.)
  let plain: bool = abs(a_blade.x) > 1.1;
  if (stem && plain) {
    up = 0.7;
    head = true;
  }
  var tall: f32 = a_form.x * (0.65 + 0.7 * fract(w_ * 7.3)) * select(1.0, 1.4, stem);
  let wide: f32 = (0.011 + 0.007 * fract(w_ * 3.1)) * min(1.0, a_tone.w * 2.0) * a_tuftRoot.w * k0.w;
  // (Gusts cross it: quick to bend, slow to let go.)
  let front: f32 = fract(a_form.w - fr.u_wind.w * 0.16);
  let gust: f32 = smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front);
  var lean: vec2f = to * (0.25 + 0.5 * fract(w_ * 11.7)) * k1.x + fr.u_wind.xy * fr.u_wind.z * (0.25 + gust + 0.08 * sin(fr.u_wind.w * 5.0 + w_ * 40.0));
  // (Pushed aside by whoever walks through it, and where they went these last seconds, standing again by and by: short grass trodden down
  // underfoot, tall grass parted round their body: `trodden_`.)
  let pushed: vec3f = trodden_(p, y, a_form.x);
  let near: f32 = pushed.z * (1.0 - smoothstep(0.3, 0.9, a_form.x));
  lean += pushed.xy * 1.6;
  // (Pressed down under the puddle jumper parked by the gate, as where one stands, out from under its middle: under its belly no higher than it, under its
  // ramp once down flat on the ground; never into its cabin. Turned half a turn, its nose along -z: SHIP_GRASS.)
  // (Into its own frame, turned as it stands, u_shipYaw its yaw's cosine and sine: glShip.ts intoShip.)
  let d: vec2f = p - fr.u_shipAt.xy;
  let s: vec2f = vec2f(fr.u_shipYaw.x * d.x - fr.u_shipYaw.y * d.y, fr.u_shipYaw.y * d.x + fr.u_shipYaw.x * d.y);
  let aside: f32 = 1.0 - smoothstep(1.81 - 0.1, 1.81 + 0.15, abs(s.x));
  let hull: f32 = aside * smoothstep(-2.62 - 0.15, -2.62 + 0.1, s.y) * (1.0 - smoothstep(4.56 - 0.1, 4.56 + 0.15, s.y));
  let ramp: f32 = aside * fr.u_shipAt.z * smoothstep(-5.08 - 0.15, -5.08, s.y) * (1.0 - smoothstep(-2.62, -2.62 + 0.2, s.y));
  var pressed: f32 = max(hull, ramp);
  let cap: f32 = select(0.30, mix(0.03, 0.43, clamp((s.y - -5.08) / 2.46, 0.0, 1.0)), ramp > hull);
  // (Only what is taller than what is over it is bent: as much as it is.)
  pressed *= clamp(1.0 - cap / max(tall, 1e-3), 0.0, 1.0) * 2.0;
  pressed = min(pressed, 1.0);
  lean += vec2f(sign(-s.x + 1e-3), 0.0) * pressed * 1.6;
  tall = mix(tall, min(tall, cap), min(1.0, max(hull, ramp)));
  let bend: f32 = up * up * tall;
  // (A stem's stalk thin, its head wide: a plain blade's corners 1.15 out, its head as wide as a bent one's.)
  let shape: f32 = select(1.0, select(0.35, select(2.6, 2.261, plain) * headNear_(headWide_(i32(grassRow(kind, 4).w + 0.5)), length(fr.u_eyeAt - vec3f(p.x, y, p.y))), head), stem);
  // (Narrowing over its kind's share of its length, today's meadow's 0.45 of its width at its tip by 0.3; seen edge-on as it twists.)
  let twist: f32 = max(0.25, abs(cos(6.283 * grassRow(kind, 3).w * up)));
  v_at = vec3f(p.x, y - 0.01, p.y) + vec3f(-to.y, 0.0, to.x) * a_blade.x * wide * shape * (1.0 - up * 1.5 * grassRow(kind, 2).w) * twist + vec3f(lean.x * bend, up * tall * (1.0 - 0.22 * min(1.6, dot(lean, lean)) * up) * (1.0 - 0.5 * near), lean.y * bend);
  v_ground_blades = normalize(vec3f(a_lie.x, sqrt(max(0.0, 1.0 - dot(a_lie.xy, a_lie.xy))), a_lie.y));
  v_fade = a_lie.z;
  v_out = normalize(v_ground_blades + 0.25 * vec3f(to.x, 0.0, to.y));
  // (Darker at its foot, lighter at its tip, a field of them its ground's colour.)
  v_color = a_tone.xyz * mix(0.74, 1.22, up) * (0.94 + 0.12 * fract(w_ * 5.7));
  // (Straw where it is dead; a stem's head at its tip.)
  if (dead) {
    v_color = mix(v_color, grassRow(kind, 3).xyz * mix(0.85, 1.1, up), 0.7);
  }
  if (stem) {
    v_color = mix(v_color, grassRow(kind, 4).xyz * (0.92 + 0.16 * fract(w_ * 9.1)), select(0.25 * up, 0.9, head || up > 0.99));
  }
  v_thin_blades = up;
  round__blades(v_at);
  // (Blades stand: they turn a side to the gate.)
  var t1_: vec3f;
  var t2_: vec3f;
  gateOn(v_at, normalize(v_out - 0.5 * vec3f(v_at.x, 0.0, v_at.z) / max(length(v_at.xz), 0.5)), &t1_, &t2_);
  v_blue = t1_;
  v_orange = t2_;
  // (A blade past those of the six its kind shows: left out.)
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(v_at, 1.0), a_blade.z * 6.0 + 0.5 < k1.w);
}

// How wide a head of its form is near, of an open panicle's, as its pictures paint them (forms::grass::paint `head_line`): an ear of wheat slender,
// a plume wide.
fn headWide_(form: i32) -> f32 {
  switch form {
    case 2, 5: { return 0.58; }
    case 3: { return 0.42; }
    case 4: { return 0.73; }
    case 6: { return 1.23; }
    case 7: { return 0.5; }
    case 8: { return 0.69; }
    default: { return 1.0; }
  }
}

// That width by how far off: up close one triangle as wide as an open panicle is a flat flag, its grains and the gaps between them one plate; so slender as
// an ear there, its whole outline by 16 m, where its pictures take over (the owner's rule, 2026-12-22: far as near).
fn headNear_(wide: f32, off: f32) -> f32 {
  return mix(min(wide, 0.4), wide, smoothstep(3.0, 16.0, off));
}

// How a tuft at `p` on its ground `y` high, its blades some `tall` m, is pushed by whoever walks through it and where they went these last seconds
// (tufts.wgsl `trodden`): the way and how far its blades lean away (a body's width parting it, wider for grass that meets them higher), and how
// much (0 to 1). A place left behind lets it stand again within some seconds, tall grass sooner, as it springs back; short grass trodden flat stays
// so longer (the owner, 2026-12-22: "walk through that grass by pushing it away").
fn trodden_(p: vec2f, y: f32, tall: f32) -> vec3f {
  let first: vec4f = trodden.at[0];
  if (first.w < 0.0 || length(p - first.xz) > 12.0) {
    return vec3f(0.0);
  }
  let reach: f32 = 0.3 + 0.25 * smoothstep(0.3, 1.2, tall);
  let back: f32 = mix(5.0, 1.5, smoothstep(0.2, 0.8, tall));
  var push: vec2f = vec2f(0.0);
  var most: f32 = 0.0;
  for (var k: i32 = 0; k < 16; k++) {
    let t: vec4f = trodden.at[k];
    if (t.w < 0.0) {
      break;
    }
    let from_: vec2f = p - t.xz;
    let by: f32 = (1.0 - smoothstep(0.4 * reach, reach, length(from_))) * step(abs(y - t.y), 0.6) * exp(-t.w / back);
    push += normalize(from_ + 1e-3) * by;
    most = max(most, by);
  }
  let l: f32 = length(push);
  return vec3f(select(vec2f(0.0), push / max(l, 1e-4) * most, l > 1e-4), most);
}

// A corner: where its blade stands round its tuft (x, z), its own turn; its side, how far up it, which blade, its chance.
var<private> a_root: vec3f;

var<private> a_blade: vec4f;

// Its tuft (TUFT_FEEDBACK).
var<private> a_tuftRoot: vec4f;

var<private> a_form: vec4f;

var<private> a_tone: vec4f;

var<private> a_lie: vec4f;
