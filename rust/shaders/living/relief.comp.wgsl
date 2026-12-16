// The relief finer than the mesh, its own step (glLandOnce.ts reliefPass), in a compute pass.
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: land.wgsl.

@group(3) @binding(2) var u_g: texture_2d_array<u32>;

fn fetch_u_g(p: vec3i, lod: i32) -> vec4u { return textureLoad(u_g, p.xy, p.z, lod); }

// (Which pixels are the land's and cross no edge: 1.)
@group(3) @binding(30) var marks: texture_2d<u32>;
@group(3) @binding(31) var into: texture_storage_2d<r32uint, write>;

var<private> gl_FragCoord: vec4f;

// (Its slopes worked out in G: every piece has them.)
const v_slots: vec4i = vec4i(0);

var<private> v_at: vec3f;

var<private> v_out: vec3f;

var<private> v_color: vec3f;

var<private> v_rel: vec3f;

var<private> v_depth: f32;

var<private> v_q: vec3f;

var<private> v_way: vec3f;

var<private> v_climate: vec2f;

var<private> v_shape: vec3f;

var<private> v_k: vec3f;

var<private> v_north: vec3f;

// (Its footprint and its slopes' normal, G's.)
var<private> g_L: f32;

var<private> g_n: vec3f;

// (How its map has it: how mountainous, how cut, how high over its sea.)
var<private> g_lie: vec3f;

var<private> pieceWater_: vec4f = vec4f(-60.0, 0.0, 0.0, 0.0);

var<private> o: u32;

var<private> byShore_: f32 = 1.0;

const R0_: mat3x3f = mat3x3f(0.000181217508, -0.00588535727, -0.00494988157, 0.00763498974, -0.000454393748, 0.000819789990, -0.000919613789, -0.00493231119, 0.00583079878);

const R1_: mat3x3f = mat3x3f(-0.00544791780, -0.00318118084, -0.0203197885, 0.0200155150, 0.00401636287, -0.00599512425, 0.00473211128, -0.0206504829, 0.00196423143);

const R2_: mat3x3f = mat3x3f(0.0470068066, -0.0470464333, 0.0386542754, -0.00659377941, -0.0524788471, -0.0558538490, 0.0605313305, 0.0308182331, -0.0361019986);

const R3_: mat3x3f = mat3x3f(-0.198239407, -0.220068266, 0.152912416, -0.266051169, 0.184395623, -0.0795370398, -0.0320784051, -0.169349708, -0.285311695);

const R4_: mat3x3f = mat3x3f(-0.000291623761, -0.000309396827, 0.000310221688, -0.000276012854, -0.000159680073, -0.000418721255, 0.000340265774, -0.000394695057, -0.0000737788959);

const R5_: mat3x3f = mat3x3f(-0.0000952601504, -0.00110715494, -0.00116901252, -0.000229468943, -0.00114976695, 0.00110762664, -0.00159365188, 0.000231734143, -0.0000896090342);

const R6_: mat3x3f = mat3x3f(-0.00243844557, 0.000136326084, 0.00408792556, 0.00396885300, 0.00122952473, 0.00232641608, -0.000988901415, 0.00459841506, -0.000743229336);

const R7_: mat3x3f = mat3x3f(0.000237907085, -0.0000283755966, 0.0000913305208, 0.0000738040259, -0.000101254573, -0.000223711191, 0.0000608227283, 0.000233855846, -0.0000857802930);

const R8_: mat3x3f = mat3x3f(0.0000477291774, 0.0000907809754, -0.0000427366253, 0.00000935230758, 0.0000430943602, 0.000101985732, 0.0000999006456, -0.0000474064303, 0.0000108706208);

const R9_: mat3x3f = mat3x3f(0.000113210237, 0.000173763642, -0.000173307986, -0.000237497115, 0.000125665022, -0.0000291451811, 0.0000618432027, 0.000164500814, 0.000205331243);

const R10_: mat3x3f = mat3x3f(0.000136412871, 0.000123567012, 0.0000557222635, -0.0000922656737, 0.000142558664, -0.0000902569730, -0.0000993016750, 0.0000372889952, 0.000160408718);

const R11_: mat3x3f = mat3x3f(0.000446463406, 0.0000464161419, 0.000158975906, -0.0000992180559, 0.000440958928, 0.000149894531, -0.000132603071, -0.000173660977, 0.000423102423);

const R12_: mat3x3f = mat3x3f(0.00115987551, -0.0000678713279, -0.0000465239864, 0.0000622023512, 0.00115358124, -0.000132149171, 0.0000538689703, 0.000129329111, 0.00115431985);

const R13_: mat3x3f = mat3x3f(0.00287107116, 0.000377954114, 0.000514412398, -0.000423060827, 0.00290153916, 0.000229366706, -0.000478005192, -0.000297892996, 0.00288674381);

const R14_: mat3x3f = mat3x3f(0.0503104841, 0.0233676969, 0.00303738131, -0.0200567692, 0.0462235699, -0.0233993024, -0.0123693554, 0.0200935832, 0.0502957922);

const R15_: mat3x3f = mat3x3f(0.0197504745, 0.0195993021, -0.0142249294, -0.0120056940, 0.0238655203, 0.0162130427, 0.0210319892, -0.00478192442, 0.0226130743);

const R16_: mat3x3f = mat3x3f(0.00000442146746, 0.00000452262188, -0.00000744069543, 0.00000235191312, 0.00000741453190, 0.00000590429106, 0.00000838370812, -0.00000446520320, 0.00000226778090);

const R17_: mat3x3f = mat3x3f(0.0000249518053, -0.00000601555762, 0.0000294465513, 0.0000296773083, -0.00000111471039, -0.0000253750606, 0.00000474801960, 0.0000385804276, 0.00000385821495);

const R18_: mat3x3f = mat3x3f(-0.0000505589611, -0.000142237976, 0.0000403263224, 0.0000358344090, 0.0000295585179, 0.000149185293, -0.000143435522, 0.0000575214294, 0.0000230564213);

const R19_: mat3x3f = mat3x3f(-0.000232685732, -0.000416030511, -0.000404228852, 0.000270664554, -0.000463087273, 0.000320805045, -0.000513052677, -0.0000556218646, 0.000352573622);

const R20_: mat3x3f = mat3x3f(0.0000305637643, -0.00243881665, 0.000548852606, -0.00196614461, -0.000362432096, -0.00150097247, 0.00154380738, -0.000413299290, -0.00192245740);

const R21_: mat3x3f = mat3x3f(0.00854331860, 0.00474322730, -0.00212450044, -0.00406772834, 0.00864676816, 0.00294736942, 0.00323501058, -0.00165384254, 0.00931662554);

const R22_: mat3x3f = mat3x3f(0.0293679185, -0.00347445849, 0.0269342440, -0.0131738877, 0.0328684200, 0.0186041836, -0.0237481377, -0.0225298713, 0.0229876239);

// Its forms by its climate (relief.ts FORMED, formedBy: the same): how far its crests are rounded, m either side; how steep its slopes' feet are left.
// None but where they are set (formBy): the far land's and the system viewer's relief as it was.
var<private> round_: f32 = 0.0;

var<private> foot_: f32 = 1.0;

// (How steep the crest read last still is there, 0 on its rounded top's line to 1 past it: its slope's share, for reliefSlope.)
var<private> crestTop_: f32 = 1.0;

// (reliefOf's and reliefOf2's lattices, each read in one of two loops, its body compiled once, not a dozen times: copied out, Windows' compiler took
// most of a minute over the land's shader, 2026-12-11. At the point: its hills, its warp's three, its hills' two finer, its finest crest; at the
// warped point: the uplands' two crests, the massif's, its spurs', its finer crests'. Each only where the land has it.)






// Its slope there seen two ways at once (px and hills a, and b: the pixel's and its mesh's, glTrial.ts finerGlsl), rise over run along the point's frame, near its
// sea less of it (byShore_): each size's own slope from the read that gave its height, how much the larger ones hold it taken as even round there. One place
// read, once, where three places a step apart had been, for the far land's pixels, whose relief was half the land's time from high up (2026-12-16).
var<private> slopeSeen_: vec3f;

var<private> slopeHeld_: vec3f;

// Its own place's climate (docs/LAND_UP_CLOSE_PLAN.md phase 1: no country of the gate's): its warmth at the sea's level and its rain, its patch's
// (terrainGlsl.ts pass 0), its seasons' swing and its rain's season, its first level's: its summer so high (m over the gate's ground), what grows by it
// (land.ts woodedAt, the trees: their climate the same, globe.ts climateAt).
// Where it lies (terrainGlsl.ts pass 0): a valley's floor, a ridge, a closed hollow's depth, m (to 64).
// Its climate's year and the way north (TERRAIN_VS, at its vertices: read aside as the trees' is, globe.ts climateAt). (B: G's, glLandOnce.ts.)
var<private> own_: vec4f;

var<private> k_: vec3f;

fn octOf(n_in: vec3f) -> u32 {
  var n = n_in;
  n /= abs(n.x) + abs(n.y) + abs(n.z);
  let e: vec2f = select(((1.0 - abs(n.yx))) * vec2f(select(-1.0, 1.0, n.x >= 0.0), select(-1.0, 1.0, n.y >= 0.0)), n.xy, n.z >= 0.0);
  return pack2x16snorm(e);
}

fn octTo(u: u32) -> vec3f {
  let e: vec2f = unpack2x16snorm(u);
  var n: vec3f = vec3f(e, 1.0 - abs(e.x) - abs(e.y));
  if (n.z < 0.0) {
    let t1_: vec2f = ((1.0 - abs(e.yx))) * vec2f(select(-1.0, 1.0, e.x >= 0.0), select(-1.0, 1.0, e.y >= 0.0));
    n.x = t1_.x;
    n.y = t1_.y;
  }
  return normalize(n);
}

fn one3(i: vec3i, n: i32) -> f32 {
  var h: u32 = ((((u32(i.x) * 374761393u)) ^ ((u32(i.y) * 668265263u))) ^ ((u32(i.z) * 2246822519u))) ^ ((u32(n) * 1274126177u));
  h = ((h ^ ((h >> 13u)))) * 1103515245u;
  return f32(h ^ ((h >> 16u))) / 4294967296.0;
}

// Turned as little as takes the way a to the way b.
fn carried(v: vec3f, a: vec3f, b: vec3f) -> vec3f {
  return v - ((a + b)) * dot(a + b, v) / max(1e-5, 1.0 + dot(a, b)) + 2.0 * b * dot(a, v);
}

// The flat land's place (m) the way d, and back.
fn atanOf(t_in: f32) -> f32 {
  var t = t_in;
  let big: bool = t > 1.0;
  if (big) {
    t = 1.0 / t;
  }
  let c: f32 = floor(t * 4.0 + 0.5) * 0.25;
  let u: f32 = ((t - c)) / ((1.0 + t * c));
  let u2: f32 = u * u;
  var a: f32 = u * ((1.0 - u2 * ((1.0 / 3.0 - u2 * ((0.2 - u2 * ((1.0 / 7.0 - u2 / 9.0))))))));
  a += select(select(select(select(0.7853981633974483, 0.6435011087932844, c < 0.875), 0.4636476090008061, c < 0.625), 0.24497866312686414, c < 0.375), 0.0, c < 0.125);
  return select(a, 1.5707963267948966 - a, big);
}

// atan(r, y), r not under 0.
fn angleOf(r: f32, y: f32) -> f32 {
  var t2_: f32;
  if (y > 0.0) {
    t2_ = atanOf(r / y);
  } else {
    var t1_: f32;
    if (y < 0.0) {
      t1_ = 3.141592653589793 - atanOf(r / -y);
    } else {
      t1_ = 1.5707963267948966;
    }
    t2_ = t1_;
  }
  return t2_;
}

// How much a noise of that size is smaller than a pixel.
fn lost(px: f32, size: f32) -> f32 {
  return smoothstep(0.22, 0.8, px / size);
}

fn bySea_(over: f32, whole: f32, deep: f32) -> f32 {
  return select(smoothstep(0.0, deep, -over), min(1.0, over / whole), over > 0.0);
}

fn hilled(over: f32) -> f32 {
  return bySea_(over, 150.0, 3000.0);
}

fn crater_(s: f32, deep: f32, rim: f32, complex: bool) -> f32 {
  if (s >= 2.0) {
    return 0.0;
  }
  if (s >= 1.0) {
    return rim * exp(-9.0 * ((s - 1.0)) * ((s - 1.0)));
  }
  if (!complex) {
    return deep * ((s * s - 1.0)) + rim * pow(s, 6.0);
  }
  let t: f32 = clamp(((s - 0.55)) / 0.45, 0.0, 1.0);
  return -deep + ((deep + rim)) * t * t * ((3.0 - 2.0 * t)) + 0.3 * deep * exp(-(s / 0.12) * ((s / 0.12)));
}

fn craterSeen_(s: f32, deep: f32, rim: f32, complex: bool, gone: f32) -> f32 {
  let v: vec2f = select(vec2f(-1.5707965, 2.9904889), vec2f(-1.9051561, 3.4279560), complex);
  let b: f32 = select(((1.0 - s * s / 4.0)) * ((1.0 - s * s / 4.0)), 0.0, s >= 2.0);
  let held: f32 = ((deep * v.x + rim * v.y)) / 4.1887902 * b;
  var t1_: f32;
  if (gone <= 0.0) {
    t1_ = crater_(s, deep, rim, complex);
  } else {
    t1_ = mix(crater_(s, deep, rim, complex), held, min(gone, 1.0));
  }
  return t1_;
}

fn craters1km_(age: f32) -> f32 {
  return 5.44e-14 * ((exp(6.93 * age) - 1.0)) + 8.38e-4 * age;
}

fn cratersOver_(d: f32, age: f32, rate: f32) -> f32 {
  let n: f32 = craters1km_(age) * rate;
  return min(0.08 / ((d * d)), select(n / ((d * d * d)), n / ((d * d)), d >= 1.0));
}

fn effAge_(d: f32, age: f32) -> f32 {
  return select(age, min(age, d / world_.craterRule_.z), world_.craterRule_.z > 0.0);
}

fn airLets_(d: f32) -> f32 {
  let t: f32 = clamp(((d - 0.5 * world_.craterRule_.y)) / ((1.5 * world_.craterRule_.y)), 0.0, 1.0);
  return t * t * ((3.0 - 2.0 * t));
}

fn seenOver_(d: f32, age: f32) -> f32 {
  var t1_: f32;
  if (world_.craterRule_.x <= 0.0 || age <= 0.0) {
    t1_ = 0.0;
  } else {
    t1_ = cratersOver_(d, effAge_(d, age), world_.craterRule_.x) * airLets_(d);
  }
  return t1_;
}

fn seenYoung_(d: f32, age: f32) -> f32 {
  if (world_.craterRule_.x <= 0.0 || age <= 0.0) {
    return 0.0;
  }
  let a: f32 = effAge_(d, age);
  let young: f32 = 8.38e-4 * min(1.0, a) * world_.craterRule_.x * select(1.0 / ((d * d * d)), 1.0 / ((d * d)), d >= 1.0);
  return min(1.0, young / max(1e-30, cratersOver_(d, a, world_.craterRule_.x)));
}

fn groundAge_(over: f32) -> f32 {
  if (over < 0.0) {
    return world_.craterAges_.w;
  }
  return mix(world_.craterAges_.y, world_.craterAges_.x, smoothstep(world_.craterAges_.z - 200.0, world_.craterAges_.z + 200.0, over));
}

// (fill, slope)
fn cellsHold_(cellKm: f32, age: f32) -> vec2f {
  let lo: f32 = seenOver_(0.20 * cellKm, age);
  let hi: f32 = seenOver_(0.80 * cellKm, age);
  return vec2f(clamp(max(0.0, lo - hi) * cellKm * cellKm, 0.0, 1.0), select(2.0, log(lo / hi) / 1.3862944, hi > 0.0 && lo > hi));
}

fn widthOf_(cellKm: f32, slope: f32, u: f32) -> f32 {
  let k: f32 = max(0.3, slope);
  return 0.20 * cellKm * pow(1.0 - u * ((1.0 - pow(4.0, -k))), -1.0 / k);
}

fn wornOf_(u: f32) -> f32 {
  return 0.3 + 0.7 * ((1.0 - u)) * ((1.0 - u));
}

fn levelWhole_(cellKm: f32, px: f32) -> bool {
  return px <= 11.0000 * cellKm;
}

fn levelGone_(cellKm: f32, px: f32) -> bool {
  return px >= 160.0000 * cellKm;
}

// (deep, rim, complex: 1 or 0), m.
fn depthsOf_(widthKm: f32, worn: f32) -> vec3f {
  let c: f32 = world_.craterComplex_;
  let k: f32 = 1000.0 * widthKm * worn * select(1.0, 0.70, world_.craterRule_.w > 0.5) * select(1.0, pow(c / widthKm, 0.70), widthKm > c);
  let old: f32 = clamp(((1.0 - worn)) / 0.7, 0.0, 1.0);
  let ghost: f32 = select(0.0, old * smoothstep(10.0, 100.0, widthKm), world_.craterRule_.w > 0.5);
  return vec3f(0.200 * k * ((1.0 - world_.craterFill_ * old)) * ((1.0 - 0.90 * ghost)), 0.036 * k * ((1.0 - 0.70 * ghost)), select(0.0, 1.0, widthKm > c));
}

fn levelMean_(cellKm: f32, hold: vec2f, age: f32) -> f32 {
  if (hold.x <= 0.0) {
    return 0.0;
  }
  var v: f32 = 0.0;
  for (var i: i32 = 0; i < 5; i++) {
    let width: f32 = widthOf_(cellKm, hold.y, 0.1 + 0.2 * f32(i));
    let young: f32 = seenYoung_(width, age);
    let d: vec3f = depthsOf_(width, young + ((1.0 - young)) * 0.53333333);
    let vol: vec2f = select(vec2f(-1.5707965, 2.9904889), vec2f(-1.9051561, 3.4279560), d.z > 0.5);
    v += ((d.x * vol.x + d.y * vol.y)) * ((500.0 * width)) * ((500.0 * width));
  }
  return hold.x / ((cellKm * cellKm * 1e6)) * v / 5.0;
}

fn formBy(mean: f32, rain: f32, term: f32) {
  let wets: f32 = rain / max(0.02, 0.02 * mean + term);
  round_ = 15.0 * smoothstep(1.0, 2.0, wets) * smoothstep(-2.0, 2.0, mean);
  foot_ = 1.0 - 0.8 * ((1.0 - smoothstep(0.4, 0.9, wets)));
}

// The same with its slope per m (relief.ts noiseD, softD, crestD): its value, then its slope in the point's frame. (slot: its own in what is kept.)
fn latticeD_(i: i32, m: mat3x3f, q: vec3f, n: i32, slot: i32) -> vec4f {
  let p: vec3f = fr.u_in[i] + m * q;
  let cell: vec3f = floor(p);
  let c: vec3i = fr.u_cell[i] + vec3i(cell);
  let f: vec3f = p - cell;
  let u: vec3f = f * f * ((3.0 - 2.0 * f));
  let du: vec3f = 6.0 * f * ((1.0 - f));
  let low_: vec4f = vec4f(one3(c, n), one3(c + vec3i(1, 0, 0), n), one3(c + vec3i(0, 1, 0), n), one3(c + vec3i(1, 1, 0), n));
  let high_: vec4f = vec4f(one3(c + vec3i(0, 0, 1), n), one3(c + vec3i(1, 0, 1), n), one3(c + vec3i(0, 1, 1), n), one3(c + vec3i(1, 1, 1), n));
  let a: f32 = low_.x;
  let b: f32 = low_.y;
  let c2: f32 = low_.z;
  let d: f32 = low_.w;
  let e: f32 = high_.x;
  let f2: f32 = high_.y;
  let g: f32 = high_.z;
  let h: f32 = high_.w;
  let k1: f32 = b - a;
  let k2: f32 = c2 - a;
  let k3: f32 = e - a;
  let k4: f32 = a - b - c2 + d;
  let k5: f32 = a - c2 - e + g;
  let k6: f32 = a - b - e + f2;
  let k7: f32 = -a + b + c2 - d + e - f2 - g + h;
  let v: f32 = a + u.x * k1 + u.y * k2 + u.z * k3 + u.x * u.y * k4 + u.y * u.z * k5 + u.z * u.x * k6 + u.x * u.y * u.z * k7;
  let dp: vec3f = du * vec3f(k1 + u.y * k4 + u.z * k6 + u.y * u.z * k7, k2 + u.z * k5 + u.x * k4 + u.z * u.x * k7, k3 + u.x * k6 + u.y * k5 + u.x * u.y * k7);
  return vec4f(v, transpose(m) * dp);
}

// (A lattice's noise and slope r, as latticeD_ reads it, faded as px sees it: softD_'s, crestD_'s, reliefOf2's two ways of seeing one read.)
fn softFrom_(r: vec4f, size: f32, px: f32) -> vec4f {
  let k: f32 = lost(px, size);
  if (k >= 1.0) {
    return vec4f(0.5, 0.0, 0.0, 0.0);
  }
  let s: f32 = 1.16 * ((1.0 - k));
  return vec4f(0.5 + s * ((r.x - 0.5)), s * r.yzw);
}

fn roundedAbs(a: f32, e: f32) -> f32 {
  return select(((a * a + e * e)) / ((2.0 * e)), a, a >= e);
}

// (J: the warp the point was read through, its slope taken back by J^T; none, mat3(1.0).)
fn crestFrom_(r: vec4f, size: f32, px: f32, J: mat3x3f) -> vec4f {
  let k: f32 = lost(px, size);
  if (k >= 1.0) {
    return vec4f(0.648, 0.0, 0.0, 0.0);
  }
  let v: f32 = 0.5 + 1.16 * ((r.x - 0.5));
  // (Rounded over px, as CREASE has it, along its slope at the point itself; its slope the sharp crest's.)
  let a0_: f32 = abs(2.0 * v - 1.0);
  let e_: f32 = max(round_, min(3.0 * px, 0.1 * size)) * 2.32 * length(transpose(J) * r.yzw);
  let a: f32 = roundedAbs(a0_, e_);
  crestTop_ = select(a0_ / e_, 1.0, a0_ >= e_);
  return vec4f(1.0 - a + ((0.648 - 1.0 + a)) * k, -2.0 * select(1.0, -1.0, 2.0 * v - 1.0 < 0.0) * 1.16 * ((1.0 - k)) * r.yzw);
}

// (Read only where px sees it at all.)
fn latticeIf_(i: i32, m: mat3x3f, size: f32, q: vec3f, n: i32, px: f32, slot: i32) -> vec4f {
  var t1_: vec4f;
  if (lost(px, size) < 1.0) {
    t1_ = latticeD_(i, m, q, n, slot);
  } else {
    t1_ = vec4f(0.5, 0.0, 0.0, 0.0);
  }
  return t1_;
}

fn readsQ_(q: vec3f, land: vec2f, px: f32, hills: f32, Q: ptr<function, array<vec4f, 7>>) {
  for (var k: i32 = 0; k < 7 + fr.u_zero; k++) {
    let i: i32 = tables.Q_LAT_[k].x;
    let soft: bool = k == 0 || k == 4 || k == 6;
    let needed: bool = soft || select(land.x > 0.0 || land.y > 0.0, land.x > 0.0, k == 5);
    var t1_: vec4f;
    if (needed) {
      t1_ = latticeIf_(i, tables.R_ALL_[i], tables.SIZE_ALL_[i].x, q, tables.Q_SEED_[k].x, select(px, hills, soft), k);
    } else {
      t1_ = vec4f(0.5, 0.0, 0.0, 0.0);
    }
    (*Q)[k] = t1_;
  }
}

fn readsW_(w: vec3f, land: vec2f, px: f32, W: ptr<function, array<vec4f, 5>>) {
  for (var k: i32 = 0; k < 5 + fr.u_zero; k++) {
    let i: i32 = tables.W_LAT_[k].x;
    var t1_: vec4f;
    if (select(land.x > 0.0, land.y > 0.0, k < 2)) {
      t1_ = latticeIf_(i, tables.R_ALL_[i], tables.SIZE_ALL_[i].x, w, tables.W_SEED_[k].x, px, 7 + k);
    } else {
      t1_ = vec4f(0.5, 0.0, 0.0, 0.0);
    }
    (*W)[k] = t1_;
  }
}

fn held_(sq: f32) -> f32 {
  return 1.0 / ((1.0 + 10.0 * sq));
}

// (A part's own slope², so much of it.)
fn sq_(k: f32, g: vec3f) -> f32 {
  return k * k * dot(g, g);
}

fn reliefSlopes(q: vec3f, land: vec2f, pa: f32, ha: f32, pb: f32, hb: f32) {
  var Q: array<vec4f, 7>;
  readsQ_(q, land, min(pa, pb), min(ha, hb), &Q);
  var w: vec3f = q;
  var J: mat3x3f = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
  if (land.x > 0.0 || land.y > 0.0) {
    // (Warped as its mesh is, for both: the same crests in the same places.)
    let w0: vec4f = softFrom_(Q[1], 3900.0, max(pa, pb));
    let w1: vec4f = softFrom_(Q[2], 3900.0, max(pa, pb));
    let w2: vec4f = softFrom_(Q[3], 3900.0, max(pa, pb));
    w = q + 2600.0 * ((vec3f(w0.x, w1.x, w2.x) - 0.5));
    // (Its slope back from the warped point: J^T g, J's rows the warps' slopes.)
    J = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0) + 2600.0 * transpose(mat3x3f(w0.yzw, w1.yzw, w2.yzw));
  }
  var W: array<vec4f, 5>;
  readsW_(w, land, min(pa, pb), &W);
  let Jt: mat3x3f = transpose(J);
  for (var way: i32 = 0; way < 2 + fr.u_zero; way++) {
    let px: f32 = select(pb, pa, way == 0);
    let hills: f32 = select(hb, ha, way == 0);
    let hk: f32 = 0.45 + 0.55 * smoothstep(0.0, 0.6, land.x);
    let A: vec4f = softFrom_(Q[0], 1900.0, hills);
    var g: vec3f = hk * 400.0 * A.yzw;
    var sq: f32 = sq_(hk * 400.0, A.yzw);
    var r: f32 = 0.0;
    var s: f32 = 0.0;
    var C: vec4f = vec4f(0.0);
    var S: vec4f = vec4f(0.0);
    var gS: vec3f = vec3f(0.0);
    if (land.x > 0.0 || land.y > 0.0) {
      if (land.y > 0.0) {
        let a: vec4f = crestFrom_(W[0], 9000.0, px, J);
        g += land.y * 420.0 * 0.6 * crestTop_ * ((Jt * a.yzw));
        let b: vec4f = crestFrom_(W[1], 3700.0, px, J);
        g += land.y * 420.0 * 0.4 * crestTop_ * ((Jt * b.yzw));
        // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
        sq += sq_(land.y * 420.0 * 0.6, Jt * a.yzw) + sq_(land.y * 420.0 * 0.4, Jt * b.yzw);
      }
      if (land.x > 0.0) {
        C = crestFrom_(W[2], 5200.0, px, J);
        r = C.x;
        let gC: vec3f = crestTop_ * ((Jt * C.yzw));
        g += land.x * 2500.0 * 0.76 * r * gC;
        sq += sq_(land.x * 2500.0 * 0.76 * r, Jt * C.yzw);
        S = crestFrom_(W[3], 2100.0, px, J);
        s = S.x;
        gS = crestTop_ * ((Jt * S.yzw));
        var k: f32 = held_(sq);
        let sK: f32 = 0.648 + k * ((s - 0.648));
        g += land.x * 2500.0 * 0.25 * ((0.7 * sK * gC + ((0.3 + 0.7 * r)) * k * gS));
        sq += sq_(land.x * 2500.0 * 0.25 * 0.7 * sK, Jt * C.yzw) + sq_(land.x * 2500.0 * 0.25 * ((0.3 + 0.7 * r)) * k, Jt * S.yzw);
      }
    }
    // (The finer sizes from the largest down, each held by those larger than it only: relief.ts heldRelief.)
    var B: vec4f = vec4f(0.0);
    var k: f32 = 1.0;
    if (land.x > 0.0) {
      B = crestFrom_(W[4], 860.0, px, J);
      k = held_(sq);
      let tK: f32 = 0.648 + k * ((B.x - 0.648));
      g += land.x * 2500.0 * 0.14 * ((0.8 * tK * gS + ((0.2 + 0.8 * s)) * k * crestTop_ * ((Jt * B.yzw))));
      sq += sq_(land.x * 2500.0 * 0.14 * 0.8 * tK, Jt * S.yzw) + sq_(land.x * 2500.0 * 0.14 * ((0.2 + 0.8 * s)) * k, Jt * B.yzw);
    }
    B = softFrom_(Q[4], 620.0, hills);
    k = held_(sq);
    g += hk * 120.0 * k * B.yzw;
    sq += sq_(hk * 120.0 * k, B.yzw);
    if (land.x > 0.0) {
      B = crestFrom_(Q[5], 340.0, px, mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0));
      k = held_(sq);
      g += land.x * 2500.0 * 0.06 * k * crestTop_ * B.yzw;
      sq += sq_(land.x * 2500.0 * 0.06 * k, B.yzw);
    }
    B = softFrom_(Q[6], 210.0, hills);
    k = held_(sq);
    g = byShore_ * ((g + hk * 34.0 * k * B.yzw));
    if (way == 0) {
      slopeSeen_ = g;
    } else {
      slopeHeld_ = g;
    }
  }
}

// The same of three points at once, q and a step e m from it two ways, added to hs, only what the two spacings see apart (cratersOf2 differ): each cell's
// crater drawn once for the three. (A crater reaches its width from its middle, 0.8 of a cell at most: from a step of a fifth of a cell every one that reaches
// the other two is among those round q; a longer step against its cells, each point by its own. A cell farther than any of its craters reaches is not drawn.)
fn cratersOf6(q: vec3f, ex: vec3f, ez: vec3f, e: f32, up: vec3f, over: f32, px: f32, px2: f32, hs: ptr<function, array<vec2f, 3>>) {
  if (world_.craterRule_.x <= 0.0) {
    return;
  }
  let age: f32 = groundAge_(over);
  if (age <= 0.0) {
    return;
  }
  for (var l: i32 = 0; l < 7 + fr.u_zero; l++) {
    let i: i32 = 16 + l;
    let cellKm: f32 = tables.SIZE_ALL_[i].x / 1000.0;
    let goneA: bool = levelGone_(cellKm, px);
    let goneB: bool = levelGone_(cellKm, px2);
    if (((goneA && goneB)) || ((levelWhole_(cellKm, px) && levelWhole_(cellKm, px2)))) {
      continue;
    }
    let hold: vec2f = cellsHold_(cellKm, age);
    if (hold.x <= 0.0) {
      continue;
    }
    var t1_: f32;
    if (goneA || goneB) {
      t1_ = levelMean_(cellKm, hold, age);
    } else {
      t1_ = 0.0;
    }
    let mean: f32 = t1_;
    let m: mat3x3f = tables.R_ALL_[i];
    let u: vec3f = normalize(m * up);
    let step_: f32 = e / tables.SIZE_ALL_[i].x;
    let once_: bool = step_ <= 0.2;
    let far_: f32 = 0.9433981132056604 + select(0.0, step_, once_) + 0.001;
    for (var b: i32 = 0; b < select(3, 1, once_) + fr.u_zero; b++) {
      let p: vec3f = fr.u_in[i] + m * select(select(q + ez, q + ex, b == 1), q, b == 0);
      let cell: vec3f = floor(p);
      let c: vec3i = fr.u_cell[i] + vec3i(cell);
      let f: vec3f = p - cell;
      for (var k: i32 = 0; k < 27 + fr.u_zero; k++) {
        let o: vec3i = vec3i(k % 3 - 1, (k / 3) % 3 - 1, k / 9 - 1);
        let out_: vec3f = max(max(vec3f(o) - f, f - vec3f(o) - 1.0), vec3f(0.0));
        if (dot(out_, out_) >= far_ * far_) {
          continue;
        }
        let at: vec3i = c + o;
        if (one3(at, 71 + world_.craterSalt_) >= hold.x) {
          continue;
        }
        let mid: vec3f = f - vec3f(o) - vec3f(one3(at, 72 + world_.craterSalt_), one3(at, 73 + world_.craterSalt_), one3(at, 74 + world_.craterSalt_));
        if (dot(mid, mid) >= far_ * far_) {
          continue;
        }
        let width: f32 = widthOf_(cellKm, hold.y, one3(at, 75 + world_.craterSalt_));
        var t2_: f32;
        if (one3(at, 76 + world_.craterSalt_) < seenYoung_(width, age)) {
          t2_ = 1.0;
        } else {
          t2_ = wornOf_(one3(at, 77 + world_.craterSalt_));
        }
        let worn: f32 = t2_;
        let dr: vec3f = depthsOf_(width, worn);
        let lost_: vec2f = vec2f(lost(px, 250.0 * width), lost(px2, 250.0 * width));
        for (var t: i32 = select(b, 0, once_); t < select(b + 1, 3, once_) + fr.u_zero; t++) {
          let off: vec3f = select(mid, mid + m * select(ez, ex, t == 1), once_ && t > 0);
          let v: f32 = dot(off, u);
          if (abs(v) >= 0.5) {
            continue;
          }
          let s: f32 = length(off - v * u) / ((width / cellKm / 2.0));
          if (s >= 2.0) {
            continue;
          }
          var t3_: f32;
          if (goneA) {
            t3_ = 0.0;
          } else {
            t3_ = craterSeen_(s, dr.x, dr.y, dr.z > 0.5, lost_.x);
          }
          var t4_: f32;
          if (goneB) {
            t4_ = 0.0;
          } else {
            t4_ = craterSeen_(s, dr.x, dr.y, dr.z > 0.5, lost_.y);
          }
          (*hs)[t] += vec2f(t3_, t4_);
        }
      }
    }
    for (var t: i32 = 0; t < 3; t++) {
      (*hs)[t] += vec2f(select(0.0, mean, goneA), select(0.0, mean, goneB));
    }
  }
}

fn ownClimate() {
  k_ = v_k;
  own_ = vec4f(v_climate.x + fr.u_land.z * fr.u_land.x + k_.x, v_climate.y, k_.y, k_.x);
}

fn waterKept() -> bool {
  return world_.kit_.x < 0.5;
}

fn waterFrom(v: u32) -> vec4f {
  let root: f32 = f32(v >> 19u) * 0.002930045171529728 + -8.0;
  return vec4f(root * abs(root), f32(((v >> 12u)) & 127u) / 127.0, ((f32(((v >> 5u)) & 127u) - 63.0)) / 63.0, select(f32(v & 15u) / 15.0, -1.0 - f32(v & 15u) / 15.0, ((v & 16u)) != 0u));
}

fn fromG() {
  let p: vec2i = vec2i(gl_FragCoord.xy);
  let a: vec4u = fetch_u_g(vec3i(p, 0), 0);
  let b: vec4u = fetch_u_g(vec3i(p, 1), 0);
  let c: vec4u = fetch_u_g(vec3i(p, 2), 0);
  let d: vec4u = fetch_u_g(vec3i(p, 3), 0);
  v_q = bitcast<vec3f>(a.xyz);
  g_L = bitcast<f32>(a.w);
  let h: f32 = bitcast<f32>(b.x);
  if (waterKept()) {
    pieceWater_ = waterFrom(b.y);
  }
  v_climate = bitcast<vec2f>(b.zw);
  let kz_: vec2f = unpack2x16float(c.y);
  v_k = vec3f(unpack2x16float(c.x), kz_.x);
  g_lie = vec3f(unpack2x16float(c.z), kz_.y);
  v_out = octTo(c.w);
  g_n = octTo(d.x);
  let zs: vec2f = unpack2x16float(d.z);
  v_north = vec3f(unpack2x16float(d.y), zs.x);
  let ld: vec2f = unpack2x16float(d.w);
  v_depth = ld.y;
  v_shape = vec3f(max(ld.x, 0.0), max(-ld.x, 0.0), zs.y);
  v_way = fr.u_up + v_q / world_.R_;
  let o_: vec3f = transpose(fr.u_origin) * v_way;
  let r_: f32 = length(o_.xz);
  var t1_: vec2f;
  if (r_ < 1e-9) {
    t1_ = vec2f(0.0);
  } else {
    t1_ = o_.xz / r_ * angleOf(r_, o_.y) * world_.R_;
  }
  let chart_: vec2f = t1_;
  let p_: vec2f = mix(fr.u_eyeAt.xz + (v_q * fr.u_eyeFrame).xz, chart_, smoothstep(2000.0, 4000.0, length(v_q)));
  v_at = vec3f(p_.x, h, p_.y);
  // (From the eye to the ground itself: its sea's surface, not how far under it a coarse piece's points lie (terrainGlsl.ts DIPS); and on the sphere, not on
  // its triangle, which sags under it between its points, by some hundreds of metres from space: their grid showed in the air before the sea.)
  let bent: f32 = ((2.0 * dot(fr.u_up, v_q) + dot(v_q, v_q) / world_.R_)) / world_.R_;
  let long_: f32 = sqrt(1.0 + bent);
  let dips_: f32 = 0.01 * max(0.0, 2.0 * world_.spacing_ / exp2(v_depth) - 20.0);
  v_rel = ((v_q - fr.u_lift + ((select(max(h, fr.u_land.x), h, h < fr.u_land.x - dips_ - 0.01) - world_.R_ * bent / ((long_ * ((1.0 + long_)))))) * v_way)) * fr.u_eyeFrame;
  v_color = vec3f(0.0);
}

fn main_() {
  fromG();
  var n: vec3f = normalize(v_out);
  ownClimate();
  let px: f32 = max(g_L * 0.7, 0.0005);
  // (What the land is, rock or soil by how steep: by its mesh's slopes, as it was; the finer ones light it only.)
  let mesh: vec3f = n;
  // (Its slopes' normal, G's.)
  n = g_n;
  let mapRead: bool = false;
  var d_: vec3f = vec3f(0.0, 1.0, 0.0);
  let m_: vec4f = vec4f(0.0);
  let w_: vec4f = vec4f(0.0);
  {
    // (How finely its slopes are kept here, m: its mesh's spacing by its depth, less as far as it has turned into its parent, and half that, its
    // slopes at twice its resolution.)
    let spacing: f32 = world_.spacing_ / exp2(v_depth) * select(1.0, 0.5, v_slots.x >= 0);
    let e: f32 = max(70.0, px);
    // (Faded in as its mesh is coarser than e, from a twentieth: under it, too faint to be seen, its reads not made at all. From 10 km up the
    // nearest pieces' slopes are 77 m apart, faded in at a thirtieth: their six reads had been half the land's time there, 2026-12-11.)
    let fade: f32 = max(0.0, smoothstep(e, 2.0 * e, spacing) - 0.05) / 0.95;
    if (fade > 0.0 && fr.u_finer > 0.5) {
      d_ = normalize(v_way);
      // (As its corners read its map, its warmth its climate's at the sea's level, cooler as high as the map has it.)
      let up: vec2f = g_lie.xy;
      byShore_ = hilled(g_lie.z);
      let over_: f32 = g_lie.z;
      formBy(v_climate.x - fr.u_land.z * over_, v_climate.y, k_.y);
      // (Along the chart's x and z there.)
      let ex: vec3f = carried(fr.u_origin[0], fr.u_origin[1], d_) * e;
      let ez: vec3f = carried(fr.u_origin[2], fr.u_origin[1], d_) * e;
      let g: f32 = 0.44 * spacing;
      // (As the pixel sees it and as its mesh has it, its lattices read once for both: relief.ts reliefSlopes.)
      var hs: array<vec2f, 3> = array<vec2f, 3>(vec2f(0.0), vec2f(0.0), vec2f(0.0));
      reliefSlopes(v_q, up, px, 3.0 * px, g, g);
      var seen: vec2f = -vec2f(dot(slopeSeen_, ex), dot(slopeSeen_, ez)) / e;
      var held: vec2f = -vec2f(dot(slopeHeld_, ex), dot(slopeHeld_, ez)) / e;
      // (Its craters with it, as the pixel and its mesh see them.)
      cratersOf6(v_q, ex, ez, e, d_, over_, px, g, &hs);
      let h0: vec2f = hs[0];
      let hx: vec2f = hs[1];
      let hz: vec2f = hs[2];
      seen += vec2f(h0.x - hx.x, h0.x - hz.x) / e;
      held += vec2f(h0.y - hx.y, h0.y - hz.y) / e;
      // (Kept as smooth as its land on a valley's floor: relief.ts floored, docs/LAND_UP_CLOSE_PLAN.md phase 2.)
      n = normalize(n + vec3f(seen.x - held.x, 0.0, seen.y - held.y) * fade * ((1.0 - 0.850 * v_shape.x)));
    }
  }
  o = octOf(n);
}

// (The tile's squares of four one after another, each its lower left, lower right, upper left and upper right pixel.)
fn pixelOf(i: u32) -> vec2u { return vec2u(2u * ((i >> 2u) & 3u) + (i & 1u), 2u * (i >> 4u) + ((i >> 1u) & 1u)); }

@compute @workgroup_size(64)
fn cs(@builtin(workgroup_id) group: vec3u, @builtin(local_invocation_index) i: u32) {
  let p = 8u * group.xy + pixelOf(i);
  if (any(p >= textureDimensions(marks)) || textureLoad(marks, p, 0).x != 1u) { return; }
  gl_FragCoord = vec4f(vec2f(p) + 0.5, 0.0, 1.0);
  main_();
  textureStore(into, p, vec4u(o, 0u, 0u, 0u));
}
