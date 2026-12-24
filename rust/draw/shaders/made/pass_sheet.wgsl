// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls, falls/shade, glows, horizon, made/blocks, made/flora, made/globe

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
    // (Water lit as it lies there: its own colours by the day's light that falls on it, a little of the sky mirrored, more of it aslant; and what it glows.)
    let its_: vec3f = clamp(c.xyz / c.w, vec3f(0.0), vec3f(1.0));
    let p_: vec2f = 2.0 * v_unit - 1.0;
    let at_: vec3f = vec3f(p_ * 2.6005 + vec2f(0.0, sht.u_centre), 0.0);
    let to_: vec3f = fr.u_eyeAt - at_;
    let n_: vec3f = vec3f(0.0, 0.0, select(-1.0, 1.0, to_.z > 0.0));
    let falls_: Falls_ = fallsHere_();
    let sun_: f32 = max(dot(n_, falls_.to), 0.0);
    var lit_: vec3f = falls_.ambient + 0.5 * falls_.ground;
    if (sun_ > 0.0) {
      lit_ += falls_.direct * sun_ * openAt(at_, n_) * v_shine_sheet.w;
    }
    let mirrors_: f32 = 0.02 + 0.98 * pow(1.0 - clamp(abs(to_.z) / max(length(to_), 1e-3), 0.0, 1.0), 5.0);
    let light_: vec3f = mix(reflects(its_) * lit_, falls_.ambient, mirrors_);
    let much_: f32 = clamp(c.w * sht.u_gain * sht.u_solid, 0.0, 1.0);
    // (What it glows, past the rods: it is far brighter than they see by, whatever the night's own light.)
    let glows: vec3f = glows_(its_, HORIZON_PAINTED_, HORIZON_CD_) * v_shine_sheet.xyz;
    o = vec4f(dithered(asSeen(light_ * v_shine_sheet.xyz + v_air_sheet.xyz) + glows) * much_, much_);
    return;
  }
  o = clamp(vec4f(mix(c.xyz, airSeen(v_air_sheet, v_shine_sheet.xyz) * c.w, 0.5 * v_air_sheet.w), c.w) * sht.u_gain * sht.u_solid, vec4f(0.0), vec4f(1.0));
}

var<private> o: vec4f;
// (Its light goes out with no noise: what tells it where, asked by `dithered`, is never read.)
var<private> gl_FragCoord: vec4f;
