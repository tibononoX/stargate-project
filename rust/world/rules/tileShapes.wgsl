//! uses: cube, noise, sums, tileNumbers, tilePlates

// Mouths, fans, lake districts, inselbergs.

fn hashed(c: i32, n: i32) -> f32 {
  let h: u32 = ((u32(c + 1) * 0x9e3779b1u) ^ (u32(n) * 0x632be5abu)) * 0x85ebca6bu;
  return f32(h) / 4294967296.0;
}

fn soft(own: f32, box: f32) -> f32 {
  return max(own, 1.5 * box);
}

fn built(h: f32) -> f32 {
  return 1.0 - smooth_(100.0, 200.0, -h);
}

fn plain_(h: f32) -> f32 {
  return 1.0 - smooth_(75.0, 300.0, h);
}

fn channel(off: f32, wide: f32, box: f32) -> f32 {
  return clamp((min(off + box / 2.0, wide) - max(off - box / 2.0, -wide)) / box, 0.0, 1.0);
}

// A river's mouth: its fingers out to sea, the land built up round each.
fn fingered(at: i32, uv: vec2f, box: f32, R: f32, wide: f32, rag: f32, H: ptr<function, f32>, river: ptr<function, f32>) {
  let u: f32 = uv.x;
  let v: f32 = uv.y;
  let dist: f32 = length(uv);
  let cell: i32 = i32(listed(at + 3).w + 0.5);
  let t4: vec4f = listed(at + 4);
  let t5: vec4f = listed(at + 5);
  let k: i32 = i32(t4.x + 0.5);
  var land: f32 = -BIG;
  var weight: f32 = 0.0;
  for (var i: i32 = 0; i < k; i++) {
    let t: f32 = select(select(select(select(t5.y, t5.x, i == 3), t4.w, i == 2), t4.z, i == 1), t4.y, i == 0);
    let s: f32 = sin_(t);
    let c: f32 = cos_(t);
    let a: f32 = u * s + v * c;
    let perp: f32 = abs(u * c - v * s);
    let L: f32 = R * (0.7 + 0.3 * hashed(cell, 2052 + 20 + i));
    if (a < -0.05 * R || a > L) {
      continue;
    }
    let half_: f32 = (R / 14.0) * (1.0 - 0.6 * (a / L)) * (1.0 + 0.4 * rag) + 2.0 * wide;
    let b: f32 = soft(0.15 * half_, box);
    let w: f32 = (1.0 - smooth_(half_ - b, half_ + b, perp)) * (1.0 - smooth_(L - b, L + b, a));
    if (w > 0.0) {
      land = max(land, 0.5 + 1.5 * (1.0 - a / L));
      weight = max(weight, w);
    }
    *river = max((*river), channel(perp, wide / sqrt(f32(k)), box) * select(0.0, 1.0, a > 0.0));
  }
  if (dist < 0.25 * R) {
    land = max(land, 2.0);
    weight = max(weight, 1.0 - smooth_(0.25 * R - soft(0.02 * R, box), 0.25 * R, dist));
  }
  if (land > (*H)) {
    *H += (land - (*H)) * built((*H)) * weight;
  }
}

fn shaped(at: i32, d: vec3f, radiusM: f32, box: f32, H: ptr<function, f32>, river: ptr<function, f32>, gravel: ptr<function, f32>, sea: ptr<function, bool>) {
  let t0: vec4f = listed(at);
  let t1: vec4f = listed(at + 1);
  let t2: vec4f = listed(at + 2);
  let t3: vec4f = listed(at + 3);
  let rel: vec3f = d - t0.xyz;
  let v: f32 = dot(rel, t1.xyz) * radiusM;
  let u: f32 = dot(rel, t2.xyz) * radiusM;
  let R: f32 = t1.w;
  let dist: f32 = length(vec2f(u, v));
  if (dist > 1.2 * R) {
    return;
  }
  let kind: i32 = i32(t0.w + 0.5);
  let cell: i32 = i32(t3.w + 0.5);
  let wide: f32 = t3.z;
  // (Its ragged edge: one noise, its size and its salt its kind's; a tide's islands a second.)
  let size: f32 = select(select(select(R / 5.0, R / 10.0, kind == 2), R / 4.0, kind == 1), R / 3.0, kind == 0);
  let rag: f32 = noise3(d * (radiusM / size), 2052 + select(select(select(4, 3, kind == 2), 2, kind == 1), 1, kind == 0)) - 0.5;
  if (kind == 0) {
    if (v <= 0.0) {
      return;
    }
    let ang: f32 = atan2_(abs(u), v);
    let blend: f32 = (1.0 - smooth_(0.75 * R, R, dist * (1.0 + 0.3 * rag))) * (1.0 - smooth_(1.05, 1.45, ang));
    if (blend <= 0.0) {
      return;
    }
    *H += blend * min(150.0, t3.x * R * 0.25) * pow_(max(0.0, 1.0 - dist / R), 1.5);
    *gravel = max((*gravel), blend * select(0.15, 0.6, t3.y > 0.5));
    return;
  }
  if (kind == 1) {
    if (v < -0.1 * R) {
      return;
    }
    let rho: f32 = length(vec2f(u / R, max(0.0, v) / (0.55 * R))) * (1.0 + 0.12 * rag);
    var land: f32 = 0.6 + 2.4 * (1.0 - min(1.0, rho));
    let blend: f32 = (1.0 - smooth_(1.02 - soft(0.1 * R, box) / R, 1.02, rho)) * built((*H));
    if (blend > 0.0 && (*H) < land) {
      *H += (land - (*H)) * blend;
    }
    return;
  }
  if (kind == 2) {
    fingered(at, vec2f(u, v), box, R, wide, rag, H, river);
    return;
  }
  let tide: bool = kind == 3;
  let from_: f32 = select(-R, -0.6 * R, tide);
  let to: f32 = select(0.1 * R, 0.35 * R, tide);
  if (v < from_ || v > to) {
    return;
  }
  var t1_: f32;
  if (tide) {
    t1_ = 0.06 + 0.34 * smooth_(from_, to, v);
  } else {
    t1_ = 0.03 + 0.2 * smooth_(from_, to, v);
  }
  let half_: f32 = R * t1_ * (1.0 + 0.2 * rag);
  if (abs(u) > half_) {
    return;
  }
  let edge: f32 = 1.0 - smooth_(0.75, 1.0, abs(u) / half_);
  var t2_: f32;
  if (tide) {
    t2_ = min(0.25, 0.03 + (0.25 * soft(0.0, box)) / (0.1 * R));
  } else {
    t2_ = 0.0;
  }
  let e: f32 = t2_;
  var t3_: f32;
  if (tide) {
    t3_ = smooth_(0.45 - e, 0.45 + e, noise3(vec3f(u / (0.1 * R) + 0.8 * (noise3(d * (radiusM / (R / 3.0)), 2057) - 0.5), v / (0.45 * R), f32(cell) * 0.37), 2064));
  } else {
    t3_ = 0.0;
  }
  let island: f32 = t3_;
  let before: f32 = (*H);
  let k: f32 = plain_(before) * edge * (1.0 - island);
  if (k > 0.0) {
    *H -= max(0.0, (*H) - (-2.0 - 8.0 * (1.0 - abs(u) / half_) * smooth_(from_, 0.0, v))) * k;
  }
  if (island > 0.0) {
    if (before < 1.2) {
      *H += (1.2 - (*H)) * built(before) * island;
    } else if (v < 0.0) {
      *H -= max(0.0, (*H) - (1.2 + 3.0 * (1.0 - abs(u) / half_))) * plain_(before) * edge * island;
    }
  }
  *sea = (*H) < 0.0;
}

// The lake district's lake by a place: whether there is one, its middle, how far off its shore, how deep, its islands' knobs, how far it holds its land.
var<private> p_here: bool;
var<private> p_at: vec3f;
var<private> p_off: f32;
var<private> p_deep: f32;
var<private> p_knob: f32;
var<private> p_holds: f32;

fn districtLake(d: vec3f, share: f32, kind: i32, box: f32, radiusM: f32) {
  p_here = false;
  p_at = vec3f(0.0);
  p_off = 0.0;
  p_deep = 0.0;
  p_knob = 0.0;
  p_holds = 0.0;
  if (share <= 0.0 || kind == 0) {
    return;
  }
  var nearest: f32 = BIG;
  var face: i32;
  var st: vec2f;
  wayFace(d, &face, &st);
  // (Metres a step of the face's ways is, here, each way: worked out, where the processor measures it.)
  let ab: vec2f = 2.0 * st - 1.0;
  let q: f32 = 1.0 + dot(ab, ab);
  let js: f32 = radiusM * 2.0 * sqrt(1.0 + ab.y * ab.y) / q;
  let jt: f32 = radiusM * 2.0 * sqrt(1.0 + ab.x * ab.x) / q;
  for (var k: i32 = 0; k < 3; k++) {
    let g: f32 = select(select(1000.0, 4000.0, k == 1), 16000.0, k == 0);
    if (g < 2.0 * box) {
      break;
    }
    let G: i32 = tile_.districtG[k];
    let c: vec2i = vec2i(floor(st * f32(G)));
    for (var dj: i32 = -1; dj <= 1; dj++) {
      for (var di: i32 = -1; di <= 1; di++) {
        let i: i32 = c.x + di;
        let j: i32 = c.y + dj;
        if (i < 0 || j < 0 || i >= G || j >= G) {
          continue;
        }
        let id: i32 = (face * G + j) * G + i;
        if (hashed(id, 2053 + 31 * k + 0) > 2.0 * share) {
          continue;
        }
        let r: f32 = g * (0.15 + 0.15 * hashed(id, 2053 + 31 * k + 3));
        if (r < 0.8 * box) {
          continue;
        }
        let at: vec2f = vec2f(f32(i) + hashed(id, 2053 + 31 * k + 1), f32(j) + hashed(id, 2053 + 31 * k + 2)) / f32(G);
        let off: f32 = length(vec2f((at.x - st.x) * js, (at.y - st.y) * jt));
        let holds: f32 = 0.8 * r + 1.5 * box;
        if (off > 1.3 * r + holds) {
          continue;
        }
        let edge: f32 = off / r + select(0.15, 0.55, kind == 1) * (noise3(d * (radiusM / (0.6 * r)), 2055 + k) - 0.5);
        if (edge >= nearest || (edge - 1.0) * r >= holds) {
          continue;
        }
        nearest = edge;
        let deep: f32 = select(0.0, select(1.0 + 2.0 * hashed(id, 2053 + 31 * k + 4), 4.0 + 16.0 * hashed(id, 2053 + 31 * k + 4), kind == 1) * (1.0 - edge * edge), edge < 1.0);
        var t1_: f32;
        if (kind == 1 && edge < 1.0) {
          t1_ = noise3(d * (radiusM / (0.25 * r)), 2063 + k);
        } else {
          t1_ = 0.0;
        }
        let n: f32 = t1_;
        p_at = unit(faceVec(face, 2.0 * at.x - 1.0, 2.0 * at.y - 1.0));
        p_off = (edge - 1.0) * r;
        p_deep = deep * (1.0 - smooth_(0.7, 0.8, n));
        p_knob = 20.0 * max(0.0, n - 0.8);
        p_holds = holds;
        p_here = true;
      }
    }
  }
}

// The ground by it at so high a level (shapes.ts lakeGround).
fn lakeGround(level: f32, h: f32) -> f32 {
  if (p_off < 0.0) {
    return select(level - max(0.2, p_deep), level + p_knob, p_knob > 0.0);
  }
  let low: f32 = level + min(0.6, 0.03 * p_off) - 0.12 * max(0.0, p_off - 0.5 * p_holds);
  return min(level + 0.6 + 0.12 * p_off, max(low, h));
}

// Its inselbergs (marks.ts domesAt): how high they stand there.
fn domesAt(d: vec3f, box: f32, radiusM: f32) -> f32 {
  if (box >= 1500.0) {
    return 0.0;
  }
  var face: i32;
  var st: vec2f;
  wayFace(d, &face, &st);
  let ab: vec2f = 2.0 * st - 1.0;
  let q: f32 = 1.0 + dot(ab, ab);
  let js: f32 = radiusM * 2.0 * sqrt(1.0 + ab.y * ab.y) / q;
  let jt: f32 = radiusM * 2.0 * sqrt(1.0 + ab.x * ab.x) / q;
  let G: i32 = tile_.domesG;
  let c: vec2i = vec2i(floor(st * f32(G)));
  var up: f32 = 0.0;
  for (var dj: i32 = -1; dj <= 1; dj++) {
    for (var di: i32 = -1; di <= 1; di++) {
      let i: i32 = c.x + di;
      let j: i32 = c.y + dj;
      if (i < 0 || j < 0 || i >= G || j >= G) {
        continue;
      }
      let id: i32 = (face * G + j) * G + i;
      if (hashed(id, 2071) > 0.35) {
        continue;
      }
      let r: f32 = 600.0 + 1400.0 * hashed(id, 2074);
      let wide: f32 = max(r, 1.2 * box);
      let off: f32 = length(vec2f(((f32(i) + hashed(id, 2072)) / f32(G) - st.x) * js, ((f32(j) + hashed(id, 2073)) / f32(G) - st.y) * jt));
      if (off >= wide) {
        continue;
      }
      let s: f32 = off / wide;
      up += (50.0 + 350.0 * hashed(id, 2075)) * sqrt(1.0 - s * s) * (r / wide) * (r / wide);
    }
  }
  return up;
}
