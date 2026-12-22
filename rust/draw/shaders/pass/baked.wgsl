//! uses: bound, fromHigh, made/globe, made/inputs, relief

// The land baked for afar (draw/src/afar.rs; world/src/pieces/afar.rs, 9b y): a page of a square of the map's coarser levels, `PAGE_` points a side,
// each point the mean of `reads` x `reads` places read by the very rules the far land is drawn with (globe's `groundAt`, as the star map's ground is:
// globed.wgsl), each as a pixel as wide as they are apart sees it, its slope theirs: so that from afar a pixel shows what the land drawn nearer
// shows, its mean. What it keeps: fromHigh.wgsl `Page_`, each the mean of what its reads have, as much of the light they give back (not of their colours
// as told). The map read as its own level has it, all of it come in (afar.rs: this frame's, but for its levels). Where it is
// (`dr.u_see`): its face, its level's pages along a face's side, which along and down; its reads each way.
const PAGE_: f32 = 128.0;

fn faceWay_(face: i32, s: f32, t: f32) -> vec3f {
  switch face {
    case 0: { return vec3f(1.0, -t, -s); }
    case 1: { return vec3f(-1.0, -t, s); }
    case 2: { return vec3f(s, 1.0, t); }
    case 3: { return vec3f(s, -1.0, -t); }
    case 4: { return vec3f(s, -t, 1.0); }
    default: { return vec3f(-s, -t, -1.0); }
  }
}

// The way to a read `r` of the page's point `p` (`n` each way), on the land's frame.
fn bakedWay_(p: vec2f, r: vec2f, n: f32) -> vec3f {
  let at: vec4f = dr.u_see[0];
  let st: vec2f = (at.zw + (p + (r + 0.5) / n) / PAGE_) / at.y;
  return normalize(transpose(fr.u_toMap) * normalize(faceWay_(i32(at.x), 2.0 * st.x - 1.0, 2.0 * st.y - 1.0)));
}

// Where a read is: its way, and from the eye's place on the land, m (as the near land has it: its noises read from there).
fn bakedAt_(d: vec3f) {
  v_way = d;
  v_q = (d - fr.u_up) * world_.R_;
}

struct Baked {
  @location(0) lies: vec4f,
  @location(1) stands: vec4f,
  @location(2) woods: vec4f,
}

@fragment
fn pixels(@builtin(position) at: vec4f) -> Baked {
  let n: i32 = i32(dr.u_see[1].x);
  let nf: f32 = f32(n);
  let p: vec2f = floor(at.xy);
  // (As far apart as its reads are, m: as the cube has them here.)
  let px: f32 = world_.R_ * length(bakedWay_(p, vec2f(1.0, 0.0), nf) - bakedWay_(p, vec2f(0.0), nf));
  mapWide_ = px;
  // First how high each of them stands, and the next past them each way (the next point's first), for their slopes: as the far land has it (pass_near:
  // its relief, its coasts finer than its mesh).
  let o: i32 = n + 1;
  var highs: array<f32, 81>;
  for (var k: i32 = 0; k < o * o; k++) {
    let d: vec3f = bakedWay_(p, vec2f(f32(k % o), f32(k / o)), nf);
    bakedAt_(d);
    var w: vec4f;
    let m: vec4f = mapAt(d, &w);
    highs[k] = reliefAt(v_q, vec2f(m.w * fr.u_land.y, ruggedAt(d, m)), px) + overAt(d, vec2f(0.0), m, px);
  }
  var b: Baked;
  // (Its trees' own colours worked out by the way, its covers as the ground's: fromHigh.wgsl `farCrowns`.)
  bakes_ = true;
  for (var k: i32 = 0; k < n * n; k++) {
    let a: i32 = k % n;
    let j: i32 = k / n;
    // (Its slope towards the next read each way: the same wherever it is, whatever page it is baked in, so that pages of the levels that read the same
    // places hold the same.)
    let h: f32 = highs[j * o + a];
    let slope: vec2f = vec2f(highs[j * o + a + 1] - h, highs[(j + 1) * o + a] - h) / px;
    let up: f32 = inverseSqrt(1.0 + dot(slope, slope));
    let d: vec3f = bakedWay_(p, vec2f(f32(a), f32(j)), nf);
    bakedAt_(d);
    // (Its map read again, and its relief's share by its shore, for what they leave for its colours: ponds, shores.)
    var w: vec4f;
    let m: vec4f = mapAt(d, &w);
    _ = ruggedAt(d, m);
    landHigh_ = h;
    // (Seen from straight above, as the star map's ground is.)
    crownUp_ = 1.0;
    grazes_ = 1.0;
    let g: vec4f = groundAt(d, v_q, h, vec3f(sqrt(max(0.0, 1.0 - up * up)), up, 0.0), px, 0.0, m, w);
    let back: vec3f = reflects(g.xyz);
    b.lies += vec4f(back * (1.0 - canopyFar_), g.w);
    b.stands += vec4f(back, 1.0) * canopyFar_;
    b.woods += vec4f(vec2f(woodsFar_, firs_) * canopyFar_, floor_ * (1.0 - canopyFar_), 0.0);
  }
  let each: f32 = 1.0 / (nf * nf);
  b.lies *= each;
  b.stands *= each;
  b.woods *= each;
  return b;
}
