// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls, falls/lamps, falls/shade, falls/suns, foot, glows, kept, made/blocks, made/flora, made/globe, made/inputs, metal, worn

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  let part: i32 = v_part.x;
  if (part == 9 && length(v_at.xy) < gt.u_hole) {
    discard;
  }
  let inside: bool = part == 3 && v_part.y == 1;
  if (inside && v_at.z < gt.u_back) {
    discard;
  }
  var glow: vec3f = vec3f(0.0);
  var halo: vec3f = vec3f(0.0);
  var c: vec3f = v_color;
  if (part == 5 || part == 6) {
    // As in the owner's pictures: the big lamp shines each side of its fold, yellow in the middle, red-orange round it, the glass below that
    // dusky; the side ones shine between the slats, along the ridge and on the slope towards the wedge, most at their foot.
    if (part == 5) {
      let q: vec2f = (v_own_gate - vec2f(0.0, 0.998)) / vec2f(0.042, 0.0265);
      let off: f32 = length(q);
      var fire: vec3f = mix(vec3f(0.78, 0.13, 0.03), vec3f(1.0, 0.4, 0.06), 1.0 - smoothstep(0.55, 1.1, off));
      fire = mix(fire, vec3f(1.0, 0.83, 0.24), 1.0 - smoothstep(0.3, 0.7, off));
      fire = mix(fire, vec3f(1.0, 0.97, 0.66), 1.0 - smoothstep(0.1, 0.42, off));
      let dusk: vec3f = mix(vec3f(0.33, 0.12, 0.13), vec3f(0.62, 0.15, 0.07), smoothstep(0.955, 0.98100, v_own_gate.y));
      let up: f32 = smoothstep(0.97700, 0.98500, v_own_gate.y);
      glow = mix(dusk, fire, up) * gt.u_lit;
      halo = mix(0.12 * dusk, vec3f(1.0, 0.36, 0.07) * (1.0 - 0.5 * smoothstep(0.3, 1.0, off)), up) * gt.u_lit;
    } else {
      let y: f32 = v_own_gate.y;
      let inner: f32 = 0.01370 + (y - 0.89750) * 0.33472;
      let outer: f32 = 0.02000 + (y - 0.87260) * 0.60461;
      let across: f32 = (abs(v_own_gate.x) - inner) / (outer - inner);
      let heat: f32 = (1.0 - smoothstep(0.3, 0.85, across)) * (1.0 - 0.75 * smoothstep(0.952, 0.99, y));
      var fire: vec3f = mix(vec3f(0.34, 0.1, 0.07), vec3f(1.0, 0.42, 0.1), smoothstep(0.08, 0.5, heat));
      fire = mix(fire, vec3f(1.0, 0.88, 0.5), smoothstep(0.5, 0.95, heat));
      glow = fire * gt.u_lit;
      halo = vec3f(1.0, 0.4, 0.1) * heat * gt.u_lit;
    }
    // (Unlit, dull glass, a little paler where the lamp behind it is.)
    if (part == 5) {
      c = mix(c, c * 1.15 + 0.02, 1.0 - smoothstep(0.1, 1.0, length((v_own_gate - vec2f(0.0, 0.985)) / vec2f(0.034, 0.034))));
    }
    c *= 1.0 - gt.u_lit;
    glow *= gt.u_glass.x;
    halo *= gt.u_glass.y;
  } else if (gt.u_lights > 0.5) {
    discard;
  }
  if (gt.u_lights > 0.5) {
    o = vec4f(halo * (1.0 - 0.5 * gt.u_veil.w), 1.0);
    return;
  }
  if (part == 1) {
    let a: f32 = f32(v_part.y) * 0.16111;
    let q: vec2f = vec2f(v_own_gate.x * cos(a) - v_own_gate.y * sin(a), v_own_gate.x * sin(a) + v_own_gate.y * cos(a) - 0.8678);
    let seed: f32 = f32(v_part.y) * 3.7 + 2.0;
    c = patina(c * (1.0 + gt.u_patina.z * (hash_gate(seed) - 0.5)), q, seed, 0.06 * gt.u_patina.y, gt.u_patina.x);
  } else if (part == 2) {
    c = patina(c, v_own_gate - vec2f(0.22 * f32(v_part.y), 0.93), gt.u_sector * 5.1 + f32(v_part.y) * 1.9 + 4.0, 0.13 * gt.u_patina.y, gt.u_patina.x);
  } else if (part == 7) {
    // (Its metal: patches a little lighter and darker, cut straight.)
    let worn: vec3f = patina(patina(c, v_own_gate - vec2f(-0.45, 0.72), gt.u_sector * 7.3 + 3.0, 0.16, 0.26), v_own_gate - vec2f(-0.7, 0.45), gt.u_sector * 3.1 + 9.0, 0.12, 0.26);
    c *= dot(worn, vec3f(1.0)) / dot(c, vec3f(1.0));
    let q: vec2f = v_own_gate * 34.0 + gt.u_sector * 7.7;
    let w: f32 = length(fwidth(q));
    let spot: f32 = (spangle(q, w) - 0.5) * (1.0 - smoothstep(0.3, 0.9, w));
    c *= 1.0 + vec3f(0.15, 0.16, 0.2) * spot;
  }
  if (gt.u_mottle.x > 0.0 && part < 4) {
    let q: vec2f = v_grain_gate * gt.u_mottle.y + gt.u_sector * 7.7;
    let w: f32 = length(fwidth(q));
    c *= 1.0 + gt.u_mottle.x * (spangle(q, w) - 0.5) * (1.0 - smoothstep(0.3, 0.9, w));
  }
  // (Its metal, metal.wgsl: laid on it as it stands, on its ring as that turns. None on its glass.)
  let ring_: bool = gt.u_sector < -0.5;
  let metal: Metal_ = metal_(vec3f(select(turned_gate(v_own_gate), v_own_gate, ring_), v_at.z) * 3.3, 0.7 * length(fwidth(v_world)));
  if (part < 5) {
    c *= metal.tones_;
  }
  // (Lit, its glass is of its lamp's colours, by the day's light too; what glows is added to it.)
  c += glow;
  let n: vec3f = select(normalize(v_out), vec3f(0.0, 0.0, 1.0), part == 9);
  var t1_: f32;
  if (part < 7) {
    t1_ = 1.0 - gt.u_carved.y * (1.0 - open__gate(v_at, gt.u_from));
  } else {
    t1_ = 1.0;
  }
  let sky: f32 = t1_;
  let hollow_: f32 = gateHollow(v_at, n);
  // (What it keeps for good, kept.wgsl: dragged along the way it turns on its ring, every way on its frame; its signs a third of it, none on its glass.)
  let from_: vec3f = v_world - gt.u_place[3].xyz;
  let own_: vec3f = vec3f(select(from_.xy, vec2f(from_.x * gt.u_turn.x - from_.y * gt.u_turn.y, from_.x * gt.u_turn.y + from_.y * gt.u_turn.x), ring_), from_.z);
  // (A sign's own strokes, by what they are made of.)
  let signed_: bool = ring_ && min(distance(v_color, gt.u_stone[gt.u_first + 3].xyz), distance(v_color, gt.u_stone[gt.u_first + 4].xyz)) < 1e-5;
  let wide_: f32 = 0.7 * length(fwidth(v_world));
  // (Its light if it is of the address one goes to, gate.wgsl.)
  var called: vec3f = vec3f(0.0);
  if (ring_) {
    called = called_(v_own_gate, signed_, wide_ / 3.3);
  }
  let to_: vec3f = fallsHere_().to;
  let half_: vec3f = normalize(fr.u_eyeAt - v_world) + to_;
  let turnedHalf_: vec2f = select(half_.xy, vec2f(half_.x * gt.u_turn.x - half_.y * gt.u_turn.y, half_.x * gt.u_turn.y + half_.y * gt.u_turn.x), ring_);
  let far_: f32 = length(v_at.xy);
  let rim_: vec2f = own_.xy / max(length(own_.xy), 1e-3);
  let round_: f32 = dot(turnedHalf_, vec2f(-rim_.y, rim_.x));
  let arc_: f32 = 2.9 * atan2(own_.y, own_.x);
  let flat_: bool = abs(n.z) > 0.6;
  var marked_: KeptAt_;
  marked_.at_ = own_;
  marked_.ways = select(0.0, 1.0, flat_ && !ring_);
  if (marked_.ways > 0.5) {
    marked_.q = own_.xy;
    marked_.h = turnedHalf_;
  } else if (flat_) {
    marked_.q = vec2f(arc_, length(own_.xy));
    marked_.h = vec2f(round_, dot(turnedHalf_, rim_));
  } else {
    marked_.q = vec2f(arc_, own_.z);
    marked_.h = vec2f(round_, half_.z);
  }
  marked_.hollow = hollow_;
  // (Its edges, in its own measures: its opening's, its lip's, its outer one.)
  marked_.edge = 3.3 * min(min(abs(far_ - 0.779), abs(far_ - 1.0)), select(abs(far_ - 0.911), 1.0, ring_));
  marked_.wet = select(1.0 - abs(n.y), 0.0, ring_);
  marked_.run = own_.xy + vec2f(own_.z, 0.0);
  let kept_: Kept_ = keptOn_(c, marked_, select(select(1.0, 0.35, signed_), 0.0, part == 5 || part == 6), wide_);
  c = kept_.colour;
  c = standsIn_(c, v_world, normalize(mat3x3f(gt.u_place[0].xyz, gt.u_place[1].xyz, gt.u_place[2].xyz) * vec3f(n.xy, n.z * gt.u_side)), 0.45, hollow_, 0.7 * length(fwidth(v_world)), gt.u_foot, gt.u_aged);
  // (What its place lays on it, worn.wgsl: on its ring as that turns; hardly any on its signs, less on its chevrons' glass, next to none once that is lit: its
  // lamp warms it; the owner, 2026-12-26.)
  let takes_: f32 = select(select(select(1.0, 0.58, part == 1), 0.6, part >= 7), 0.42 * (1.0 - 0.85 * gt.u_lit), part == 5 || part == 6);
  let wears_: Wears_ = wornOn_(c, own_, vec3f(n.xy, n.z * gt.u_side), (gt.u_place * vec4f(n.xy, 0.0, 0.0)).y, hollow_, v_world.y - gt.u_foot.w, plantRound_(own_.xy), select(takes_, 0.12, signed_), 0.7 * length(fwidth(v_world)));
  c = wears_.colour;
  var slope_: vec3f = select(vec3f(0.0), metal.slope * (1.0 - 0.8 * wears_.over), part < 5);
  slope_ = vec3f(select(slope_.xy, turned_gate(slope_.xy), ring_), slope_.z);
  let bumped_: vec3f = metalOut_(n, slope_);
  // (What lies on it slopes too, on its ring as that is turned.)
  let lain_: vec3f = vec3f(select(wears_.slope.xy, vec2f(wears_.slope.x * gt.u_turn.x + wears_.slope.y * gt.u_turn.y, wears_.slope.y * gt.u_turn.x - wears_.slope.x * gt.u_turn.y), ring_), wears_.slope.z);
  let out_: vec3f = metalOut_(vec3f(bumped_.xy, bumped_.z * gt.u_side), lain_);
  // (What it reflects, lit, through the eye's curve: docs/real-sky-plan/05 phase 2.)
  // (The place's lamps with it, on what it reflects, before the eye's curve: lamps.ts, the gate's own light on its stone_gate as on all else; none of it on its
  // chevrons' glass, which glows.)
  var t2_: vec3f;
  if (part < 5) {
    t2_ = gateFalls_(v_world, out_);
  } else {
    t2_ = vec3f(0.0);
  }
  let open_: f32 = openAt(v_world, out_) * v_shine_gate.w;
  let bright_: vec3f = fallsHere_().direct * reflects(1.4 * c + 0.12) * (kept_.lit * open_ * step(0.0, dot(out_, to_)) * (1.0 - wears_.over));
  let lit: vec3f = bright_ + metalLit_(fallsHere_(), v_world, fr.u_eyeAt, reflects(c), out_, open_, sky, select(1.0, mix(0.8, 1.8, metal.rubs_) + kept_.polish_, part < 5) * (1.0 - 0.85 * wears_.over))
    + reflects(c) * (lampsFall_(v_world - fr.u_eyeAt, out_, 0.0, t2_) + besideMetal_(v_world, out_) * sky);
  let seen_: vec3f = asSeen(lit * v_shine_gate.xyz + v_air_gate.xyz);
  // (`glows_` of black is not nothing, and by day it is seen.)
  let bidden_: vec3f = select(vec3f(0.0), glows_(called * (1.0 - 0.5 * wears_.over)), any(called > vec3f(0.0)));
  o = vec4f(dithered(seen_ + select(bidden_, glows_(glow), part == 5 || part == 6) * v_shine_gate.xyz), 1.0);
}

var<private> o: vec4f;

