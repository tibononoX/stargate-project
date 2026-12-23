//! uses: made/blocks, made/flora, made/strewn, things, stones/kinds

// A world's own stone painted (the plant maker's slice 5): as today's rocks are (`rockPaint`), by its kind's own grain, beds and skin in place of its
// world's one rock's; then what its way did to it. Its marks lie straight, down its sides or along its length: never round it in waves.
fn stonePaint_(kind: i32, at: vec3f, n: ptr<function, vec3f>, bed: f32, stone: vec3f, moss: vec3f, grows: vec2f, edge_: f32, light: f32, own: f32, px: f32, up: f32, shade: f32, foot: f32, cut: f32) -> vec3f {
  rockPx_ = px;
  let grain: vec4f = stoneTold_(kind, 2);
  let beds: vec4f = stoneTold_(kind, 3);
  let skin: vec4f = stoneTold_(kind, 5);
  let worn: vec4f = stoneTold_(kind, 6);
  // (Each stone elsewhere in the blocks; they lie aslant: on a flat side their cells would stand in rows.)
  let aslant: mat3x3f = mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  let else_: vec3f = 23.0 * vec3f(own, fract(own * 7.31), fract(own * 23.17));
  let q: vec3f = aslant * at + else_;
  let wide: vec4f = rockRelief(q, 1.5);
  let patches: vec4f = rockMarks(q, 1.3);
  let middle: vec4f = rockRelief(q, 4.1);
  let close: vec4f = rockRelief(q, 15.0);
  let broad: f32 = wide.x;
  let mid: f32 = middle.x;
  let fine: f32 = close.x;
  // Its stone: broad patches, warmer and cooler, here and there rusty.
  var c: vec3f = stone * (0.82 + grain.z * (0.26 * broad + 0.1 * mid) + 0.04 * fine);
  c *= mix(vec3f(1.05, 1.0, 0.93), vec3f(0.95, 1.0, 1.06), smoothstep(0.3, 0.7, patches.z));
  c = mix(c, c * vec3f(1.14, 0.93, 0.72), grain.w * 0.6 * smoothstep(0.55, 0.8, 0.6 * patches.w + 0.4 * mid));
  // Its beds: each its own tone, its edges as uneven as its grain, or straight where it is banded; between two, here and there, the crack it splits along.
  let bent: f32 = 1.0 - 0.75 * beds.w;
  let across: f32 = (bed + bent * (min(0.3, 0.6 * beds.x) * (broad - 0.5) + min(0.06, 0.3 * beds.x) * (mid - 0.5)) + min(0.012, 0.16 * beds.x) * (fine - 0.5)) / beds.x;
  let one_: f32 = floor(across);
  let in_: f32 = across - one_;
  c *= 1.0 + beds.y * cut * (1.0 - smoothstep(0.12, 0.4, px / beds.x)) * (rockNumber(vec2f(one_, floor(own * 97.0))) - 0.5);
  let runs: f32 = rockMarks(q + 1.9 * floor(across + 0.5), 2.3).z;
  let thin: f32 = 0.001 + 0.0075 * smoothstep(0.56, 0.85, runs) * (0.3 + 1.2 * fine);
  let crack: f32 = (1.0 - smoothstep(thin, thin + 0.003 + px, min(in_, 1.0 - in_) * beds.x)) * smoothstep(0.54, 0.68, runs) * (1.0 - smoothstep(0.012, 0.05, px)) * cut;
  c *= 1.0 - beds.z * crack;
  // Its crystals; its pits, where its fine relief is lowest.
  if (grain.x > 0.0) {
    let fleck: f32 = rockMarks(q, 46.0).y;
    c *= 1.0 + grain.x * (0.15 * smoothstep(0.7, 0.8, fleck) - 0.22 * (1.0 - smoothstep(0.2, 0.3, fleck)));
  }
  let pit: f32 = min(1.6, grain.y) * (1.0 - smoothstep(0.2, 0.3 + 0.08 * grain.y, fine));
  c *= 1.0 - 0.14 * pit;
  // Where it broke, paler, rubbed here and there.
  c = mix(c, c * 1.15 + 0.025, worn.y * edge_ * smoothstep(0.3, 0.62, 0.6 * mid + 0.4 * fine));
  // Its relief: uneven, as the light shows it; smooth where wind, water or ice polished it.
  let n0: vec3f = *n;
  let crumbled: f32 = (0.3 + 0.7 * smoothstep(0.42, 0.68, patches.w)) * (1.0 - 0.75 * stoneTold_(kind, 4).w);
  var climb: vec3f = (0.34 * (wide.yzw - 0.5) + crumbled * (0.36 * (middle.yzw - 0.5) + (0.5 + 0.5 * pit) * (close.yzw - 0.5))) * 0.96;
  climb = climb * aslant;
  // Dissolved by rain, straight furrows down its sides and pans on its tops; water's dark streaks down them.
  let down: vec3f = vec3f(1.0, 0.14, 1.0) * at + else_;
  if (skin.w > 0.01) {
    let furrow: vec4f = rockRelief(down, 7.0);
    let side: f32 = smoothstep(-0.1, 0.25, up);
    climb += skin.w * side * 0.9 * (furrow.yzw - 0.5) * vec3f(1.0, 0.14, 1.0);
    c *= 1.0 - 0.2 * skin.w * side * (1.0 - smoothstep(0.3, 0.55, furrow.x));
  }
  if (skin.z > 0.01) {
    let run: f32 = rockRelief(vec3f(1.0, 0.07, 1.0) * at + else_, 5.0).x;
    c *= 1.0 - 0.42 * skin.z * smoothstep(0.52, 0.7, run) * (1.0 - smoothstep(0.35, 0.8, up)) * (0.7 + 0.6 * mid);
  }
  // Scratched by ice along its length, all one way.
  if (worn.x > 0.01) {
    let lines: vec4f = rockRelief(vec3f(0.05, 1.0, 1.0) * at + else_, 26.0);
    let some: f32 = worn.x * smoothstep(0.35, 0.6, patches.x + 0.35) * (1.0 - smoothstep(0.012, 0.04, px));
    climb += some * 0.5 * (lines.yzw - 0.5) * vec3f(0.0, 1.0, 1.0);
    c *= 1.0 + some * 0.16 * (smoothstep(0.55, 0.75, lines.x) - smoothstep(0.45, 0.25, lines.x));
  }
  *n = normalize((*n) - climb + (*n) * dot((*n), climb));
  // A desert's dark skin, on what sees the sky.
  c = mix(c, c * vec3f(0.62, 0.52, 0.45), skin.x * smoothstep(-0.2, 0.5, up + 0.9 * (broad - 0.5)));
  // Its foot, stained by its soil, or white with its ground's salt.
  let low: f32 = 1.0 - smoothstep(0.0, 0.15, foot + 0.12 * (mid - 0.5));
  c = mix(c, c * vec3f(0.74, 0.68, 0.57), 0.65 * low * (1.0 - skin.y));
  c = mix(c, vec3f(0.78, 0.75, 0.69), 0.55 * skin.y * low * smoothstep(0.35, 0.65, fine + 0.3 * mid));
  // Lichens: round crusts in companies, of its rock's two colours, the second rarer, most where the light is.
  let crusty: f32 = grows.y * worn.z;
  if (crusty > 0.01) {
    let often: f32 = crusty * smoothstep(0.34, 0.66, patches.w) * (0.85 + 0.15 * up);
    let spot: f32 = max(rockMarks(q, 15.0).x, rockMarks(q + 3.7, 34.0).x) + 0.55 * (fine - 0.5) + 0.25 * (mid - 0.5);
    let crust: f32 = smoothstep(0.0, 0.12, spot - 1.02 + 0.62 * often);
    c = mix(c, mix(stoneTold_(kind, 7).xyz, stoneTold_(kind, 8).xyz, smoothstep(0.68, 0.71, patches.z)) * (0.45 + 0.6 * dot(stone, vec3f(0.34))), 0.55 * crust);
  }
  // Moss: on its tops, in its hollows, on its shaded side; its edge ragged.
  let much: f32 = grows.x * worn.w;
  let tufts: f32 = 0.6 * mid + 0.4 * fine;
  rockMoss_ = 0.82 * up + 0.26 * shade + 0.6 * (1.0 - light) + 0.55 * (tufts - 0.5) + 0.75 * (broad - 0.5);
  let grown: f32 = mossOn(rockMoss_, much);
  if (grown > 0.0) {
    c = mix(c, moss * (0.68 + 0.24 * tufts + 0.18 * smoothstep(0.05, 0.5, rockMoss_ - 1.1 + 0.95 * much)), 0.95 * grown);
    *n = normalize(mix((*n), n0, 0.4 * grown));
  }
  return c;
}
// Its own colour before all that: its rock's as written, or its world's rock's, made its own; on a flow and its ash the flow's (as `tintOf`).
fn stoneColour_(kind: i32) -> vec3f {
  let c: vec4f = stoneTold_(kind, 1);
  return c.xyz * select(vec3f(1.0), fr.u_rock, c.w > 0.5);
}
