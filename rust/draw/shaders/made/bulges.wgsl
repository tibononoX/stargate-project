// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/blocks, world

const DHD_FEET: array<vec2f, 12> = array<vec2f, 12>(vec2f(-3.979986, 4.92878), vec2f(-4.226211, 4.968742), vec2f(-4.438618, 4.9099), vec2f(-4.560293, 4.76802), vec2f(-4.560347, 4.576422), vec2f(-4.437051, 4.391143), vec2f(-4.223443, 4.261826), vec2f(-3.976759, 4.223123), vec2f(-3.763096, 4.285403), vec2f(-3.639707, 4.43198), vec2f(-3.641368, 4.618881), vec2f(-3.765918, 4.800722));

fn bulgeOne(i: i32, j: i32) -> f32 {
  var h: u32 = ((u32(i) * 374761393u) ^ (u32(j) * 668265263u)) ^ 0x2545f491u;
  h = (h ^ (h >> 13u)) * 1274126177u;
  return f32(h ^ (h >> 16u)) / 4294967296.0;
}

fn bulgeSmooth(p: vec2f, size: f32) -> f32 {
  let u: vec2f = p / size + world_.bulgeShift_;
  let i: vec2f = floor(u);
  var fr: vec2f = u - i;
  fr = fr * fr * (3.0 - 2.0 * fr);
  let k: vec2i = vec2i(i);
  let a: f32 = mix(bulgeOne(k.x, k.y), bulgeOne(k.x + 1, k.y), fr.x);
  let b: f32 = mix(bulgeOne(k.x, k.y + 1), bulgeOne(k.x + 1, k.y + 1), fr.x);
  return mix(a, b, fr.y);
}

fn bulgeBump(d: f32, wide: f32) -> f32 {
  return select(exp(-(d / wide) * (d / wide)), 0.0, d > 3.0 * wide);
}

fn offFeet(p: vec2f) -> f32 {
  var d: f32 = 1e9;
  var inside: bool = true;
  for (var i: i32 = 0; i < 12; i++) {
    let a: vec2f = DHD_FEET[i];
    let e: vec2f = DHD_FEET[(i + 1) % 12] - a;
    let w: vec2f = p - a;
    let t: f32 = clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    d = min(d, length(w - e * t));
    if ((e.x * w.y - e.y * w.x) * 1.0 < 0.0) {
      inside = false;
    }
  }
  return select(d, 0.0, inside);
}

fn contactShade(d: f32) -> f32 {
  return min(1.0, exp(-d / 0.035) + 0.25 * exp(-d / 0.16));
}

fn contactAt(p: vec2f) -> f32 {
  if (length(p) > 3.006072 && length(p - vec2f(-4.1, 4.6)) > 0.89) {
    return 0.0;
  }
  let dz: f32 = max(0.0, abs(p.y) - 0.23595);
  let leg: f32 = min(length(vec2f(max(0.0, max(1.431474 + p.x, -p.x - 2.516072)), dz)), length(vec2f(max(0.0, max(1.431474 - p.x, p.x - 2.516072)), dz)));
  return max(contactShade(leg), 0.85 * contactShade(offFeet(p)));
}

fn bulgeAt(p: vec2f) -> f32 {
  if (length(p) > 3.006072 && length(p - vec2f(-4.1, 4.6)) > 0.89) {
    return 0.0;
  }
  let ragged: f32 = 1.0 + world_.bulgeLook_.x * (bulgeSmooth(p, world_.bulgeLook_.y) - 0.5);
  let dz: f32 = max(0.0, abs(p.y) - 0.23595);
  let lean: f32 = 1.0 + world_.bulgeLook_.w * sign(p.y);
  var most: f32 = 0.0;
  for (var s: i32 = 0; s < 2; s++) {
    let side: f32 = select(1.0, -1.0, s == 0);
    let dx: f32 = max(0.0, max(world_.bulgeLook_.z * (1.431474 - side * p.x), side * p.x - 2.516072));
    most = max(most, world_.bulge_.x * lean * bulgeBump(length(vec2f(dx, dz)), world_.bulge_.y));
  }
  most = max(most, world_.bulge_.z * bulgeBump(offFeet(p), world_.bulge_.w));
  return most * ragged;
}

fn moundsNear(p: vec2f) -> vec4i {
  let g: vec2f = (p - mounds_.moundsAt_.xy) / mounds_.moundsAt_.z;
  if (mounds_.moundsAt_.w < 0.5 || g.x < 0.0 || g.y < 0.0 || g.x >= 32.0 || g.y >= 32.0) {
    return vec4i(0);
  }
  // (Four cells in each, their four lips' numbers in eight bits apiece: desk/src/lips.rs `Cells`.)
  let c: vec2i = vec2i(g);
  let four: vec4i = mounds_.moundCell_[c.y * 8 + (c.x >> 2u)];
  let own: i32 = four[c.x & 3];
  return vec4i(own & 255, (own >> 8u) & 255, (own >> 16u) & 255, (own >> 24u) & 255);
}

fn moundOne(k: i32, p: vec2f) -> f32 {
  if (k == 0) {
    return 0.0;
  }
  let m: vec4f = mounds_.mound_[k - 1];
  let w: f32 = 0.5625 * m.z + 0.03;
  let d: f32 = max(0.0, length(p - m.xy) - m.z);
  return select(m.w * exp(-(d / w) * (d / w)), 0.0, d > 3.0 * w);
}

// What the ground does round a stone near (docs/plant-maker-plan/23, T5): how shut in it is against it (x), how far its wind's ripples have died down
// there (y), 0 to 1. From where its lip starts, under it (desk/src/lips.rs INSET): none is as round as this, and from its side it stood out as a dark crescent.
fn stoneBy(k: i32, p: vec2f) -> vec2f {
  if (k == 0) {
    return vec2f(0.0);
  }
  let m: vec4f = mounds_.mound_[k - 1];
  let d: f32 = max(0.0, length(p - m.xy) - m.z);
  let w: vec2f = vec2f(d) / vec2f(0.34 * m.z + 0.01, 0.55 * m.z + 0.02);
  return exp(-w * w);
}

// How far from the eye that goes, m: to where the ground's relief ends, or nearer where there are more lips than the block holds; and how much of it is left.
fn stonesEnd_() -> f32 {
  return clamp(mounds_.moundsAt_.w, 1.0, max(fr.u_parallax, 1.0));
}
fn stonesNear(off: f32) -> f32 {
  let far: f32 = stonesEnd_();
  return 1.0 - smoothstep(0.6 * far, far, off);
}

// How far from where it starts a stone shows on its ground, m: its lip over 1.5 mm, its ripples dying down (desk/src/lips.rs `reach`).
fn lipReach_(m: vec4f) -> f32 {
  return max((0.5625 * m.z + 0.03) * sqrt(log(max(m.w / 0.0015, 1.0))), 1.9 * (0.55 * m.z + 0.02));
}

// The highest of a square's lips, m.
fn lipTop_(near: vec4i) -> f32 {
  var top: f32 = 0.0;
  for (var i = 0; i < 4; i++) {
    if (near[i] > 0) { top = max(top, mounds_.mound_[near[i] - 1].w); }
  }
  return top;
}

fn stonesBy(p: vec2f) -> vec2f {
  let near: vec4i = moundsNear(p);
  return max(max(stoneBy(near.x, p), stoneBy(near.y, p)), max(stoneBy(near.z, p), stoneBy(near.w, p)));
}

fn moundAt(p: vec2f, near: vec4i) -> f32 {
  return max(max(moundOne(near.x, p), moundOne(near.y, p)), max(moundOne(near.z, p), moundOne(near.w, p)));
}
