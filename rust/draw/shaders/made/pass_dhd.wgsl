// Made from the game's shaders by tools/today/modules.mjs.
//! uses: dhd, falls, falls/lamps, falls/shade, falls/suns, foot, glows, kept, made/blocks, made/cover, made/crowns, made/flora, made/globe, made/inputs, metal, things, worn

var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  if (dh.u_cast > 0.5) {
    var k: f32 = dh.u_shadow.w * (1.0 - smoothstep(1.6, 3.4, length(v_at + UP * 0.820)));
    k *= 1.0 - dh.u_ring.z * ring_dhd(v_at * dh.u_world + fr.u_stands, vec4f(dh.u_sun * dh.u_world, 0.005), dh.u_ring.xy);
    o = vec4f(dh.u_shadow.xyz * k, k);
    return;
  }
  if (v_part_dhd == 10) {
    // The base's shade on the ground, none towards its edge (v_out: how far out, across and deep).
    let away: vec3f = vec3f(v_out.x, 0.0, dot(v_out, vec3f(0.0, 0.51414, 0.85771)));
    let near: f32 = 1.0 - smoothstep(0.55, 1.0, length(away));
    o = vec4f(0.0, 0.0, 0.0, dh.u_under * near);
    return;
  }
  // (The dome's own roundness, not its triangles': a light's edge on it shows them.)
  let n: vec3f = normalize(select(v_out, vec3f(v_at.x, (v_at.y - 0.147) * 4.7081, v_at.z), v_part_dhd == 6));
  let eye: vec3f = normalize(dh.u_eye - v_at);
  // (Its bronze: metal.wgsl. Its keys hardly clouded, in tones alone: their signs are to be read; its dome is stone.)
  let bronze: Bronze_ = bronze_(v_at + 3.7, 0.7 * length(fwidth(v_world)));
  let cast_: f32 = select(1.0, 0.0, v_part_dhd == 6 || v_part_dhd == 4);
  let lit: f32 = dot(n, dh.u_from);
  let p: vec2f = v_at.xz;
  var c: vec3f;
  // What it is made of, the light's own highlights on it aside.
  var body: vec3f = vec3f(-1.0);
  // Its own light, and what of it spreads.
  var glow: vec3f = vec3f(0.0);
  var halo: vec3f = vec3f(0.0);
  // How near a key's own edge, where what blows about stays.
  var brim_: f32 = 0.0;
  let grained: vec3f = grain_dhd(n) * select(bronze.tint, vec3f(mix(1.0, dot(bronze.tint, vec3f(0.3, 0.59, 0.11)), 0.35)), v_part_dhd == 3);
  if (v_part_dhd == 3 || v_part_dhd == 4) {
    var k: vec4f = dh.u_keys[v_key];
    let place: vec4f = dh.u_place[v_key];
    let seed: f32 = f32(v_key) * 3.7 + 1.0;
    let s: f32 = sin(place.x);
    let co: f32 = cos(place.x);
    let outward: vec2f = vec2f(-s, co);
    let right: vec2f = vec2f(co, s);
    let middle: f32 = 0.5 * (place.z + place.w);
    let q: vec2f = vec2f(dot(p, right), middle - dot(p, outward));
    // The patina: one key hardly unlike the next, up to three straight-cut patches, as faint.
    c = mix(vec3f(0.238, 0.219, 0.201), vec3f(0.262, 0.24, 0.219), hash_dhd(seed)) * grained;
    let f: f32 = 0.5 * (fwidth(q.x) + fwidth(q.y));
    for (var i: i32 = 0; i < 3; i++) {
      let h: f32 = seed + f32(i) * 11.3;
      let a: f32 = hash_dhd(h + 0.1) * 6.2832;
      let side: f32 = dot(q, vec2f(cos(a), sin(a)));
      let which: f32 = hash_dhd(h + 0.3);
      let patch_: vec3f = select(select(vec3f(1.06, 1.05, 1.03), vec3f(0.965, 0.95, 0.94), which < 0.64), vec3f(0.93, 0.94, 0.955), which < 0.36);
      c *= mix(vec3f(1.0), patch_, smoothstep(-f, f, side - 0.012 - 0.03 * hash_dhd(h + 0.5)));
    }
    if (v_part_dhd == 4) {
      c = vec3f(0.36, 0.327, 0.291);
      c *= 1.0 - max(k.x, k.y);
      glow = mix(COPPER, PEACH, 0.35 * past_dhd(lit, 0.6)) * k.x + mix(BLUE * 0.8, ICE, 0.35 * past_dhd(lit, 0.6)) * k.y;
      halo = 0.35 * (ORANGE * k.x + BLUE * k.y);
    } else {
      // Its edge: how far inside it.
      let r: f32 = length(p);
      let da: f32 = abs(atan2(dot(p, right), dot(p, outward)));
      let edge: f32 = min(min(place.w - r, r - place.z), r * sin(max(0.0, place.y - da))) - 0.006;
      brim_ = 1.0 - smoothstep(-0.002, 0.007, edge);
      let on: f32 = max(k.x, k.y);
      // (Lit, a thin line_dhd, but never too thin to show.)
      let frame: f32 = 1.0 - past_dhd(edge, mix(0.0052, max(0.0024, 1.5 * fwidth(edge)), on));
      // Its symbol, upright for whoever faces it from its side; its shadow under it, crisp.
      let size: f32 = select(0.054, 0.081, v_key >= 0 && place.w > 0.3);
      let cell: vec2f = vec2f(f32(v_key % 8), f32(v_key / 8));
      let uv: vec2f = vec2f(q.x, -q.y - select(0.005, 0.0, place.w > 0.3)) / size + 0.5;
      let grid: vec2f = vec2f(8.0, 5.0);
      let low: vec2f = vec2f(dot(dh.u_from.xz, right), -dot(dh.u_from.xz, outward));
      let under: vec2f = uv + vec2f(low.x, -low.y) * 0.036;
      let at: vec2f = (cell + clamp(uv, vec2f(0.02), vec2f(0.98))) / grid;
      let atUnder: vec2f = (cell + clamp(under, vec2f(0.02), vec2f(0.98))) / grid;
      let ink: f32 = smoothstep(0.3, 0.7, lookHere_u_symbols(at).x);
      let dark: f32 = smoothstep(0.3, 0.7, lookHere_u_symbols(atUnder).x);
      c *= 1.0 + 0.07 * hash_dhd(seed + 5.0);
      c = mix(c, c * 1.45 + 0.03, k.w);
      c = mix(c, vec3f(0.06, 0.05, 0.05), 0.75 * dark * (1.0 - 0.8 * on));
      c = mix(c, mix(vec3f(0.709, 0.662, 0.581), vec3f(0.868, 0.838, 0.769), k.w), ink);
      c = mix(c, c * 1.5, 0.6 * frame * (1.0 - ink));
      let bright: f32 = max(ink, frame);
      c = mix(c, vec3f(0.0), bright * on);
      glow = bright * (mix(mix(COPPER, PEACH, 0.62), PEACH, ink) * k.x + mix(mix(BLUE, ICE, 0.4), ICE, ink) * k.y);
      halo = mix(0.6 * bright, 1.0, ink) * (ORANGE * k.x + BLUE * k.y);
    }
  } else if (v_part_dhd == 0) {
    c = vec3f(0.184, 0.168, 0.156) * grained;
    var lines: f32 = max(max(arc(p, vec2f(-0.575, -0.03), 0.085), arc(p, vec2f(-0.3, 0.62), 0.6)), max(arc(p, vec2f(-0.98, 0.42), 0.56), arc(p, vec2f(-0.2, -0.95), 0.62)));
    lines = max(lines, max(max(arc(p, vec2f(0.18, 0.78), 0.82), arc(p, vec2f(1.22, 0.62), 0.86)), max(arc(p, vec2f(0.31, 0.02), 0.215), arc(p, vec2f(0.9, -0.5), 0.6))));
    c = mix(c, vec3f(0.573, 0.522, 0.449), 0.8 * lines);
  } else if (v_part_dhd == 1) {
    c = vec3f(0.214, 0.195, 0.18) * grained;
    // Strokes cut across it, in pairs, a little aslant.
    let oval: vec2f = p / vec2f(0.656, select(0.600, 0.508, p.y > 0.0));
    let at0: f32 = 0.55 * (atan2(-oval.x, oval.y) + 0.16 * dot(normalize(p), n.xz));
    var strokes: f32 = max(max(line_dhd(at0 + 0.1, 0.0016), line_dhd(at0 + 0.14, 0.0016)), max(line_dhd(at0 + 0.21, 0.0016), line_dhd(at0 - 0.17, 0.0016)));
    strokes = max(strokes, max(max(line_dhd(at0 - 0.23, 0.0016), line_dhd(at0 - 0.86, 0.0016)), max(line_dhd(at0 + 0.84, 0.0016), line_dhd(at0 + 0.9, 0.0016))));
    c = mix(c, vec3f(0.484, 0.437, 0.377), 0.6 * strokes);
    body = c;
    // The small pattern round its foot: a band of close-set cuts, outside and below.
    let outside: f32 = dot(normalize(p), n.xz);
    // (It goes on along the arms, fading out towards their tips.)
    let foot: f32 = 1.0 - smoothstep(2.05, 2.5, abs(atan2(-oval.x, oval.y)));
    let low: f32 = past_dhd(outside, 0.0) * (1.0 - past_dhd(n.y, 0.02)) * foot;
    let about_: f32 = atan2(-oval.x, oval.y) * 22.0;
    let cut: f32 = max(line_dhd(fract(about_) - 0.5, 0.11), line_dhd(fract(about_ * 0.5 + 0.25) - 0.5, 0.05) * past_dhd(-n.y, 0.35));
    let fine: f32 = 1.0 - smoothstep(0.25, 0.6, fwidth(about_));
    c = mix(c, vec3f(0.088, 0.082, 0.076), low * (0.35 + 0.5 * cut * fine));
    c = mix(c, vec3f(0.088, 0.082, 0.076), 0.8 * line_dhd(n.y - 0.02, 0.03) * past_dhd(outside, 0.0) * foot);
  } else if (v_part_dhd == 7) {
    c = vec3f(0.188, 0.17, 0.157);
    // Curves engraved round it: where leaning planes cut it, its own.
    let id: f32 = f32(v_key);
    let tall: f32 = -dot(v_at, UP);
    let flat_: vec3f = v_at + UP * tall;
    let way: f32 = hash_dhd(id + 0.2) * 6.2832;
    let lean1: f32 = dot(flat_.xz, vec2f(cos(way), sin(way)));
    let lean2: f32 = dot(flat_.xz, vec2f(sin(way * 1.7), cos(way * 1.7)));
    var lines: f32 = max(line_dhd(tall - 0.590 + 1.5 * lean1 - 0.1 * hash_dhd(id), 0.0024), line_dhd(tall - 0.476 - 1.9 * lean2, 0.0024));
    lines = max(lines, line_dhd(tall - 0.656 - 0.9 * lean2 + 0.06, 0.0024));
    c = vec3f(0.215, 0.194, 0.178) * grained;
    c = mix(c, vec3f(0.607, 0.551, 0.47), 0.75 * lines);
    // (No shade painted on it, nor on the dish: what the light does there is the sun's maps' to say.)
  } else if (v_part_dhd == 8) {
    let tall: f32 = -dot(v_at, UP);
    c = mix(vec3f(0.049, 0.046, 0.043), vec3f(0.106, 0.097, 0.091), line_dhd(fract(tall * 26.0) - 0.5, 0.18));
  } else if (v_part_dhd == 9) {
    c = vec3f(0.053, 0.05, 0.047);
  } else if (v_part_dhd == 2) {
    // Its top nearly black between the keys, a lighter edge, dark walls.
    c = select(select(vec3f(0.076, 0.072, 0.069), vec3f(0.237, 0.218, 0.197), n.y > 0.3), vec3f(0.05, 0.048, 0.047), n.y > 0.97);
  } else if (v_part_dhd == 5) {
    // The pleats: nearly black.
    c = vec3f(0.235, 0.217, 0.200);
  } else if (v_part_dhd == 11) {
    // The band and its teeth, a dark line_dhd where the dome goes in; lit by the dome, blue when it is the next thing to press.
    c = mix(vec3f(0.045, 0.042, 0.04), vec3f(0.354, 0.329, 0.301), past_dhd(length(p), 0.1163));
    glow = 0.85 * BLUE * dh.u_dome.w;
    halo = 0.4 * glow;
  } else {
    // The dome: polished red stone; lit, red-orange round the lamp in it, seen through it.
    let up: f32 = clamp(n.y, 0.0, 1.0);
    c = vec3f(0.40, 0.132, 0.104);
    c *= 1.0 + 0.2 * dh.u_dome.z;
    let off: f32 = length(cross(LAMP - v_at, eye)) / 0.115;
    let ember: vec3f = mix(vec3f(0.4, 0.05, 0.018), vec3f(0.72, 0.17, 0.04), 1.0 - smoothstep(0.1, 0.75, off));
    var fire: vec3f = mix(vec3f(1.0, 0.27, 0.11), vec3f(1.0, 0.8, 0.24), 1.0 - smoothstep(0.36, 0.74, off));
    fire = mix(fire, vec3f(1.0, 0.98, 0.7), 1.0 - smoothstep(0.24, 0.54, off));
    fire *= mix(0.86, 1.0, smoothstep(0.0, 0.3, up));
    glow = mix(ember * dh.u_dome.x * 0.7, fire, dh.u_dome.y);
    halo = mix(ember * dh.u_dome.x * 0.25, vec3f(0.42, 0.13, 0.03), dh.u_dome.y);
    c *= 1.0 - max(0.55 * dh.u_dome.x, dh.u_dome.y);
    // The open gate in it, at the back.
    glow += vec3f(0.6, 0.6, 0.95) * min(1.0, 7.0 * dh.u_horizon.z) * smoothstep(0.9, 0.975, dot(reflect(-eye, n), normalize(dh.u_shine - vec3f(0.0, 0.5, 0.0))));
    glow += BLUE * dh.u_dome.w * (1.0 - past_dhd(up, 0.3));
  }
  if (dh.u_lights > 0.5) {
    o = vec4f(halo * (1.0 - 0.5 * dh.u_veil.w), 1.0);
    return;
  }
  let hollow_: f32 = select(select(select(0.0, 0.35, v_part_dhd == 9), 0.45, v_part_dhd == 0), 0.75, v_part_dhd == 4);
  // (What it keeps for good, kept.wgsl: its keys rubbed smooth where they are pressed, their signs hardly marked, none on its dome.)
  let to_: vec3f = fallsHere_().to;
  let half_: vec3f = normalize(transpose(mat3x3f(dh.u_put[0].xyz, dh.u_put[1].xyz, dh.u_put[2].xyz)) * (normalize(fr.u_eyeAt - v_world) + to_) + vec3f(1e-6)) * length(normalize(fr.u_eyeAt - v_world) + to_);
  let key_: bool = v_part_dhd == 3;
  let side_: vec3f = abs(n);
  var marked_: KeptAt_;
  marked_.at_ = v_at + 5.3;
  marked_.q = v_at.xy;
  marked_.h = half_.xy;
  if (side_.y > max(side_.x, side_.z)) {
    marked_.q = v_at.xz;
    marked_.h = half_.xz;
  } else if (side_.x > side_.z) {
    marked_.q = v_at.zy;
    marked_.h = half_.zy;
  }
  marked_.ways = 1.0;
  marked_.hollow = select(hollow_, 0.45, v_part_dhd == 2 || v_part_dhd == 5 || v_part_dhd == 11);
  marked_.edge = select(1.0, 0.014 * (1.0 - brim_), key_);
  marked_.touched = select(select(0.0, 0.5 * max(n.y, 0.0), v_part_dhd == 1), 1.0 - 0.6 * brim_, key_);
  marked_.wet = select(1.0 - side_.y, 0.0, key_);
  marked_.run = vec2f(v_at.x + v_at.z, v_at.y);
  let kept_: Kept_ = keptOn_(c, marked_, select(select(1.0, 0.3, v_part_dhd == 4), 0.0, v_part_dhd == 6), 0.7 * length(fwidth(v_world)));
  c = kept_.colour;
  c = standsIn_(c, v_world, normalize(mat3x3f(dh.u_put[0].xyz, dh.u_put[1].xyz, dh.u_put[2].xyz) * n), 0.25, hollow_, 0.7 * length(fwidth(v_world)), dh.u_foot, dh.u_aged);
  // (What its place lays on it, worn.wgsl: little on its keys, less on their signs, none on its dome when that is lit.)
  let takes_: f32 = select(select(select(1.0, 0.45, v_part_dhd == 3), 0.12, v_part_dhd == 4), 0.3 * (1.0 - min(1.0, dh.u_dome.x + dh.u_dome.y)), v_part_dhd == 6);
  // (What blows about stays along its keys' edges, between them and in its pleats.)
  let held_: f32 = select(max(0.5 * hollow_, 0.8 * brim_), 0.45, v_part_dhd == 2 || v_part_dhd == 5 || v_part_dhd == 11);
  let wears_: Wears_ = wornOn_(c, v_at * 1.5 + 5.3, n, (dh.u_put * vec4f(n, 0.0)).y, held_, v_world.y - dh.u_foot.w, wrn.cold.z, takes_, 1.05 * length(fwidth(v_world)));
  c = wears_.colour;
  // (Lit, a key, its symbol, the dome are of their lamp's colours by the day's light too; what glows is added below.)
  c = min(c + glow, vec3f(1.0));
  // (What it reflects: docs/real-sky-plan/05 phase 2.)
  c = reflects(c);
  // (Its light: the jumper's sum, metal.wgsl; painted to be lit by three tenths more than all there is, forms/src/dhd/told.rs.)
  let faces_: vec3f = normalize(mat3x3f(dh.u_put[0].xyz, dh.u_put[1].xyz, dh.u_put[2].xyz) * metalOut_(n, cast_ * (1.0 - 0.6 * wears_.over) * bronze.slope + wears_.slope));
  let open_: f32 = openAt(v_world, faces_) * v_shine_dhd.w;
  var seen: vec3f = metalLit_(fallsHere_(), v_world, fr.u_eyeAt, 1.3 * c, faces_, open_, 1.0 - 0.6 * hollow_, (select(1.6, 3.0, v_part_dhd == 6) + kept_.smoothed) * (1.0 - 0.85 * wears_.over));
  seen += fallsHere_().direct * (1.4 * c + 0.03) * (kept_.lit * open_ * step(0.0, dot(faces_, to_)) * (1.0 - wears_.over));
  // The open gate's light: a wide disc's, soft round every shape, and its sheen on the bronze where that mirrors it (the far keys; hardly any:
  // a blue key is the next one to press).
  if (body.x < 0.0) {
    body = c;
  }
  seen += dh.u_horizon * (2.4 * body * smoothstep(-0.3, 1.0, dot(n, dh.u_shine)) + select(0.7, 0.0, v_part_dhd == 6) * (0.25 + body) * smoothstep(0.66, 0.98, dot(reflect(-eye, n), dh.u_shine)));
  // The lit dome's light on what is round it, less and less.
  if (v_part_dhd != 6) {
    let way: vec3f = LAMP + vec3f(0.0, 0.05, 0.0) - v_at;
    // (As strong as the dome is bright.)
    let strong_: f32 = lampStrong_();
    seen += (c + 0.012) * vec3f(1.0, 0.41, 0.09) * strong_ * (0.12 * dh.u_dome.x + dh.u_dome.y) * exp(-max(0.0, length(way) - 0.1) * 8.0) * max(0.0, 0.35 + dot(n, normalize(way)));
  }
  seen += c * besideMetal_(v_world, faces_) * (1.0 - 0.6 * hollow_);
  seen += c * lampsFall_(v_world - fr.u_eyeAt, normalize(mat3x3f(dh.u_put[0].xyz, dh.u_put[1].xyz, dh.u_put[2].xyz) * n), 0.0, gateFalls_(v_world, normalize(mat3x3f(dh.u_put[0].xyz, dh.u_put[1].xyz, dh.u_put[2].xyz) * n)));
  let seen_: vec3f = asSeen(seen * v_shine_dhd.xyz + v_air_dhd.xyz);
  o = vec4f(dithered(seen_ + glows_(glow) * v_shine_dhd.xyz), 1.0);
}

var<private> o: vec4f;

