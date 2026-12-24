//! uses: bound, made/blocks, made/strewn, stones/faced, stones/grown, stones/kinds

// A world's own stone painted (docs/plant-maker-plan/23-rocks-painted-better.md): its rock's picture (stones/faced); then what its way did to it, its marks straight,
// down its sides or along its length; then what grows on it (stones/grown). `n` its way out, bent by its relief; `stone` its own colour; `grows` how much
// moss and how much of its lichens it bears there; `edge_` how much of an edge it is, `light` how light it is there, `own` a number of its own, `px` how wide a pixel is
// on it, m; `up` how much it faces up, `shade` how much away from its star; `foot` how high over its ground.
fn stoneDressed_(kind: i32, layer: i32, o: On_, n: ptr<function, vec3f>, stone: vec3f, grows: vec2f, edge_: f32, light: f32, own: f32, px: f32, up: f32, shade: f32, foot: f32) -> vec3f {
  rockPx_ = px;
  let skin: vec4f = stoneTold_(kind, 5);
  let worn: vec4f = stoneTold_(kind, 6);
  // (Each stone elsewhere in the blocks; they lie aslant: on a flat side their cells would stand in rows.)
  let aslant: mat3x3f = mat3x3f(0.0, 0.8, 0.6, -0.8, 0.36, -0.48, -0.6, -0.48, 0.64);
  let else_: vec3f = 23.0 * vec3f(own, fract(own * 7.31), fract(own * 23.17));
  let q: vec3f = aslant * o.at + else_;
  let wide: vec4f = rockRelief(q, 1.5);
  let patches: vec4f = rockMarks(q, 1.3);
  let mid: f32 = rockRelief(q, 4.1).x;
  let close: vec4f = rockRelief(q, 15.0);
  let broad: f32 = wide.x;
  let n0: vec3f = *n;
  let s: Faced_ = facedStone_(kind, layer, o, n0, stone, own, edge_, worn.y, wide);
  var c: vec3f = s.colour;
  var climb: vec3f = s.climb;
  // Dissolved by rain, straight furrows down its sides and pans on its tops; water's dark streaks down them.
  if (skin.w > 0.01) {
    let furrow: vec4f = rockRelief(vec3f(1.0, 0.14, 1.0) * o.at + else_, 7.0);
    let side: f32 = smoothstep(-0.1, 0.25, up);
    climb += skin.w * side * 0.9 * (furrow.yzw - 0.5) * vec3f(1.0, 0.14, 1.0);
    c *= 1.0 - 0.2 * skin.w * side * (1.0 - smoothstep(0.3, 0.55, furrow.x));
  }
  if (skin.z > 0.01) {
    let run: f32 = rockRelief(vec3f(1.0, 0.07, 1.0) * o.at + else_, 5.0).x;
    c *= 1.0 - 0.42 * skin.z * smoothstep(0.52, 0.7, run) * (1.0 - smoothstep(0.35, 0.8, up)) * (0.7 + 0.6 * mid);
  }
  // Scratched by ice along its length, all one way.
  if (worn.x > 0.01) {
    let lines: vec4f = rockRelief(vec3f(0.05, 1.0, 1.0) * o.at + else_, 26.0);
    let some: f32 = worn.x * smoothstep(0.35, 0.6, patches.x + 0.35) * (1.0 - smoothstep(0.012, 0.04, px));
    climb += some * 0.5 * (lines.yzw - 0.5) * vec3f(0.0, 1.0, 1.0);
    c *= 1.0 + some * 0.16 * (smoothstep(0.55, 0.75, lines.x) - smoothstep(0.45, 0.25, lines.x));
  }
  *n = normalize(n0 - climb + n0 * dot(n0, climb));
  // A desert's dark skin, on what sees the sky.
  c = mix(c, c * vec3f(0.62, 0.52, 0.45), skin.x * smoothstep(-0.2, 0.5, up + 0.9 * (broad - 0.5)));
  // Its foot, stained a little by its soil (its ground itself lies over it: stones/seated), or white with its ground's salt.
  let low: f32 = 1.0 - smoothstep(0.0, 0.15, foot + 0.12 * (mid - 0.5));
  c = mix(c, c * vec3f(0.74, 0.68, 0.57), 0.3 * low * (1.0 - skin.y));
  c = mix(c, vec3f(0.78, 0.75, 0.69), 0.55 * skin.y * low * smoothstep(0.35, 0.65, close.x + 0.3 * mid));
  // What grows on it: moss on its tops, in its hollows, on its shaded side (`rockMoss_`: how ready it is for it, kept with its pictures for afar).
  rockMoss_ = 0.82 * up + 0.26 * shade + 0.6 * (1.0 - light) + 0.33 * (mid - 0.5) + 0.22 * (close.x - 0.5) + 0.75 * (broad - 0.5);
  let crusts: f32 = grows.y * worn.z;
  let much: f32 = grows.x * worn.w;
  if (crusts > 0.01) { c = crusted_(kind, c, o, n, stone, crusts, patches.zw, up, own); }
  if (much > 0.01) { c = mossed_(kind, c, o, n, n0, much, q, close, rockMoss_, vec3f(light, up, shade), own); }
  return c;
}
