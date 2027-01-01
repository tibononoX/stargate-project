//! uses: made/flora, ship

// A ship's glows, in the place of its solid parts (made/pass_ship.wgsl) in the program that lays them: one program of all three was made three times over by the card's driver, the
// longest of a load (2027-01-01).
var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  if (i32(v_how_ship.x + 0.5) == 18) {
    // (The headlight's: seen_ship the more the further in front of it one is, warm white.)
    let far: f32 = length(v_local_ship.xy);
    let ahead: f32 = dot(normalize(v_normal), normalize(shp.u_shipEye - v_world));
    var glow: vec3f = vec3f(1.0, 0.95, 0.84) * pow(max(1.0 - far, 0.0), 2.0) * smoothstep(-0.1, 0.7, ahead) * shp.u_head * 0.8;
    // (Never by more than an eye open as by day has it: by the night's it was white to its rim, a slab two metres wide.)
    glow = seen__ship(((reflects(glow) * 20000.0) * min(shp.u_cd, 1e-3)), 0.0);
    o = vec4f(glow, 0.0);
    return;
  }
  // (Seen the more the further behind it one is; from in front not at all. Blue to cyan and round, as the show's film of it: SGA 1x01, 1:21:50. "A little
  // bit of cyan, very faintly": the owner, 2026-12-30; never by more than twice an eye open as by day.)
  // (By how far from the strip's own line one is, 0.4 m of it, leaning as it leans; gone about a strip's width off it: twice as far, it was "too wide", the owner, 2026-12-30.)
  let p: vec2f = v_local_ship.xy * v_local_ship.zw;
  let along: vec3f = normalize(shp.u_place[1].xyz);
  let leans: vec2f = vec2f(dot(along, shp.u_right), dot(along, shp.u_up));
  let way: vec2f = leans / max(length(leans), 1e-3);
  let from_: f32 = length(vec2f(p.x * way.y - p.y * way.x, max(abs(dot(p, way)) - 0.2 * length(leans), 0.0)));
  let far: f32 = min(from_ / 0.2, 1.0);
  let behind: f32 = dot(normalize(v_normal), normalize(shp.u_shipEye - v_world));
  let light: f32 = pow(1.0 - far, 3.0) * smoothstep(-0.05, 0.8, behind) * shp.u_glow;
  // (Laid on the picture as its edges are smoothed, by its root (`evened`): what is faint shows more than its light, so it falls off the faster.)
  // (Orange right beside the strip, 5 cm from its line, as on the show's: on the strip's own edge alone, it was seen from close by only; the owner, the same day.)
  let tint = mix(vec3f(0.8, 0.5, 0.3), vec3f(0.17, 0.55, 1.15), smoothstep(0.05, 0.085, from_));
  let glow = seen__ship(tint * light * 4200.0 * min(shp.u_cd, 1e-4), 0.0);
  o = vec4f(glow, 0.0);
}

var<private> o: vec4f;
