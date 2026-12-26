// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls, falls/lamps, falls/shade, falls/suns, made/blocks, made/flora, made/globe, relief

fn main_() {
  // Engraved: the stone under it darker; a worn edge: paler.
  let cover: f32 = v_how_gateLines.y * clamp(v_half + 0.5 - abs(v_off), 0.0, 1.0);
  let pale: bool = v_how_gateLines.x > 1.0;
  let n_: vec3f = normalize(mat3x3f(gt.u_place[0].xyz, gt.u_place[1].xyz, gt.u_place[2].xyz) * vec3f(0.0, 0.0, 1.0));
  let open_: f32 = openAt(v_world, n_) * v_shine_gateLines.w;
  let falls_: Falls_ = fallsHere_();
  let whole_: f32 = dot(falls_.ambient + falls_.direct, vec3f(0.2126, 0.7152, 0.0722));
  let here_: vec3f = falls_.ambient + falls_.direct * open_ + besideFalls_(v_world, n_) + lampsFall_(v_world - fr.u_eyeAt, n_, 0.0, gateFalls_(v_world, n_));
  let lit_: f32 = dot(here_, vec3f(0.2126, 0.7152, 0.0722));
  let over_: f32 = lit_ / max(whole_, 1e-4);
  // (The light it was told, out of what a mid-grey is seen as under it (`seen_grey`); what is worn reflects of it, by the light that is here; its air.)
  let told_: vec3f = -log(max(1.0 - unencoded(0.4 * gt.u_light), vec3f(1e-4))) / 0.13287;
  let seen_: vec3f = select(vec3f(0.0), reflects(gt.u_worn) * told_ * over_, pale) * v_shine_gateLines.xyz + v_air_gateLines.xyz;
  o = vec4f(asSeen(seen_), cover * min(1.0, abs(v_how_gateLines.x - 1.0)));
}

var<private> o: vec4f;

