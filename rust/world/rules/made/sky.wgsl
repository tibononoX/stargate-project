// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, lattice, made/blocks, made/globe

fn glareAt(d: vec3f) -> vec3f {
  let off: f32 = max(0.3, degrees(acos(clamp(dot(d, fr.u_glareWay), -1.0, 1.0))));
  var g: vec3f = fr.u_glare.xyz * fr.u_glare.w * (10.0 / (off * off * off) + 0.6 / (off * off));
  // (Its other suns' too, each as bright as it is.)
  for (var i: i32 = 0; i < 2; i++) {
    if (i >= fr.u_sunCount) {
      break;
    }
    let o: f32 = max(0.3, degrees(acos(clamp(dot(d, fr.u_suns[i].xyz), -1.0, 1.0))));
    g += fr.u_sunsGlare[i].xyz * (10.0 / (o * o * o) + 0.6 / (o * o));
  }
  return g;
}

fn skyAt(d: vec3f) -> vec2f {
  let e: f32 = asin(clamp(d.y, -1.0, 1.0)) / 1.5707963;
  return vec2f(atan2(d.x, d.z) / 6.2831853 + 0.5, 0.5 + 0.5 * sign(e) * sqrt(abs(e)));
}

// How much of a disc of angular radius a one of radius b hides, their middles apart (radians): heavens.ts covered.
fn discCover(a: f32, b: f32, apart: f32) -> f32 {
  if (apart >= a + b) {
    return 0.0;
  }
  if (apart <= abs(b - a)) {
    return select((b * b) / (a * a), 1.0, b >= a);
  }
  let x: f32 = (apart * apart + a * a - b * b) / (2.0 * apart);
  let y: f32 = apart - x;
  let lens: f32 = a * a * acos(clamp(x / a, -1.0, 1.0)) - x * sqrt(max(0.0, a * a - x * x)) + b * b * acos(clamp(y / b, -1.0, 1.0)) - y * sqrt(max(0.0, b * b - y * y));
  return clamp(lens / (3.1415927 * a * a), 0.0, 1.0);
}

// Its air's glow along a way passing so far from its middle (its radii) outside it, its layer met along it: a few steps along it.
fn nearGlowPast(rho: f32) -> vec3f {
  let top: f32 = 1.0 + fr.u_nearGlowAt.x + 3.0 * fr.u_nearGlowAt.y;
  if (rho >= top) {
    return vec3f(0.0);
  }
  let half_: f32 = sqrt(top * top - rho * rho);
  var sum: f32 = 0.0;
  for (var k: i32 = 0; k < 12; k++) {
    let s: f32 = half_ * ((f32(k) + 0.5) / 6.0 - 1.0);
    let h: f32 = sqrt(rho * rho + s * s) - 1.0 - fr.u_nearGlowAt.x;
    sum += exp(-h * h / (fr.u_nearGlowAt.y * fr.u_nearGlowAt.y));
  }
  return fr.u_nearGlow * sum * half_ / 6.0;
}

// The way the sunlight comes to its air: how many times its air straight up it crosses (x), the share of it lit from the top down (y), where its shadow ends (z).
fn planetSunWay(a0: vec4f, e: f32) -> vec3f {
  let chap: f32 = sqrt(1.5707963 / a0.w);
  if (e >= 0.0) {
    return vec3f(min(chap, 1.0 / max(e, 1e-3)), 1.0, 0.0);
  }
  let high: f32 = (inverseSqrt(max(1.0 - e * e, 1e-6)) - 1.0) / a0.w;
  return vec3f(chap * (2.0 - exp(-high)), exp(-high), high);
}

fn planetScattered(a0: vec4f, a1: vec4f, a2: vec4f, c: f32) -> vec3f {
  let g: f32 = a1.w;
  return (a0.xyz * 0.0596831 * (1.0 + c * c) + a1.xyz * 0.0795775 * (1.0 - g * g) / pow(max(1.0 + g * g - 2.0 * g * c, 1e-6), 1.5)) / max(a2.xyz, vec3f(1e-6));
}

fn planetFaceAir(a0: vec4f, a1: vec4f, a2: vec4f, e: f32, m: f32, c: f32) -> vec3f {
  let w: vec3f = planetSunWay(a0, e);
  let t: vec3f = max(a2.xyz, vec3f(1e-6));
  let m1: vec3f = w.x * (a2.xyz - a1.w * a1.xyz) / t;
  return planetScattered(a0, a1, a2, c) * m / (m + m1) * (1.0 - exp(-t * w.y * (m + m1)));
}

fn planetLimbAir(a0: vec4f, a1: vec4f, a2: vec4f, e: f32, z: f32, column: f32, c: f32) -> vec3f {
  let w: vec3f = planetSunWay(a0, e);
  let lit: f32 = select(exp(-max(0.0, w.z - z)), 1.0, e >= 0.0);
  return planetScattered(a0, a1, a2, c) * lit * exp(-(a2.xyz - a1.w * a1.xyz) * w.x * exp(-max(w.z, z))) * (1.0 - exp(-a2.xyz * column));
}

fn planetThrough(a0: vec4f, a1: vec4f, a2: vec4f, m: f32) -> vec3f {
  return exp(-max(a2.xyz - a0.xyz - a1.xyz, vec3f(0.0)) * m) * 2.0 / (2.0 + (a0.xyz + (1.0 - a1.w) * a1.xyz) * m);
}

fn planetFace(a0: vec4f, a1: vec4f, a2: vec4f, deck: f32, ground: vec3f, mu: f32, mu0: f32, c: f32) -> vec3f {
  let lit: f32 = max(mu0, 0.0);
  if (a0.w < 0.0) {
    return ground * lit / 3.1415927;
  }
  if (a0.w == 0.0) {
    return ground * lit / (lit + max(mu, 1e-3)) / 12.566371;
  }
  let chap: f32 = sqrt(1.5707963 / a0.w);
  let m: f32 = min(chap, 1.0 / max(mu, 1e-3));
  let under: vec3f = a2.w * (deck + (1.0 - deck) * (1.0 - deck) * ground / (1.0 - deck * ground)) + (1.0 - a2.w) * ground;
  let scatters: vec3f = a0.xyz + (1.0 - a1.w) * a1.xyz;
  let back: vec3f = scatters / (2.0 + scatters);
  return under * lit / 3.1415927 * planetThrough(a0, a1, a2, min(chap, 1.0 / max(lit, 1e-3))) * planetThrough(a0, a1, a2, m) / (1.0 - back * under) + planetFaceAir(a0, a1, a2, mu0, m, c);
}

fn planetLimb(a0: vec4f, a1: vec4f, a2: vec4f, q: f32, e: f32, c: f32) -> vec3f {
  let z: f32 = (q - 1.0) / a0.w;
  return planetLimbAir(a0, a1, a2, e, z, 2.0 * sqrt(1.5707963 / a0.w) * exp(-z), c) * (1.0 - smoothstep(7.0, 9.0, z));
}

// A way turned by a turn (neighbours.ts turned).
fn planetTurned(q: vec4f, v: vec3f) -> vec3f {
  return v + 2.0 * cross(q.xyz, cross(q.xyz, v) + q.w * v);
}

// Which face of a cube a way is on and where (globeMap.ts wayFace, the graphics card's own order): s, t, face.
fn cubeAt(d: vec3f) -> vec3f {
  let a: vec3f = abs(d);
  if (a.x >= a.y && a.x >= a.z) {
    return select(vec3f(d.z / a.x, -d.y / a.x, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 1.0), vec3f(-d.z / a.x, -d.y / a.x, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 0.0), d.x > 0.0);
  }
  if (a.y >= a.z) {
    return select(vec3f(d.x / a.y, -d.z / a.y, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 3.0), vec3f(d.x / a.y, d.z / a.y, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 2.0), d.y > 0.0);
  }
  return select(vec3f(-d.x / a.z, -d.y / a.z, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 5.0), vec3f(d.x / a.z, -d.y / a.z, 0.0) * vec3f(0.5, 0.5, 1.0) + vec3f(0.5, 0.5, 4.0), d.z > 0.0);
}

fn skyAlong(d: vec3f) -> vec3f {
  let c: vec3f = look_u_skyView(skyAt(d), 0.0).xyz;
  var t1_: vec3f;
  if (fr.u_skyHdr.x > 0.5) {
    t1_ = asSeen(fr.u_skyHdr.y * c);
  } else {
    t1_ = c;
  }
  return t1_;
}

// What the giant's air swallows straight up, by colour, all of it; and what its haze scatters of it.
fn giantTakes() -> vec3f {
  return fr.u_giantAir.y * (fr.u_giantAir.z * vec3f(0.25, 0.5, f32(1)) + (1.0 - fr.u_giantAir.z) * 0.60) + fr.u_giantAbsorb;
}

fn giantHaze() -> vec3f {
  return fr.u_giantAir.y * (1.0 - fr.u_giantAir.z) * 0.60 * fr.u_giantHaze;
}

// The sunlight reaching its air at p (its radii, from its middle), hp scale heights up, through what is over it (its haze's forward-scattered light going
// on), and how much of its air there is lit: under the sun's horizon only what rises above its shadow, the light grazing through its air, reddened: its
// terminator soft, a band of sunsets along it.
fn giantSunAt(p: vec3f, hp: f32, lit: ptr<function, f32>) -> vec3f {
  let h: f32 = fr.u_giantAir.x;
  let chap: f32 = sqrt(1.5707963 / h);
  let e: f32 = dot(normalize(p), fr.u_sunway);
  let take: vec3f = giantTakes() - giantHaze() * fr.u_giantAir.w;
  if (e >= 0.0) {
    *lit = 1.0;
    return exp(-take * exp(-hp) * min(chap, 1.0 / max(e, 1e-3)));
  }
  let high: f32 = (inverseSqrt(max(1.0 - e * e, 1e-6)) - 1.0) / h;
  *lit = exp(-max(0.0, high - hp));
  return exp(-take * 2.0 * chap * exp(-max(high, hp)));
}

// The light its air sends the eye along d, met at p hp scale heights up, column times its air straight up on the way: its gas's blue (Rayleigh's) and
// its haze's own colour, mostly forward (Henyey and Greenstein's), once scattered; and what it lets through of what is behind (its forward light going on).
fn giantAirAt(p: vec3f, hp: f32, column: f32, d: vec3f, through_: ptr<function, vec3f>) -> vec3f {
  let takes: vec3f = giantTakes();
  let haze: vec3f = giantHaze();
  *through_ = exp(-(takes - haze * fr.u_giantAir.w) * column);
  var lit: f32;
  let sun: vec3f = giantSunAt(p, hp, &lit);
  let c: f32 = dot(fr.u_sunway, d);
  let g: f32 = fr.u_giantAir.w;
  let scatter: vec3f = fr.u_giantAir.y * fr.u_giantAir.z * vec3f(0.25, 0.5, f32(1)) * 0.0596831 * (1.0 + c * c) + haze * 0.0795775 * (1.0 - g * g) / pow(1.0 + g * g - 2.0 * g * c, 1.5);
  return fr.u_sun.xyz * sun * lit * scatter / max(takes, vec3f(1e-6)) * (1.0 - exp(-takes * column));
}

fn hash_2(p_in: vec3f) -> f32 {
  var p = p_in;
  p = fract(p * 0.1031);
  p += dot(p, p.zyx + 31.32);
  return fract((p.x + p.y) * p.z);
}

// How wide a star's point is, in pixels: its light falls to 0.6 so far from its middle. Narrower it would blink as it goes from a pixel to the next.
const STAR_WIDE_: f32 = 0.5;

// A step `v` of a way `s`, told in the order of its face's own three, as `f` in `starsAt`.
fn faced_(v: vec3f, s: vec3f, face: f32) -> vec3f {
  if (face < 1.5) { return vec3f(v.y, v.z, v.x * sign(s.x)); }
  if (face < 3.5) { return vec3f(v.z, v.x, v.y * sign(s.y)); }
  return vec3f(v.x, v.y, v.z * sign(s.z));
}

// How a star of its own (`own` 0 to 1) shimmers just now through the air before it, `air` the depth of it that way: a little overhead, more and in colours
// low down, some stars more than others; less and less as the eye climbs, none once it is over the air. Its light on the whole stays what it is.
fn shimmer_(own: f32, air: f32) -> vec3f {
  let under: f32 = 1.0 - smoothstep(0.3, 1.0, fr.u_globe.y / max(fr.u_airs.z, 1e-9));
  if (air < 1e-4 || under <= 0.0) { return vec3f(1.0); }
  let t: f32 = fr.u_wind.w;
  let deep: f32 = min(1.25 * sqrt(air), 1.3) * under * (0.6 + 0.8 * fract(own * 719.0));
  let k: vec3f = 6.2831853 * fract(own * vec3f(37.0, 91.0, 173.0));
  let quick: f32 = 0.8 + 0.4 * fract(own * 411.0);
  // (Each colour a little after the other, the more the more air: the low ones sparkle red and blue.)
  let late: vec3f = min(0.9 * air, 1.6) * vec3f(-1.0, 0.0, 1.0);
  let n: vec3f = 0.45 * sin(quick * 7.3 * t + k.x + late) + 0.35 * sin(quick * 12.1 * t + k.y + 1.3 * late) + 0.3 * sin(quick * 19.7 * t + k.z + 1.7 * late);
  return exp(deep * n - 0.1 * deep * deep);
}

// The star of a way `s` among them, `across` and `down` what a pixel beside it and one under it add to it: a point as fine as a pixel shows, round on the
// window wherever it stands there; `air` as `shimmer_` has it. Its fourth: 1 where it is within its reach.
fn starsAt(s: vec3f, across: vec3f, down: vec3f, air: f32) -> vec4f {
  let a: vec3f = abs(s);
  var f: vec3f;
  var face: f32;
  if (a.x >= a.y && a.x >= a.z) {
    f = vec3f(s.y, s.z, a.x);
    face = select(1.0, 0.0, s.x > 0.0);
  } else if (a.y >= a.z) {
    f = vec3f(s.z, s.x, a.y);
    face = select(3.0, 2.0, s.y > 0.0);
  } else {
    f = vec3f(s.x, s.y, a.z);
    face = select(5.0, 4.0, s.z > 0.0);
  }
  let g: vec2f = (atan(f.xy / f.z) * 1.2732395 * 0.5 + 0.5) * 180.0;
  let cell: vec2f = floor(g);
  var at: vec2f;
  var m: f32;
  var t: f32;
  if (fr.u_starsMapped > 0.5) {
    let c: vec4f = fetch_u_starCells(vec2i(i32(face) * 180 + i32(cell.x), i32(cell.y)), 0);
    if (c.w == 0.0) {
      return vec4f(0.0);
    }
    at = cell + 0.2 + 0.6 * c.xy;
    m = -2.0 + c.z * 9.5;
    t = (c.w * 255.0 - 1.0) / 254.0;
  } else {
    let key: vec3f = vec3f(cell, face * 17.0 + 3.0);
    if (hash_2(key + 0.37) > 0.0916) {
      return vec4f(0.0);
    }
    at = cell + 0.2 + 0.6 * vec2f(hash_2(key + 1.7), hash_2(key + 2.9));
    m = max(-1.5, 7.5 + log(max(hash_2(key + 4.1), 1e-7)) / (0.42 * 2.3025851));
    t = hash_2(key + 5.3);
  }
  // (Where it stands, less this way, in pixels of the window.)
  let to: vec2f = tan((at / 90.0 - 1.0) * 0.78539816);
  let off: vec3f = normalize(vec3f(to, 1.0)) - normalize(f);
  let sx: vec3f = faced_(across, s, face);
  let sy: vec3f = faced_(down, s, face);
  let ways: vec2f = vec2f(dot(sx, sx), dot(sy, sy));
  let p: vec2f = vec2f(dot(off, sx), dot(off, sy)) / ways;
  let r2: f32 = dot(p, p);
  if (r2 > 12.0) {
    return vec4f(0.0);
  }
  // (Their colours as faint as the eye sees them: white, a little blue or orange.)
  var hue: vec3f = mix(vec3f(0.8, 0.88, 1.0), mix(vec3f(1.0), vec3f(1.0, 0.88, 0.74), smoothstep(0.55, 1.0, t)), smoothstep(0.0, 0.45, t));
  hue /= dot(hue, vec3f(0.2126, 0.7152, 0.0722));
  let own: f32 = fract(dot(cell, vec2f(0.7548777, 0.5698403)) + 0.137 * face);
  // (The bright ones up to twice as bright as they are, the faintest half, or as sharp as they are now the sky is one even carpet of them.)
  let light: f32 = fr.u_starLight * (1.0 + smoothstep(4.0, 1.0, m) - 0.5 * smoothstep(4.5, 7.0, m)) * exp2(-0.4 * 3.3219281 * m) * exp(-r2 / (2.0 * STAR_WIDE_ * STAR_WIDE_)) / (6.2831853 * STAR_WIDE_ * STAR_WIDE_ * sqrt(ways.x * ways.y));
  return vec4f(hue * light * shimmer_(own, air), 1.0);
}

// The Milky Way: a band of the faint stars along a great circle among them, some 20.5 magnitudes a square arcsecond at its brightest, lanes of dust along it.
// The galaxies as smudges, each leaning as its disc does: its light falling off from its middle over its disc, its bulge's; an irregular one lumpy.
fn galaxiesAt(s: vec3f) -> vec3f {
  var sum: vec3f = vec3f(0.0);
  for (var i: i32 = 0; i < 8; i++) {
    if (i >= fr.u_galaxyCount) {
      break;
    }
    let g: vec4f = fr.u_galaxies[i];
    let along: f32 = dot(s, g.xyz);
    if (along < cos(min(3.0 * g.w, 1.5))) {
      continue;
    }
    let o: vec3f = s - g.xyz * along;
    let n: vec3f = fr.u_galaxyAxes[i].xyz;
    let c: vec3f = cross(g.xyz, n);
    let major: vec3f = select(normalize(cross(g.xyz, select(vec3f(0.0, 1.0, 0.0), vec3f(1.0, 0.0, 0.0), abs(g.x) < 0.9))), normalize(c), length(c) > 1e-4);
    let minor: vec3f = cross(g.xyz, major);
    let q: f32 = max(abs(dot(n, g.xyz)), 0.1);
    let x: f32 = dot(o, major) / g.w;
    let y: f32 = dot(o, minor) / (g.w * q);
    let r: f32 = sqrt(x * x + y * y);
    let lumps: f32 = mix(1.0, 0.55 + 0.9 * same3(vec3f(x * 4.0, y * 4.0, f32(i) * 7.0), 94), fr.u_galaxyLight[i].w);
    sum += fr.u_galaxyLight[i].xyz * (exp(-r / 0.35) + fr.u_galaxyAxes[i].w * exp(-r * r / 0.0049)) * lumps;
  }
  return sum * fr.u_starLight;
}

fn milkyAt(s: vec3f) -> vec3f {
  // (The galaxy's own light along the way from where the system lies, its dust's lanes and clouds in it, by colour (galaxyStars.ts milkyFrom): as
  // bright from the Earth's place at its brightest as the band was; a fine grain of its star clouds over it.)
  if (fr.u_starsMapped > 0.5) {
    let g: vec3f = s * fr.u_galaxyTurn;
    let lon: f32 = atan2(g.y, g.x);
    let lat: f32 = asin(clamp(g.z, -1.0, 1.0));
    let t: vec2f = vec2f(clamp((lon / 6.2831853 + 0.5) * 128.0, 0.5, 128.5), 180.0 + clamp((lat / 3.1415927 + 0.5) * 64.0, 0.5, 63.5));
    let c: vec4f = lookHere_u_starCells(t / vec2f(1080.0, 244.0));
    if (c.w == 0.0) {
      return vec3f(0.0);
    }
    let grain: f32 = 0.85 + 0.3 * same3(g * 9.0, 92);
    return c.xyz / max(dot(c.xyz, vec3f(0.2126, 0.7152, 0.0722)), 1e-3) * exp2(-14.0 + c.w * 22.0) * fr.u_starLight * 300.0 * grain;
  }
  let lat: f32 = asin(clamp(dot(s, normalize(vec3f(0.32, 0.86, 0.4))), -1.0, 1.0));
  let band: f32 = exp(-lat * lat / 0.045) + 0.25 * exp(-lat * lat / 0.4);
  if (band < 0.01) {
    return vec3f(0.0);
  }
  let lanes: f32 = 1.0 - 0.6 * smoothstep(0.45, 0.75, same3(s * 7.0, 91)) * exp(-lat * lat / 0.01);
  let clumps: f32 = 0.55 + 0.45 * same3(s * 3.0, 92) + 0.25 * same3(s * 13.0, 93);
  return vec3f(1.0, 0.96, 0.9) * fr.u_starLight * 5.4e-9 / 1.8e-11 * band * lanes * clumps;
}

// From there to its k-th place round it, between the four corners' (terrain.ts ringFrom).
fn ringAt(k: i32, ab: vec2f) -> vec2f {
  let t: vec2f = ab / 32.0;
  let r: vec4f = mix(fr.u_ring[2 * k], fr.u_ring[2 * k + 1], t.y);
  return mix(r.xy, r.zw, t.x);
}

// What its heights are counted from, m over the gate's ground: near its own there (u_high), so that 32 bits keep them to a fraction of a millimetre, not
// half of one as they do some km up.
fn level_() -> f32 {
  return fr.u_high + fr.u_land.x;
}

// Taken off a chance as often as a kind may lie there: whether it is that one's.
fn takes(u: ptr<function, f32>, often: f32) -> bool {
  *u -= often * fr.u_area;
  return (*u) < 0.0;
}

fn hash(n: f32) -> f32 {
  return fract(sin(n) * 43758.5453);
}

fn turb(x: f32) -> f32 {
  return (vnoise(x) * 0.65 + vnoise(x * 2.3 + 7.7) * 0.35) * 2.0 - 1.0;
}

// How far a ribbon strays from its ring along the oval (km), as the 2D's (lib/glAurora.ts path).
fn path(along: f32, k: f32, act: f32, t: f32, f: f32, dance: f32) -> f32 {
  let a1: f32 = 300.0 + 250.0 * act;
  let a2: f32 = 70.0 + 50.0 * act;
  var m: f32 = a1 * sin(along / 1100.0 + t * 0.003 + k * 2.4 + fr.u_aurora_state.w) + a2 * sin(along / 360.0 - f * 0.004 + k * 4.1) + 10.0 * sin(along / 92.0 + f * 0.02 + k * 2.3);
  let rough: f32 = smoothstep(0.15, 0.75, vnoise(along / 850.0 + t * 0.004 + k * 19.0)) * (0.6 + 0.6 * dance);
  // (Each kink no taller than a fifth of its length: no marbled contour lines, the owner's no-go.)
  m += rough * ((70.0 + 70.0 * act) * turb(along / 650.0 + f * 0.004 + k * 9.0) + (30.0 + 25.0 * act) * turb(along / 280.0 + f * 0.008 + k * 6.0) + (4.0 + 4.0 * act) * turb(along / 80.0 - f * 0.03 + k * 3.0));
  return m;
}

// Where a way from o meets a ball about the middle: its two distances along it (none: x > y).
fn ball(o: vec3f, d: vec3f, r: f32) -> vec2f {
  let b: f32 = dot(o, d);
  let disc: f32 = b * b - (dot(o, o) - r * r);
  if (disc < 0.0) {
    return vec2f(1.0, -1.0);
  }
  let q: f32 = sqrt(disc);
  return vec2f(-b - q, -b + q);
}

// The oval's latitude at a way from the middle: its magnetic latitude, less on its day side (its night side's edges there nearer the pole); and round
// it from midnight (radians: 0 at midnight, ±pi at noon).
fn ovalAt(w: vec3f, east: vec3f) -> vec2f {
  let z: f32 = dot(w, fr.u_aurora_pole);
  let flat_: vec3f = w - fr.u_aurora_pole * z;
  let round_: f32 = atan2(dot(flat_, east), dot(flat_, fr.u_aurora_night));
  return vec2f(asin(min(1.0, abs(z))) - (0.5 - 0.5 * cos(round_)) * fr.u_aurora_oval.z, round_);
}

// The sky's light along a way as it is, before the eye's curve: its picture's (SKY_GLSL skyAlong); on a card that draws in no floats, its curve undone
// as near as it can be (its night sight aside).
fn skyLight_(d: vec3f) -> vec3f {
  let c: vec3f = look_u_skyView(skyAt(d), 0.0).xyz;
  if (fr.u_skyHdr.x > 0.5) {
    return fr.u_skyHdr.y * c;
  }
  let t: vec3f = min(pow(c, vec3f(2.2)), vec3f(0.999));
  return -log(1.0 - t);
}
