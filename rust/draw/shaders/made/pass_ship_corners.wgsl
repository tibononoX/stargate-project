// Made from the game's shaders by tools/today/modules.mjs.
//! uses: made/flora, ship

var<private> v_at: vec3f;

fn main_() {
  // (Across a face still, of a part drawn out or in one way more than another: as turned alone where it is not.)
  let px: vec3f = shp.u_place[0].xyz;
  let py: vec3f = shp.u_place[1].xyz;
  let pz: vec3f = shp.u_place[2].xyz;
  v_normal = mat3x3f(cross(py, pz), cross(pz, px), cross(px, py)) * turned_ship(a_normal);
  v_colour = a_colour;
  v_at = a_at;
  v_local_ship = a_local;
  v_how_ship = a_how;
  let hinge: vec3f = vec3f(0.0, shp.u_turn.xy);
  v_hull = (shp.u_place * vec4f(hinge + turned_ship(a_at - hinge), 1.0)).xyz;
  var q: vec3f = v_hull + vec3f(0.0, select(shp.u_lift, 0.0, a_how.x > 19.5 && a_how.x < 20.5), 0.0);
  if (shp.u_pass == 4) {
    q += shp.u_right * a_local.x * a_local.z + shp.u_up * a_local.y * a_local.w;
  }
  v_world = q;
  // From the sun.
  if (shp.u_pass == 3) {
    gl_Position = shp.u_light * vec4f(v_hull, 1.0);
    return;
  }
  v_chart = (shp.u_park * vec4f(q, 1.0)).xyz;
  round__ship(v_chart);
  // Its shadow: laid on the ground along the sun.
  if (shp.u_pass == 1) {
    q = vec3f(q.x - shp.u_sun.x / shp.u_sun.y * q.y, 0.002, q.z - shp.u_sun.z / shp.u_sun.y * q.y);
  }
  gl_Position = shp.u_view * vec4f(q, 1.0);
}

var<private> a_at: vec3f;

var<private> a_how: vec3f;

var<private> a_normal: vec3f;

var<private> a_colour: vec3f;

var<private> a_local: vec4f;
