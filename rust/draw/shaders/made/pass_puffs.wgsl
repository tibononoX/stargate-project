// Made from the game's shaders by tools/today/modules.mjs.
//! uses: bound, horizon, made/blocks, made/flora, made/groundPaint, made/inputs

var<private> v_at: vec3f;

fn main_() {
  let n: vec3f = normalize(v_out);
  let dome: vec3f = normalize(v_dome);
  let from_: vec3f = fr.u_eyeAt;
  let eye: vec3f = normalize(from_ - v_at);
  // How much of the look of a cloud it has: all of it where it is seen_puffs from all round, the same from every side; in the 2D game, seen_puffs from in front alone, as much as is set.
  let aside: f32 = 1.0;
  let foamy: f32 = aside * pff.u_foam.x;
  var foam: vec3f = v_foam * vec3f(1.0, 1.0, 0.9) * 1.25 * pff.u_foam.y;
  let turned: f32 = 1.0 - abs(dot(n, eye));
  // Whole there, as nearly everywhere on it: nothing more to work out.
  let tuft: bool = pff.u_shell.x > 0.0;
  // How far over the event horizon, as that is bent.
  let above: f32 = v_at.z - bentAt(min(1.0, length(v_at.xy - vec2f(0.0, pff.u_centre)) / 2.6005), pff.u_bent) * 2.6005;
  let frays: bool = pff.u_shell.y > 0.0 && aside > 0.0 && turned > 0.93 - 0.06 - 0.45 * min(1.0, pff.u_shell.y * 2.0);
  // (Along its outline alone: torn where it faces the eye, what is behind showed through.)
  let outline: f32 = smoothstep(0.4, 0.75, turned);
  let tears: bool = outline > 0.0 && ((pff.u_torn > 0.0 && v_spike > 0.05) || (pff.u_sides.w > 0.0 && v_side > 0.05));
  let melts: bool = pff.u_melts > 0.0 && above < 0.1;
  // (Its far side: never seen_puffs.)
  if (!tuft && dot(n, eye) < -0.3) {
    discard;
  }
  if (pff.u_pass == 0 && !tuft && !frays && !tears && !melts && pff.u_deep.z <= 0.0 && (pff.u_look.z <= 0.0 || turned < mix(1.3, 0.82, pff.u_look.z) - 0.05 - 1.3 * pff.u_look.z)) {
    cover_puffs = vec4f(1.0);
    o = vec4f(0.0);
    return;
  }
  // (Nothing of a tuft there, whatever its foam.)
  let come: f32 = smoothstep(0.0, 0.2, v_tuft.z) * (1.0 - v_tuft.z * v_tuft.z);
  let thin: f32 = -0.2 - 1.05 * length(v_tuft.xy) - 0.75 * (1.0 - come) + 0.6 * (pff.u_spray.x - 0.5);
  if (tuft && thin < -1.58) {
    discard;
  }
  let grain: bool = pff.u_pass == 1 || (!tuft && (melts || pff.u_deep.z > 0.0 || pff.u_look.z > 0.0));
  // Fine streaks, the way it goes.
  var fine: f32 = 0.0;
  var a: f32 = 0.5;
  var q: vec3f = v_streaks;
  if (grain) {
    for (var i: i32 = 0; i < 3 + fr.u_zero; i++) {
      fine += a * (noise_puffs(q) - 0.5);
      q = q * 2.15 + 3.1;
      a *= 0.7;
    }
  }
  var clumps: f32 = 0.0;
  a = 0.62;
  q = v_clumps;
  if (grain) {
    for (var i: i32 = 0; i < 3 + fr.u_zero; i++) {
      clumps += a * (noise_puffs(q) - 0.5);
      q = q * 2.35 + 5.0;
      a *= 0.65;
    }
  }
  fine = mix(clumps, fine, 0.9 * v_in_puffs.y);
  var fade: f32 = 1.0;
  var whole: f32 = select(1.0, 1.0 - smoothstep(-0.05, 0.05, turned - mix(1.3, 0.82, pff.u_look.z) + 1.3 * pff.u_look.z * fine), pff.u_look.z > 0.0);
  // (Into flakes, its edges first.)
  if (pff.u_pass == 0 && pff.u_deep.z > 0.0) {
    whole *= smoothstep(-0.05, 0.05, 1.1 * clumps + 0.7 * fine - 0.5 * (1.0 - abs(dot(dome, eye))) + 1.05 - 1.9 * pff.u_deep.z);
  }
  // Its foot goes over into the event horizon flake by flake.
  if (pff.u_melts > 0.0) {
    if (pff.u_pass == 0) {
      whole *= mix(smoothstep(-0.08, 0.08, v_at.z / pff.u_melts - 0.45 + 1.3 * clumps + 0.5 * fine), 1.0, aside);
    }
    // (Seen from all round, it is the disc's own colours there: only its very rim, lying on it, fades.)
    fade = smoothstep(0.0, 0.1, above);
  }
  if (pff.u_shell.x > 0.0) {
    // Ragged, thinning out as it goes.
    foam = vec3f(v_tuft.x * 0.55 * pff.u_spray.y, v_tuft.y * 0.95 * pff.u_spray.y, v_tuft.w * 61.0 + 0.5 * v_tuft.z);
    if (pff.u_pass == 0) {
      whole = smoothstep(-0.24, 0.24, 1.35 * billow(foam) + thin) * aside;
    }
  } else if (pff.u_pass == 0 && frays) {
    // Its own edges frayed as they turn away.
    whole *= mix(1.0, 1.0 - smoothstep(-0.06, 0.06, turned - 0.93 + 0.9 * min(1.0, pff.u_shell.y * 2.0) * (0.5 - foamAt(foam * 1.5 * pff.u_spray.y + 11.0))), aside);
  }
  // A tongue, a crest frays towards its tip.
  if (pff.u_pass == 0 && tears && !tuft) {
    whole *= smoothstep(-0.1, 0.1, billow(foam * vec3f(1.7, 1.7, 1.2) + 31.0) + 0.75 - outline * max(pff.u_torn * (0.35 + 1.1 * v_spike) * step(0.05, v_spike), pff.u_sides.w * (0.35 + 1.2 * v_side) * step(0.05, v_side)));
  }
  if (pff.u_pass == 0) {
    if (whole < 0.02 || fade < 0.004) {
      discard;
    }
    cover_puffs = vec4f(0.0, 0.0, 0.0, whole);
    o = vec4f(0.0);
    return;
  }
  // By its own light, whitest where the eye looks deep into it: as the dome it is, then as its puffs, blue where they come out from
  // between the others.
  var light: f32 = 0.43 + 0.28 * dot(dome, eye) + pff.u_deep.x * (0.3 * dot(n - dome, eye) + 0.9 * (min(v_in_puffs.x, 1.05) - 0.81));
  light += 0.72 * pff.u_look.x * fine;
  // Its fine water, the event horizon's own (the owner's request): small waves of three sizes, how they tilt, how high they are.
  let detail: f32 = pff.u_deep.y * (1.0 - pff.u_deep.w * pff.u_deep.w);
  var tilt: vec3f = vec3f(0.0);
  var high: f32 = 0.0;
  a = 1.0;
  q = v_clumps * 2.6 * pff.u_fine.y;
  for (var i: i32 = 0; i < 3 + fr.u_zero; i++) {
    let s: vec4f = sloped(q);
    tilt += a * s.xyz;
    high += a * s.w;
    q = vec3f(0.8 * q.x + 0.6 * q.y, 0.8 * q.y - 0.6 * q.x, q.z) * 2.15 + 7.7;
    a *= 0.72;
  }
  light += detail * (0.52 * high - 0.13);
  // Whether it is before the white disc, or past it.
  let behind: vec2f = from_.xy + (v_at.xy - from_.xy) * from_.z / max(0.001, from_.z - v_at.z) - vec2f(0.0, pff.u_centre);
  let disc: f32 = 1.0 - smoothstep(-0.02, 0.02, length(behind) - 2.600);
  // It is the disc stretching out: as white at first, its own shades coming with the way it goes, its edges lost in the disc last.
  let far: f32 = 1.0 - abs(dot(dome, eye));
  light += pff.u_deep.w * pff.u_deep.w * 0.75 + 0.9 * pff.u_deep.w * disc * smoothstep(0.15, 0.8, far);
  var f: f32 = max(0.012, 0.75 * fwidth(light));
  let blue: f32 = mix(-0.22, 0.26, pff.u_look.y);
  // Its tones, the bluest first: flat patches, or melting into one another the more detailed it is.
  f += 0.055 * detail;
  var c: vec3f = mix(vec3f(0.45, 0.62, 0.83), vec3f(0.36, 0.51, 0.76), min(1.0, detail));
  c = mix(c, vec3f(0.63, 0.77, 0.92), smoothstep(-f, f, light - blue - 0.18));
  c = mix(c, vec3f(0.82, 0.89, 0.97), smoothstep(-f, f, light - blue - 0.38));
  c = mix(c, mix(vec3f(0.97, 0.985, 1.0), vec3f(0.60, 0.79, 0.98), (1.0 - pff.u_white) * pff.u_deep.w), smoothstep(-f, f, light - blue - 0.60));
  if (detail > 0.0) {
    // The light is inside it: as on the open surface, its waves catch it where they tilt just so, all over where it faces the eye,
    // only their steep sides further round.
    let round__puffs: vec3f = dome - eye * dot(dome, eye);
    let off: vec3f = tilt - eye * dot(tilt, eye) - 1.5 * round__puffs;
    let d: f32 = length(off) / (0.8 * max(0.05, pff.u_fine.x));
    let soft: f32 = min(0.6, fwidth(d));
    c = mix(c, vec3f(0.72, 0.84, 0.97), 0.6 * min(1.0, detail) * (1.0 - smoothstep(1.0, 1.5 + soft, d)) * step(c.x, 0.72));
    c = mix(c, vec3f(0.97, 0.99, 1.0), min(1.0, detail) * (1.0 - smoothstep(0.85 - 0.5 * soft, 1.0 + 0.5 * soft, d)));
  }
  if (foamy > 0.0) {
    // Its billows: white on top, steel blue, a deep blue in the creases; the paler side of each towards the sky.
    var t1_: f32;
    if (pff.u_shell.x > 0.0) {
      t1_ = billow(foam);
    } else {
      t1_ = foamAt(foam);
    }
    let top: f32 = t1_;
    let side: vec3f = normalize(vec3f(0.0, 1.0, 0.0) + 0.5 * eye);
    var t2_: f32;
    if (pff.u_shell.x > 0.0) {
      t2_ = billow(foam + 0.16 * side);
    } else {
      t2_ = foamAt(foam + 0.16 * side);
    }
    let relief: f32 = t2_ - top;
    // Pale on top and at its front, dark below: the whole of it as one cloud.
    let cloud: f32 = pff.u_steel.y * (0.34 * dome.y + 0.3 * max(0.0, dome.z) * (0.45 + 0.55 * smoothstep(-0.5, 0.6, dome.y)) - 0.06);
    let calm: f32 = 1.0 - 0.5 * pff.u_steel.z * (1.0 - 0.6 * smoothstep(0.1, 0.7, max(dome.y, dome.z)));
    var h: f32 = 0.47 + calm * (top - 0.47 + 0.16 * high) - 0.9 * calm * pff.u_foam.w * relief + 0.2 * pff.u_foam.w * dot(n - dome, side) + cloud - 0.5 * (pff.u_foam.z - 0.5);
    // (A tuft: as pale as it is thick, its upper side paler.)
    if (pff.u_shell.x > 0.0) {
      h = 0.2 + calm * 0.62 * (top - 0.1) + 0.12 * pff.u_foam.w * v_tuft.y + cloud - 0.5 * (pff.u_foam.z - 0.5);
    }
    // (Still the white disc as it bursts out, and as it goes back into it.)
    h += 0.75 * pff.u_deep.w + 0.22 * v_spike + 0.3 * v_side * min(1.0, 2.0 * pff.u_sides.x);
    let e: f32 = max(0.045 + 0.07 * pff.u_steel.z, 0.7 * fwidth(h));
    var f_: vec3f = mix(vec3f(0.1, 0.19, 0.38), vec3f(0.22, 0.36, 0.6), smoothstep(-e, e, h - 0.22));
    f_ = mix(f_, vec3f(0.42, 0.57, 0.79), smoothstep(-e, e, h - 0.36));
    f_ = mix(f_, vec3f(0.64, 0.77, 0.92), smoothstep(-e, e, h - 0.5));
    f_ = mix(f_, vec3f(0.85, 0.92, 0.985), smoothstep(-e, e, h - 0.64));
    f_ = mix(f_, vec3f(0.98, 0.99, 1.0), smoothstep(-e, e, h - 0.82));
    var steel: vec3f = mix(vec3f(0.17, 0.2, 0.3), vec3f(0.29, 0.33, 0.45), smoothstep(-e, e, h - 0.22));
    steel = mix(steel, vec3f(0.42, 0.48, 0.6), smoothstep(-e, e, h - 0.36));
    steel = mix(steel, vec3f(0.57, 0.64, 0.73), smoothstep(-e, e, h - 0.5));
    steel = mix(steel, vec3f(0.78, 0.85, 0.89), smoothstep(-e, e, h - 0.66));
    steel = mix(steel, vec3f(0.96, 0.98, 0.98), smoothstep(-e, e, h - 0.86));
    f_ = mix(f_, steel, pff.u_steel.x);
    c = mix(c, f_, min(1.0, foamy));
    // It is the event horizon drawn out: at its foot its very water, going on up the column, then foam, patch by patch.
    let drawn: f32 = 1.0 - smoothstep(0.0, 1.0, (above - 0.08) / max(0.05, 6.5 * pff.u_melts) - 0.9 * (top - 0.45) * smoothstep(0.1, 0.8, above));
    if (pff.u_melts > 0.0 && drawn > 0.0) {
      let there: vec3f = vec3f(v_at.xy - vec2f(0.0, pff.u_centre), v_at.z) / 2.6005;
      let water: vec3f = deepWater_puffs(there, length(fwidth(there)), pff.u_behindClock.x, pff.u_behindClock.y, pff.u_behind.y, pff.u_behind.z, pff.u_behind.w, pff.u_over, mix(vec3f(0.60, 0.79, 0.98), vec3f(0.97, 0.99, 1.0), pff.u_white));
      // (As far as the disc is deep water yet: else its picture.)
      let deep: f32 = smoothstep(0.0, 1.0, 1.7 * pff.u_behind.x - 0.7 * (1.0 - min(1.0, length(there.xy))));
      var t3_: vec3f;
      if (deep < 1.0) {
        t3_ = mix(discAt((v_at.xy - vec2f(0.0, pff.u_centre))), water, deep);
      } else {
        t3_ = water;
      }
      c = mix(c, t3_, drawn);
    }
  }
  if (pff.u_veil.w > 0.0) {
    c = mix(c, pff.u_veil.xyz + vec3f(0.1, 0.14, 0.2), pff.u_veil.w);
  }
  cover_puffs = vec4f(0.0, 0.0, 0.0, whole);
  o = vec4f(mix(min(c, vec3f(1.0)), airSeen(v_air_puffs, v_shine_puffs.xyz), 0.5 * v_air_puffs.w), 1.0) * fade;
}

var<private> o: vec4f;
