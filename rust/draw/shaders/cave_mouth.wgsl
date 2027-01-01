//! uses: bound, cave, falls, made/strewn, stones/faced, stones/grown, stones/looked, stones/seated

// A cave's rock where it stands in the open, by its mouth and by a hole in its roof (docs/rust-plan/27-caves/15-mouths-photographs.md): greyer and darker than within,
// its world's moss on what looks up and in its hollows; and the land's own ground gone in over its floor, as far as the day comes, ragged.

// A place of it there: its colour as it is seen, its way out, how much of it is ground.
struct Out_ {
  col: vec3f,
  n: vec3f,
  ground: f32,
}
// `col`, `n`: as it is within; `n0` its worn face; `sky` how much of the sky it sees, `over` how much land lies over it, m; `on` where on the chart; `high` how high its look stands
// there; `earth`: it is the earth spilt from its floor over the land.
fn caveOut_(which: u32, col: vec3f, n: vec3f, n0: vec3f, spot: vec3f, dx: vec3f, dy: vec3f, told: vec2f, on: vec2f, high: f32, earth: bool) -> Out_ {
  let land = cavesOf[which].land;
  let broad: vec4f = rockRelief(spot + 3.0, 0.45);
  let mid: vec4f = rockRelief(spot.zyx + 9.0, 2.3);
  let fine: vec4f = rockRelief(spot, 14.0);
  let day: f32 = told.x + 0.22 * (broad.x - 0.5) + 0.12 * (mid.x - 0.5);
  let out_: f32 = smoothstep(0.22, 0.62, day);
  if (out_ <= 0.0 && !earth) {
    return Out_(col, n, 0.0);
  }
  // Its rock, weathered: a grey film on all of it, black where water runs over it, pale crusts.
  let tone: f32 = dot(col, vec3f(0.3, 0.55, 0.15));
  // (Lava's black goes to a brown grey.)
  let aged: vec3f = select((0.17 + 0.9 * tone) * vec3f(1.0, 0.94, 0.86), tone * vec3f(0.86, 0.87, 0.84), cavesOf[which].right.w > 0.5);
  var c: vec3f = mix(col, aged, 0.75 * out_);
  c *= 1.0 - 0.42 * out_ * smoothstep(0.42, 0.66, rockRelief(spot * vec3f(1.0, 0.12, 1.0) + 31.0, 1.1).x);
  c = mix(c, vec3f(0.66, 0.67, 0.6), 0.5 * out_ * smoothstep(0.66, 0.72, mid.x + 0.25 * (fine.x - 0.5)));
  var face: vec3f = n;
  // Its moss: on what looks up, lower on what is in the shade of the brow; thick by the land, none far under it.
  let px: f32 = max(length(dx), length(dy));
  let soft: f32 = clamp(8.0 * px, 0.03, 0.35);
  if (land.z >= 0.0 && !earth) {
    let by: f32 = out_ * smoothstep(2.6, 0.2, told.y);
    let share: f32 = by * (0.95 * smoothstep(-0.25, 0.75, n0.y) + 0.9 * (broad.x - 0.5) + 0.5 * (mid.x - 0.5) + 0.25 * (0.5 - high));
    if (share > 0.05) {
      var w: vec3f = pow(abs(n0), vec3f(4.0));
      w = max(w / max(w.x, max(w.y, w.z)) - 0.12, vec3f(0.0));
      let o: On_ = On_(spot, dx, dy, vec3f(0.0, 1.0, 0.0), vec2f(0.0), vec3f(0.0));
      let tufts: f32 = smoothstep(0.42, 0.58, rockRelief(spot + 17.0, 3.0).x);
      let t: Turf_ = turfOf_(o, w, vec2f(0.3, 0.7), select(2, 3, tufts > 0.5));
      let laid: f32 = smoothstep(-soft, soft, t.high - 1.0 + 1.3 * share);
      let moss: vec3f = mix(unpacked_(land.z), unpacked_(land.w), tufts);
      c = mix(c * (1.0 - 0.3 * smoothstep(0.0, 0.3, share)), moss * mix(0.55, 1.25, smoothstep(0.1, 0.8, t.tone)), laid);
      let up: vec3f = 1.2 * t.climb;
      face = normalize(mix(face, normalize(n0 - up + n0 * dot(n0, up)), laid));
    }
  }
  // The land's ground over its floor: what lies flat first, and round what stands out of it; its earth barer the farther in.
  let flat_: f32 = smoothstep(0.5, 0.78, n0.y + 0.16 * (mid.x - 0.5) + 0.1 * (fine.x - 0.5) + 0.12 * (0.5 - high));
  let in_: f32 = smoothstep(0.12, 0.34, told.x + 0.4 * (broad.x - 0.5) + 0.22 * (mid.x - 0.5));
  // (None on its brow, which stands out of it: world/src/caves/brows.rs `BARE`.)
  let ground: f32 = select(flat_ * in_ * smoothstep(-0.04, -0.02, told.y), 1.0, earth);
  if (ground > 0.0) {
    let cover: i32 = i32(land.x);
    let bare: vec3f = earthAt_(cover, land.y, on);
    // (No bog's pool on its slope: what is far darker than its earth is water, what is far lighter its rim.)
    let kept: vec3f = groundAt_(cover, land.y, 0.0, on).xyz;
    let own: vec3f = mix(toneAt(cover, land.y, 2), grassThere(cover, land.y, on), 0.4);
    let than_: f32 = dot(kept, vec3f(0.3, 0.55, 0.15)) / max(dot(own, vec3f(0.3, 0.55, 0.15)), 0.01);
    let pool: f32 = max(1.0 - smoothstep(0.6, 0.85, than_), smoothstep(1.4, 1.9, than_));
    let seen: vec3f = mix(kept, own, pool);
    var g: vec3f = mix(mix(bare, own, pool), seen, smoothstep(0.45, 0.9, told.x + 0.5 * (mid.x - 0.5)));
    // (Its leaves, its crumbs: light and dark by a hand's width and by a finger's.)
    g *= 1.0 + 0.45 * (mid.x - 0.5) + 0.6 * (fine.x - 0.5) + 0.7 * (1.0 - smoothstep(0.003, 0.012, px)) * (rockRelief(spot.zyx, 60.0).x - 0.5);
    c = mix(c, g, ground);
    face = normalize(mix(face, normalize(n0 - 0.5 * (fine.yzw - 0.5) - 0.25 * (mid.yzw - 0.5)), ground));
  }
  return Out_(c, face, ground);
}
