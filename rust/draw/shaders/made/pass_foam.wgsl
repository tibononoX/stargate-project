// Made from the game's shaders by tools/today/modules.mjs.
//! uses: horizon, lattice, made/crowns, made/fire, made/flora

fn main_() {
  let p: vec2f = v_p_foam;
  let r: f32 = length(p);
  let edge: f32 = 1.0 - smoothstep(1.0 - fom.u_px * 1.5, 1.0, r);
  if (edge <= 0.0) {
    discard;
  }
  let q: vec2f = p * fom.u_patch + fom.u_seed * 40.0;
  let whitest: vec3f = mix(vec3f(0.60, 0.79, 0.98), vec3f(0.97, 0.99, 1.0), fom.u_form.z);
  let fringe: vec3f = mix(mix(vec3f(0.60, 0.79, 0.98), vec3f(0.82, 0.92, 1.0), fom.u_form.z), vec3f(0.10, 0.42, 0.96), fom.u_azure);
  var there: f32 = 1.0;
  var halo: f32 = 0.0;
  var fleck: vec4f = vec4f(0.0);
  if (fom.u_mask.x < 3.0) {
    let rag: f32 = torn(vec3f(q, fom.u_time * 0.5 * fom.u_churn), 0.72);
    let m: vec2f = p - fom.u_middle;
    let sided: vec2f = vec2f(dot(m, fom.u_side), fom.u_long * dot(m, vec2f(-fom.u_side.y, fom.u_side.x)));
    let d: f32 = fom.u_mask.x + fom.u_mask.y * length(sided) + fom.u_mask.z * dot(p, fom.u_side) + fom.u_mask.w * 2.0 * rag;
    // (None of it yet while its flecks come.)
    there = smoothstep(-fom.u_form.y, fom.u_form.y, d - 0.5 * (1.0 - fom.u_fleck.w));
    // (As it forms, a soft white glow ahead of it, going over into it.)
    halo = smoothstep(-max(0.05, fom.u_form.x) * mix(0.62, 0.34, fom.u_azure), 0.0, d) * min(1.0, fom.u_form.x);
    halo *= mix(0.35 + 0.65 * halo, 0.8 * halo, fom.u_azure);
    // The flecks, in clusters. As it forms they close in from the ring to the middle, as the white does after them (the owner's rule);
    // as it goes, many near it, fewer further off.
    let front: f32 = mix(1.12, -0.1 - 0.5 * fom.u_fleck.y, fom.u_fleck.w);
    let come: f32 = select(smoothstep(front, front + fom.u_fleck.y, select(length(vec2f(sided.x, sided.y * fom.u_fleckLong / fom.u_long)) + 0.35 * rag, 0.0, fom.u_fleck.w <= 0.0)), 1.0, fom.u_azure > 0.0);
    let near: f32 = fom.u_flecks * select(0.65, smoothstep(-0.1 - 1.25 * fom.u_fleck.y, -0.1, d), fom.u_azure > 0.0) * smoothstep(0.4, 0.62, noise_foam(vec3f(q * 1.25 + 3.0, fom.u_time * 0.4 * fom.u_fleck.z)));
    if (near * come > 0.0) {
      let f: f32 = noise_foam(vec3f(q * 7.0 * fom.u_fleck.x, fom.u_time * 1.6 * fom.u_fleck.z)) + 0.4 * (noise_foam(vec3f(q * 15.0 * fom.u_fleck.x, 5.0)) - 0.5);
      // (None at first, then the brightest; the power, so that their number grows evenly.)
      let cut: f32 = mix(1.35, mix(0.95, 0.56, near), pow(come, 0.22));
      var a: f32 = smoothstep(cut - 0.03, cut + 0.03, f);
      fleck = vec4f(mix(mix(vec3f(0.82, 0.92, 1.0), vec3f(0.34, 0.36, 0.96), fom.u_azure), vec3f(0.97, 0.99, 1.0), smoothstep(cut + 0.05, cut + 0.14, f)), a);
    }
    if (there + halo + fleck.w <= 0.0) {
      discard;
    }
  }
  // (Where it glows over the surface, blue before it is white.)
  let white: f32 = smoothstep(-0.6, 0.6, fom.u_white.x + fom.u_white.y * r);
  var c: vec3f = mix(vec3f(0.36, 0.56, 0.96), whitest, smoothstep(0.35, 0.95, white));
  var a: f32 = white * there;
  // Over what light there is round it, its flecks.
  let round_: vec4f = vec4f(mix(fringe, fleck.xyz, fleck.w), max(halo, fleck.w));
  c = mix(round_.xyz, c, there);
  a = mix(a + round_.w * (1.0 - there), max(a, round_.w * (1.0 - there)), fom.u_azure);
  if (fom.u_veil.w > 0.0) {
    c = mix(c, fom.u_veil.xyz + vec3f(0.2, 0.28, 0.4), fom.u_veil.w);
  }
  a *= edge * fom.u_alpha;
  o = vec4f(c * a, a);
}

var<private> o: vec4f;
