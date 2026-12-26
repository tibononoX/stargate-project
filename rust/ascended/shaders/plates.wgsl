//! uses: ground/clear, ground/drift, ground/plates

// A frozen lake as the viewer shows it (rust-plan/20, part 15): the game's own plates (draw/shaders/ground/plates.wgsl) over a bed of its own, there being no lake.

// Stones half sunk in a bed, `share` of its cells `wide` m having one, each of its own size and turn, its corners rounded off, lit on the side of the sun:
// how much of a stone is there; its shade; the dark at its foot, on the other side.
fn sunkIn_(q: vec2f, wide: f32, k: u32, share: f32, to: vec2f, px: f32) -> vec3f {
  let seen: f32 = 1.0 - smoothstep(wide / 6.0, wide / 2.0, px);
  var o: vec3f = vec3f(0.0);
  if (seen <= 0.0) {
    return o;
  }
  let by: vec2i = vec2i(floor(q / wide));
  for (var i: i32 = 0; i < 9; i++) {
    let c: vec2i = by + vec2i(i % 3 - 1, i / 3 - 1);
    let e: u32 = iceMixed_(c, k);
    if (highOf_(e, 50021u) > share) {
      continue;
    }
    let long_: f32 = 0.16 + 0.34 * pow(highOf_(e, 30011u), 1.5);
    let size: vec2f = long_ * vec2f(1.0, 0.62 + 0.35 * highOf_(e, 7919u));
    let its: mat2x2f = onSpun_(6.2832 * highOf_(e, 22483u));
    let at: vec2f = q / wide - vec2f(c) - 0.2 - 0.6 * vec2f(highOf_(e, 1u), highOf_(e, 40503u));
    let z: vec2f = at * its;
    let shaded: vec2f = pow(abs(((at + 0.35 * long_ * to) * its) / size), vec2f(2.7));
    let foot: f32 = 1.0 - smoothstep(0.75, 1.25, pow(shaded.x + shaded.y, 0.37));
    let round: vec2f = pow(abs(z / size), vec2f(2.7));
    let off: f32 = pow(round.x + round.y, 0.37);
    o.z = max(o.z, foot);
    if (off > 1.2) {
      continue;
    }
    let on: f32 = 1.0 - smoothstep(0.86, 1.0, off + 0.22 * (onDrift_(1.6 * z / long_ + 9.0, e % 997u) - 0.5));
    if (on > o.x) {
      let light: f32 = 0.3 * smoothstep(-0.6, 0.7, dot(at, to) / long_);
      o = vec3f(on, clamp(0.15 + 0.45 * highOf_(e, 60013u) + light + 0.35 * (onDrift_(3.0 * z / long_ + 5.0, e % 991u) - 0.5), 0.0, 1.0), o.z);
    }
  }
  return vec3f(o.x * seen, o.y, o.z * seen);
}
// The lake's bed through its water, `h` and `slant` as ground/clear's.
fn lakeBed_(p: vec2f, h: vec2f, slant: f32, to: vec2f, px: f32) -> vec3f {
  let q: vec2f = p + 1.7 * slant * h;
  let far: f32 = sqrt(1.0 + slant * slant);
  let water: vec3f = mix(vec3f(0.02, 0.42, 0.58), vec3f(0.01, 0.13, 0.27), smoothstep(1.08, 1.6, far));
  let silt: f32 = fineIn_(q, 2.8, 915u, px) + 0.35 * (fineIn_(q, 0.35, 925u, px) - 0.5);
  var c: vec3f = mix(vec3f(0.05, 0.36, 0.42), vec3f(0.36, 0.80, 0.78), smoothstep(0.36, 0.64, silt));
  c = mix(c, vec3f(0.01, 0.17, 0.22), 0.85 * smoothstep(0.55, 0.66, fineIn_(q, 1.7, 935u, px)));
  let stony: f32 = smoothstep(0.4, 0.56, cloudIn_(q, 2.1, 945u, px));
  let small: vec3f = sunkIn_(q, 0.17, 955u, 0.6 * stony, to, px);
  let large: vec3f = sunkIn_(q, 0.6, 956u, 0.05 + 0.4 * stony, to, px);
  c = mix(c, vec3f(0.01, 0.14, 0.19), 0.6 * small.z);
  c = mix(c, mix(vec3f(0.03, 0.22, 0.27), vec3f(0.27, 0.58, 0.57), small.y), small.x);
  c = mix(c, vec3f(0.01, 0.14, 0.19), 0.6 * large.z);
  c = mix(c, mix(vec3f(0.03, 0.22, 0.27), vec3f(0.27, 0.58, 0.57), large.y), large.x);
  return mix(water, c, 0.95 * exp(-0.85 * (far - 1.0)));
}
fn platedIce_(p: vec2f, rel: vec3f, to: vec2f, px: f32) -> vec3f {
  let in_: vec3f = wayIn_(rel);
  return platesOver_(lakeBed_(p, in_.xy, in_.z, to, px), p, rel, to, px);
}
