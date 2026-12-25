// Made from the game's shaders by tools/today/modules.mjs.
//! uses: glows, horizon, made/blocks, made/flora, made/globe

fn main_() {
  var c: vec4f = lookHere_u_disc_(v_unit);
  if (c.w < 0.004) {
    discard;
  }
  // (At the ring, still the surface it comes from.)
  if (sht.u_whirl.y > 0.0) {
    let w: vec4f = whirled(v_st);
    let much: f32 = smoothstep(0.0, 0.35, sht.u_whirl.y);
    let t1_: vec3f = mix(c.xyz, w.xyz * c.w, much * smoothstep(0.0, 0.16, 1.0 - v_st.x));
    c.x = t1_.x;
    c.y = t1_.y;
    c.z = t1_.z;
    c *= mix(1.0, w.w, much);
    if (c.w < 0.02) {
      discard;
    }
  }
  let t2_: vec3f = min(c.xyz * (1.0 + v_lit), vec3f(c.w));
  c.x = t2_.x;
  c.y = t2_.y;
  c.z = t2_.z;
  if (inLight()) {
    // (Its own light, never lit from outside (docs/LOOK_RULES.md); past the rods: it is far brighter than they see by, whatever the night's own light.)
    let its_: vec3f = clamp(c.xyz / c.w, vec3f(0.0), vec3f(1.0));
    let much_: f32 = wholly_(clamp(c.w * sht.u_gain * sht.u_solid, 0.0, 1.0));
    o = vec4f(dithered(asSeen(v_air_sheet.xyz) + glows_(its_) * v_shine_sheet.xyz) * much_, much_);
    return;
  }
  o = clamp(vec4f(mix(c.xyz, airSeen(v_air_sheet, v_shine_sheet.xyz) * c.w, 0.5 * v_air_sheet.w), c.w) * sht.u_gain * sht.u_solid, vec4f(0.0), vec4f(1.0));
}

var<private> o: vec4f;
// (Its light goes out with no noise: what tells it where, asked by `dithered`, is never read.)
var<private> gl_FragCoord: vec4f;
