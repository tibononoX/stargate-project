// Made from the game's shaders by tools/today/modules.mjs.

// What a place's wet ground goes by, set before its covers are chosen (wetGround.ts WetHere; dry as it is here).
var<private> wetLow_: f32 = 1000.0;

var<private> wetSoft_: f32 = 0.0;

var<private> wetTan_: f32 = 10.0;

var<private> wetFloor_: f32 = 0.0;

var<private> wetTide_: f32 = 0.0;

var<private> wetRun_: f32 = 0.0;

fn tideOf(country: f32, low: f32) -> f32 {
  return max(smoothstep(0.5, 0.56, country), 1.0 - smoothstep(2.0, 5.0, low));
}

fn seasOwn(low: f32, above: f32) -> bool {
  return abs(low - above) < 0.15;
}

fn wateredBy(wets: f32, share: f32) -> f32 {
  return wets + share * max(0.0, 3.0 - wets);
}

fn poolOf(groves: f32, tops: f32, tan_: f32) -> f32 {
  return smoothstep(0.658, 0.678, mix(tops, groves, 0.6)) * (1.0 - smoothstep(0.05, 0.08, tan_));
}
