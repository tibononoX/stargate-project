// Made from the game's shaders by tools/today/modules.mjs.
//! uses: glade, made/blocks, made/inputs, made/look

// The woods, one pattern from space to the gate (the owner, 2026-12-10: the levels' seams; before, the near land's groves, the far land's broad woods
// and the planet's were three patterns, swapped one for the next as one came down): wooded country over some hundreds of metres (broadAt: woods
// where it is over 0.4, as the far land had them), groves and glades in it (38 and 15 m, as the near land had them), each lost, as it grows too small
// to see, into how much of the land it covers (WOODS_COVER, measured). px: a pixel's width there, m; soft: how gradual a wood's edge is. land.ts
// wood: the same, nothing lost. Where a cover's trees stand under one roof (biomeKit.ts stand, docs/biomes-plan/10), its gaps in place of all that:
// where their noise is over m.z (cover.ts standHere), of the groves' two noises or, m.y, the finer jungle's, lost into how much of the land they leave
// (GAPS, measured) as they grow too small to see. land.ts woodBy: the same.
fn fades(px: f32, size: f32) -> f32 {
  return smoothstep(0.22, 0.8, px / size);
}

// (Of q, the planet's point there as a step from the eye's: look.ts, the same wherever the chart is centred.)
fn broadAt(q: vec3f, px: f32) -> f32 {
  let ka: f32 = fades(px, 420.0);
  let kb: f32 = fades(px, 150.0);
  var a: f32 = 0.5;
  var b: f32 = 0.5;
  if (ka < 1.0) {
    a = mix(lookAt_(0, LOOK0_, q, 90), 0.5, ka);
  }
  if (kb < 1.0) {
    b = mix(lookAt_(1, LOOK1_, q, 91), 0.5, kb);
  }
  return a * 0.6 + b * 0.4;
}

fn woodsBy(q: vec3f, px: f32, soft: f32, m: vec3f) -> f32 {
  var groves: f32 = 0.0;
  if (m.x < 1.0) {
    let t: f32 = 0.50 - 3.0 * (broadAt(q, px) - 0.40);
    let k38: f32 = fades(px, 38.0);
    var share: f32 = 1.0 - smoothstep(0.14, 0.86, t);
    if (k38 < 1.0) {
      let k15: f32 = fades(px, 15.0);
      var low: f32 = 0.5;
      if (k15 < 1.0) {
        low = mix(lookAt_(3, LOOK3_, q, 6), 0.5, k15);
      }
      share = mix(smoothstep(t - soft, t + soft, lookAt_(2, LOOK2_, q, 5) * 0.75 + low * 0.25), share, k38);
    }
    // (Its country lost too, from very high: the share of all of it.)
    groves = mix(share, 0.72, fades(px, 420.0));
  }
  var closed: f32 = 0.0;
  if (m.x > 0.0) {
    let k20: f32 = fades(px, 20.0);
    closed = smoothstep(0.17, 0.83, m.z);
    if (k20 < 1.0) {
      let low: f32 = lookAt_(3, LOOK3_, q, 6);
      var g: f32 = 0.0;
      if (m.y < 1.0) {
        g = 0.5 * lookAt_(2, LOOK2_, q, 5) + 0.5 * low;
      }
      if (m.y > 0.0) {
        g = mix(g, 0.6 * low + 0.4 * lookAt_(11, LOOK11_, q, 41), m.y);
      }
      closed = mix(1.0 - smoothstep(m.z - 0.02, m.z + 0.02, g), closed, k20);
    }
  }
  return mix(groves, closed, m.x);
}

fn grassAt(grass: vec3f, dry: f32) -> vec3f {
  return grass * mix(vec3f(0.78, 0.93, 0.8), vec3f(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, dry));
}

fn mix_(x: i32, y: i32, n: i32) -> u32 {
  var h: u32 = ((u32(x) * 374761393u) ^ (u32(y) * 668265263u)) ^ (u32(n) * 1274126177u);
  h = (h ^ (h >> 13u)) * 1103515245u;
  return h ^ (h >> 16u);
}

// `same`, and how it rises along each of its ways (yz).
fn sameD_(p: vec2f, n: i32) -> vec3f {
  let cell: vec2f = floor(p);
  let i: vec2i = vec2i(cell);
  let t: vec2f = p - cell;
  let f: vec2f = t * t * (3.0 - 2.0 * t);
  let d: vec2f = 6.0 * t * (1.0 - t);
  let x: u32 = u32(i.x) * 374761393u;
  let y: u32 = u32(i.y) * 668265263u;
  let k: u32 = u32(n) * 1274126177u;
  var h: vec4u = vec4u(x, x + 374761393u, x, x + 374761393u) ^ (vec4u(y, y, y + 668265263u, y + 668265263u) ^ vec4u(k));
  h = (h ^ (h >> vec4u(13u))) * 1103515245u;
  let c: vec4f = vec4f(h ^ (h >> vec4u(16u))) / 4294967296.0;
  let side: vec2f = vec2f(c.y - c.x, c.w - c.z);
  let up: f32 = mix(c.x, c.y, f.x);
  let down: f32 = mix(c.z, c.w, f.x);
  return vec3f(mix(up, down, f.y), d.x * mix(side.x, side.y, f.y), d.y * (down - up));
}

fn same(p: vec2f, n: i32) -> f32 {
  // (One floor for the cell and the place in it: globeGlsl.ts same3.)
  let cell: vec2f = floor(p);
  let i: vec2i = vec2i(cell);
  var f: vec2f = p - cell;
  f = f * f * (3.0 - 2.0 * f);
  // (Its four corners' numbers, `one`'s to a bit, their products made once: the ground asks this some hundred times a pixel.)
  let x: u32 = u32(i.x) * 374761393u;
  let y: u32 = u32(i.y) * 668265263u;
  let k: u32 = u32(n) * 1274126177u;
  var h: vec4u = vec4u(x, x + 374761393u, x, x + 374761393u) ^ (vec4u(y, y, y + 668265263u, y + 668265263u) ^ vec4u(k));
  h = (h ^ (h >> vec4u(13u))) * 1103515245u;
  let c: vec4f = vec4f(h ^ (h >> vec4u(16u))) / 4294967296.0;
  return mix(mix(c.x, c.y, f.x), mix(c.z, c.w, f.x), f.y);
}

fn woodAt_1(q: vec3f, p: vec2f, m: vec3f) -> f32 {
  return smoothstep(24.0, 62.0, length(p - fr.u_gateAt - vec2f(0.0, 4.0))) * outOfGlade_(p - fr.u_gateAt) * woodsBy(q, 0.0, 0.11, m);
}

fn woodAt_2(q: vec3f, p: vec2f) -> f32 {
  return woodAt_1(q, p, vec3f(0.0, 0.0, 1.0));
}

// How much grass grows there, how much of it is a wood's floor, how tall the grass is, how dry (q the planet's point, p the chart's).
fn turfAt(q: vec3f, p: vec2f) -> vec4f {
  let g: vec2f = p - fr.u_gateAt;
  let off: f32 = length(g - vec2f(0.0, 4.0));
  let wood: f32 = woodAt_2(q, p);
  let ragged: f32 = lookAt_(4, LOOK4_, q, 33);
  // (Worn by those who came through, out of the gate and to the DHD.)
  var way: f32 = length(vec2f(g.x + 0.6 * sin(g.y * 0.35), g.y - clamp(g.y, 0.5, 15.0)));
  way = min(way, 0.6 + length(g - vec2f(-3.6, 5.9)));
  let worn: f32 = 1.0 - smoothstep(0.5, 2.3, way + 1.5 * (ragged - 0.5));
  let bare: f32 = smoothstep(0.66, 0.84, lookAt_(5, LOOK5_, q, 32) * 0.62 + ragged * 0.38);
  let grass: f32 = (1.0 - max(worn * 0.85, bare * 0.8)) * (1.0 - 0.8 * wood);
  let tall: f32 = (0.45 + 0.55 * smoothstep(0.35, 0.7, lookAt_(6, LOOK6_, q, 34))) * mix(0.62, 1.0, smoothstep(6.0, 20.0, off)) * (0.55 + 0.45 * grass);
  return vec4f(grass, wood, tall, lookAt_(7, LOOK7_, q, 31) * 0.7 + lookAt_(8, LOOK8_, q, 35) * 0.3);
}

// How near a gap's or a wood's edge a place is where its trees stand so (land.ts edgeBy: the same): where its young grow.
fn edgesBy(q: vec3f, m: vec3f) -> f32 {
  var groves: f32 = 0.0;
  if (m.x < 1.0) {
    let t: f32 = 0.50 - 3.0 * (broadAt(q, 0.0) - 0.40);
    groves = 1.0 - smoothstep(t, t + 0.19, lookAt_(2, LOOK2_, q, 5) * 0.75 + lookAt_(3, LOOK3_, q, 6) * 0.25);
  }
  var closed: f32 = 0.0;
  if (m.x > 0.0) {
    closed = smoothstep(m.z - 0.08, m.z, mix(0.5 * lookAt_(2, LOOK2_, q, 5) + 0.5 * lookAt_(3, LOOK3_, q, 6), 0.6 * lookAt_(3, LOOK3_, q, 6) + 0.4 * lookAt_(11, LOOK11_, q, 41), m.y));
  }
  return mix(groves, closed, m.x);
}

fn grassOf_(i: i32) -> f32 {
  return select(select(select(select(select(select(select(select(select(select(select(select(select(select(select(0.0, 0.35, i == 31), 1.0, i == 29), 1.0, i == 28), 0.5, i == 26), 1.0, i == 24), 0.3, i == 23), 0.5, i == 22), 1.0, i == 21), 0.5, i == 20), 0.6, i == 19), 1.0, i == 7), 1.0, i == 6), 1.0, i == 5), 1.0, i == 4), 1.0, i == 2);
}
