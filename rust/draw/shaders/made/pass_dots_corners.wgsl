// Made from the game's shaders by tools/today/modules.mjs.
//! uses: afar, bound, carries, dots, falls, falls/airs, falls/lamps, falls/leaves, glowed, made/airFar, made/blocks, made/crowns, made/dots, made/flora, made/globe, relief, shaped, snowed, wood_ends, world

fn main_() {
  gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
  v_px = 1.0;
  v_its = vec4u(0u);
  v_light = vec4u(0u);
  v_group = vec2u(0u);
  let kind: i32 = i32(a_which + 0.5);
  let layer_: i32 = i32(fa.u_pool[kind].x);
  if (layer_ < 0) {
    gl_Position = vec4f(2.0, 2.0, 2.0, 1.0);
    return;
  }
  let sphere: vec4f = fa.u_spheres[kind];
  let own: vec3f = a_how.xyz;
  let size: f32 = a_place.w;
  var centre: vec3f = a_place.xyz + stood_(sphere.xyz, own.x) * size;
  var r: f32 = sphere.w * size;
  var toward: vec3f = fr.u_eyeAt - centre;
  var off: f32 = length(toward);
  toward /= off;
  // (Gathered far off: left by its own chance, standing for its neighbours, drawn as a group of its wood's trees, or not at all: forestGroups.ts.)
  let far_: f32 = off * fa.u_zoom / size;
  let big_: f32 = size * seenBig(sphere.w);
  if (!leftNow(far_, own.z, fract(own.z * 91.7 + own.y * 13.1), off * fa.u_zoom / big_)) {
    return;
  }
  var t1_: i32;
  if (off * fa.u_zoom / big_ < 400.0) {
    t1_ = -1;
  } else {
    t1_ = groupNow(far_, fract(own.z * 91.7 + own.y * 13.1));
  }
  let group_: i32 = t1_;
  if (group_ >= 0) {
    centre = a_place.xyz + vec3f(0.0, 8.0 * size, 0.0);
    r = GROUP_REACH[group_] * size;
    toward = fr.u_eyeAt - centre;
    off = length(toward);
    toward /= off;
  }
  // Its share of the dither: from where its impostor gives way (where its impostor would begin, with no full pictures of it now); as its block came; gone
  // by degrees as the ground is painted in its stead.
  let from_: f32 = select(clamp((off * fa.u_zoom / big_ - 400.0) / 80.0, 0.0, 1.0), pictured_(off * fa.u_zoom / big_, fa.u_models), fa.u_pool[kind].y < 0.0);
  let to: f32 = 1.0 - treeEnds_(off, fa.u_reach, own.yz);
  let clip: vec4f = dr.u_see * vec4f(centre - fr.u_eyeAt, 1.0);
  let px: f32 = 2.0 * r * 900.0 / fa.u_zoom / max(clip.w, 0.01);
  // (Out of the view: none of the rest is worked out.)
  let edge: vec2f = clip.w + 2.0 * px / dts.u_window * clip.w;
  if (min(from_, to) <= 0.0 || clip.w <= 0.0 || any((abs(clip.xy) > edge))) {
    return;
  }
  gl_Position = clip;
  v_px = max(1.0, px);
  // The picture of it the eye's way is nearest, and the way that one's up lies on the screen.
  let local: vec3f = inward_(toward, own.x);
  let cell: vec2f = floor((octOf_dots(local) * 0.5 + 0.5) * 11.0 + 0.5);
  var d: vec3f = wayOf(-1.0 + 2.0 * cell / 11.0);
  var right: vec3f;
  var up: vec3f;
  frameOf(d, &right, &up);
  // (A group's picture: its wood's cover's, its size's, the nearest of their heights, one of its variants; the frame the group's way, in the world's.)
  // (The next height's picture taken by each at its own angle, a little apart, not by all along one ring under the eye.)
  let view_: i32 = i32(clamp(clamp(toward.y, 0.0, 1.0) * 3.0 + 0.6 * (fract(own.y * 23.3) - 0.5), 0.0, 3.0) + 0.5);
  var index_: u32 = 0u;
  if (group_ >= 0) {
    let sinV: f32 = f32(view_) / 3.0;
    let h_: vec2f = select(normalize(toward.xz), vec2f(0.0, 1.0), length(toward.xz) < 1e-4);
    d = vec3f(h_.x * sqrt(1.0 - sinV * sinV), sinV, h_.y * sqrt(1.0 - sinV * sinV));
    // (From straight above too, by the eye's way over the ground, as its picture lies on the screen.)
    right = vec3f(h_.y, 0.0, -h_.x);
    up = cross(d, right);
    let cover_: i32 = GROUP_COVER[(i32(a_ground.w + 0.5) >> 1u) * 31 + kind / 7];
    let led_: i32 = CONIFER_OF[kind / 7];
    index_ = u32((((cover_ * 2 + led_) * 3 + group_) * 4 + view_) * 2 + i32(fract(own.y * 7.7) * 2.0));
  }
  var side: vec3f = cross(vec3f(0.0, 1.0, 0.0), toward);
  side = select(normalize(side), vec3f(1.0, 0.0, 0.0), length(side) < 1e-4);
  let tip: vec4f = dr.u_see * vec4f(centre + cross(toward, side) * r - fr.u_eyeAt, 1.0);
  var lies: vec2f = (tip.xy / tip.w - clip.xy / clip.w) * dts.u_window;
  lies = select(normalize(lies), vec2f(0.0, 1.0), length(lies) < 1e-4);
  let small: f32 = clamp(log2(select(32.0, 64.0, group_ >= 0) / max(px, 1.0)) - 0.5, 0.0, 5.0);
  var t2_: vec3f;
  if (group_ >= 0) {
    t2_ = fr.u_sunTo;
  } else {
    t2_ = inward_(fr.u_sunTo, own.x);
  }
  var sun: vec3f = t2_;
  sun = vec3f(dot(sun, right), dot(sun, up), dot(sun, d));
  // (Its leaves' colour now, its wood's and its own tint: its year, treeYear.ts.)
  var look_: vec4f = fa.u_looks[kind / 7 * 2 + (i32(a_ground.w + 0.5) & 1)];
  // (The dead: none, ever.)
  if (kind % 7 >= 5) {
    look_.w = 0.0;
  }
  // (A group's: each pixel's kind tells its own.)
  if (group_ >= 0) {
    v_group = vec2u((1u | (u32(view_) << 1u)) | (u32((i32(a_ground.w + 0.5) & 1)) << 3u), 0u);
  }
  v_its = vec4u(((select((u32(cell.x) | (u32(cell.y) << 4u)) | (u32(layer_) << 8u), index_, group_ >= 0) | (u32(small * 25.4 + 0.5) << 16u)) | (u32(min(from_, to) * 255.0 + 0.5) << 23u)) | select(0u, 1u << 31u, sun.z < 0.0), pack2x16snorm(lies), pack2x16snorm(sun.xy), in30(look_.xyz));
  // Its light, a white leaf's whose face is turned a little up: wholly in the shade, then in the sun, turned from it and to it.
  let with_: Carries_ = carries_(centre);
  v_air_dots = with_.air;
  v_shine_dots = with_.shine;
  let behind: f32 = max(-dot(toward, fr.u_sunTo), 0.0);
  let falls_: Falls_ = fallsHere_();
  var shade: vec3f = litLight(falls_, vec3f(own.y), 0.0, 0.5, 1.0, 1.0, behind, 0.0);
  let from__: vec3f = litLight(falls_, vec3f(own.y), 0.0, 0.5, 1.0, 1.0, behind, v_shine_dots.w);
  var more: vec3f = litLight(falls_, vec3f(own.y), 1.0, 0.5, 1.0, 1.0, behind, v_shine_dots.w) - from__;
  let always: f32 = dot(from__ - shade, vec3f(1.0)) / max(dot(more, vec3f(1.0)), 1e-5);
  // (The place's lamps on it, as on a near tree's leaves, its side to the eye: lamps.ts.)
  shade += lampsFall_(centre - fr.u_eyeAt, normalize(fr.u_eyeAt - centre), 0.6, gateFalls_(centre, normalize(fr.u_eyeAt - centre)));
  // (How deep its neighbours' shade begins is by its own chance: by its place among those left where they thin out, or those left, the lowest chances, stand
  // all in the shade. A group's many trees: the share of them the sun reaches.)
  var line: f32 = ((fa.u_pool[kind].z - sphere.y) * size - shadeUnder(a_ground.xyz, a_how.w, min(own.z * standsFor(far_), 1.0))) / r;
  if (group_ >= 0) {
    line = 2.5 * woodLit_(steepOn(a_ground.xyz, fr.u_sunTo), a_how.w) - 1.5;
  }
  // The air before it, as the land's: what it leaves of the light by colour, what it adds of its own (glsl.ts airAt), before the eye's curve.
  var left: vec3f = v_shine_dots.xyz;
  var added: vec3f = v_air_dots.xyz;
  let g: f32 = fr.u_globe.x;
  if (g > 0.0) {
    var through: vec3f;
    var shines: vec3f;
    let lean_: f32 = (select(-1.0, 1.0, (1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y)) >= 0.0) * mix(1.0, 1.7, abs((1.0 - 2.0 * smoothstep(0.25 * fr.u_airs.z, fr.u_airs.z, fr.u_globe.y)))));
    landInAir_(-toward, 0.0, off / world_.R_, 8, lean_, vec3f(0.0), 400.0, 1);
    airLight(fr.u_frame[1] * (1.0 + fr.u_globe.y), fr.u_frame * -toward, 0.0, off / world_.R_, 8, lean_, &through, &shines);
    shines *= fr.u_globe.z;
    // (As the land's: the air's colour as it is, its light laid over; no more dimmed as the 2D's land was for an eye used to the day, docs/real-sky-plan/05
    // phase 3.)
    left = mix(left, through, g);
    added = mix(added, shines, g);
  }
  // (What it glows by night, on the whole: with the air's own light, over all of it. The dead have no leaf that does.)
  let glows_: vec4f = fa.u_glows[kind / 7 * 2 + (i32(a_ground.w + 0.5) & 1)];
  if (glows_.w > 0.0) {
    let lights_: vec3f = glows_.xyz * left * (fract(glows_.w) * look_.w * glowOwn_(own.y) * glowNow_(glowChance_(own.y)));
    added += lights_;
    // (How much of that light is its own, and a number of its own: its lights one by one, at its pixels.)
    let part_: f32 = dot(lights_, vec3f(0.2126, 0.7152, 0.0722)) / max(dot(added, vec3f(0.2126, 0.7152, 0.0722)), 1e-9);
    v_group.x |= (u32(clamp(part_, 0.0, 1.0) * 255.0 + 0.5) << 16u) | (u32(fract(own.y * 97.3 + own.x * 13.7) * 255.0) << 24u);
  }
  // (The eye's curve worked out once a dot, at its crown's mean light, not at each of its pixels (a far tree is a few of them; at each, twice the
  // trees' time): what its leaves reflect on the whole, as its crowns are seen from afar (canopy.ts), its light as the eye sees it on that, 0 to 1
  // as in30 holds it (the light itself is up to some ten times that): docs/real-sky-plan/05 phase 2.)
  // (Its pictures' mean colour, its firs' or its broadleaves' (canopy.ts crownsOf, from the eye a little up), times its leaves' tint now, as many of
  // them as are on it, its bare branches seen through the rest (its year, treeYear.ts): what it reflects on the whole. An estimate of a dark crown had
  // made every far tree glow, the curve's share over it, 2026-12-14.)
  // (Its snow, told its pixels in eight bits; on the whole some quarter of it is white.)
  let snowy_: f32 = snowOnTree_(own.x, (i32(a_ground.w + 0.5) & 1) == 1);
  v_group.x |= u32(snowy_ * 255.0 + 0.5) << 8u;
  let bright_: f32 = max(dot(reflects(mix(mix(vec3f(0.17, 0.15, 0.13), dts.u_kindTones[kind / 7].xyz * look_.xyz, look_.w), snowOver_(), 0.25 * snowy_)), vec3f(0.2126, 0.7152, 0.0722)), 1e-4);
  // (Its light through the air, the air's own with it: the curve's share at their mean.)
  let mean_: f32 = bright_ * dot((shade + 0.5 * more) * left, vec3f(0.2126, 0.7152, 0.0722)) + dot(added, vec3f(0.2126, 0.7152, 0.0722));
  // (The eye's curve linear here, as at the crown's mean; the screen's encoding, which bends each colour apart, at each pixel.)
  let curve_: f32 = (1.0 - exp(-mean_)) / max(mean_, 1e-6);
  let seenAs_: f32 = bright_ * curve_;
  shade *= seenAs_;
  more *= seenAs_;
  added *= curve_;
  v_group.y = bitcast<u32>(1.0 / curve_);
  v_tone = 1.0 / bright_;
  // (A group's picture has the brightest of its trees' tops in front, more so the higher the eye: its light held to its trees' own when each is drawn alone.)
  if (group_ >= 0) {
    v_tone *= select(0.96, 0.87, view_ == 3);
  }
  // (The eye's night sight at its mean light, as asSeen has it at each pixel of all else: its colours going to a blue-grey in the dark. Left out
  // with the curve, the far trees stayed green in the moonlight, 2026-12-14.)
  let cd_: f32 = select(1e9, mean_ * fr.u_adapted.y + lampSeen_, fr.u_adapted.y > 0.0);
  v_rods = select(0.0, 0.85 * (1.0 - smoothstep(-2.5, 0.5, log(max(cd_, 1e-9)) * 0.4342945)), cd_ < 3.1623);
  v_light = vec4u(in30(shade * left), in30(more * left), in30(added), ((u32(clamp((line + 1.5) / 2.5, 0.0, 1.0) * 255.0 + 0.5) | (u32(clamp(0.5 * always, 0.0, 1.0) * 255.0 + 0.5) << 8u)) | (u32(kind / 7 * 2 + (i32(a_ground.w + 0.5) & 1)) << 16u)) | (u32(look_.w * 255.0 + 0.5) << 24u));
}

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_ground: vec4f;

var<private> a_which: f32;

// (Thinned and gathered by degrees, not at a step: a tree past its own chance's reach fades (v_kept) over FADES_ octaves of how many it stands for; one
// going from a level of groups to the next is drawn at both over a band of picks (v_upper), its upper level by a square of its own (a_copy 1), each as
// much as it covers (the wrapper). Those left, in part, stand for as many more as the fading keeps back; as many at the upper level as keep the wood's
// cover, over every pick. FADES_ is the tiles' too: desk/src/afield.rs FADES.)
var<private> a_copy: f32;
