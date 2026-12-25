//! uses: bound, falls, made/air, made/blocks, made/crowns, made/sky

// What shines gives back, one text for all of it (docs/rust-plan/15-the-new-light/07-the-last-steps.md; the owner, 2026-12-25: "stuff like jumper's windshield, water,
// ice etc"): ice, wet ground, the jumper's glass and paint, the gate's and the DHD's metal; the water once it is made anew. Its colours in their right place, no shape of anything.

// The sky the way `d` looks, as light: its own there, through the place's fog and dust; no lower than just over the skyline. From high up the eye's sky is another
// place's: `ambient` then, the sky's there on the whole.
fn skySeen_(d: vec3f, ambient: vec3f) -> vec3f {
  let high_: f32 = smoothstep(0.0003, 0.002, fr.u_globe.y);
  if (high_ >= 1.0) {
    return ambient;
  }
  let to: vec3f = normalize(vec3f(d.x, max(abs(d.y), 0.02), d.z));
  var c: vec3f = fr.u_skyHdr.y * look_u_skyView(skyAt(to), 0.0).xyz;
  if (fr.u_mist.x + fr.u_mist.z > 0.0) {
    let mist_: vec2f = mistAlong(1.0, 0.0) * vec2f(fr.u_mist.y, fr.u_mist.w) / to.y;
    let left_: f32 = exp(-mist_.x - mist_.y);
    c = c * left_ + (fr.u_mistFog * mist_.x + fr.u_mistDust * mist_.y) / max(mist_.x + mist_.y, 1e-7) * (1.0 - left_);
  }
  return mix(c, ambient, high_);
}
// The same off what is rough: half of it from all round, no lower than some 12 degrees up (docs/render-tricks/15-reflections.md, 23.3).
fn skyRough_(d: vec3f, ambient: vec3f) -> vec3f {
  return mix(ambient, skySeen_(vec3f(d.x, max(d.y, 0.2), d.z), ambient), 0.5);
}

// How closed a wood is round a thing at `at`: the eye's own, less the higher it is over the ground there, none over its trees.
fn woodsAbout_(at: vec3f) -> f32 {
  return fr.u_wooded.x * (1.0 - smoothstep(4.0, 16.0, at.y - fr.u_wooded.y));
}
// What a thing at `at` sees the way `to`, over the skyline: the sky, and round it the trees of the wood it stands in, some 20 to 50 degrees up as from a clearing.
fn overSeen_(l: Falls_, at: vec3f, to: vec3f, sky: vec3f) -> vec3f {
  let trees_: f32 = woodsAbout_(at) * (1.0 - smoothstep(0.35, 0.75, to.y));
  if (trees_ <= 0.01) {
    return sky;
  }
  return mix(sky, crownsBeside_(l, trees_, to, 1.0), trees_);
}
