//! uses: bound, made/blocks

// The suns as they truly are (world/src/sky/faces.rs `Told`), told with the new light on: each one's disc by its own edge, colour and spots, its corona at an
// eclipse, a flare on it; its rays in the eye; the eye's own white. All noughts: they are drawn as they were. The sun's first, then the frame's others.
struct SunFace {
  // Its edge: how fast each colour fades to it (Hestroffer and Magnan's powers); how soft it is, a share of its radius.
  edge: vec4f,
  // What is shown of its light, by colour: less its flare's, less what the dark glass takes; how many spots it has.
  disc: vec4f,
  // What light is left in the middle of a spot; how strong its rays in the eye.
  left: vec4f,
  // Its corona: how bright by its edge, its disc's middle = 1 (0: none is told); how far out it is seen, in radii; how round it is; the star's own number.
  corona: vec4f,
  // The way to its north, the sky's; how much of its pink edge is shown.
  north: vec4f,
  // A flare's place on its ball, a way; its radius, in the star's. How bright it is beside the disc's mean; 1 where there is one.
  flare: vec4f,
  burns: vec4f,
  // Its spots' places, ways too, and their radii.
  spots: array<vec4f, 14>,
}
struct SunFaces {
  // What makes white what they light, for an eye used to them; 1 where they are told.
  white: vec4f,
  // What each one's glare in the eye is held under; 0: nothing holds it.
  held: vec4f,
  // The sky's own glow is held past the first, by no more than the second in all; what is lit out there past the third, by no more than the fourth.
  glow: vec4f,
  sun: array<SunFace, 3>,
}
@group(3) @binding(127) var<uniform> suns_: SunFaces;

fn sunsTold_() -> bool { return suns_.white.w > 0.5; }
fn whitened_(x: vec3f) -> vec3f { return select(x, x * suns_.white.xyz, sunsTold_()); }

// Light held past `most`, by no more than `room` over it in all: what is less is as it was.
fn heldPast_(x: vec3f, most: f32, room: f32) -> vec3f {
  let l = dot(x, vec3f(0.2126, 0.7152, 0.0722));
  if (!sunsTold_() || l <= most) { return x; }
  return x * ((most + (l - most) / (1.0 + (l - most) / room)) / l);
}
// The same, each colour by itself: the brighter the whiter, as light too strong for an eye is (held as one, a giant's edge was a yellow line in its crescent).
fn heldEach_(x: vec3f, most: f32, room: f32) -> vec3f {
  let over = max(x - most, vec3f(0.0));
  return min(x, vec3f(most)) + over / (1.0 + over / room);
}

// A share of a turn, 0 to 1, cut in `n`, a number each, and what goes softly from one to the next.
fn sunNumber_(i: u32, which: u32) -> f32 {
  var h: u32 = (i * 374761393u) ^ (which * 668265263u);
  h = (h ^ (h >> 13u)) * 1274126177u;
  return f32((h ^ (h >> 16u)) & 65535u) / 65535.0;
}
fn sunRound_(x: f32, n: u32, which: u32) -> f32 {
  let at = x * f32(n);
  let i = u32(at);
  return mix(sunNumber_(i % n, which), sunNumber_((i + 1u) % n, which), smoothstep(0.0, 1.0, at - f32(i)));
}

// The disc of the `k`th, its middle that way, `off` from it, `rs` its radius, `px` a pixel's width, all in radians: its light beside its mean over the disc; how much of
// the pixel it takes.
fn sunDisc_(k: i32, t: vec3f, way: vec3f, off: f32, rs: f32, px: f32) -> vec4f {
  let soft = max(px, suns_.sun[k].edge.w * rs);
  let takes = 1.0 - smoothstep(rs - soft, rs + soft, off);
  if (takes <= 0.0) { return vec4f(0.0); }
  let q = min(1.0, off / rs);
  let mu = sqrt(max(0.0, 1.0 - q * q));
  let powers = suns_.sun[k].edge.xyz;
  var c = pow(vec3f(max(mu, 1e-3)), powers) * (powers + 2.0) * 0.5;
  // (Its spots once its disc is wide enough in the view for one to be seen.)
  let fine = px / rs;
  let wide = smoothstep(6.0, 10.0, 1.0 / fine);
  let across = t - way * dot(t, way);
  let n = across * (q / max(length(across), 1e-9)) - way * mu;
  if (wide > 0.0) {
    var dark = 0.0;
    for (var i = 0; i < i32(suns_.sun[k].disc.w); i++) {
      let spot = suns_.sun[k].spots[i];
      let x = length(n - spot.xyz);
      let edge = max(fine / max(mu, 0.25), 0.12 * spot.w);
      dark = max(dark, 0.45 * (1.0 - smoothstep(spot.w - edge, spot.w + edge, x)) + 0.55 * (1.0 - smoothstep(0.5 * spot.w - edge, 0.5 * spot.w + edge, x)));
    }
    c *= mix(vec3f(1.0), suns_.sun[k].left.xyz, dark * wide);
  }
  c *= suns_.sun[k].disc.xyz;
  // (A flare's patch, a pixel wide at the least, all its light in it; past a point's edge it is lost, in the glare.)
  if (suns_.sun[k].burns.w > 0.5) {
    let patch_ = suns_.sun[k].flare;
    let shown_ = max(patch_.w, fine);
    c += suns_.sun[k].burns.xyz * (patch_.w * patch_.w / (shown_ * shown_)) * (1.0 - smoothstep(0.6 * shown_, 1.4 * shown_, length(n - patch_.xyz)));
  }
  return vec4f(c, takes);
}

// The faint light round it, told once nearly all of it is hidden, beside its mean over the disc: the corona (the law of its brightness, van de Hulst's), in long
// streamers along its equator while the star is quiet, all round while it is stirred, a few straight rays in it; within, the thin pink edge.
fn sunCorona_(k: i32, t: vec3f, way: vec3f, off: f32, rs: f32, px: f32) -> vec3f {
  let told_ = suns_.sun[k].corona;
  let r = off / rs;
  if (told_.x <= 0.0 || r > told_.y) { return vec3f(0.0); }
  let across = normalize(t - way * dot(t, way) + vec3f(1e-9, 0.0, 0.0));
  let pole = normalize(suns_.sun[k].north.xyz - way * dot(suns_.sun[k].north.xyz, way) + vec3f(0.0, 1e-6, 0.0));
  let high = dot(across, pole);
  let round_ = atan2(high, dot(across, cross(pole, way))) / 6.2831853 + 0.5;
  let x = 1.0 / max(r, 1.0);
  let own = u32(told_.w);
  let rays_ = 0.65 * sunRound_(round_, 17u, own) + 0.35 * sunRound_(round_, 53u, own + 1u);
  let flat_ = mix(1.0, 0.3 + 1.6 * pow(max(0.0, 1.0 - high * high), 2.0), (1.0 - told_.z) * smoothstep(1.0, 1.8, r));
  let law = (0.0532 * pow(x, 2.5) + 1.425 * pow(x, 7.0) + 2.565 * pow(x, 17.0)) / 4.043;
  let powers = suns_.sun[k].edge.xyz;
  let middle = (powers + 2.0) * 0.5 * suns_.sun[k].disc.xyz;
  let past = smoothstep(1.0 - px / rs, 1.0 + px / rs, r);
  var c = vec3f(told_.x * law * flat_ * mix(1.0, 0.4 + 1.2 * rays_, smoothstep(1.02, 1.5, r)) * (1.0 - smoothstep(0.4 * told_.y, told_.y, r)));
  // (The pink edge, a hundredth of its radius high: a pixel at the least, all its light in it.)
  let high_ = max(0.01, 1.5 * px / rs);
  c += suns_.sun[k].north.w * vec3f(4e-5, 1.1e-5, 1.5e-5) * (0.01 / high_) * (1.0 - smoothstep(0.3 * high_, high_, r - 1.0));
  return c * middle * past;
}

// How much of a sun the bodies before it leave that way, `t`: the way as the sun has it, less the air's bending, or a sun wholly hidden showed over what hides it, so
// much was it lifted and they not. (Its giant and its moons; the giant's rings are asked for apart.)
fn bodiesLeave_(t: vec3f, px: f32) -> f32 {
  var left = leaves_(fr.u_giant, t, px);
  for (var i = 0; i < min(fr.u_moonCount, 4); i++) { left *= leaves_(fr.u_moons[i], t, px); }
  return left;
}
fn leaves_(body: vec4f, t: vec3f, px: f32) -> f32 {
  let along = dot(t, body.xyz);
  if (body.w <= 0.0 || along < 0.0) { return 1.0; }
  return smoothstep(1.0 - 1.5 * px / body.w, 1.0, length(t - body.xyz * along) / body.w);
}
// How much is seen of what its planet lights of a moon's dark side, that way and so wide: none before a sun it hides, a hole in so bright a ring being black to an eye.
fn shineSeen_(way: vec3f, wide: f32) -> f32 {
  let hidden_ = min(suns_.sun[0].north.w, 1.0);
  if (!sunsTold_() || hidden_ <= 0.0) { return 1.0; }
  return 1.0 - hidden_ * (1.0 - smoothstep(1.0, 1.5, length(way - fr.u_sunway) / wide));
}
// Its light through what stands before it, held as its glare is by its disc and less and less away from it: laid over a disc one can look at, it was a white blot, its
// edge ragged by its own spots.
fn beamsHeld_(x: vec3f, d: vec3f) -> vec3f {
  if (suns_.held.x <= 0.0) { return x; }
  let r = length(d - fr.u_sunway) / max(fr.u_seen.x, 1e-4);
  let most = suns_.held.x * (1.0 + r * r);
  return x * (most / (most + dot(x, vec3f(0.2126, 0.7152, 0.0722))));
}

// What is seen of the glare of the `k`th, `off` from it in degrees that way, so bright there: in fine straight rays round it, an eye's own (its lashes', its lens's
// fibres), as bright on the whole as with none; held under what it is held to. `right`, `up`: the eye's ways; `px`: a pixel's width, degrees.
fn sunVeil_(k: i32, d: vec3f, way: vec3f, off: f32, bright: f32, right: vec3f, up: vec3f, px: f32) -> f32 {
  var by = 1.0;
  let much = suns_.sun[k].left.w * smoothstep(0.4, 1.6, off) * (1.0 - smoothstep(4.0, 12.0, off));
  if (much > 0.0) {
    let across = d - way * dot(d, way);
    let x = clamp(atan2(dot(across, up), dot(across, right)) / 6.2831853 + 0.5, 0.0, 0.999999);
    // (One finer than a pixel or two is not drawn.)
    let shown_ = smoothstep(vec2f(1.5), vec2f(3.0), 6.2831853 * off / px / vec2f(97.0, 233.0));
    let each_ = vec2f(sunRound_(x, 97u, 7u), sunRound_(x, 233u, 8u)) * 2.0 - 1.0;
    by += much * dot(each_ * shown_, vec2f(0.6, 0.4));
  }
  let most = suns_.held[k];
  if (most > 0.0) { by *= most / (most + bright * by); }
  // (None over what hides it, once it is hidden: a hole in so bright a ring is black to an eye; it was a grey disc, brighter than the sky.)
  let hidden_ = min(suns_.sun[k].north.w, 1.0);
  if (hidden_ > 0.0) {
    var rs = degrees(fr.u_seen.x);
    if (k > 0) { rs = degrees(fr.u_suns[k - 1].w); }
    by *= mix(1.0, smoothstep(0.8 * rs, 1.1 * rs, degrees(acos(clamp(dot(d, way), -1.0, 1.0)))), hidden_);
  }
  return by;
}
