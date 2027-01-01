//! uses: kit, made/inputs, made/pieces, made/relief, made/rivers, overBeds, world

// The land by a river's own line (docs/rust-plan/24, RW1). A river's course falls all the way: its bed is told so, on its map, in its squares, in its streams. What is laid over its
// map (its rolling land, its hills, its craters) knew nothing of it, and the water, which stood so much under the land there, rode it up and down. Here the line rules: the water's top
// is its bed's height as told, its bank's top so much over it, and all that is laid on the land gives way to it: nothing on the line, never under it near by.

// How much of a river has its line held, and how much of its width is there, by how much of a river it is yet (Water_ r.w: from its source, to where it is no more known): its
// valley opens first, then its water shows, or it ran on land its line does not hold yet.
const HELD_: f32 = 0.15;
const SHOWN_: f32 = 0.4;
// How far off its bank the land a river's line stands over comes up to it, m, at the least, a metre under it, and at the most: its own gravel, laid at some 3 to 5 %.
const SILTS_: vec3f = vec3f(600.0, 30.0, 1900.0);
// How far off its bank what is laid on the land may go under a line as it likes, m, from none to all of it; how much that is, m.
const DIPS_: vec2f = vec2f(500.0, 1900.0);
const FREE_: f32 = 600.0;

// How high the land stands there over the line of a river near it, m, at least (banksAt): what may be laid on it.
var<private> overLine_: f32 = 10000.0;

// How much the line of each of a place's rivers holds its land (linedWater).
var<private> linesHeld_: vec4f;

// How far off its bank a river may move its land, m: no further than its squares tell of it, five of the finest cells off its middle (tileRivers.wgsl `besides`). A line far under its land
// reached three km, and where the squares let go of it the land stood in a wall (ticket 203).
fn reaches_() -> f32 {
  return 4.5 * 1.5707963267948966 * world_.R_ / 24576.0;
}

fn holds_(full: f32) -> f32 {
  return smoothstep(0.0, HELD_, full);
}

// How near a place is to a river's bed, for one that runs into it to come to its line: whole on it, none as far off its edge as that one is wide (JOINS_: at the least, at the most, m).
// (220 m off whatever its width, one that ran along a steep river's side before it met it was as high as that river beside it, up its course and down again, and by its steps 12.9 m at once.)
const JOINS_: vec2f = vec2f(10.0, 220.0);
fn joins_(main_: vec4f, threads: f32) -> f32 {
  return holds_(main_.w) * (1.0 - smoothstep(0.0, clamp(2.0 * main_.y, JOINS_.x, JOINS_.y), abs(main_.x) - bedOf(main_.y, threads)));
}

// How far past its mouth a river is, that lies so far (off, m) across the one it runs into: whole past so much. Not where that one lies cells away, further than a square tells of any past its
// mouth: there it is on its way yet, round a bend.
fn pastMouth_(whole: f32, off: f32) -> f32 {
  return smoothstep(0.0, whole, off) * (1.0 - smoothstep(4.0 * readCell_, 6.0 * readCell_, off));
}

// Each of three cells' share in a line's place t between them (0 on the middle one's middle), as a curve; past the half cell a tile knows both sides of, by its edge, straight on from the
// second to the third: the curve gone on there went under both, and a river that came down a slope to a flat ran a metre up again (RW1).
fn threeCells_(t: f32) -> vec3f {
  let s: f32 = clamp(t, -0.5, 0.5);
  return vec3f(0.5 * (0.5 - s) * (0.5 - s), 0.75 - s * s, 0.5 * (0.5 + s) * (0.5 + s)) + (t - s) * select(vec3f(-1.0, 1.0, 0.0), vec3f(0.0, -1.0, 1.0), t > s);
}

// Its rolling land, mid (m, whole: made/inputs midHere, midAt), its map so high over its sea, on ground so high over its stream (room, m): no more than as high again, none on the stream's
// bed, never down to it. So its uplands are the deeper cut and its lowlands the gentler, and no swell lies across a valley. Under its sea, and on a world whose water has
// left no streams told, whole.
fn streamed(mid: f32, over: f32, room: f32) -> f32 {
  if (over <= 0.0 || isDry() > 0.5 || world_.ranges_ <= 0.0) {
    return mid;
  }
  return mid * letBe_(rolled(over) * mid, room);
}

// How much of v, m, is let be where the land stands so high over a line (room, m): all of it where that is much the more; at most as much as that up, half of it down.
fn letBe_(v: f32, room: f32) -> f32 {
  let most: f32 = room * select(1.0, 0.5, v < 0.0);
  return most / sqrt(most * most + v * v + 1e-4);
}

// Its rivers as its land has them (base: its map's height there less from_): each one's line come to that of the one it runs into beside it, which may be coming to a third's, and down to
// its land in its sea alone (with land that lay far under it, it came up again where that did); its width there from where its line is held. How much it holds: nothing across the one it runs into, where a square still tells of it for a
// cell or more.
fn linedWater(w: Water_, base: f32, from_: f32) -> Water_ {
  var out: Water_ = w;
  // (One by one: an array written by a number worked out as it runs takes Windows' compiler minutes.)
  let l0: vec3f = oneLine_(w, 0, base, from_);
  let l1: vec3f = oneLine_(w, 1, base, from_);
  let l2: vec3f = oneLine_(w, 2, base, from_);
  let l3: vec3f = oneLine_(w, 3, base, from_);
  out.r[0].y = l0.x;
  out.r[1].y = l1.x;
  out.r[2].y = l2.x;
  out.r[3].y = l3.x;
  out.r[0].z = l0.y;
  out.r[1].z = l1.y;
  out.r[2].z = l2.y;
  out.r[3].z = l3.y;
  linesHeld_ = vec4f(l0.z, l1.z, l2.z, l3.z);
  return out;
}

// One of them: its width, its line, how much that holds.
fn oneLine_(w: Water_, i: i32, base: f32, from_: f32) -> vec3f {
  let r: vec4f = w.r[i];
  if (r.w <= 0.0) {
    return vec3f(r.yz, 0.0);
  }
  var line: f32 = r.z;
  var held: f32 = holds_(r.w);
  if (w.mate[i] != 0.0) {
    let m: i32 = i32(abs(w.mate[i])) - 1;
    let main_: vec4f = w.r[m];
    var its: f32 = main_.z;
    var third: f32 = its;
    var near_: f32 = 0.0;
    if (w.mate[m] != 0.0) {
      let n: i32 = i32(abs(w.mate[m])) - 1;
      third = w.r[n].z;
      near_ = joins_(w.r[n], w.threads[n]);
      its = mix(its, third, near_);
    }
    // (To the one it runs into; on the bed of the one that runs into beside it, to that one's.)
    line = mix(mix(line, its, joins_(main_, w.threads[m])), third, near_);
    held *= 1.0 - smoothstep(0.5, 0.95, main_.w) * pastMouth_(bedOf(main_.y, w.threads[m]) + 0.01, -sign(w.mate[i]) * main_.x);
  }
  let under: f32 = line - from_ - base;
  if (under > 0.0) {
    line -= under * (1.0 - smoothstep(-1.0, 2.0, base + from_));
  }
  return vec3f(r.y * smoothstep(HELD_, SHOWN_, r.w), line, held);
}

fn heldBy_(i: i32) -> f32 {
  return dot(linesHeld_, vec4f(vec4i(i) == vec4i(0, 1, 2, 3)));
}

// Its map's land (base, m less from_, its valleys let down to its rivers' lines) laid up to the lines that stand over it, and how high it stands over them all, for what is laid on it.
// (None laid in a lake's water: calm.)
fn laidUp_(w: Water_, base: f32, from_: f32) -> f32 {
  var up: f32 = 0.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    let under: f32 = r.z - from_ - base;
    if (r.w <= 0.0 || under <= 0.0) {
      continue;
    }
    let off: f32 = abs(r.x) - bedOf(r.y, w.threads[i]) - bankOf(r.y) / 0.35;
    up = max(up, under * heldBy_(i) * drawsUp_(w) * (1.0 - smoothstep(0.0, min(clamp(SILTS_.y * under, SILTS_.x, SILTS_.z), reaches_()), off)));
  }
  let h: f32 = base + up;
  overLine_ = 10000.0;
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    if (r.w <= 0.0) {
      continue;
    }
    let off: f32 = abs(r.x) - bedOf(r.y, w.threads[i]) - bankOf(r.y) / 0.35;
    let near_: f32 = heldBy_(i) * (1.0 - smoothstep(DIPS_.x, DIPS_.y, off));
    overLine_ = min(overLine_, max(0.0, h - r.z + from_) + FREE_ * (1.0 - near_) / max(near_, 0.05));
  }
  return h;
}

fn drawsUp_(w: Water_) -> f32 {
  return smoothstep(0.0, 0.5, w.calm);
}

// Its ground h (less from_) once all is laid on it, brought to its rivers' lines: on a river's bed and its banks its bank's top, so much over the line (waterOn: its water stands that much under
// it), and from there back to its own over the more ground the further off it was. Twice over: a stream on the side of a deeper river's valley holds the land beside it against that one's pull,
// as far as it would be pulled off its line; by its own height alone it held none, and stood on a wall over a hillside gone from under it (the owner, 2026-12-27).
fn onLines(w: Water_, h: f32, from_: f32) -> f32 {
  let once: f32 = broughtTo_(w, h, h, from_);
  if (once == h) {
    return h;
  }
  return broughtTo_(w, h, once, from_);
}

// So brought, each river's reach by how far off its line the ground is, and was once brought (`was`). (Weighed so that on a river's own bed no other's line counts.)
fn broughtTo_(w: Water_, h: f32, was: f32, from_: f32) -> f32 {
  var to: f32 = 0.0;
  var by: f32 = 0.0;
  var most: f32 = 0.0;
  // (None raised out of water that stands there: a river's banks crossed a bay as a causeway, ticket 286.)
  let raised: f32 = drawsUp_(w) * smoothstep(-1.0, 0.0, h + from_ - w.a.x);
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let r: vec4f = w.r[i];
    if (r.w <= 0.0) {
      continue;
    }
    let bank: f32 = bankBy(w, i, r.y);
    let top: f32 = r.z - from_ + bank;
    let off: f32 = abs(r.x) - bedOf(r.y, w.threads[i]) - bank / 0.35;
    let far: f32 = max(abs(top - h), abs(top - was) * raised);
    let k: f32 = heldBy_(i) * (1.0 - smoothstep(0.0, min(40.0 + 6.0 * far, reaches_()), off)) * select(1.0, raised, top > h);
    let much: f32 = k * k * k * k / (1.0001 - k);
    to += much * top;
    by += much;
    most = max(most, k);
  }
  return select(h, mix(h, to / max(by, 1e-20), most), by > 1e-20);
}
