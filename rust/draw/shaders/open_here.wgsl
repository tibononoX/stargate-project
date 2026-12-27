//! uses: bound, made/blocks, made/inputs, world

// Whether a place is open sea and nothing else, for a tile (pass/sort.wgsl) and for four pixels of one (`planet.wgsl` `farAlone_`).
// So far under it that no shore, bank or reef comes out within the pixel. None where a lamp falls on it, nor with the eye under it. `deep`: its water (`waterFrom`);
// `wide`: its pixel, m; `q`: its way from the eye's foot; `way`: from the planet's middle; `high`: how high its land lies there.
fn openSeaHere_(deep: vec4f, wide: f32, q: vec3f, way: vec3f, high: f32) -> bool {
  if (!waterKept() || drowned() || deep.w < -0.5 || deep.x <= 3.0 + 0.2 * wide || high >= fr.u_land.x + 0.4) { return false; }
  // (On the chart: x, z, then how high.)
  let at_ = vec3f(fr.u_eyeAt.xz + (q * fr.u_eyeFrame).xz, high);
  let lamps = (torch_.torchAt_.w > 0.0 && distance(q + high * way, fr.u_lift) < torch_.torchTo_.w + wide) || (gate_.gateOn_.x >= 0.5 && length(at_) < 110.0 + wide) ||
    (gate_.lampsBy_.w > 0.5 && all(abs((at_.xy - gate_.lampsBy_.xy) * gate_.lampsBy_.z - 12.0) < vec2f(12.0 + wide * gate_.lampsBy_.z)));
  return !lamps;
}
// Whether the land is drawn as it is played, not for a tool.
fn plainHere() -> bool { return fr.u_globe.w >= 1.5 && fr.u_globe.w < 8.0 && fr.u_albedo == 0.0 && fr.u_tintLevels <= 0.0; }
