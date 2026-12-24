// Made from the game's shaders by tools/today/modules.mjs.
//! uses: carries, horizon, made/blocks, made/flora

fn main_() {
  // (Its last points round it are its first, to the last bit: worked out apart, they left a crack where they meet.)
  let turn: f32 = fract(a_st.y) * 6.2831853;
  var p: vec2f = a_st.x * vec2f(cos(turn), sin(turn));
  v_unit = 0.5 + 0.5 * p;
  // (Worked out here and a little above, for their light: one loop, so that it is compiled once.)
  var high: f32 = 0.0;
  var above: f32 = 0.0;
  var bend: vec2f = vec2f(0.0);
  for (var k: i32 = 0; k < 2 + fr.u_zero; k++) {
    var moved: vec2f;
    let h: f32 = waved(p + vec2f(0.0, 0.02 * f32(k)), &moved);
    if (k == 0) {
      high = h;
      bend = moved;
    } else {
      above = h;
    }
  }
  // (Their sides that face up a little lighter, those that face down darker; its calm water's are, in its picture.)
  v_lit = select(0.0, clamp(0.35 * (high - above) / 0.02, -0.2, 0.2), sht.u_ripple.x > 0.0);
  // Its calm water's waves, as they are drawn on it: the height whose slope tilts its glints, where they are (the owner's request, 2026-12-10).
  if (sht.u_calm.x > 0.0) {
    let r: f32 = length(p);
    high += sht.u_calm.x * calmWater_sheet(p + bend, r, p / max(r, 0.04), sht.u_calm.y, phaseAt_sheet(p)).w * (1.0 - smoothstep(0.86, 1.0, r));
  }
  v_st = a_st;
  var out_: f32 = 0.0;
  if (sht.u_whirl.y > 0.0) {
    // A funnel to a point, swollen and pinched along it, its tail winding about.
    let f: f32 = 1.0 - a_st.x;
    // (Or a smooth wide cone, then a long neck.)
    let soft: f32 = sht.u_whirled.w;
    out_ = sht.u_whirl.x * mix(pow(f, 1.15), 0.56 * f + 0.44 * pow(f, 6.0), soft);
    let wind: f32 = 4.2 * f - 5.0 * sht.u_whirl.w;
    p *= 1.0 + sht.u_whirl.y * smoothstep(0.0, 0.3, f) * mix(1.0, 0.3, soft) * (0.2 * sin(10.0 * f - 4.0 * sht.u_whirl.w) + 0.25 * f + 0.3 * (noise_sheet(vec3f(p * 3.2, 5.0 * f - 1.6 * sht.u_whirl.w)) - 0.5));
    p += sht.u_whirl.z * f * f * vec2f(cos(wind), sin(wind));
  }
  v_world = vec3f(p * 2.6005 + vec2f(0.0, sht.u_centre), (bentAt(a_st.x, sht.u_bent) + high - out_) * 2.6005);
  let with_: Carries_ = carries_(v_world, 30.0);
  v_air_sheet = with_.air;
  v_shine_sheet = with_.shine;
  gl_Position = seen_sheet(v_world);
}

// From its middle to the ring, round it in turns.
var<private> a_st: vec2f;
