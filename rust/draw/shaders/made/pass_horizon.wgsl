// Made from the game's shaders by tools/today/modules.mjs.
//! uses: horizon, made/blocks, made/crowns, made/flora, stirred

fn main_() {
  let p: vec2f = v_p_horizon;
  var r: f32 = length(p);
  let edge: f32 = 1.0 - smoothstep(1.0 - hzn.u_px * 1.5, 1.0, r);
  if (edge <= 0.0) {
    discard;
  }
  // Behind the vortex: deep water, churning. (Where it is, not drawn to the middle as the rest of the disc: that stretched it.)
  var sea: vec3f = vec3f(0.0);
  if (hzn.u_behind.x > 0.0) {
    var t1_: f32;
    if (hzn.u_bent.x == 0.0) {
      t1_ = 0.0;
    } else {
      t1_ = bentAt(r, hzn.u_bent);
    }
    sea = deepWater(vec3f(v_p_horizon, t1_), hzn.u_px, hzn.u_behindClock, hzn.u_froth.z, hzn.u_behind.y, hzn.u_behind.z, hzn.u_behind.w, hzn.u_over, mix(vec3f(0.60, 0.79, 0.98), vec3f(0.97, 0.99, 1.0), hzn.u_white));
  }
  // (All of it so: the calm surface under it, the dearest part, is not worked out.)
  if (hzn.u_behind.x >= 1.0 && hzn.u_sheen.x <= 0.0 && hzn.u_veil.w <= 0.0) {
    o = vec4f(clamp(sea, vec3f(0.0), vec3f(1.0)) * hzn.u_alpha * edge, hzn.u_alpha * edge);
    return;
  }
  let t: f32 = hzn.u_time;
  // Nothing flows: its waves stay in place and change through the noise_horizon's third axis, each place at its own moment (a slow, fixed
  // phase that varies over the surface), so it never sharpens and softens all at once (which made it breathe). Each layer is turned
  // to its own angle, so the noise_horizon's lattices never line up.
  var raised: f32;
  var risen_: f32;
  let touch: vec4f = touchedAt(p, &raised) + stirredAt_(p, vec4f(hzn.u_waveSpeed, hzn.u_waveLength, hzn.u_waveStrength, hzn.u_waveTurb), &risen_);
  var bend: vec2f = touch.xy;
  var crest: f32 = touch.z;
  var swell: f32 = touch.w;
  // How it tilts the water, its glints in rings_horizon with it.
  var touched: vec2f = bend * 70.0;
  // Each place's own moment in the shimmer (fixed: drawn once into u_phaseMap by PHASE_SHADER, as two bytes).
  let ph: vec4f = look_u_phaseMap(p * 0.5 + 0.5, 0.0);
  let phase: f32 = (ph.x * 255.0 + ph.y) / 255.0 * 20.0 - 5.0;
  var outward: vec2f = p / max(r, 0.04);
  // Broad rings_horizon from the middle to the rim, and back from it, weaker; their fronts uneven. The slope: how they tilt, for their light.
  var lift: f32 = 0.0;
  var slope: f32 = 0.0;
  if (hzn.u_swell.y > 0.0) {
    let uneven: f32 = 0.013 * hzn.u_ring.z * (phase - 5.0);
    let s: f32 = hzn.u_swell.x - r - uneven;
    let back: f32 = hzn.u_swell.x - 2.0 + r - uneven;
    lift = (rings_horizon(s) + hzn.u_ring.w * rings_horizon(back)) * hzn.u_swell.y * 1.5;
    slope = (rings_horizon(s + 0.03) - rings_horizon(s - 0.03) - hzn.u_ring.w * (rings_horizon(back + 0.03) - rings_horizon(back - 0.03))) * hzn.u_swell.y * 1.5;
    crest += lift;
    swell += 0.4 * abs(lift);
    bend += outward * slope * 0.06;
    touched += outward * slope * 1.4;
  }
  // Drawn to the middle as a cloth held by the ring: hardly at all at the rim, more and more towards the middle, stretched on its way.
  // It trembles, in broad waves running over it, held by the ring (before it is drawn in: after, its stretched flakes were smeared).
  if (hzn.u_stir.y > 0.0) {
    bend += 0.02 * hzn.u_stir.y * smoothstep(1.0, 0.75, r) * vec2f(sin(dot(p, vec2f(7.0, 4.0)) + 24.0 * hzn.u_stir.z), sin(dot(p, vec2f(-5.0, 6.0)) - 19.0 * hzn.u_stir.z));
    let moved: vec2f = p + bend;
    r = length(moved);
    outward = moved / max(r, 0.04);
  }
  bend += outward * hzn.u_swell.z * pow(max(0.0, 1.0 - r), max(1.0, hzn.u_swell.w));
  let ps: vec2f = p + bend;
  let q: vec2f = ps * 31.0;
  let qa: vec2f = mat2x2f(0.877, 0.479, -0.479, 0.877) * q;
  // (Only its froth and its white as it closes are made of these: not worked out while it is calm.)
  var n1: f32 = 0.5;
  if (hzn.u_froth.x + hzn.u_froth.y > 0.0 || hzn.u_whiten.x > -3.0) {
    n1 = noise_horizon(vec3f(qa, t * 0.3 + phase + 1.0));
  }
  let h: f32 = 0.5 + 0.9 * (n1 - 0.5) + crest * 0.18 + lift * 0.2;
  // The water, after the show (the owner's request, 2026-12-07): how it tilts here, from waves of three sizes and rings_horizon round the
  // middle, uneven, drifting; whatever touches it tilts it too.
  let g: vec2f = touched + calmWater(ps, r, outward, t, phase).xy;
  // The light is behind its middle: it glints where the water is tilted just so, more and more from there. Flat in the middle, so big
  // there; further out only a wave's steep side does, a thin arc. Closing, it takes less.
  let off: vec2f = g - ps * 2.6 / (hzn.u_reach * (1.0 + hzn.u_gather.x) * (1.0 + 0.3 * hzn.u_curve * smoothstep(0.6, 1.0, r)));
  // (Steeper than it need be, it still glints: only its outline did, and the show's are solid.)
  var steep: f32 = dot(off, outward);
  if (steep > 0.0) {
    steep *= mix(1.0, 0.3, smoothstep(0.12, 0.45, r));
  }
  let d: f32 = length(vec2f(steep, (1.0 - hzn.u_stretch) * dot(off, vec2f(-outward.y, outward.x)))) / (hzn.u_glints * (1.0 + hzn.u_middle * exp(-20.0 * r * r)) * (1.0 + 0.8 * hzn.u_gather.x));
  let fine: f32 = min(0.6, fwidth(d));
  // How its waves show between the glints: lit from above.
  let hr: f32 = 0.5 + 0.3 * dot(g, vec2f(-0.35, 0.93));
  // The body: a deep, even blue, darker towards the rim; a soft pale glow behind the glints, steady.
  var col: vec3f = mix(hzn.u_body, hzn.u_deep, smoothstep(0.2, 1.0, r));
  col += hzn.u_core * exp(-r * r * hzn.u_glowSize) * hzn.u_glow;
  // The ripples everywhere, faint: a shade lighter on the crests, darker in the troughs.
  // A click's ripple stirs them up as it passes: the same ripples, stronger where it is.
  col += vec3f(0.035, 0.055, 0.1) * hzn.u_ripples * (1.0 + swell * 8.0) * (smoothstep(0.35, 0.8, hr) - 0.4);
  // (The wave: lit on the side that faces up, dark on the other, the blue it lifts a little lighter.)
  let tilt: f32 = slope * (0.5 + dot(outward, vec2f(-0.4, 0.9)));
  col += vec3f(0.06, 0.11, 0.2) * max(lift, 0.35 * lift) + vec3f(0.1, 0.17, 0.3) * max(tilt, 0.4 * tilt);
  // (Its hollows dark blue, however high it is: never black.)
  if (hzn.u_swell.y > 0.0) {
    col = max(col, hzn.u_deep * 0.6);
  }
  // (Closing, the blue pales, more and more, and crinkles finely.)
  if (hzn.u_whiten.z > 0.0) {
    col = mix(col, mix(vec3f(0.36, 0.52, 0.84), vec3f(0.72, 0.84, 0.97), smoothstep(0.35, 1.0, hzn.u_whiten.z)), min(1.0, 1.15 * hzn.u_whiten.z) * (1.0 - 0.25 * r * r));
    col += hzn.u_whiten.w * vec3f(0.26, 0.21, 0.1) * (smoothstep(0.15, 0.85, hr) - 0.5) * smoothstep(0.1, 0.6, r);
  }
  // The glints: white, a rim of pale blue, all of it bluer and fainter towards the ring.
  let away: f32 = smoothstep(0.3, 1.0, r);
  col += hzn.u_core * hzn.u_halo * exp(-0.6 * d * d) * (1.0 - 0.7 * away);
  // (And near the ring, many more that are hardly there.)
  col = mix(col, hzn.u_tint, 0.16 * min(1.0, hzn.u_curve) * smoothstep(0.45, 0.85, r) * (1.0 - smoothstep(1.7, 2.3 + fine, d)));
  col = mix(col, hzn.u_tint, (0.75 - 0.35 * away) * (1.0 - smoothstep(1.0, 1.35 + fine, d)));
  col = mix(col, mix(hzn.u_glintColor, hzn.u_tint, away), (1.0 - 0.45 * away) * (1.0 - smoothstep(1.0 - hzn.u_soft - 0.5 * fine, 1.0 + 0.5 * fine, d)));
  // Closing: the white bursts out of the middle and runs to the ring, light ahead of it.
  if (hzn.u_whiten.x > -3.0) {
    // (Uneven: broad lobes, another shape each time, growing as it runs out; ragged by its own waves.)
    let lobe: vec2f = p * mat2x2f(3.1, 1.7, -2.3, 4.4) + hzn.u_froth.z * vec2f(40.0, 70.0);
    let uneven: f32 = (0.5 * sin(lobe.x + 0.9 * sin(lobe.y)) + 0.3 * sin(1.7 * lobe.y + 1.1 * sin(lobe.x)) + 0.05 * (phase - 5.0)) * min(1.0, 0.35 + r);
    let past: f32 = r - hzn.u_whiten.x + 0.25 * hzn.u_spill.y * uneven - (0.35 * hzn.u_whiten.y + 0.12 * hzn.u_spill.y) * (h - 0.5);
    let whitest: vec3f = mix(vec3f(0.60, 0.79, 0.98), vec3f(0.97, 0.99, 1.0), hzn.u_white);
    // Its light, first white, then blue, further off.
    let spill: f32 = exp(-max(0.0, past) * 4.5 / max(0.2, hzn.u_spill.x));
    col += vec3f(0.34, 0.42, 0.5) * min(1.0, hzn.u_spill.x) * sqrt(spill);
    // (Never brighter than the white itself: its middle looked grey.)
    col = min(mix(col, whitest, 0.65 * min(1.0, hzn.u_spill.x) * spill), mix(vec3f(1.0), whitest, sqrt(spill)));
    col = mix(whitest, col, smoothstep(-hzn.u_whiten.y, hzn.u_whiten.y, past));
  }
  // Its froth: the same waves, so high that their crests fill it with white flakes, milky between them; as it thins out, the
  // last flakes are its glints.
  if (hzn.u_froth.x + hzn.u_froth.y > 0.0) {
    var k: f32 = mix(hzn.u_froth.x, hzn.u_froth.y, smoothstep(hzn.u_froth.w, max(1.0, hzn.u_froth.w + 0.45), r));
    // Its patches, and its own broad waves (as it is drawn to the middle, whole: no shimmer of its own).
    var wide: vec4f = vec4f(0.0);
    let at: vec2f = ps * 22.0 * hzn.u_speck.x + hzn.u_froth.z * 90.0;
    for (var j: i32 = 0; j < select(2, 4, hzn.u_specks.w > 0.0) + fr.u_zero; j++) {
      wide += noise_horizon(select(select(select(vec3f(qa * 0.42 * hzn.u_flakes.x + hzn.u_froth.z * 40.0, t * 0.1 * hzn.u_flakes.w + hzn.u_stir.x), vec3f(at * 2.14, 5.0), j == 3), vec3f(at, hzn.u_speck.y), j == 2), vec3f(p * 3.4 * hzn.u_flakes.x + hzn.u_froth.z * 40.0, t * 0.07 * hzn.u_flakes.w + 0.4 * hzn.u_stir.x), j == 0)) * vec4f(f32(j == 0), f32(j == 1), f32(j == 2), f32(j == 3));
    }
    k += 0.55 * min(k, 0.6) * (wide.x - 0.5);
    let f: f32 = mix(0.93 + 0.4 * (1.0 - d), 0.7 * wide.y + 0.3 * n1 + crest * 0.3, smoothstep(0.1, 0.5, k));
    let cut: f32 = mix(0.93, 0.13, k);
    // (A wave through it shows in its milk too.)
    col += vec3f(0.16, 0.2, 0.22) * clamp(crest, -1.0, 1.0) * min(k, 1.0);
    col = mix(col, vec3f(0.47, 0.64, 0.87), min(1.0, 0.9 * hzn.u_flakes.z) * smoothstep(0.12, 0.75, k));
    col = mix(col, vec3f(0.72, 0.84, 0.97), min(1.0, 0.8 * hzn.u_flakes.z) * smoothstep(cut - 0.13, cut - 0.13 + 1.2 * hzn.u_flakes.y, f) * smoothstep(0.05, 0.3, k));
    col = mix(col, mix(vec3f(0.60, 0.79, 0.98), vec3f(0.97, 0.99, 1.0), hzn.u_white), smoothstep(cut, cut + hzn.u_flakes.y, f) * smoothstep(0.0, 0.1, k));
    if (hzn.u_specks.w > 0.0) {
      // The flecks it began with, back behind the vortex (the owner's idea), from the ring inward: the tops of its own waves, drawn
      // in with it, quick; they only lighten it, each in its milk.
      let s: f32 = wide.z + 0.4 * (wide.w - 0.5) + 0.6 * hzn.u_speck.z * (h - 0.5);
      let near: f32 = hzn.u_specks.x * mix(smoothstep(0.4, 0.62, wide.x), 1.0, hzn.u_specks.y) * (1.0 + hzn.u_specks.z * smoothstep(0.35, 1.0, r));
      let front: f32 = mix(1.1, -0.5, hzn.u_specks.w);
      let top: f32 = mix(1.35, 0.95 - 0.39 * near, pow(smoothstep(front, front + 0.7, r), 0.22));
      let soft: f32 = mix(0.03, 0.26, hzn.u_speck.z);
      col = max(col, mix(col, vec3f(0.47, 0.64, 0.87), 0.85 * hzn.u_speck.z * smoothstep(top - 0.34, top, s)));
      col = max(col, mix(col, vec3f(0.72, 0.84, 0.97), smoothstep(top - soft, top, s)));
      col = max(col, mix(col, vec3f(0.97, 0.99, 1.0), smoothstep(top + 0.4 * soft - 0.012, top + 1.2 * soft, s)));
    }
  }
  // The deep water, from the ring inward, as its white goes.
  if (hzn.u_behind.x > 0.0) {
    col = mix(col, sea, smoothstep(0.0, 1.0, 1.7 * hzn.u_behind.x - 0.7 * (1.0 - length(v_p_horizon))));
  }
  // Lightning: the surface catches the flash as water does. Its ripples light up, the ones facing the sky (the top)
  // and the bolt's side the most, with a faint sheen over the whole of it.
  if (hzn.u_sheen.x > 0.0) {
    let facing: f32 = clamp(0.55 + 0.35 * p.y + 0.25 * p.x * hzn.u_sheen.y, 0.0, 1.0);
    col += vec3f(0.84, 0.88, 1.0) * hzn.u_sheen.x * facing * (0.08 + 0.38 * smoothstep(0.5, 0.9, hr));
  }
  // The air in front softens it, lit by the surface's own light (its body and glow), so it glows through the fog
  // rather than going grey.
  if (hzn.u_veil.w > 0.0) {
    col = mix(col, hzn.u_veil.xyz + (hzn.u_body + hzn.u_core * hzn.u_glow * 0.5) * 0.8, hzn.u_veil.w);
  }
  let a: f32 = hzn.u_alpha * edge;
  o = vec4f(clamp(col, vec3f(0.0), vec3f(1.0)) * a, a);
}

var<private> o: vec4f;
