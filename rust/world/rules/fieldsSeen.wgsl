// A field of flowers seen from farther than its plants are drawn (fields.wgsl): its ground's and its grass's colour goes to that of the kind that stands there, as much
// as it is in flower that day (`u_fields`: by the half of the planet, the sort of ground, the kind; its colour, how much of it: desk/src/sown.rs).
//! uses: fields, made/blocks, made/inputs, made/look

// How much there is of each sort of open ground where a colour was read last, its covers given back since or a tuft's own; whether it is a tuft's.
var<private> fieldShares_: vec4f = vec4f(0.0);
var<private> fieldTuft_: bool = false;
fn fieldSharesNow_() -> vec4f {
  return vec4f(cw5_, cw6_ + cw7_, cw2_ + cw19_, cw9_ + cw18_);
}
// A colour c of the ground, `left` of it open and no wood; px: how wide a pixel is, m; north: whether its half of the planet is the north.
fn fieldSeen_(c: vec3f, q: vec3f, shares: vec4f, left: f32, px: f32, north: bool) -> vec3f {
  let much: f32 = left * (1.0 - smoothstep(60.0, 200.0, px)) * smoothstep(14.0, 60.0, select(max(length(q), 800.0 * px), length(q), fieldTuft_));
  if (world_.fields_.x <= 0.0 || much <= 0.0 || shares.x + shares.y + shares.z + shares.w <= 0.0) {
    return c;
  }
  // (The most of them there; one alone at nearly every place.)
  let two: vec2f = max(shares.xz, shares.yw);
  let ground: i32 = select(select(3, 2, shares.z >= shares.w), select(1, 0, shares.x >= shares.y), two.x >= two.y);
  let field: f32 = fieldAt_(q, ground);
  if (field <= 0.0) {
    return c;
  }
  // (Two bands mixed where they meet, as their plants are.)
  let band: f32 = fieldBand_(q) + 3.5;
  let first: i32 = i32(floor(band));
  let of_: i32 = select(16, 0, north) + 4 * ground;
  let hue: vec4f = mix(fr.u_fields[of_ + (first & 3)], fr.u_fields[of_ + ((first + 1) & 3)], smoothstep(0.2, 0.8, band - floor(band)));
  // (Thicker and thinner by the clump, as long as it can be told. None on snow.)
  let clumps: f32 = mix(1.0, 0.55 + 0.9 * lookAt_(7, LOOK7_, q, 6135), 1.0 - smoothstep(4.0, 14.0, px));
  let snow: f32 = smoothstep(0.55, 0.75, min(c.x, min(c.y, c.z)));
  return mix(c, hue.xyz, clamp(much * field * hue.w * clumps * min(1.0, max(two.x, two.y)) * (1.0 - snow), 0.0, 0.85));
}
