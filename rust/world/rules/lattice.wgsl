//! uses: hash

// (Then the planet's three flat sheets by the same middle, one a pair of its cube's faces: the cell it is in and which face; where in it, m, and where on its face's plane: sheet.wgsl.)
struct Lattices { cell: array<vec4i, 23>, within: array<vec4f, 23>, zero: i32, sheet: array<vec4i, 3>, sheetIn: array<vec4f, 3> }
@group(0) @binding(5) var<uniform> lattices: Lattices;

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

const R_ALL_: array<mat3x3f, 23> = array<mat3x3f, 23>(R0_, R1_, R2_, R3_, R4_, R5_, R6_, R7_, R8_, R9_, R10_, R11_, R12_, R13_, R14_, R15_, R16_, R17_, R18_, R19_, R20_, R21_, R22_);

const SIZE_ALL_: array<f32, 23> = array<f32, 23>(130.0, 47.0, 13.0, 3.0, 1900.0, 620.0, 210.0, 3900.0, 9000.0, 3700.0, 5200.0, 2100.0, 860.0, 340.0, 18.0, 32.0, 102400.0, 25600.0, 6400.0, 1600.0, 400.0, 100.0, 25.0);

var<private> round_: f32 = 0.0;

var<private> crestTop_: f32 = 1.0;

// The same, over some width of the crest's sides: what its gullies' way down is told by (gullies.wgsl), which may not turn at once at its top.
var<private> crestWide_: f32 = 1.0;

fn lost(px: f32, size: f32) -> f32 {
  return smoothstep(0.22, 0.8, px / size);
}

// A wall's least width, in the points it is drawn by (rust-plan/20, part 41, "No teeth"): over fewer its line goes from point to point as a saw's, a quarter of its height at one and
// a half, a sixteenth at this. How far apart those stand, m: the finest land's, told as none (0), stand so far all the same.
const WALL_POINTS_: f32 = 4.0;
fn apart_(px: f32) -> f32 {
  return max(px, world_.spacing_ / 65536.0);
}

// The same for the land's own shapes, whose rules are given 0.44 of it (made/pieces.wgsl `landAt`).
fn apartBy_(g: f32) -> f32 {
  return apart_(g / 0.44);
}

fn latticeD_(i: i32, m: mat3x3f, q: vec3f, n: i32, slot: i32) -> vec4f {
  let p: vec3f = lattices.within[i].xyz + m * q;
  let cell: vec3f = floor(p);
  let c: vec3i = lattices.cell[i].xyz + vec3i(cell);
  let f: vec3f = p - cell;
  let u: vec3f = f * f * (3.0 - 2.0 * f);
  let du: vec3f = 6.0 * f * (1.0 - f);
  // (Its eight corners' numbers, `one3`'s to a bit, their products made once.)
  let x: u32 = u32(c.x) * 374761393u;
  let y: u32 = u32(c.y) * 668265263u;
  let z: u32 = u32(c.z) * 2246822519u;
  let k: u32 = u32(n) * 1274126177u;
  let flat4_: vec4u = vec4u(x, x + 374761393u, x, x + 374761393u) ^ (vec4u(y, y, y + 668265263u, y + 668265263u) ^ vec4u(k));
  var low4_: vec4u = flat4_ ^ vec4u(z);
  var high4_: vec4u = flat4_ ^ vec4u(z + 2246822519u);
  low4_ = (low4_ ^ (low4_ >> vec4u(13u))) * 1103515245u;
  high4_ = (high4_ ^ (high4_ >> vec4u(13u))) * 1103515245u;
  let low_: vec4f = vec4f(low4_ ^ (low4_ >> vec4u(16u))) / 4294967296.0;
  let high_: vec4f = vec4f(high4_ ^ (high4_ >> vec4u(16u))) / 4294967296.0;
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

fn softFrom_(r: vec4f, size: f32, px: f32) -> vec4f {
  let k: f32 = lost(px, size);
  if (k >= 1.0) {
    return vec4f(0.5, 0.0, 0.0, 0.0);
  }
  let s: f32 = 1.16 * (1.0 - k);
  return vec4f(0.5 + s * (r.x - 0.5), s * r.yzw);
}

fn roundedAbs(a: f32, e: f32) -> f32 {
  return select((a * a + e * e) / (2.0 * e), a, a >= e);
}

fn crestFrom_(r: vec4f, size: f32, px: f32, J: mat3x3f) -> vec4f {
  let k: f32 = lost(px, size);
  if (k >= 1.0) {
    return vec4f(0.648, 0.0, 0.0, 0.0);
  }
  let v: f32 = 0.5 + 1.16 * (r.x - 0.5);
  // (Rounded over px, as CREASE has it, along its slope at the point itself; its slope the sharp crest's.)
  let a0_: f32 = abs(2.0 * v - 1.0);
  let e_: f32 = max(round_, min(3.0 * px, 0.1 * size)) * 2.32 * length(transpose(J) * r.yzw);
  let a: f32 = roundedAbs(a0_, e_);
  crestTop_ = select(a0_ / e_, 1.0, a0_ >= e_);
  crestWide_ = smoothstep(0.0, 0.3, a0_);
  return vec4f(1.0 - a + (0.648 - 1.0 + a) * k, -2.0 * select(1.0, -1.0, 2.0 * v - 1.0 < 0.0) * 1.16 * (1.0 - k) * r.yzw);
}

fn latticeIf_(i: i32, m: mat3x3f, size: f32, q: vec3f, n: i32, px: f32, slot: i32) -> vec4f {
  var t1_: vec4f;
  if (lost(px, size) < 1.0) {
    t1_ = latticeD_(i, m, q, n, slot);
  } else {
    t1_ = vec4f(0.5, 0.0, 0.0, 0.0);
  }
  return t1_;
}
