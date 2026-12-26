//! uses: solids

// The land's height at a place of its square of heights (its own count, from its first), between its four nearest, m, and what is told of it.
fn solidHighAt_(at: vec2f, first: u32, side: i32) -> vec2f {
  let f = floor(at);
  let k = at - f;
  let i = vec2i(f);
  var all: array<vec2f, 4>;
  for (var n = 0; n < 4; n++) {
    let q = i + vec2i(n & 1, n >> 1);
    let on = ((q % side) + side) % side;
    all[n] = solidHigh[first + u32(on.y * side + on.x)];
  }
  return mix(mix(all[0], all[1], k.x), mix(all[2], all[3], k.x), k.y);
}

// A corner of a piece of land in small: `at`: across and back on it (its frame: -1 to 1 across, ahead less than 0), then 0 its top, 1 its cut side's top,
// 2 its foot. Its own numbers (draw/src/solids.rs `Land`): where it begins in its square of heights, one of its units across there; one ahead, where its
// square begins, so many places a side; units a metre up, the height it stands on, its foot, how tall it is told, m; the jumper's height over it, how
// that changes a unit ahead, how far aside it is told near (units), how it falls away with the world's round, m a unit ahead squared; its squares of
// lines, how many a place of the ground, and how far aside its way goes a unit ahead; its lift.
@vertex
fn corners(@location(0) at: vec3f, @location(1) which: u32) -> SolidLand {
  let start = solidOf[which].own[0];
  let on = solidOf[which].own[1];
  let up = solidOf[which].own[2];
  let line = solidOf[which].own[3];
  let how = solidOf[which].own[5];
  let first = u32(on.z + 0.5);
  let side = i32(on.w + 0.5);
  let ahead = -at.y;
  let here = start.xy + start.zw * at.x + on.xy * ahead;
  // (Its slope over a place each way, or a hair of its own where its places are nearer.)
  let e = max(0.018, 1.0 / max(length(start.zw), 1e-3));
  let e_z = max(0.018, 1.0 / max(length(on.xy), 1e-3));
  let h = solidHighAt_(here, first, side);
  let dx = solidHighAt_(here + start.zw * e, first, side).x - solidHighAt_(here - start.zw * e, first, side).x;
  let dz = solidHighAt_(here - on.xy * e_z, first, side).x - solidHighAt_(here + on.xy * e_z, first, side).x;
  let high = h.x - line.w * ahead * ahead;
  let scale = up.x * how.x;
  let y = (high - up.y) * scale;
  let n = normalize(vec3f(-dx * scale / (2.0 * e), 1.0, -dz * scale / (2.0 * e_z)));
  var near = 0.0;
  if (line.z > 0.0) {
    near = smoothstep(-130.0, 0.0, high - line.x - ahead * line.y) * smoothstep(line.z, line.z * 0.35, abs(at.x - ahead * solidOf[which].own[4].y));
  }
  let place = vec3f(at.x, select(y, -up.z, at.z > 1.5), at.y);
  let wet = clamp(h.y, 0.0, 1.0) * step(h.y, 1.0);
  let told = select(vec4f(clamp((high - up.y) / max(up.w, 1e-3), 0.0, 1.0), clamp(h.y - 1.0, 0.0, 1.0), near, wet), vec4f(-1.0, y, 0.0, 0.0), at.z > 0.5);
  let along = clamp(length(at.xy) / max(how.y, 1e-3), 0.0, 1.0);
  return SolidLand(solidOf[which].seen * vec4f(place, 1.0), n, solidOf[which].eye.xyz - place, place, told, along, which, here * solidOf[which].own[4].x);
}
