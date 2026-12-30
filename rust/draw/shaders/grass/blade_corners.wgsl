//! uses: bound, carries, falls/lamps, grass/grasses, grass/heads, made/blocks, made/flora, made/inputs, pressed

// A blade's corners: today's things-blades, as it was made into made/pass_blades_corners. Run by pass/blades_corners.wgsl.

var<private> v_at: vec3f;

var<private> v_head: vec4f;

// How far a seed stem leans, of what a leaf does: a stalk is stiff (as painted far off: forms::grass::stems `STEM_STIFF`).
const STEM_STIFF_: f32 = 0.6;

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
  var to: vec2f = vec2f(cos(turn), sin(turn));
  // (Its kind's, of its world's (grasses.wgsl `grassRow`): so many of its blades seed stems, taller and thin, so many dead.)
  let kind: i32 = i32(a_lie.w + 0.5) & 63;
  let k0: vec4f = grassRow(kind, 0);
  let k1: vec4f = grassRow(kind, 1);
  // (None on a tuft that stands near the feet alone, tuft.wgsl: as many heads there as farther, some 40 a square metre where one blade in five has one.)
  let stem: bool = fract(w_ * 13.37) < k1.y && (i32(a_lie.w + 0.5) & 64) == 0;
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
  // (Under a ship, or where one lay: tuft.wgsl says which may be. One that lies all under its hull is seen by nobody.)
  let press: Pressed_ = pressedBlade_(vec3f(p.x, y, p.y), tall);
  if (press.high <= 0.0 && press.under < -tall) {
    gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
    return;
  }
  let whole: f32 = tall;
  let laid: vec2f = flattened_(press, tall, &to, fract(w_ * 29.3));
  tall = laid.x;
  // (Gusts cross it: quick to bend, slow to let go.)
  let front: f32 = fract(a_form.w - fr.u_wind.w * 0.16);
  let gust: f32 = smoothstep(1.0, 0.86, front) * smoothstep(0.0, 0.86, front);
  var lean: vec2f = to * (0.25 + 0.5 * fract(w_ * 11.7)) * k1.x * select(1.0, STEM_STIFF_, stem) + fr.u_wind.xy * fr.u_wind.z * (0.25 + gust + 0.08 * sin(fr.u_wind.w * 5.0 + w_ * 40.0));
  // (Pushed aside by whoever walks through it, and where they went these last seconds, standing again by and by: short grass trodden down
  // underfoot, tall grass parted round their body: `trodden_`.)
  let pushed: vec3f = trodden_(p, y, a_form.x);
  let near: f32 = pushed.z * (1.0 - smoothstep(0.3, 0.9, a_form.x));
  lean += pushed.xy * 1.6;
  var aside: vec2f = lean * (up * up * tall) + to * (laid.y * pow(up, 1.2));
  aside += press.away * max(dot(aside, -press.away) - max(press.off - 0.05, 0.0), 0.0); // (Beside a ship, not in through its side.)
  // (A stem's stalk thin; its head's triangle wide enough for the head cut out of it, a plain blade's corners 1.15 out as wide as a bent one's: heads.wgsl.)
  let form: f32 = grassRow(kind, 4).w;
  // (Three quarters as wide as painted: as wide, near the eye, they were clubs.)
  let shape: f32 = select(1.0, select(0.35, 0.75 * headWide_(i32(form + 0.5)) * select(1.0, 0.87, plain) / HEAD_ * headThin_(wide, p, i32(form + 0.5)), head), stem);
  v_head = vec4f(0.0);
  if (stem && (head || up > 0.99)) {
    v_head = vec4f(a_blade.x * select(1.0, 0.87, plain), select(1.0, 0.0, head), form, fract(w_ * 9.1 + a_form.z));
  }
  // (Narrowing over its kind's share of its length, today's meadow's 0.45 of its width at its tip by 0.3; seen edge-on as it twists; a head neither.)
  let twist: f32 = select(max(0.25, abs(cos(6.283 * grassRow(kind, 3).w * up))), 1.0, stem && head);
  v_at = vec3f(p.x, y - 0.01, p.y) + vec3f(-to.y, 0.0, to.x) * a_blade.x * wide * shape * select(1.0 - up * 1.5 * grassRow(kind, 2).w, 1.0, stem && head) * twist + vec3f(aside.x, up * tall * (1.0 - 0.22 * min(1.6, dot(lean, lean)) * up) * (1.0 - 0.5 * near), aside.y);
  v_ground_blades = normalize(vec3f(a_lie.x, sqrt(max(0.0, 1.0 - dot(a_lie.xy, a_lie.xy))), a_lie.y));
  v_fade = a_lie.z;
  // (Folded along its middle: one half of it turned to the light, the other away.)
  v_out = normalize(v_ground_blades + 0.25 * vec3f(to.x, 0.0, to.y) + 0.45 * sign(a_blade.x) * vec3f(-to.y, 0.0, to.x));
  // (Darker at its foot, lighter at its tip, a field of them its ground's colour.)
  v_color = a_tone.xyz * (0.94 + 0.12 * fract(w_ * 5.7));
  // (Each a little its own: yellower or bluer, as light on the whole.)
  let hue_: f32 = 2.0 * fract(w_ * 41.3) - 1.0;
  v_color *= vec3f(1.0 + 0.07 * hue_, 1.0 - 0.01 * hue_, 1.0 - 0.16 * hue_);
  // (Straw where it is dead; a stem's head at its tip.)
  if (dead) {
    v_color = mix(v_color, grassRow(kind, 3).xyz * mix(0.85, 1.1, up), 0.7);
  }
  if (stem) {
    // (No two alike: some of their young colour still, some gone to straw, as many of each. All of one, they were a sheet laid over the grass.)
    let ripe_: vec3f = clamp(grassRow(kind, 3).xyz / max(grassRow(kind, 4).xyz, vec3f(0.02)), vec3f(0.6), vec3f(1.6));
    let its_: vec3f = grassRow(kind, 4).xyz * pow(ripe_, vec3f(1.1 * (fract(w_ * 23.7) - 0.5))) * (0.86 + 0.28 * fract(w_ * 9.1));
    v_color = mix(v_color, its_, select(0.25 * up, 0.9, head || up > 0.99));
  }
  v_color *= swardLit_(a_form.x * tall / max(whole, 1e-3), a_tone.w, select(up, max(up, 0.85), head));
  v_thin_blades = up;
  let with_: Carries_ = carries_(v_at);
  v_air_blades = with_.air;
  v_shine_blades = with_.shine;
  // (Blades stand: they turn a side to the gate.)
  var t1_: vec3f;
  var t2_: vec3f;
  gateOn(v_at, normalize(v_out - 0.5 * vec3f(v_at.x, 0.0, v_at.z) / max(length(v_at.xz), 0.5)), &t1_, &t2_);
  v_blue = t1_;
  v_orange = t2_;
  // (A blade past those of the six its kind shows: left out.)
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(v_at, 1.0), a_blade.z * 6.0 + 0.5 < k1.w);
}

// Whether anything presses a blade `tall` m on its ground there: asked of a tuft near one alone (tuft.wgsl).
fn pressedBlade_(at: vec3f, tall: f32) -> Pressed_ {
  if (a_lie.w > 127.5) {
    return pressedHere_(at, tall, true);
  }
  return Pressed_(tall, 9.0, vec2f(0.0), 9.0, vec2f(0.0));
}

// How a blade `tall` m lies where a ship is over it, or was: how high its tip then is and how far out, its own way `to` turned as it was pushed (pressed.wgsl). As long as it was: what it
// loses of its height it lies along the ground. `own`: its own chance.
fn flattened_(press: Pressed_, tall: f32, to: ptr<function, vec2f>, own: f32) -> vec2f {
  if (press.high >= tall) { return vec2f(tall, 0.0); }
  let lies: f32 = 1.0 - press.high / tall;
  // (Outwards by its outline and under what is higher; its own way farther in, but never back in.)
  let edge: f32 = max(smoothstep(-0.8, -0.1, press.under), smoothstep(0.1, 0.3, press.high));
  let turned: vec2f = *to - press.out * min(dot(*to, press.out), 0.0);
  *to = normalize(mix(*to, turned + press.out * (0.4 + 0.5 * own), edge * min(1.0, 4.0 * lies)) + vec2f(1e-4, 0.0));
  let high: f32 = max(press.high * mix(1.0, 0.5 + 0.5 * own, lies), 0.012);
  return vec2f(high, sqrt(max(tall * tall - high * high, 0.0)));
}

// How much slimmer a head is near the eye than its kind's leaves' breadth makes it: no wider there than an ear on a leaf of 24 mm, its pictures' width by 18 m
// (far as near). As broad as its leaves, a broad-leaved grass had ears 6 cm wide: leaves themselves (World 27, 2026-12-25). A panicle and a plume are more air
// than seed: as wide as they reach, filled where a pixel holds all of it, they were leaves too; as wide as their seeds together, then.
fn headThin_(wide: f32, p: vec2f, form: i32) -> f32 {
  let airy: f32 = select(1.0, 0.45, headWide_(form) > 1.7);
  return mix(airy * min(1.0, 0.012 / max(wide, 1e-4)), 1.0, smoothstep(8.0, 18.0, length(p - fr.u_eyeAt.xz)));
}

// How wide a head of its form is, of its blade's half width, as its pictures paint them (forms::grass::paint `head_line`): an ear of wheat slender, a
// plume wide.
fn headWide_(form: i32) -> f32 {
  switch form {
    case 2, 5: { return 1.5; }
    case 3: { return 1.1; }
    case 4: { return 1.9; }
    case 6: { return 2.4; }
    case 7: { return 1.3; }
    case 8: { return 1.8; }
    default: { return 2.6; }
  }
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
