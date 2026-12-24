//! uses: bound, made/air, made/blocks, made/globe, made/inputs, made/sky, relief

// Other worlds beside this one's (desk/src/beside.rs), up to three: each its own scene drew from the same eye, into its colour and its depth; laid
// in here where the nearest of them is nearer than all this one has drawn, before the sky, which is drawn only where nothing is. Their depths are
// told as this one's is (piece.wgsl `placed`): so near over how far, the eye the same; the nearest taken pixel by pixel, each laid in whole by
// its own scene, so none is laid over another and none needs to be laid into another's. Places none holds hold the first again
// (`Scene::beside`). Round each land, where the way passes through its air, the sky its scene drew there: its air as it draws it, over the stars
// behind; as this one's sky would have them. Those drawn beside are the sky's planets whose radius is told below nought (`Moment::apart`),
// `u_planetLight`'s w how far their air reaches, in their radii; which of them each is, `besides`.
@group(3) @binding(105) var u_other: texture_2d<f32>;
@group(3) @binding(106) var u_otherDeep: texture_depth_2d;
@group(3) @binding(107) var u_other1: texture_2d<f32>;
@group(3) @binding(108) var u_otherDeep1: texture_depth_2d;
@group(3) @binding(109) var u_other2: texture_2d<f32>;
@group(3) @binding(110) var u_otherDeep2: texture_depth_2d;
// Which of the sky's planets each is, below nought none (`Scene::beside_airs`); how much more open this world's eye is than each one's own.
struct Besides {
  which: vec4f,
  open: vec4f,
}
@group(3) @binding(111) var<uniform> besides: Besides;

struct Beside {
  @location(0) o: vec4f,
  @builtin(frag_depth) deep: f32,
}

/// The depth's "so near", m (piece.wgsl `NEAREST_`).
const SO_NEAR: f32 = 0.05;
/// Its sky's depth, round its land: nearer than nothing, farther than all.
const AIR_DEEP: f32 = 1e-30;

// This world's own air between the eye and what is drawn beside, `far` away (in this world's radii), laid over it as this world's sky lays it over
// what shines beyond its air (pass_sky.wgsl, its end: `behind` there its `beyond` as seen): from in the air, the air that way as the sky has it, which
// ends before any other world; from space, round its ball as `globeOver` lays it, as far as what is beside only (one before its ball none). Far out,
// where its ball is among the sky's bodies, none (the owner, 2026-12-22: a nearer world's air over a farther body, phase 9a).
fn airOver(behind: vec3f, d: vec3f, way: vec3f, far: f32) -> vec3f {
  if (fr.u_globe.y >= 199.0) {
    return behind;
  }
  let up = vec3f(d.x, max(d.y, 0.0), d.z);
  let through = sunThrough(max(0.0, fr.u_globe.y), d.y);
  let mist = mistAlong(1.0, 0.0) * vec2f(fr.u_mist.y, fr.u_mist.w) / max(d.y, 0.004);
  let veiled = exp(-mist.x - mist.y);
  let mistLight = (fr.u_mistFog * mist.x + fr.u_mistDust * mist.y) / max(mist.x + mist.y, 1e-7) * (1.0 - veiled);
  var c: vec3f;
  if (fr.u_skyHdr.x > 0.5) {
    c = throughAir(behind, through * veiled, asSeen(fr.u_skyHdr.y * look_u_skyView(skyAt(normalize(up)), 0.0).xyz * veiled + mistLight));
  } else {
    c = throughAir(behind, letThrough(through), paintedOn(skyAlong(normalize(up))));
    c = mix(c, asSeen(mistLight / max(1.0 - veiled, 1e-4)), 1.0 - veiled);
  }
  if (fr.u_globe.x > 0.0) {
    c = mix(c, airUpTo(behind, way, far), fr.u_globe.x);
  }
  return c;
}

// As `globeOver` (made/globe) where the way misses its land, its air ending `far` off.
fn airUpTo(behind: vec3f, d: vec3f, far: f32) -> vec3f {
  let up = fr.u_frame[1];
  let o = up * (1.0 + fr.u_globe.y);
  var air = meets(up, d, fr.u_airs.z);
  air = vec2f(max(air.x, 0.0), min(air.y, far));
  let land = meets(up, d, world_.globeUnder_ + min(fr.u_globe.y, 0.0));
  if (land.x <= land.y && land.x > 0.0) {
    air.y = min(air.y, land.x);
  }
  if (air.x >= air.y) {
    return behind;
  }
  var through: vec3f;
  var light: vec3f;
  let mid = clamp(-dot(o, d), air.x, air.y);
  if (mid - air.x < 1e-7) {
    airLight(o, d, air.x, air.y, 16, 1.7, &through, &light);
  } else {
    var farther: vec3f;
    var more: vec3f;
    airLight(o, d, air.x, mid, 12, -1.7, &through, &light);
    airLight(o, d, mid, air.y, 12, 1.7, &farther, &more);
    light += through * more;
    through *= farther;
  }
  return throughAir(behind, letThrough(through), asSeen(fr.u_globe.z * light));
}

// What the one in that place drew there. Light: told by its own eye's opening, seen here by this world's (one eye sees both).
fn otherAt(k: i32, p: vec2i) -> vec4f {
  let its = drewAt(k, p);
  if (inLight()) {
    return vec4f(its.xyz * besides.open[k], its.w);
  }
  return its;
}
fn drewAt(k: i32, p: vec2i) -> vec4f {
  if (k == 0) {
    return textureLoad(u_other, p, 0);
  }
  if (k == 1) {
    return textureLoad(u_other1, p, 0);
  }
  return textureLoad(u_other2, p, 0);
}

// Its noise is on it already.
fn keptTo_(c: vec3f) -> vec3f {
  if (inLight()) {
    return clamp(c, vec3f(0.0), vec3f(CEILING_));
  }
  return c;
}

@fragment
fn pixels(@builtin(position) at: vec4f, @location(0) window: vec2f) -> Beside {
  let p = vec2i(at.xy);
  let deeps = vec3f(textureLoad(u_otherDeep, p, 0), textureLoad(u_otherDeep1, p, 0), textureLoad(u_otherDeep2, p, 0));
  let deep = max(deeps.x, max(deeps.y, deeps.z));
  let d = normalize(fr.u_way * vec3f(window, 1.0));
  let way = fr.u_frame * vec3f(d.x, d.y, -d.z);
  if (deep > 0.0) {
    // (How far along the way: its depth is so near over how far ahead, the way's length so many times that.)
    let far = SO_NEAR / deep * length(fr.u_way * vec3f(window, 1.0)) / world_.R_;
    let o = otherAt(select(select(2, 1, deep == deeps.y), 0, deep == deeps.x), p);
    return Beside(vec4f(keptTo_(airOver(o.xyz, d, way, far)), o.w), deep);
  }
  // (Where they drew nothing but their sky: the air of the first whose air the way passes through; else this one's own sky.)
  for (var k: i32 = 0; k < 3; k++) {
    let i = i32(besides.which[k]);
    if (i < 0 || i >= fr.u_planetCount) {
      continue;
    }
    let b = fr.u_planets[i];
    // (Only one with air: an airless world's scene draws no sky to be laid in, this world's own is drawn there.)
    if (b.w >= 0.0 || fr.u_planetLight[i].w <= 1.0) {
      continue;
    }
    let along = dot(way, b.xyz);
    let off = length(way - b.xyz * along);
    if (along > 0.0 && atan2(off, along) < -b.w * fr.u_planetLight[i].w) {
      let o = otherAt(k, p);
      return Beside(vec4f(keptTo_(airOver(o.xyz, d, way, 1e30)), o.w), AIR_DEEP);
    }
  }
  discard;
  return Beside(vec4f(0.0), 0.0);
}
