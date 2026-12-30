//! uses: bound, kinds, close, stream, dead, suns_told, made/blocks

// How each sun is drawn in the sky, and in the eye, by what it is told of (suns_told.wgsl).

// Light held past `most`, by no more than `room` over it in all: what is less is as it was.
fn heldPast_(x: vec3f, most: f32, room: f32) -> vec3f {
  let l = dot(x, vec3f(0.2126, 0.7152, 0.0722));
  if (l <= most) { return x; }
  return x * ((most + (l - most) / (1.0 + (l - most) / room)) / l);
}
// The same, each colour by itself: the brighter the whiter, as light too strong for an eye is (held as one, a giant's edge was a yellow line in its crescent).
fn heldEach_(x: vec3f, most: f32, room: f32) -> vec3f {
  let over = max(x - most, vec3f(0.0));
  return min(x, vec3f(most)) + over / (1.0 + over / room);
}

// The disc of the `k`th, its middle that way, `off` from it, `told_` its radius (never told narrower than `sunWide_`), `px` a pixel's width, all in radians: its light
// beside its mean over the disc; how much of the pixel it takes.
fn sunWide_(rs: f32, px: f32) -> f32 { return max(rs, 0.7 * px); }
// How far apart two ways are, radians. (By the cosine a thousandth of a radian has three steps: a point of a sun trembled.)
fn sunOff_(t: vec3f, way: vec3f) -> f32 { return 2.0 * asin(min(1.0, 0.5 * length(t - way))); }
// Where a way meets its ball, the eye near it or far: how far out on its disc, its edge 1; how squarely, the cosine; the way out of it there, as on a round ball. (An oval is
// a ball pressed along its axis: met as one, all ways stretched as much.) Looking away from it, more than a quarter turn from its middle, one comes no nearer than one is.
struct OnSun_ { q: f32, mu: f32, n: vec3f }
fn onSun_(k: i32, t: vec3f, way: vec3f, rs: f32) -> OnSun_ {
  let more = suns_.sun[k].shape.x - 1.0;
  let north = suns_.sun[k].north.xyz;
  let oval = suns_.sun[k].shape.w == f32(POLES_) && more > 0.0;
  var to = t - way;
  var ray = t;
  if (oval) { to += north * (dot(to, north) * more); ray += north * (dot(ray, north) * more); }
  let far = dot(ray, ray);
  let out_ = (to - ray * (dot(to, ray) / far)) / sin(rs);
  let beside = length(out_);
  let away = dot(ray, ray - to) <= 0.0;
  let q = select(beside, max(1.0, length(ray - to) / sin(rs)), away);
  let mu = select(sqrt(max(0.0, 1.0 - q * q)), 0.0, away);
  let n = out_ * min(1.0, 1.0 / max(beside, 1e-9)) - ray * (mu / sqrt(far));
  if (!oval) { return OnSun_(q, mu, n); }
  return OnSun_(q, clamp(-dot(normalize(n + north * (dot(n, north) * more)), t), 0.0, 1.0), n);
}
fn sunDisc_(k: i32, t: vec3f, way: vec3f, off: f32, told_: f32, px: f32) -> vec4f {
  let rs = min(told_ * suns_.sun[k].shape.y, 1.5707);
  let fine = px / tan(rs);
  let soft = max(fine, suns_.sun[k].edge.w);
  // (Near it, a width is no angle: `onSun_` says how near the look comes.)
  if (rs < 0.4 && off > 1.25 * rs * (1.0 + soft) + px) { return vec4f(0.0); }
  let kind = i32(suns_.sun[k].shape.w);
  // (What bends the light: close.wgsl.)
  if (kind == HOLE_BARE_ || kind == HOLE_) { return vec4f(0.0); }
  if (kind >= HOLE_DISC_) {
    let across_ = normalize(cross(way, suns_.sun[k].north.xyz) + vec3f(1e-6, 0.0, 0.0));
    let at = vec2f(dot(t, across_), dot(t, cross(across_, way))) / (tan(rs) * max(dot(t, way), 0.05));
    var its = holeDisc_(k, t, way, rs, at, fine);
    // (Hardly wider than a few pixels, it is a point as any other is, of its light on the whole.)
    let as_ = smoothstep(0.25, 0.6, fine);
    if (as_ > 0.0) {
      let round_ = 1.0 - smoothstep(1.0 - soft, 1.0 + soft, off / rs);
      let w = mix(its.w, round_, as_);
      its = vec4f(mix(its.xyz * its.w, vec3f(round_ / (1.0 + 0.2 * soft * soft)), as_) / max(w, 1e-6), w);
    }
    return vec4f(its.xyz * suns_.sun[k].disc.xyz, its.w);
  }
  let on = onSun_(k, t, way, rs);
  let takes = 1.0 - smoothstep(1.0 - soft, 1.0 + soft, on.q);
  if (takes <= 0.0) { return vec4f(0.0); }
  let mu = on.mu;
  let n = select(on.n, sunBent_(k, on.n, t, mu), kind == DEAD_);
  let powers = suns_.sun[k].edge.xyz;
  // (A pixel over its edge has the mean of what is in it, not its rim's dark; hardly wider than a pixel, it is of one light; and its soft edge, which reaches as far
  // out as in, takes no more light than it has: so it gives all its light however wide it is, or one flown away from grew brighter by half as it became a point.)
  let rim = sqrt(0.4 * min(soft, 1.0));
  var c = mix(pow(vec3f(max(mu, rim)), powers) * (powers + 2.0) * 0.5, vec3f(1.0), smoothstep(0.15, 0.4, fine)) / (1.0 + 0.2 * soft * soft);
  c *= sunTones_(k, n, fine) * sunLimb_(k, mu);
  // (A pixel's width on it where it is met: from close, its middle is far nearer than its edge.)
  var at = sunAt_(k, t, way, n);
  let met = select(max(0.0, dot(t, way) / sin(rs) - mu), at.far_, at.far_ >= 0.0);
  if (suns_.sun[k].close.z > 0.0) { at = sunDrawn_(k, at, n); }
  var ground = sunGround_(k, at, n, mu, px * max(met, 1e-9) / max(pow(mu, 0.7), 0.06));
  // (Its spots once its disc is wide enough in the view for one to be seen.)
  let wide = smoothstep(6.0, 10.0, 1.0 / fine);
  if (wide > 0.0) {
    var dark = 0.0;
    var deep = 0.0;
    let along = t - n * dot(t, n);
    let each_ = px / sin(rs);
    for (var i = 0; i < i32(suns_.sun[k].disc.w); i++) {
      let spot = suns_.sun[k].spots[i];
      var x = length(n - spot.xyz);
      if (x > 1.5 * spot.w) { continue; }
      // (From close, fine straight streaks round it, out from its middle.)
      let streaks = suns_.sun[k].close.z * (1.0 - smoothstep(0.02, 0.06, each_ / spot.w));
      var streak = 0.0;
      // (Its dark middle lies lower than its ground: seen aslant it is past where it would be.)
      let low = length(n + along * (0.08 * spot.w * suns_.sun[k].close.z / max(mu, 0.35)) - spot.xyz);
      var inner = low;
      if (streaks > 0.0) {
        let aside = normalize(cross(spot.xyz, vec3f(0.31, 0.87, 0.38)));
        let round_ = fract(atan2(dot(n, cross(spot.xyz, aside)), dot(n, aside)) / 6.2831853 + 1.0);
        // (Not round: a little in here, out there, its dark middle by itself. That has no streaks.)
        let fray = 0.09 * sunRound_(round_, 11u, u32(i + 50)) + 0.07 * sunRound_(round_, 27u, u32(i + 40)) - 0.08;
        inner = low * (1.0 + suns_.sun[k].close.z * (0.2 * sunRound_(round_, 4u, u32(i + 20)) - 0.1 - 0.4 * fray));
        x *= 1.0 + suns_.sun[k].close.z * (0.16 * sunRound_(round_, 5u, u32(i + 30)) - 0.08 + fray);
        streak = streaks * smoothstep(0.5 * spot.w, 0.62 * spot.w, x) * (0.5 * sunRound_(round_, 61u, u32(i + 90)) + 0.5 * sunRound_(round_, 157u, u32(i + 70)) - 0.5);
        x += 0.14 * spot.w * streak;
      }
      let edge = max(each_ / max(mu, 0.25), 0.12 * spot.w);
      deep = max(deep, 1.0 - smoothstep(0.1 * spot.w, 0.55 * spot.w, inner));
      dark = max(dark, (0.45 + 0.8 * streak) * (1.0 - smoothstep(spot.w - edge, spot.w + edge, x)) + 0.55 * (1.0 - smoothstep(0.5 * spot.w - edge, 0.5 * spot.w + edge, inner)));
    }
    c *= mix(vec3f(1.0), suns_.sun[k].left.xyz, dark * wide);
    // (Deep in it only a red glow is left.)
    c *= mix(vec3f(1.0), vec3f(0.95, 0.66, 0.52), deep * wide * suns_.sun[k].close.z);
    // (And where it lives a spot is of its own fire, no grey.)
    if (suns_.sun[k].pace.w > 0.0) { c *= mix(vec3f(1.0), vec3f(1.0, 0.74, 0.45), min(1.0, 1.4 * dark) * wide * suns_.sun[k].high.w); }
    // (It hardly boils there, the less the darker it is.)
    // (Where it lives, it lies as dark as the ground about it.)
    let still = select(vec3f(1.0), mix(vec3f(1.0), vec3f(0.3, 0.13, 0.045), suns_.sun[k].high.w), suns_.sun[k].pace.w > 0.0);
    ground = mix(ground, still, min(1.0, 2.0 * dark) * 0.85 * (1.0 - suns_.sun[k].left.y));
  }
  c *= ground * suns_.sun[k].disc.xyz;
  // (A flare's patch, a pixel wide at the least, all its light in it; past a point's edge it is lost, in the glare.)
  if (suns_.sun[k].burns.w > 0.5) {
    let patch_ = suns_.sun[k].flare;
    let shown_ = max(patch_.w, fine);
    let near = suns_.sun[k].close.z;
    if (near < 1.0) { c += (1.0 - near) * suns_.sun[k].burns.xyz * (patch_.w * patch_.w / (shown_ * shown_)) * (1.0 - smoothstep(0.6 * shown_, 1.4 * shown_, length(n - patch_.xyz))); }
    if (near > 0.0) { c = mix(c, sunBurns_(k, n, c, fine), near); }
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
  if (hidden_ <= 0.0) { return 1.0; }
  return 1.0 - hidden_ * (1.0 - smoothstep(1.0, 1.5, length(way - fr.u_sunway) / wide));
}
// Its light through what stands before it, held as its glare is by its disc and less and less away from it: laid over a disc one can look at, it was a white blot, its
// edge ragged by its own spots.
fn beamsHeld_(x: vec3f, d: vec3f) -> vec3f {
  if (suns_.held.x <= 0.0) { return x; }
  let r = length(d - fr.u_glareWay) / max(fr.u_seen.x, 1e-4);
  let most = suns_.held.x * (1.0 + r * r);
  return x * (most / (most + dot(x, vec3f(0.2126, 0.7152, 0.0722))));
}

// What is seen of the glare of the `k`th, `off` from it in degrees that way, so bright there: in fine straight rays round it, an eye's own (its lashes', its lens's
// fibres), as bright on the whole as with none; held under what it is held to. `right`, `up`: the eye's ways; `px`: a pixel's width, degrees.
fn sunVeil_(k: i32, d: vec3f, way: vec3f, off: f32, bright: f32, right: vec3f, up: vec3f, px: f32) -> f32 {
  var by = 1.0;
  // (None while but a part of it is over the world's edge: a sunrise from orbit has no star of rays, a camera's; the owner, 2026-12-29.)
  let much = suns_.sun[k].left.w * (1.0 - suns_.sun[k].askew_rest.w) * smoothstep(0.4, 1.6, off) * (1.0 - smoothstep(4.0, 12.0, off));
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
  // (The world's own edge is no such hole: it hides from under.)
  let hidden_ = min(suns_.sun[k].north.w, 1.0) * suns_.sun[k].rest.w;
  if (hidden_ > 0.0) {
    var rs = degrees(fr.u_seen.x);
    if (k > 0) { rs = degrees(fr.u_suns[k - 1].w); }
    by *= mix(1.0, smoothstep(0.8 * rs, 1.1 * rs, degrees(acos(clamp(dot(d, way), -1.0, 1.0)))), hidden_);
  }
  return by;
}
