//! uses: bound, made/blocks

// The lamps' light on what faces `n` at a place, one text for all that is drawn (docs/rust-plan/15-the-new-light/02-the-design.md): his flashlight (sim/src/torch.rs), the
// gate's (sim/src/gate_light.rs) and molten rock's. A place is told twice: `at`, in the gate's own frame, `rel`, from the eye. `wrap`: how far round it a
// lamp's light goes on what is thin or round (0: what faces away has none). No other text reads their numbers.

// How much of the event horizon whoever walks hides from there: its light is broad, their shadow softer and fainter the farther it falls.
fn gateHides_(at: vec3f) -> f32 {
  let to: vec3f = vec3f(0.0, gate_.gateOn_.w, 0.0) - at;
  let far: vec2f = fr.u_stands.xz - at.xz;
  if (at.y - fr.u_stands.y > 0.5 && length(far) < 0.6) {
    return 0.0;
  }
  let k: f32 = clamp(dot(far, to.xz) / max(dot(to.xz, to.xz), 0.01), 0.0, 1.0);
  let off: f32 = length(far - to.xz * k);
  let soft: f32 = 0.05 + length(to.xz) * k * 2.6 / max(length(fr.u_stands.xz), 2.0);
  let high: f32 = at.y + to.y * k - fr.u_stands.y;
  return min(0.85, 0.3 / (0.2 + soft)) * (1.0 - smoothstep(0.24 - soft, 0.24 + soft, off)) * (1.0 - smoothstep(1.75 - soft, 1.75 + soft, high)) * step(-0.5, high);
}

// The event horizon's waves, thrown from it, out of focus, broader the farther (`draw/src/gate_waves.rs`: two sizes of them, each at a moment and a quarter of its swing
// later): soft patches that run and flicker, about 1 as a mean; as much of them as its water is calm (`gateOn_.y`), at its own clock's moment, s (`gatePlume_.w`, round in 600).
fn shimmer(p: vec3f) -> f32 {
  let wide: f32 = 1.0 + abs(p.z) / 3.0;
  var q: vec2f = vec2f(p.x, p.y - gate_.gateOn_.w) / (2.600 * wide);
  // (The land before it is told a little dimmer than all the disc's light would have it.)
  let less: f32 = 0.72 * min(1.0, abs(p.z) / 1.6) / (1.0 + abs(p.z) / 22.0) * (1.0 - smoothstep(0.7, 2.1, length(q)));
  if (gate_.gateOn_.y <= 0.0) {
    return 1.0 - less;
  }
  q.y += 0.721 * log(wide);
  let turns: f32 = 6.2831853 * gate_.gatePlume_.w;
  let now: vec4f = 2.0 * look_u_gateWaves(q / 4.0 + gate_.gatePlume_.w * vec2f(0.005, -0.01), 0.0) - 1.0;
  let broad: vec2f = vec2f(cos(turns * 0.45), sin(turns * 0.45));
  let fine: vec2f = vec2f(cos(turns * 1.15), sin(turns * 1.15));
  let h: f32 = dot(now.xy, broad) + 0.6 * dot(now.zw, fine);
  // (A crest gathers the light, a trough spreads it: brighter flecks, broader and fainter shade between.)
  return (1.0 - less) * (1.0 + gate_.gateOn_.y / (1.0 + abs(p.z) / 22.0) * (h + 0.7 * (h * h - 0.2176)));
}

// The small lamps' there, as many as there are: those of the box of the ground it is in, each as far as it shows (sim/src/lamps.rs, whose `light_at` is this).
fn lampsNear_(at: vec3f, n: vec3f) -> vec3f {
  var lit: vec3f = vec3f(0.0);
  let q: vec2f = (at.xz - gate_.lampsBy_.xy) * gate_.lampsBy_.z;
  if (gate_.lampsBy_.w < 0.5 || min(q.x, q.y) < 0.0 || max(q.x, q.y) >= 24.0) {
    return lit;
  }
  let mine: vec4u = gate_.lampsIn_[24 * i32(q.y) + i32(q.x)];
  for (var w: i32 = 0; w < 4; w++) {
    var left: u32 = mine[w];
    while (left != 0u) {
      let k: i32 = 32 * w + i32(firstTrailingBit(left));
      left &= left - 1u;
      let lamp: vec4f = gate_.lampsAre_[2 * k];
      let v: vec3f = lamp.xyz - at;
      let d2: f32 = dot(v, v);
      let far: f32 = min(1.0, d2 / (lamp.w * lamp.w));
      let ends: f32 = (1.0 - far * far) * (1.0 - far * far);
      let its: vec4f = gate_.lampsAre_[2 * k + 1];
      lit += its.xyz * (max(0.0, dot(n, v) / sqrt(d2 + 0.01)) * ends / (d2 + 0.05 + its.w));
    }
  }
  return lit;
}
// How far the gate's own light shows, m (1.5 at the least).
fn gateReach_() -> f32 { return gate_.gateOn_.x; }

// The event horizon's light on what lies at its foot, as a wall of light standing on the ground gives it: summed from its twelve points below, next to none of
// it fell right by the water, where most does, and by night a dark line lay there (the owner, 2026-12-25: "that dark 'shadow' shouldn't happen as the EH still
// emits light"). From the form factor of a square standing on what it lights, as wide as the water at the ground; the same as the sum's from some 2 m on.
fn gateFoot_(at: vec3f, n: vec3f) -> f32 {
  let low: f32 = gate_.gateOn_.w - gate_.gateOn_.z;
  let there: f32 = (1.0 - smoothstep(0.4, 1.2, at.y - gate_.gateOn_.z)) * (1.0 - smoothstep(2.0, 4.0, abs(at.z)));
  if (there <= 0.0 || abs(low) >= gate_.gateDisc_.w) {
    return 0.0;
  }
  let half_: f32 = sqrt(gate_.gateDisc_.w * gate_.gateDisc_.w - low * low);
  let z: f32 = max(abs(at.z), 0.01);
  let up: f32 = length(vec2f(z, low + gate_.gateDisc_.w));
  let wide: vec2f = vec2f(half_ - at.x, half_ + at.x);
  let e: vec2f = atan(wide / z) - z / up * atan(wide / up);
  return there * 0.5 * max(0.0, e.x + e.y) * min(1.0, max(0.0, n.y) + max(0.0, -n.z * sign(at.z)));
}

// The gate's light there: the event horizon's (its waves not yet: `gateWaved_`), and the small lamps', its chevrons'. At a corner, for what is drawn by the thousand.
fn gateOn(at: vec3f, n: vec3f, blue: ptr<function, vec3f>, orange: ptr<function, vec3f>) {
  *blue = vec3f(0.0);
  *orange = lampsNear_(at, n);
  let off: f32 = length(at);
  let shows_: f32 = gateReach_();
  if (gate_.gateOn_.x < 0.5 || off > shows_) {
    return;
  }
  // (The disc: what of it is over what it stands on, each point of it as bright, both its faces; on a face as square as it is to it, as square as the disc
  // is to the way between them, over the square of their distance. At most as much as a sky of it would give.)
  var e: f32 = 0.0;
  for (var i: i32 = 0; i < 12; i++) {
    let r: f32 = sqrt((f32(i) + 0.5) / 12.0) * gate_.gateDisc_.w;
    let a: f32 = f32(i) * 2.39996;
    var v: vec3f = vec3f(cos(a) * r, gate_.gateOn_.w + sin(a) * r, 0.0);
    let shows: f32 = step(gate_.gateOn_.z, v.y);
    v -= at;
    let d2: f32 = dot(v, v) + 0.5;
    e += shows * max(0.0, dot(n, v)) * abs(v.z) / (d2 * d2);
  }
  *blue = gate_.gateDisc_.xyz * min(3.1415927, max(gateFoot_(at, n), e * 3.1415927 * gate_.gateDisc_.w * gate_.gateDisc_.w / 12.0));
  // (The kawoosh: a big soft ball of the same light, a little round what faces away; the ring and its disc hide half of it from behind them.)
  if (gate_.gatePlume_.y > 0.0) {
    var v: vec3f = vec3f(0.0, gate_.gateOn_.w, gate_.gatePlume_.x) - at;
    let d2: f32 = dot(v, v);
    let faces: f32 = max(0.0, (dot(n, v) / sqrt(d2 + 0.01) + 0.25) / 1.25);
    *blue += gate_.gatePlumeLight_.xyz * faces * 3.1415927 * gate_.gatePlume_.y * gate_.gatePlume_.y / (gate_.gatePlume_.y * gate_.gatePlume_.y + d2) * select(1.0, 0.5, at.z < 0.0);
  }
  *blue *= (1.0 - gateHides_(at)) * (1.0 - smoothstep(0.6 * shows_, shows_, off));
}

// The same with its waves thrown over it: at a pixel, of what its corners were told.
fn gateWaved_(at: vec3f, blue: vec3f, orange: vec3f) -> vec3f {
  if (gate_.gateOn_.x > 0.5 && length(at) < gateReach_()) {
    return blue * shimmer(at) + orange;
  }
  return orange;
}

// All of it at once.
fn gateFalls_(at: vec3f, n: vec3f) -> vec3f {
  if (gate_.gateOn_.x < 0.5 || length(at) > gateReach_()) {
    return lampsNear_(at, n);
  }
  var blue: vec3f;
  var orange: vec3f;
  gateOn(at, n, &blue, &orange);
  return blue * shimmer(at) + orange;
}

fn torchOn(rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  if (torch_.torchAt_.w <= 0.0) {
    return vec3f(0.0);
  }
  let v: vec3f = rel - torch_.torchAt_.xyz;
  let d2: f32 = dot(v, v);
  if (d2 >= torch_.torchTo_.w * torch_.torchTo_.w) {
    return vec3f(0.0);
  }
  let d: f32 = sqrt(d2);
  let l: vec3f = v / max(d, 1e-4);
  let a: f32 = dot(l, torch_.torchTo_.xyz);
  let cone: f32 = torch_.torchMore_.x * smoothstep(torch_.torchCone_.x, torch_.torchCone_.y, a) + (1.0 - torch_.torchMore_.x) * smoothstep(torch_.torchCone_.z, torch_.torchCone_.w, a);
  let faces: f32 = clamp((wrap - dot(n, l)) / (1.0 + wrap), 0.0, 1.0);
  var lit: vec3f = torch_.torchLight_.xyz * (cone * faces * (1.0 - smoothstep(0.5 * torch_.torchTo_.w, torch_.torchTo_.w, d)) * smoothstep(0.15, 0.4, d) / (d2 + torch_.torchAt_.w));
  // (By night, what stands nearer than where its beam lands, told dimmer, or a trunk before him is white: `sim::torch::nearer`.)
  if (torch_.torchMore_.w > 0.0) {
    lit *= pow(clamp((d2 + torch_.torchAt_.w) * torch_.torchMore_.z / max(cone, 1e-3), 1e-6, 1.0), torch_.torchMore_.w);
  }
  return lit;
}

// The lamps' light here, the torch's and the gate's, and how much brighter it truly is than it is told (`lampSeen_`).
fn lampsSeen(torch: vec3f, gate: vec3f) -> vec3f {
  let grey: vec3f = vec3f(0.2126, 0.7152, 0.0722);
  lampSeen_ = dot(torch, grey) * torch_.torchMore_.y + dot(gate, grey) * gate_.gatePlume_.z;
  return torch + gate;
}

// Molten rock's light at rel from the eye on what faces n (desk/src/lava_light.rs), told for an eye used to it, as the rock itself is (`lavaOn_.y`): each a patch of it, its light on what is turned to it, some round what faces away.
fn lavaLit(rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  var e: f32 = 0.0;
  for (var i: i32 = 0; i < 8; i++) {
    if (f32(i) >= gate_.lavaOn_.x) {
      break;
    }
    let v: vec3f = gate_.lavaAt_[i].xyz - rel;
    let d2: f32 = dot(v, v);
    e += gate_.lavaAt_[i].w * clamp((dot(n, v) / sqrt(d2 + 0.01) + 0.35 + wrap) / (1.35 + wrap), 0.0, 1.0) / (d2 + 0.3183 * gate_.lavaAt_[i].w + 1.0) * (1.0 - smoothstep(70.0, 140.0, sqrt(d2)));
  }
  return vec3f(1.0, 0.36, 0.08) * (0.00751913 * gate_.lavaOn_.y * e);
}

// All the lamps there (`gate`: `gateWaved_` or `gateFalls_`). Asked once a pixel, before its light is given (`asSeen` reads `lampSeen_`).
fn lampsFall_(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  let lit: vec3f = lampsSeen(torchOn(rel, n, wrap), gate);
  if (gate_.lavaOn_.x > 0.0) {
    let molten: vec3f = lavaLit(rel, n, wrap);
    lampSeen_ += dot(molten, vec3f(0.2126, 0.7152, 0.0722)) * gate_.lavaOn_.z;
    return lit + molten;
  }
  return lit;
}
// The land's: its molten rock lights it by itself where it is (made/firePaint `fireOver`), and `lavaMore_` is told apart.
fn lampsBare_(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  return lampsSeen(torchOn(rel, n, wrap), gate);
}

// What molten rock throws on the land over what it has from it by itself (`has`), so that the ground is lit as what lies and stands on it: asked after its lamps.
fn lavaMore_(rel: vec3f, n: vec3f, has: vec3f) -> vec3f {
  if (gate_.lavaOn_.x <= 0.0) {
    return vec3f(0.0);
  }
  let more: vec3f = max(vec3f(0.0), lavaLit(rel, n, 0.0) - has);
  lampSeen_ += dot(more, vec3f(0.2126, 0.7152, 0.0722)) * gate_.lavaOn_.z;
  return more;
}
