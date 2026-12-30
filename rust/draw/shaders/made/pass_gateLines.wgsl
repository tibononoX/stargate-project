// Made from the game's shaders by tools/today/modules.mjs.
//! uses: falls, falls/lamps, falls/shade, falls/suns, made/blocks, made/flora, made/globe, relief, worn

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  // Engraved: the stone under it darker; a worn edge: paler.
  let cover: f32 = v_how_gateLines.y * clamp(v_half + 0.5 - abs(v_off), 0.0, 1.0);
  let pale: bool = v_how_gateLines.x > 1.0;
  let n_: vec3f = normalize(mat3x3f(gt.u_place[0].xyz, gt.u_place[1].xyz, gt.u_place[2].xyz) * vec3f(0.0, 0.0, 1.0));
  let open_: f32 = openAt(v_world, n_) * v_shine_gateLines.w;
  let falls_: Falls_ = fallsHere_();
  let whole_: f32 = dot(falls_.ambient + falls_.direct, vec3f(0.2126, 0.7152, 0.0722));
  let here_: vec3f = falls_.ambient + falls_.direct * open_ + besideFalls_(v_world, n_) + lampsFall_(v_world - fr.u_eyeAt, n_, 0.0, gateFalls_(v_world, n_));
  // (The light it was told, out of what a mid-grey is seen as under it (`seen_grey`): how much of the world's own its side has. No colour is taken of it: a lamp's
  // white light on them came out as red as their star's, the owner's picture of 2026-12-26.)
  let told_: vec3f = -log(max(1.0 - unencoded(0.4 * gt.u_light), vec3f(1e-4))) / 0.13287;
  let has_: f32 = select(1.0, dot(told_, vec3f(0.2126, 0.7152, 0.0722)) / max(whole_, 1e-4), whole_ > 1e-4);
  // (What its place lays on it, in its grooves too, their signs' hardly: they stay to be read.)
  let from_: vec3f = v_world - gt.u_place[3].xyz;
  let ring_: bool = gt.u_sector < -0.5;
  let own_: vec3f = vec3f(select(from_.xy, vec2f(from_.x * gt.u_turn.x - from_.y * gt.u_turn.y, from_.x * gt.u_turn.y + from_.y * gt.u_turn.x), ring_), from_.z);
  // (A worn edge stands out: as bare as the face beside it. Filled as a groove is, moss left dashes of it.)
  let wears_: Wears_ = wornOn_(select(vec3f(0.02), gt.u_worn, pale), own_, vec3f(0.0, 0.0, gt.u_side), 0.0, select(0.8, 0.0, pale), v_world.y - gt.u_foot.w, plantRound_(own_.xy), select(0.8, 0.1, ring_), 0.7 * length(fwidth(v_world)));
  let engraved_: vec3f = select(0.55 * wears_.over * wears_.colour, wears_.colour, pale);
  let seen_: vec3f = reflects(engraved_) * here_ * has_ * v_shine_gateLines.xyz + v_air_gateLines.xyz;
  o = vec4f(asSeen(seen_), cover * min(1.0, abs(v_how_gateLines.x - 1.0)));
}

var<private> o: vec4f;

