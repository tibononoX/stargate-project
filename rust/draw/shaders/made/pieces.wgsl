// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, kit, made/blocks, world

fn climateKept(k: vec2u) -> vec2f {
  return vec2f(f32(k.x & 1048575u) / 2048.0 + -200.0, f32(k.y & 1048575u) / 65536.0);
}

fn shapeKept(k: vec2u) -> vec3f {
  let lie: f32 = (f32(k.y >> 20u) - 2048.0) / 2047.0;
  return vec3f(max(lie, 0.0), max(-lie, 0.0), f32(k.x >> 20u) / 64.0);
}

fn poleOf() -> vec3f {
  return select(vec3f(fr.u_toMap[0][1], fr.u_toMap[1][1], fr.u_toMap[2][1]), transpose(fr.u_toMap) * world_.sunward_, world_.locked_ > 0.5);
}

fn northBy(lat: f32) -> f32 {
  return select(lat, -sqrt(max(0.0, 1.0 - lat * lat)) * smoothstep(-0.1, 0.05, lat), world_.locked_ > 0.5);
}

// Its way, and how far that is from its middle's (terrain.ts wayOf).
fn offOf(ab: vec2f, d: ptr<function, vec3f>) -> vec3f {
  let m: vec3f = a_middle.xyz;
  let x: vec3f = (ab.x - 16.0) * a_along.xyz + (ab.y - 16.0) * a_across.xyz;
  let L: f32 = length(m);
  let Lq: f32 = length(m + x);
  let off: vec3f = x / Lq - m * (2.0 * dot(m, x) + dot(x, x)) / ((L + Lq) * L * Lq);
  *d = m / L + off;
  return off;
}

fn heightOf(at: vec2i, k: f32) -> f32 {
  let v: vec2u = fetch_u_atlas(at, 0).xy;
  return mix(bitcast<f32>(v.x), bitcast<f32>(v.y), k);
}

fn slopesRaw(v: vec2u) -> vec4f {
  return vec4f(f32(v.x & 65535u), f32(v.x >> 16u), f32(v.y & 65535u), f32(v.y >> 16u));
}

fn slopesFrom(raw: vec4f) -> vec4f {
  return raw * 0.00003051850947599719 - 1.000030518509476;
}

fn cratersKept() -> bool {
  return isDry() > 0.5 && world_.craterRule_.x > 0.0;
}

fn cratersFrom(v: u32) -> vec2f {
  return vec2f((f32(v >> 8u) - 8388608.0) / 256.0, f32(v & 255u) / 255.0);
}

fn waterKept() -> bool {
  return isDry() < 0.5;
}

fn waterPacked(deep: f32, river: f32, salt: f32, gravel: f32) -> u32 {
  let root: f32 = sign(deep) * sqrt(abs(deep));
  let d: u32 = u32(clamp((root - -8.0) / 24.0, 0.0, 1.0) * 8191.0 + 0.5);
  return ((((d << 19u) | (u32(clamp(river, 0.0, 1.0) * 127.0 + 0.5) << 12u)) | (u32(clamp(salt, -1.0, 1.0) * 63.0 + 63.5) << 5u)) | select(0u, 16u, gravel < -0.5)) | u32(clamp(select(gravel, -1.0 - gravel, gravel < -0.5), 0.0, 1.0) * 15.0 + 0.5);
}

fn waterFrom(v: u32) -> vec4f {
  let root: f32 = f32(v >> 19u) * 0.002930045171529728 + -8.0;
  return vec4f(root * abs(root), f32((v >> 12u) & 127u) / 127.0, (f32((v >> 5u) & 127u) - 63.0) / 63.0, select(f32(v & 15u) / 15.0, -1.0 - f32(v & 15u) / 15.0, (v & 16u) != 0u));
}

// Its gravel, and whether its sea does not reach there, from the last of the four (mixed between its places).
fn gravelOf(w: f32) -> f32 {
  return max(0.0, select(w, -1.0 - w, w < -0.5));
}
