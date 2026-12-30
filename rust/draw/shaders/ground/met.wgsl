//! uses: fromHigh, ground/ice_tones, made/ground, world

// A kind of ground's own colour, broadly, as its place's climate has it.
fn hueOf_(k: i32) -> vec3f {
  if (k > 10) { return iceMean_(k); }
  switch (k) {
    case 0: { return meadow_; }
    case 1: { return soilC_; }
    case 2: { return fr.u_floor; }
    case 3: { return stone_; }
    case 4: { return mix(stone_, soilC_, 0.35); }
    case 5: { return fr.u_snow; }
    case 6: { return soilC_ * 1.05; }
    case 7: { return soilC_ * 0.58; }
    case 8: { return mix(soilC_, stone_, stoneIn_()); }
    case 9: { return soilC_ * 1.08; }
    default: { return soilC_ * 0.62; }
  }
}
// Where kinds of ground meet, the higher of the two laid shows, never a blur: what a place's colour, all its kinds' mixed, is to be taken by for it to be those two's, so much of the first
// (`by`). `kinds`, `strong`: its three strongest and how strong each is.
// (By the third too, and as strong as they are before it is let go of, looks.wgsl `twoOf_`: where the second gives way to the third neither is laid, and the first took the colour of
// all three as it was, a brown line on snow wherever gravel gave way to earth under it, the owner, 2026-12-29: "Still looks very jagged".)
fn metBy_(ka: i32, kb: i32, by: f32, kinds: vec3i, strong: vec3f) -> vec3f {
  let all_: vec3f = hueOf_(kinds.x) * strong.x + hueOf_(kinds.y) * strong.y + hueOf_(kinds.z) * strong.z;
  return mix(hueOf_(kb), hueOf_(ka), by) / max(all_ / max(strong.x + strong.y + strong.z, 1e-5), vec3f(0.02));
}
// How far that is gone, for a pixel so wide, m: a third kind counts in the mean of them all, not in what is laid. Gone at once with the grain, `oneFar_`, a snowy plain was
// 4 % darker from one ring of the near ground to the next, by its lakes from 300 m up (2026-12-30); by degrees, before the far land's own paint begins (`paintedFar_`).
fn metFar_(px: f32) -> f32 { return smoothstep(0.18, 2.0, px); }
