// A world's own small plants (the plant maker's slice 7, docs/plant-maker-plan/10-small-plants.md) in the plants' pixels, near, in their pictures and in the
// sun's maps: a frond or a leaf (material 60), a flower's head (61), a horsetail's whorl (62), each cut and shaded by its kind's own numbers
// (forms/src/flora/herbs `painted`); a stem (63), in its year's colour. The numbers: u_leafA its pairs of pinnae or lobes (0: uncut), where its blade is
// widest, its foot's width, how deep it is cut (1: to its rib); u_leafB its bare stalk's share, how much its pinnae are cut again, a whorl's rays;
// u_leafC its head's form, its rays or petals, its heart's share; u_barkA its heart's colour. Its flowers' sorts, their petals: blooms.
//! uses: blooms, made/blocks, made/flora

// A frond: along its blade x, across it t, 1 at its outline.
fn frondAt_(uv: vec2f) -> vec2f {
  let x: f32 = (uv.x - tr.u_leafB.x) / max(1.0 - tr.u_leafB.x, 0.01);
  if (x < 0.0) {
    return vec2f(x, abs(uv.y));
  }
  let top: f32 = clamp(tr.u_leafA.y, 0.01, 0.95);
  let up: f32 = mix(tr.u_leafA.z, 1.0, sin(1.5708 * clamp(x / top, 0.0, 1.0)));
  let y: f32 = clamp((x - top) / (1.0 - top), 0.0, 1.0);
  return vec2f(x, abs(uv.y) / max(select(1.0 - pow(y, 1.6), up, x < top), 0.001));
}
fn offFrond_(uv: vec2f) -> bool {
  let at: vec2f = frondAt_(uv);
  if (at.x < 0.0) {
    return at.y > 0.09;
  }
  if (at.y > 1.0) {
    return true;
  }
  let deep: f32 = tr.u_leafA.w;
  let in_: f32 = (at.y - 1.0 + deep) / max(deep, 0.01);
  if (tr.u_leafA.x < 0.5 || in_ <= 0.0 || abs(uv.y) < 0.045) {
    return false;
  }
  // (Its pinnae, leaning towards its tip, each narrower to its own; cut again, its edge toothed into leaflets.)
  let off: f32 = abs(fract(at.x * tr.u_leafA.x - 0.9 * at.y) - 0.5);
  let tooth: f32 = abs(fract(at.y * 7.0) - 0.5) * 2.0;
  return off > mix(0.5, 0.46, deep) * sqrt(max(1.0 - in_ * in_, 0.0)) * (1.0 - 0.55 * tr.u_leafB.y * tooth);
}
// A whorl from over it: so many thin branches round its joint, each its own length.
fn offWhorl_(uv: vec2f) -> bool {
  let p: vec2f = vec2f((uv.x - 0.5) * 2.0, uv.y);
  let r: f32 = length(p);
  let a: f32 = atan2(p.y, p.x) / 6.2831853 * tr.u_leafB.z;
  let gap: f32 = abs(fract(a) - 0.5) * 6.2831853 / max(tr.u_leafB.z, 1.0) * r;
  return r > 1.0 - 0.3 * h_trees(vec2f(floor(a), 3.0)) || gap > 0.034 * (1.3 - r);
}
// A head seen flat: from its middle.
fn headFlat_(uv: vec2f) -> vec2f {
  return vec2f((uv.x - 0.5) * 2.0, uv.y);
}
// Whether a point is off an umbel's plate: small round heads, one in its middle, half of them on a ring, the rest on its rim.
fn offUmbel_(p: vec2f) -> bool {
  let rays: f32 = max(tr.u_leafC.y, 5.0);
  if (length(p) < 0.17) {
    return false;
  }
  for (var k: i32 = 0; k < 2; k++) {
    let n: f32 = select(floor(0.62 * rays), ceil(0.4 * rays), k == 1);
    let ring: f32 = select(0.76, 0.41, k == 1);
    let a: f32 = floor(atan2(p.y, p.x) / 6.2831853 * n + 0.5) * 6.2831853 / n;
    if (length(p - ring * vec2f(cos(a), sin(a))) < min(2.75 * ring / n, 0.24)) {
      return h_trees(floor(p * 14.0) + 2.0) > 0.86;
    }
  }
  return true;
}
// How far a spike's point is from its nearest flower's middle, 1 at that one's edge: they stand in rows up it, each row between the last one's.
fn spireAt_(uv: vec2f) -> f32 {
  let w: f32 = max(0.95 * sqrt(max(1.0 - uv.x, 0.0)), 0.05);
  let g: vec2f = vec2f(uv.x * 13.0, uv.y / w * 1.5 + 0.5 * floor(fract(uv.x * 6.5) * 2.0));
  return 2.0 * length(fract(g) - 0.5);
}
// A spike: its rim as round as its flowers, smaller towards its tip; closed but at its foot, where the oldest stand apart.
fn offSpire_(uv: vec2f) -> bool {
  let w: f32 = 0.95 * sqrt(max(1.0 - uv.x, 0.0)) * smoothstep(-0.02, 0.1, uv.x);
  let v: f32 = abs(uv.y);
  return v > w || (v > 0.14 && spireAt_(uv) > mix(1.02, 1.5, smoothstep(0.05, 0.3, uv.x) * smoothstep(1.0, 0.7, v / max(w, 0.05))));
}
// Where a point of a head is on the whole flower, as far as that is open: a flat one's petals drawn in to its heart, a ball's all of it, a spike's or a bell's slender; petals
// that are cards of their own are folded by their corners (sown/opens).
fn drawnIn_(form: i32, uv: vec2f) -> vec2f {
  let open: f32 = herbOpen_.x;
  if (open >= 1.0 || form == 7) {
    return uv;
  }
  if (form < 3 || form == 5 || form == 10) {
    let p: vec2f = headFlat_(uv);
    let r: f32 = max(length(p), 1e-4);
    let heart: f32 = select(0.0, min(tr.u_leafC.z, 0.4), form < 2 || form == 10);
    let q: vec2f = p * (select(heart + (r - heart) / mix(0.32, 1.0, open), r, r < heart) / r);
    return vec2f(0.5 * q.x + 0.5, q.y);
  }
  return vec2f(uv.x, uv.y / mix(0.5, 1.0, open));
}
fn offOwnHead_(uv_: vec2f, is: i32) -> bool {
  let form: i32 = i32(tr.u_leafC.x + 0.5);
  let uv: vec2f = drawnIn_(form, uv_);
  let v: f32 = abs(uv.y);
  if (form > 6 && form != 10) {
    return offBloom_(form, uv, is);
  }
  if (form == 6) {
    return offSpire_(vec2f(uv.x, uv.y * select(1.0, 1.5, is == 2)));
  }
  if (form == 3) {
    // (Hung: its stalk's end first, its mouth of five points last.)
    let w: f32 = select(0.5 + 0.2 * uv.x + 0.3 * uv.x * uv.x * uv.x, 0.55 * sqrt(uv.x / 0.25), uv.x < 0.25);
    return v > w * select(1.0, 0.7, is == 2) || uv.x > 0.84 + 0.16 * abs(cos(uv.y * 5.0));
  }
  if (form == 4) {
    // (A ball of bracts, a brush out of it; in seed, its down.)
    if (uv.x < 0.42) {
      return v > 0.6 * sqrt(max(sin(3.1416 * (0.08 + uv.x * 1.6)), 0.0));
    }
    let reach: f32 = 1.0 - 0.3 * h_trees(vec2f(floor(uv.y * 9.0), 4.0));
    return v > mix(0.4, 0.95, (uv.x - 0.42) / 0.58) || uv.x > reach || (uv.x > 0.66 && fract(uv.y * 9.0) > 0.72);
  }
  let p: vec2f = headFlat_(uv) * select(1.0, 1.7, is == 2 && (form < 2 || form == 10));
  if (form == 5) {
    return offUmbel_(p);
  }
  let r: f32 = length(p);
  if (form == 2 || is == 2 || r < tr.u_leafC.z) {
    return r > 0.84 + 0.16 * h_trees(floor(p * 5.0) + 1.0);
  }
  // (Petals round its heart, its sort's.)
  return rayAt_(p).x < 0.0;
}

// A cushion's flowers, up to a centimetre across: a ball anywhere in two of three cells of 2 cm, its skin passing through some; 1 on one.
fn herbDots_(at: vec3f) -> f32 {
  let q: vec3f = at * 50.0;
  let i: vec3f = floor(q);
  let own: vec3f = vec3f(h_trees(i.xy + 7.3 * i.z), h_trees(i.yz + 11.7 * i.x), h_trees(i.zx + 13.1 * i.y));
  return smoothstep(0.27, 0.23, length(q - i - 0.27 - 0.46 * own)) * step(0.33, h_trees(own.xy * 91.0));
}

// Whether a point is off one of these.
fn offHerb_(m: i32, uv: vec2f, is: i32) -> bool {
  if (m == 61) {
    return offOwnHead_(uv, is);
  }
  if (m == 62) {
    return offWhorl_(uv);
  }
  return m == 60 && offFrond_(uv);
}
// The colour a point has before its year's: its leaf's, a little lighter towards its tip and along its rib, each pinna its own; a stem its skin's.
fn herbTone_(m: i32, uv: vec2f, colour: vec3f) -> vec3f {
  if (m == 63) {
    return tr.u_bark * (0.86 + 0.16 * uv.x);
  }
  if (m == 62) {
    return colour * (0.85 + 0.25 * length(headFlat_(uv)));
  }
  let at: vec2f = frondAt_(uv);
  let own: f32 = h_trees(vec2f(floor(at.x * max(tr.u_leafA.x, 1.0) - 0.9 * at.y), select(1.0, 2.0, uv.y > 0.0)));
  let rib: f32 = smoothstep(0.09, 0.02, abs(uv.y));
  return colour * (0.84 + 0.14 * clamp(at.x, 0.0, 1.0) + select(0.0, 0.14 * own, tr.u_leafA.x > 0.5) + 0.16 * rib);
}
// And after it: a head's heart in its own colour, its florets and petals a little apart.
fn herbHead_(m: i32, uv: vec2f, c: vec3f, is: i32) -> vec3f {
  if (m != 61 || is < 1) {
    return c;
  }
  let form: i32 = i32(tr.u_leafC.x + 0.5);
  // (A bud green yet, its colour coming through.)
  return mix(headTone_(form, drawnIn_(form, uv), c, is), vec3f(0.2, 0.32, 0.1), 0.8 * herbOpen_.y);
}
fn headTone_(form: i32, uv: vec2f, c: vec3f, is: i32) -> vec3f {
  if (form == 4) {
    return select(flowered_(c, is) * (0.8 + 0.3 * fract(uv.y * 9.0)), tr.u_barkA.xyz * (0.75 + 0.4 * h_trees(floor(uv * vec2f(14.0, 6.0)))), uv.x < 0.42);
  }
  if (form > 6 && form != 10) {
    return bloomed_(form, uv, c, is);
  }
  if (form == 6) {
    // (Each flower lighter in its middle, the spike's shade between them; marked, the lowest in its second colour.)
    return inTwo_(flowered_(c, is), uv.x, is) * mix(1.08, 0.5, smoothstep(0.55, 1.3, spireAt_(vec2f(uv.x, uv.y * select(1.0, 1.5, is == 2)))));
  }
  let p: vec2f = headFlat_(uv);
  if ((form < 2 || form == 10) && is == 1) {
    let r: f32 = length(p);
    let petal: vec3f = petalled_(flowered_(c, is), rayAt_(p));
    return mix(petal, tr.u_barkA.xyz * (0.8 + 0.3 * h_trees(floor(p * 12.0))), smoothstep(tr.u_leafC.z + 0.05, tr.u_leafC.z - 0.05, r));
  }
  return select(flowered_(c, is), inTwo_(flowered_(c, is), 1.0 - uv.x, is), form == 3) * (0.82 + 0.28 * h_trees(floor(uv * vec2f(13.0, 5.0)) + 5.0));
}
