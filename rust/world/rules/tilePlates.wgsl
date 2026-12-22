//! uses: craters, cube, noise, sums, tileNumbers

// A place's land as its plates made it, worn down towards its sea, its volcanoes over it.

const BIG: f32 = 1.0e30;

fn angle(a: vec3f, b: vec3f) -> f32 { return 2.0 * asin_(min(1.0, 0.5 * length(a - b))); }

// Which plates are round a place (globeMap.ts roundOf): the one it is on, the next two, the nearest of the other kind (-1: none); how far off each is.
fn roundOf(d: vec3f, N: array<f32, NOISE_COUNT>, who: ptr<function, vec4i>, off: ptr<function, vec4f>) {
  let w: vec3f = unit(d + 0.3 * (vec3f(N[0], N[1], N[2]) - 0.5));
  *who = vec4i(0, 0, 0, -1);
  *off = vec4f(BIG);
  var kinds: vec2i = vec2i(-1);
  var kindsOff: vec2f = vec2f(BIG);
  for (var k: i32 = 0; k < tile_.plates; k++) {
    let o: f32 = angle(w, tile_.plateAt[k].xyz) - tile_.plateAt[k].w;
    if (o < (*off).x) {
      let t1_: vec3i = vec3i(k, (*who).x, (*who).y);
      (*who).x = t1_.x;
      (*who).y = t1_.y;
      (*who).z = t1_.z;
      let t2_: vec3f = vec3f(o, (*off).x, (*off).y);
      (*off).x = t2_.x;
      (*off).y = t2_.y;
      (*off).z = t2_.z;
    } else if (o < (*off).y) {
      let t3_: vec2i = vec2i(k, (*who).y);
      (*who).y = t3_.x;
      (*who).z = t3_.y;
      let t4_: vec2f = vec2f(o, (*off).y);
      (*off).y = t4_.x;
      (*off).z = t4_.y;
    } else if (o < (*off).z) {
      (*who).z = k;
      (*off).z = o;
    }
    let kind: i32 = select(1, 0, tile_.plateSpin[k].w > 0.5);
    if (o < kindsOff[kind]) {
      kinds[kind] = k;
      kindsOff[kind] = o;
    }
  }
  let other: i32 = select(0, 1, tile_.plateSpin[(*who).x].w > 0.5);
  (*who).w = kinds[other];
  (*off).w = kindsOff[other];
}

// How two plates move against each other at a place of the first: over 0 together, under it apart (globeMap.ts pushOf).
fn pushOf(mine: i32, other: i32, d: vec3f) -> f32 {
  let toward: vec3f = tile_.plateAt[other].xyz - tile_.plateAt[mine].xyz;
  let across: vec3f = unit(toward - d * dot(d, toward));
  return clamp(-dot(cross(tile_.plateSpin[other].xyz, d) - cross(tile_.plateSpin[mine].xyz, d), across), -1.5, 1.5);
}

// How a continent's crust thins out towards an ocean's plate, and a trench (coasts.ts thinned, trench).
fn thinned(into: f32, push: f32, grain: f32) -> f32 {
  let parts: f32 = smooth_(0.05, 0.35, -push);
  let dives: f32 = smooth_(0.05, 0.35, push);
  let wide: f32 = 70.0 * parts + 25.0 * (1.0 - parts - dives) + 60.0 * dives;
  let middle: f32 = 110.0 * parts + 70.0 * dives;
  return smooth_(middle - wide, middle + wide, into + 250.0 * grain * (1.0 - dives));
}

fn trench(over: f32) -> f32 {
  return bell(over, select(45.0, 60.0, over > 0.0));
}

fn brings(plate: i32, grain: f32) -> f32 {
  return smooth_(0.3, 0.7, select(0.1, 0.64, tile_.plateSpin[plate].w > 0.5) + grain);
}

// A small moon's ground over its sphere along a way of its map, m: its ellipsoid and its broad lumps (world/src/map/rock.rs).
fn rockAt(way: vec3f) -> f32 {
  let m: vec4f = tile_.rockMeridian;
  let d: vec3f = vec3f(way.x * m.x + way.z * m.y, way.x * m.y - way.z * m.x, way.y);
  let e: vec3f = d / tile_.rock.xyz;
  var k: f32 = 0.0;
  for (var n: i32 = 0; n < 8; n++) {
    let l: vec4f = tile_.lumps[n];
    k += tile_.lumpsHigh[n / 4][n % 4] * exp_((dot(d, l.xyz) - 1.0) * l.w);
  }
  return tile_.rock.w * ((1.0 + k) / sqrt(dot(e, e)) - 1.0);
}

// A place's land before its sea and its volcanoes: its height (m), how mountainous (globeMap.ts shapeAt); deep: its ocean floor's depth for its age there (m).
fn landAt(d: vec3f, N: array<f32, NOISE_COUNT>, who: vec4i, off: vec4f, deep: f32, raw: ptr<function, f32>, mount: ptr<function, f32>) {
  // (A small moon's land is its shape alone: no swells, no ranges.)
  if (tile_.rock.w > 0.0) {
    *raw = rockAt(d);
    *mount = 0.0;
    return;
  }
  if (tile_.plates == 0) {
    *raw = tile_.peak * 0.7 * (N[8] - 0.5);
    *mount = smooth_(0.55, 0.75, N[9]);
    return;
  }
  let own: f32 = 1.9 * (N[3] - 0.5);
  let grain: f32 = own + tile_.spread;
  let mine: bool = tile_.plateSpin[who.x].w > 0.5;
  var crust: f32 = select(0.1, 0.64, mine) + grain;
  if (who.w >= 0) {
    let into: f32 = ((off.w - off.x) / 2.0) * tile_.radiusKm * select(-1.0, 1.0, mine);
    crust = 0.1 + 0.54 * thinned(into, pushOf(who.x, who.w, d), own) + grain;
  }
  let continent: f32 = smooth_(0.3, 0.7, crust);
  let interior: f32 = 300.0 + 800.0 * (N[4] - 0.5);
  let floor_: f32 = -deep - 600.0 * (N[5] - 0.5);
  var h: f32 = floor_ + (interior - floor_) * continent;
  let here: f32 = brings(who.x, grain);
  // What its two nearest edges make there, each as much as it is the nearer.
  let edges: vec2f = vec2f((off.y - off.x) / 2.0, (off.z - off.x) / 2.0) * tile_.radiusKm;
  let nearer: f32 = 0.5 + 0.5 * smooth_(0.0, 150.0, edges.y - edges.x);
  var up: f32 = 0.0;
  for (var k: i32 = 0; k < 2; k++) {
    let with_: i32 = select(who.z, who.y, k == 0);
    let edge: f32 = select(edges.y, edges.x, k == 0);
    let part: f32 = select(1.0 - nearer, nearer, k == 0);
    if (part <= 0.0 || select(off.z, off.y, k == 0) >= BIG) {
      continue;
    }
    let push: f32 = pushOf(who.x, with_, d);
    let there: f32 = brings(with_, grain);
    if (push > 0.05) {
      let m: f32 = min(1.0, push);
      let over: f32 = select(-edge, edge, who.x < with_);
      let both: f32 = here * there;
      let landward: f32 = here * (1.0 - there);
      let seaward: f32 = (1.0 - here) * there;
      let seas: f32 = (1.0 - here) * (1.0 - there);
      let range: f32 = m * (0.62 * bell(over, select(320.0, 150.0, over < 0.0)) + 0.25 * bell(over - 360.0, 520.0));
      let coast: f32 = m * (landward * wedge(edge, 170.0, 110.0, 300.0) + seaward * wedge(-edge, 170.0, 110.0, 300.0));
      let arc: f32 = 0.7 * m * bell(over - 140.0, 80.0);
      up += part * (both * range + coast + seas * arc);
      h += part * (tile_.peak * (0.62 * both * range + 0.55 * coast) + (deep + 900.0) * 1.3 * seas * arc - 3500.0 * m * (landward * trench(edge) + seaward * trench(-edge) + seas * trench(over)));
    } else if (push < -0.05) {
      let m: f32 = min(1.0, -push);
      let basins: f32 = 0.25 + 0.75 * smooth_(0.35, 0.65, N[7]);
      let shoulder: f32 = bell(edge - 170.0, 110.0);
      h += part * continent * (-1300.0 * basins * bell(edge, 90.0) + 600.0 * shoulder) * m;
      up += part * continent * 0.3 * m * shoulder;
    }
  }
  let worn: f32 = continent * smooth_(0.82, 0.95, 1.0 - abs(2.0 * N[6] - 1.0)) * 0.35;
  *raw = h + tile_.peak * 0.18 * worn;
  *mount = min(1.0, up + worn);
}

// The land worn down towards its sea (globeMap.ts lowered).
fn lowered(h: f32, inside: f32, to: f32) -> f32 {
  if (h <= 0.0 || to >= inside) {
    return h;
  }
  let r: f32 = to / inside;
  let e: f32 = h - inside;
  let w: f32 = 0.1 * inside;
  let low: f32 = select(to + r * r * e, r * h * (1.0 + (1.0 - r) * (1.0 - h / inside)), e < 0.0);
  let over: f32 = select(select(((e + w) * (e + w)) / (4.0 * w), e, e >= w), 0.0, e <= -w);
  return low + (1.0 - r * r) * over + (inside - to) * smooth_(1000.0, 3500.0, e);
}

// How deep its sea is over its coasts' shelves and past them (coasts.ts drowned); shelf: how far down its crust's edge it is filled, its brink, how much steeper its front.
fn drowned(deep: f32, shelf: vec3f) -> f32 {
  let scale: f32 = tile_.standing.w;
  let sunk: f32 = scale * deep;
  if (deep <= 0.0 || shelf.x < 1.0) {
    return sunk;
  }
  let edge: f32 = min((shelf.y * shelf.x) / (shelf.x + 2.0 * shelf.y), scale * shelf.x);
  if (deep <= shelf.x) {
    return min(sunk, edge * pow_(deep / shelf.x, 2.0 / 3.0));
  }
  return min(max(sunk, edge), edge + max(1.5 * scale, shelf.z) * (deep - shelf.x));
}

// Its coasts' own plains (coasts.ts plainAt).
fn plainAt(h: f32, fill: f32) -> f32 {
  let p: f32 = 100.0 * min(1.0, fill / 1200.0);
  return select(h, (h * (h + 0.15 * p)) / (h + p), p > 0.0 && h > 0.0);
}

// A place's height over its sea as it stands now (globeMap.ts standsAt): made as its plates made it, lift its volcanoes' over that, to where its insides stand.
fn standsAt(made: f32, lift: f32, to: f32, shelf: vec3f) -> f32 {
  var t1_: f32;
  if (made > 0.0) {
    t1_ = lowered(made, tile_.standing.x, to);
  } else {
    t1_ = made;
  }
  let h: f32 = t1_ + lift - tile_.standing.y;
  var t2_: f32;
  if (h < 0.0) {
    t2_ = -drowned(-h, shelf);
  } else {
    t2_ = plainAt(h, shelf.x);
  }
  return t2_ + tile_.standing.z;
}

// A volcano (volcanoes.ts riseOf, roughOf; its kinds in KINDS' order: shield, giant, swell, strato, caldera, patera, seamount; then an impact crater,
// simple and complex: craters.ts, mapCraters.ts).
fn volcano(at: i32, d: vec3f, rise: ptr<function, f32>, rough: ptr<function, f32>, raw: ptr<function, f32>) {
  let v0: vec4f = listed(at);
  let v1: vec4f = listed(at + 1);
  let wide: f32 = max(v0.w, 1.2 * tile_.cellRad);
  let off: f32 = angle(d, v0.xyz);
  if (off >= wide) {
    return;
  }
  let kind: i32 = i32(v1.y + 0.5);
  if (kind >= 7) {
    let r: f32 = wide / 2.0;
    let kc: f32 = (v1.w / r) * (v1.w / r);
    let gone: f32 = select(clamp((tile_.cellRad / v1.w - 0.3) / 0.3, 0.0, 1.0), 1.0, r > v1.w);
    // (A hollow of its land, worn with it: added to it, not over it.)
    *raw += craterSeen_(off / r, listed(at + 2).x * kc, v1.x * kc, kind == 8, gone);
    return;
  }
  let s: f32 = off / wide;
  let k: f32 = (v0.w / wide) * (v0.w / wide);
  var h: f32;
  if (kind == 3) {
    h = pow_(1.0 - s, select(1.8, 1.4, v1.z > 0.5));
  } else if (kind == 6) {
    h = pow_(1.0 - s, 1.3);
  } else if (kind == 2 || kind == 4 || kind == 5) {
    h = (1.0 - s * s) * (1.0 - s * s);
  } else {
    h = pow_(1.0 - s * s, 1.5);
  }
  h *= v1.x * k;
  // (Its crater, once so many cells wide; before, as wide as those and as much shallower: as much of it gone as there is.)
  let least: f32 = 1.5 * tile_.cellRad;
  if (v1.w > least && off < v1.w) {
    h -= listed(at + 2).x * (1.0 - pow_(off / v1.w, 6.0));
  } else if (tile_.meant > 0 && v1.w <= least && off < least) {
    h -= listed(at + 2).x * (v1.w / least) * (v1.w / least) * (1.0 - pow_(off / least, 6.0));
  }
  *rise += h;
  let steep: f32 = select(select(0.2, 0.35, kind == 1), 0.6, kind == 3 || kind == 6);
  *rough = max((*rough), steep * (1.0 - s * s) * min(1.0, v0.w / wide));
}
