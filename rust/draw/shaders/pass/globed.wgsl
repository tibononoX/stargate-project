//! uses: bound, fromHigh, made/globe, made/inputs, relief

// The planet's ground as it is from afar, unlit, baked onto the six faces of a cube for the star map (draw/src/globed.rs; today's maps/groundWorker.ts):
// its land's own colours, its seas, its ice and its woods, by the very function the land is drawn with from high up (globe's `groundAt`). The faces one
// under the other, `FACE_` points each, as a cube's are read: the way of each point on the map's frame (+x, -x, +y, -y, +z, -z), then on the land's.
const FACE_: f32 = 512.0;

fn cubeWay(face: i32, s: f32, t: f32) -> vec3f {
  switch face {
    case 0: { return vec3f(1.0, -t, -s); }
    case 1: { return vec3f(-1.0, -t, s); }
    case 2: { return vec3f(s, 1.0, t); }
    case 3: { return vec3f(s, -1.0, -t); }
    case 4: { return vec3f(s, -t, 1.0); }
    default: { return vec3f(-s, -t, -1.0); }
  }
}

// Its height, its map's and its summer's warmth as its lines go by it at a place of a face.
fn standsAt(face: i32, s: f32, t: f32, px: f32) -> vec3f {
  let d: vec3f = normalize(transpose(fr.u_toMap) * normalize(cubeWay(face, s, t)));
  let q: vec3f = (d - fr.u_up) * world_.R_;
  var w: vec4f;
  let m: vec4f = mapAt(d, &w);
  gullyUp_ = d;
  let high: f32 = m.x + fr.u_land.x + reliefAt(q, vec2f(m.w * fr.u_land.y, ruggedAt(d, m)), px);
  return vec3f(high, m.x, m.y - fr.u_land.z * (high - m.x - fr.u_land.x) + look_u_climate(fr.u_toMap * d, 0.0).x - 0.005 * farRough(d, px));
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> @location(0) vec4f {
  let face: i32 = i32(floor(at.y / FACE_));
  let s: f32 = 2.0 * at.x / FACE_ - 1.0;
  let t: f32 = 2.0 * (at.y - f32(face) * FACE_) / FACE_ - 1.0;
  // (Its way on the land's frame: the map's turned back.)
  let d: vec3f = normalize(transpose(fr.u_toMap) * normalize(cubeWay(face, s, t)));
  let px: f32 = world_.R_ * 2.0 / FACE_;
  mapWide_ = px;
  straight_ = true;
  // (Its coasts, lakes and lines as today's surface.ts bakes them, from the high look on (fromHigh.wgsl `bakeWide_`): each as wide again as what
  // makes it changes from this texel to the next, half the change across one, as surfaceTexture.ts has it: its height, its map's, its summer's
  // warmth as its lines go by it, their raggedness that a texel still shows with it. To the texels on both its sides, whichever is further off: the
  // card's own differences (dpdx) are of a texel's one neighbour in its pair, and a coast between two pairs was left a hard step. Ticket 40.)
  // (Under a branch of its own, the same for every texel: with `--old-look` none of it is worked out, nor mixed into today's by the compiler.)
  if (fr.u_globe.w >= 1.5) {
    let here: vec3f = standsAt(face, s, t, px);
    var most: array<vec3f, 2> = array<vec3f, 2>(vec3f(0.0), vec3f(0.0));
    for (var k: i32 = 0; k < 4; k++) {
      let by: vec2f = select(vec2f(0.0, 1.0), vec2f(1.0, 0.0), k < 2) * select(-2.0, 2.0, (k & 1) == 1) / FACE_;
      most[k / 2] = max(most[k / 2], abs(standsAt(face, s + by.x, t + by.y, px) - here));
    }
    let wide: vec3f = 0.5 * sqrt(most[0] * most[0] + most[1] * most[1]);
    bakeWide_ = 1.0;
    texelSea_ = wide.x;
    texelLake_ = wide.y;
    texelSummer_ = wide.z;
  }
  v_way = d;
  v_q = (d - fr.u_up) * world_.R_;
  var w: vec4f;
  let m: vec4f = mapAt(d, &w);
  // (As high as its map has it, its relief over it as a point some kilometres wide sees it, its finer noise averaged away: planet.wgsl.)
  gullyUp_ = d;
  let high: f32 = m.x + fr.u_land.x + reliefAt(v_q, vec2f(m.w * fr.u_land.y, ruggedAt(d, m)), px);
  landHigh_ = high;
  crownUp_ = 1.0;
  grazes_ = 1.0;
  let g: vec4f = groundAt(d, v_q, high, vec3f(0.0, 1.0, 0.0), px, 0.0, m, w);
  // (Its height over its sea in its alpha, as a share of its highest land, the sea and what is under it 0: what the sky lights a near planet's relief by.
  // Read by nothing else: the map and the sky's far grounds take its colours alone.)
  return vec4f(clamp(g.xyz, vec3f(0.0), vec3f(1.0)), clamp((high - fr.u_land.x) / world_.top_, 0.0, 1.0));
}
