//! uses: falls/ship, made/flora, ship, ship_glass

// A ship's panes, in the place of its solid parts (made/pass_ship.wgsl) in the program that lays them.
var<private> v_at: vec3f;

fn main_() {
  grainAt_ = gl_FragCoord.xy;
  sunShip_ = shipOpen_(v_hull, v_chart, v_shine_ship.w);
  let n: vec3f = normalize(v_normal);
  let col: vec3f = v_colour;
  // The glass: the sky_ship in it, the more the flatter one looks along it; a faint tint of its own.
  let v: vec3f = normalize(shp.u_shipEye - v_world);
  // (What lies on it: from within, that alone.)
  let within: bool = dot(n, v) < 0.0;
  let lies: vec4f = glassMarks_(n, within, pixel());
  if (within) {
    o = vec4f(seen__ship(lies.xyz, lies.w), lies.w);
    return;
  }
  let c: f32 = max(dot(n, v), 0.0);
  let mirror: f32 = 0.05 + 0.95 * pow(1.0 - c, 5.0);
  let r: vec3f = reflect(-v, n);
  let tint: f32 = 0.2;
  // (The sky in it as it is that way, with the trees round it, the ground as bright as it lights level ground; the star's glint as a mirror's, a rough one's; its own tint lit by the sky_ship.)
  let seen_ship: vec3f = sky_ship(r, 0.0) + fallsShip_().direct * pow(max(dot(r, fallsShip_().to), 0.0), 400.0) * 64.0 * sunShip_;
  let shows: f32 = mirror + tint * (1.0 - mirror);
  let glass: vec3f = seen_ship * mirror + reflects(col) * (open__ship(n) + besideShip_(n) + lamps_(n)) * tint * (1.0 - mirror);
  let all: f32 = lies.w + shows * (1.0 - lies.w);
  o = vec4f(seen__ship(lies.xyz + glass * (1.0 - lies.w), all), all);
}

var<private> o: vec4f;
