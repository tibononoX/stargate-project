//! uses: bound, made/blocks, made/flora, made/ground, made/inputs, made/lamps, made/strewn, stones/kinds, stones/paint

// A world's own stone by its model's corners, as today's rocks were (made/pass_things_corners): its ball, how it lies and its look its kind's; its
// whole model near, its middle level farther, each giving way to the next where the eye no longer tells them apart, then to its pictures.
var<private> v_at: vec3f;

fn main_() {
  let kind: i32 = stoneKind_(a_own.x);
  let ball: vec4f = stoneTold_(kind, 0);
  let where_: i32 = i32(a_own.y + 0.5);
  let south: f32 = f32((where_ >> 5u) & 1);
  let cover: i32 = where_ & 31;
  v_snow = snowOn(cover, warmNow(a_own.z, a_own.w, south), where_ >> 6u);
  let to: mat3x3f = stoneLaid_(kind, a_how.x, normalize(vec3f(-a_how.z, 1.0, -a_how.w)));
  let at: vec3f = to * a_at * a_place.w + a_place.xyz;
  let n: vec3f = to * a_out;
  let px: f32 = 2.0 * ball.w * a_place.w * fr.u_focal / max(length(a_place.xyz + to * ball.xyz * a_place.w - fr.u_eyeAt), 0.01);
  let less: f32 = stoneLess_(px);
  v_shown = select(vec2f(less, 1.0), vec2f(givenWay(1, px), less), stoneLevel_(a_own.x) == 1);
  v_spot = a_at * a_place.w;
  v_to = to;
  // (Its ground at its foot, as the ground at one's feet has it there: its soil under its grass, its woods' floor, its soil, its stones, its snow.)
  let mat_: i32 = select(footMaterial(cover), 5, v_snow > 0.5);
  let soil_: vec3f = toneAt(cover, south, 2);
  var ground_: vec3f;
  if (mat_ == 0) {
    ground_ = mix(soil_, grassThere(cover, south, a_place.xz), 0.4);
  } else {
    ground_ = select(select(select(soil_, mix(soil_, fr.u_rock, 0.5), mat_ == 4), fr.u_snow, mat_ == 5), fr.u_floor, mat_ == 2);
  }
  v_ground = vec4f(ground_, f32(mat_));
  v_over = vec2f(at.y - a_place.y - a_how.z * (at.x - a_place.x) - a_how.w * (at.z - a_place.z), ball.w * a_place.w);
  v_rocky = vec3f(a_color.x * a_place.w, a_color.y, stoneEdge_(a_color.z));
  v_grows = vec4f(growsOn(cover), clamp((a_how.y - 0.82) / 0.34, 0.001, 0.999));
  v_moss = vec4f(tintOf(4, cover, south, a_place.xz), a_place.w);
  v_color = stoneColour_(kind) * a_how.y;
  v_thin_things = f32(kind);
  v_at = at;
  v_out = n;
  round__things(at);
  var blue: vec3f;
  var orange: vec3f;
  gateOn(at, n, &blue, &orange);
  v_blue = blue;
  v_orange = orange;
  gl_Position = select(vec4f(2.0, 2.0, 2.0, 1.0), dr.u_see * vec4f(at, 1.0), ball.w > 0.0 && v_shown.x < v_shown.y);
}

var<private> a_at: vec3f;

var<private> a_place: vec4f;

var<private> a_how: vec4f;

var<private> a_out: vec3f;

var<private> a_color: vec3f;

var<private> a_own: vec4f;
