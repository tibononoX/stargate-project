// Made from the game's shaders by tools/today/modules.mjs.
//! uses: fromHigh, made/air, made/airFar, made/blocks, made/light, made/sky, world

// The air between the eye and a place (docs/real-sky-plan/05 phase 6): what it leaves of the light from it, by colour (Beer's law, all the air along
// the way, as thick as it is at each height, the way straight from the eye's height to the place's over the planet's round: its fall over so far
// undone; the mist low in the valleys with it, mist: as much as there is of it, none without air), in through; what it adds of its own, before the eye's curve: the
// light the air scatters towards the eye along the way, as much as it takes from behind (Koschmieder's law by colour: the air's own light along a
// way to the horizon, the sky's there, as the land far enough fades into it; the weather's fog and dust with it, each its own light, by how much each
// takes: MIST_GLSL), and the sun's glare in the eye; in its fourth how much it takes on
// the whole (what glows, drawn as it is seen, reads it). Before, the land seen was mixed towards the sky's colour as the eye sees it, by one share for
// every colour, the glare laid over as a screen.
fn airAt(at: vec3f, way: vec3f, off: f32, mist: f32, through: ptr<function, vec3f>) -> vec4f {
  let behind: vec3f = skyLight_(normalize(vec3f(way.x, max(0.015, way.y * 0.5), -way.z)));
  let h0: f32 = max(-2000.0, fr.u_hazeEye);
  let h1: f32 = max(-2000.0, at.y + off * off / world_.twiceR_);
  let e0: vec3f = exp(-h0 / fr.u_hazeHigh);
  let thick: vec3f = select(fr.u_hazeHigh * (e0 - exp(-h1 / fr.u_hazeHigh)) / (h1 - h0), e0, abs(h1 - h0) < 1.0);
  let low: f32 = select(0.0, mist * exp(-max(0.0, at.y + 110.0) / 120.0), fr.u_hazeGas.z > 0.0);
  let lowMist_: f32 = max(0.0, off - 220.0) * low / 4200.0 * hazeOnLand();
  let clear: vec3f = (fr.u_hazeGas * thick.x + fr.u_hazeDust * thick.y + fr.u_hazeHaze * thick.z + nearPlaced(h0, h1, thick.y)) * off + lowMist_;
  let weather: vec2f = mistAlong(off, h1 - h0);
  let all_: vec3f = clear + weather.x + weather.y;
  *through = exp(-all_);
  let own: vec3f = (behind * clear + fr.u_mistFog * weather.x + fr.u_mistDust * weather.y) / max(all_, vec3f(1e-7));
  var own_: vec3f = own * (1.0 - (*through));
  airWhole(at, way, off, weather, lowMist_, behind, through, &own_);
  return vec4f(own_ + glareAt(vec3f(way.x, way.y, -way.z)), 1.0 - dot((*through), vec3f(0.2126, 0.7152, 0.0722)));
}
