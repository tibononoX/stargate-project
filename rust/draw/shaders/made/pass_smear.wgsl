// Made from the game's shaders by tools/today/modules.mjs.
//! uses: horizon, made/blocks, made/flora

var<private> v_at: vec2f;

fn main_() {
  let q: vec2f = v_at * 2.0 - 1.0;
  let r: f32 = length(q);
  let disc: bool = blr.u_disc.w > 0.0;
  let way: vec2f = select((v_at - blr.u_grows.xy) * blr.u_grows.z, 0.5 * q / max(r, 0.04) * (blr.u_disc.x * smoothstep(0.0, 0.4, r) + blr.u_disc.y * pow(max(0.0, 1.0 - r), blr.u_disc.z) * smoothstep(0.0, 0.2, r)), disc);
  var sum: vec4f = vec4f(0.0);
  // (Its outline alone blurred: the rest as it is.)
  let still: bool = !disc && blr.u_soft <= 0.0 && blr.u_grows.z == 0.0;
  if (still) {
    sum = look_u_drawn(v_at, 0.0) * 24.0;
  } else {
    for (var i: i32 = 0; i < 24 + fr.u_zero; i++) {
      let k: f32 = (f32(i) + 0.5) / 24.0;
      let turn: f32 = f32(i) * 2.399963;
      var at: vec2f = v_at + way * (fract(f32(i) * 0.618034) - 0.5) + blr.u_soft * sqrt(k) * vec2f(cos(turn), sin(turn)) / blr.u_size;
      // (A disc goes on to its rim: nothing of what lies past it comes in.)
      if (disc) {
        let d: vec2f = at * 2.0 - 1.0;
        at = 0.5 + 0.5 * d * min(1.0, 0.985 / max(length(d), 0.001));
      }
      sum += look_u_drawn(at, 0.0);
    }
  }
  o = sum / 24.0;
  if (disc) {
    o *= 1.0 - smoothstep(1.0 - 3.0 / blr.u_size.x, 1.0, r);
  }
  if (blr.u_edge > 0.0) {
    // Its outline near, or not: most pixels are all inside, or all outside.
    var near: f32 = there_smear(look_u_drawn(v_at, 0.0));
    for (var i: i32 = 0; i < 12 + fr.u_zero; i++) {
      let turn: f32 = f32(i) * 2.399963;
      near += there_smear(look_u_drawn(v_at + blr.u_edge * select(0.5, 1.0, i < 8) * vec2f(cos(turn), sin(turn)) / blr.u_size, 0.0));
    }
    if (near > 0.0 && near < 12.99) {
      var wide: vec4f = vec4f(0.0);
      var inside: f32 = 0.0;
      for (var i: i32 = 0; i < 44 + fr.u_zero; i++) {
        let turn: f32 = f32(i) * 2.399963;
        let c: vec4f = look_u_drawn(v_at + way * (fract(f32(i) * 0.618034) - 0.5) + blr.u_edge * sqrt((f32(i) + 0.5) / 44.0) * vec2f(cos(turn), sin(turn)) / blr.u_size, 0.0);
        wide += c;
        inside += there_smear(c);
      }
      // (Going over into what is inside, which stays as it is.)
      o = mix(o, wide / 44.0, smoothstep(0.0, 0.3, 1.0 - inside / 44.0));
    }
  }
}

var<private> o: vec4f;
