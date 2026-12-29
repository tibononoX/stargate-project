//! uses: bound, clouded, fromHigh, made/airFar, made/blocks, made/globe

// A world's clouds from high up, laid over the finished land by its depth, with their shade on it: draw/src/clouds.rs.
const SO_NEAR_: f32 = 0.05;

@fragment
fn pixels(@builtin(position) px: vec4f, @location(0) window: vec2f) -> @location(0) vec4f {
  let deep: f32 = textureLoad(u_onceDepth, vec2i(px.xy), 0);
  let ray: vec3f = fr.u_way * vec3f(window, 1.0);
  let long_: f32 = length(ray);
  let way: vec3f = vec3f(ray.x, ray.y, -ray.z) / long_;
  let to: vec3f = fr.u_frame * way;
  let up: vec3f = fr.u_frame[1];
  let o: vec3f = up * (1.0 + fr.u_globe.y);
  // (Their middle height, by which they are met; none before the eye, none behind the land or what stands nearer.)
  let high: f32 = clouded_.tops.x * 0.7 + clouded_.tops.y * 0.3;
  let meet: vec2f = meets(up, to, high / world_.R_);
  if (meet.x > meet.y || meet.x <= 0.0) { discard; }
  var land: f32 = 1e30;
  if (deep > 0.0) { land = SO_NEAR_ / deep * long_ / world_.R_; }
  if (land < meet.x) { discard; }
  let here: vec3f = o + to * meet.x;
  let d: vec3f = normalize(here);
  let slant: f32 = -dot(d, to);
  // (How wide a pixel is there, km, along its longer way half counted.)
  let wide: f32 = length(fr.u_way[1]) * 2.0 / f32(textureDimensions(u_onceDepth).y) * meet.x * world_.R_ * 0.001 / sqrt(max(slant, 0.05));
  let on: vec3f = fr.u_toMap * d;
  let sun: vec3f = fr.u_toMap * fr.u_sunAt;
  let c: Cloud_ = cloudAt_(on, wide, true, false);
  let any: f32 = anyOf_(c);
  let thick: f32 = thickHere_(c);
  // (Of the land's light, what comes up through them; and what they and bright ground send to and fro between them, for a ground that sends half back.)
  let under_: f32 = letThrough_(c, max(slant, 0.2)) / (1.0 - 0.5 * any * sentBack_(thick, 0.6));

  // Their shade, where the light that reaches the land came through them: beside them as the sun is low.
  let mu: f32 = dot(on, sun);
  var shade: f32 = 1.0;
  if (deep > 0.0 && under_ > 0.02 && mu > -0.05) {
    let aside: vec3f = (sun - on * mu) / max(mu, 0.12) * (high / world_.R_);
    shade = letThrough_(cloudAt_(normalize(on + aside), max(wide, 1.0), false, true), max(mu, 0.05));
    // (What the sky and the clouds' own sides light of it stays, more of it the lower the sun.)
    shade = mix(1.0, shade, smoothstep(-0.05, 0.12, mu) * 0.6);
  }

  var direct: vec3f;
  var ambient: vec3f;
  var from_: vec3f;
  starLitAt(d, high + fr.u_land.x, &direct, &ambient, &from_);
  // (Heaps lit as masses: the side to the sun bright, the other in the sky's light, by how the tops rise towards it.)
  let flat_: vec3f = sun - on * mu;
  let along: f32 = length(flat_);
  let step_: f32 = max(1.6 * wide, 4.0);
  // (Less of it the wider a pixel: from far off a heap's two sides are one.)
  let sides: f32 = 0.4 * (1.0 - smoothstep(1.5, 9.0, wide));
  var lit: f32 = max(mu, 0.0);
  if (sides > 0.0 && any > 0.02 && along > 1e-3 && mu > -0.1) {
    let ahead: Cloud_ = cloudAt_(normalize(on + flat_ / along * step_ / weatherHeld_.hour.z), wide, false, false);
    let rise: f32 = clamp((ahead.stands - c.stands) / step_, -1.0, 1.0);
    lit = mix(lit, max(0.0, mu - rise * along) / sqrt(1.0 + rise * rise), sides);
  }
  let back: f32 = sentBack_(thick, clamp(mu, 0.05, 1.0));
  let cloud: vec3f = 0.97 * (back * lit * direct + sentBack_(thick, 0.5) * ambient);

  var through: vec3f;
  var air: vec3f;
  let off: f32 = meet.x * world_.R_;
  if (fr.u_farAir.w > 0.5) {
    airToSeen(way, off, high, &through, &air);
  } else {
    let into: f32 = max(0.0, meets(up, to, fr.u_airs.z).x);
    airLight(o, to, min(into, meet.x), meet.x, 8, -1.7, &through, &air);
  }
  let much: f32 = clouded_.much;
  let covers: f32 = any * much;
  let left: f32 = mix(1.0, min(under_ * shade, 1.0), much);
  // (The land under them dimmed, never the air before them.)
  let seen: vec3f = asSeen(covers * cloud * through + (1.0 - left) * fr.u_globe.z * air);
  return vec4f(seen, 1.0 - left);
}
