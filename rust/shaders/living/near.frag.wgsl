// The near land on its own triangles: here, its edges (glTrial.ts).
// Made from the game's own shader by rust/tools/makeShaders.mjs; what it shares with the others: land.wgsl.

@group(3) @binding(6) var u_sunMap: texture_depth_2d;

fn shade_u_sunMap(p: vec3f) -> f32 { return textureSampleCompareLevel(u_sunMap, s3_0, p.xy, p.z); }

@group(3) @binding(7) var u_sunMap2: texture_depth_2d;

fn shade_u_sunMap2(p: vec3f) -> f32 { return textureSampleCompareLevel(u_sunMap2, s3_0, p.xy, p.z); }

@group(3) @binding(8) var u_sunMap3: texture_depth_2d;

fn shade_u_sunMap3(p: vec3f) -> f32 { return textureSampleCompareLevel(u_sunMap3, s3_0, p.xy, p.z); }

@group(3) @binding(9) var u_ground: texture_2d_array<f32>;

fn lookBy_u_ground(p: vec3f, dx: vec2f, dy: vec2f) -> vec4f { return textureSampleGrad(u_ground, s3_1, p.xy, i32(round(p.z)), dx, dy); }

fn look_u_ground(p: vec3f, lod: f32) -> vec4f { return textureSampleLevel(u_ground, s3_1, p.xy, i32(round(p.z)), lod); }

@group(3) @binding(20) var s3_0: sampler_comparison;

@group(3) @binding(21) var s3_1: sampler;

var<private> gl_FragCoord: vec4f;

struct Four_ { u: array<vec4f, 2>, W: array<vec4f, 2>, t: array<vec4f, 2>, id: array<vec4u, 2>, runs: array<vec4u, 2>, lies: vec2f, at: vec2f }

struct River_ { r: vec4f, t: f32, known: f32 }

// (Its craters seen at three places a pixel: relief.ts cratersOf6.)
const v_kind: i32 = 4;

var<private> v_at: vec3f;

var<private> v_out: vec3f;

var<private> v_color: vec3f;

const v_thin: f32 = 0.0;

const v_paint: vec4f = vec4f(0.0);

const v_look: vec2f = vec2f(0.0);

var<private> v_rel: vec3f;

// Its piece's depth and how far turned into its parent (terrainGlsl.ts; -1: the old ring mesh), tinted by them or not (the debug view).
var<private> v_depth: f32;

// Its slopes' places and frame (terrainGlsl.ts TERRAIN_VS; the old ring mesh: none), the slopes' atlas.
var<private> v_slots: vec4i;

var<private> v_abk: vec3f;

var<private> v_along: vec3f;

// Its water where its slopes were read last (terrain.ts WATER_KEPT_GLSL): how deep it is, m (under 0: how high the ground stands over it), what a river covers of it, its salt, its gravel.
var<private> pieceWater_: vec4f = vec4f(-60.0, 0.0, 0.0, 0.0);

// A dry world's craters where its slopes were read last (terrain.ts CRATERS_KEPT_GLSL): how high they lie, m, how fresh they are; 0 elsewhere.
var<private> pieceCraters_: vec2f = vec2f(0.0);

// Whether a river is near enough there for each pixel to draw it (riverPixels.ts).
var<private> riversBy_: bool = false;

// Where its own relief is read, from the eye's point (relief.ts: u_cell and u_in the eye's; the old ring mesh: the point itself, none set).
var<private> v_q: vec3f;

var<private> v_way: vec3f;

// How much of the sun's maps' word there is where openAt was last asked: 1 within them, 0 past them.
var<private> mapped_: f32 = 0.0;





// (How many hexagons' rows to a repeat: 2√3, some two hexagons across it.)
const G_HEX: f32 = 3.4641016151377544;

// Material m's height there (0 to 1), as groundRead lays it (its hexagons, the higher over the lower), at the size its shapes are a hand to a stride across
// (DEPTH_SIZE: the middle one, its stones some 30 cm; sand's ripples at the smallest), a pixel px m wide: what its relief is seen in depth by (glTrial.ts
// GROUND_LAY's parallax).


var<private> o: vec4f;

const LOOK0_: mat3x3f = mat3x3f(0.00215616360, 0.00100147272, 0.000130173485, -0.000859575821, 0.00198101014, -0.00100282725, -0.000530115233, 0.000861153565, 0.00215553395);

const LOOK1_: mat3x3f = mat3x3f(0.00421343456, 0.00418118444, -0.00303465160, -0.00256121472, 0.00509131099, 0.00345878245, 0.00448682436, -0.00102014388, 0.00482412252);

const LOOK2_: mat3x3f = mat3x3f(0.0119146913, 0.0121872758, -0.0200507161, 0.00633778693, 0.0199802123, 0.0159105107, 0.0225918871, -0.0120325476, 0.00611107273);

const LOOK3_: mat3x3f = mat3x3f(0.0425844144, -0.0102665517, 0.0502554476, 0.0506492729, -0.00190243906, -0.0433067700, 0.00810328678, 0.0658439298, 0.00658468685);

const LOOK4_: mat3x3f = mat3x3f(-0.170303869, -0.479117391, 0.135836033, 0.120705378, 0.0995655338, 0.502518882, -0.483151233, 0.193756394, 0.0776637350);

const LOOK5_: mat3x3f = mat3x3f(-0.0590947890, -0.105658542, -0.102661296, 0.0687402042, -0.117609466, 0.0814742971, -0.130299093, -0.0141261878, 0.0895425071);

const LOOK6_: mat3x3f = mat3x3f(0.00174650081, -0.139360952, 0.0313630061, -0.112351121, -0.0207104055, -0.0857698553, 0.0882175647, -0.0236171023, -0.109854709);

const LOOK7_: mat3x3f = mat3x3f(0.0657178354, 0.0364863638, -0.0163423111, -0.0312902180, 0.0665136013, 0.0226720725, 0.0248846968, -0.0127218657, 0.0716663503);

const LOOK8_: mat3x3f = mat3x3f(0.198431882, -0.0234760709, 0.181988135, -0.0890127544, 0.222083919, 0.125703943, -0.160460390, -0.152228860, 0.155321783);

const LOOK9_: mat3x3f = mat3x3f(0.142310659, -0.00902980588, 0.183710172, 0.161141822, 0.118110964, -0.119022694, -0.0886807647, 0.200128836, 0.0785331721);

const LOOK10_: mat3x3f = mat3x3f(0.00461926982, -0.150018911, -0.126173452, 0.194617386, -0.0115825857, 0.0208966076, -0.0234411358, -0.125725579, 0.148628204);

const LOOK11_: mat3x3f = mat3x3f(-0.0232774670, -0.0135923181, -0.0868209147, 0.0855208368, 0.0171608232, -0.0256155309, 0.0202190209, -0.0882338815, 0.00839262519);

const LOOK12_: mat3x3f = mat3x3f(0.122217697, -0.122320727, 0.100501116, -0.0171438265, -0.136445002, -0.145220007, 0.157381459, 0.0801274060, -0.0938651964);

const LOOK13_: mat3x3f = mat3x3f(-0.00991197034, -0.0110034133, 0.00764562078, -0.0133025585, 0.00921978115, -0.00397685199, -0.00160392026, -0.00846748538, -0.0142655848);

const LOOK14_: mat3x3f = mat3x3f(-0.0117890457, -0.0125075313, 0.0125408767, -0.0111579664, -0.00645515188, -0.0169270294, 0.0137554249, -0.0159557576, -0.00298255111);

const LOOK15_: mat3x3f = mat3x3f(-0.0000656236592, -0.000762706734, -0.000805319735, -0.000158078605, -0.000792061680, 0.000763031684, -0.00109784907, 0.000159639077, -0.0000617306680);

const LOOK16_: mat3x3f = mat3x3f(-0.00222640683, 0.000124471642, 0.00373245377, 0.00362373535, 0.00112260953, 0.00212411903, -0.000902909987, 0.00419855289, -0.000678600698);

const LOOK17_: mat3x3f = mat3x3f(0.00488335595, -0.000582446457, 0.00187467911, 0.00151492474, -0.00207838333, -0.00459196655, 0.00124846653, 0.00480019894, -0.00176075338);

const LOOK20_: mat3x3f = mat3x3f(0.0000272825742, 0.0000247134025, 0.0000111444527, -0.0000184531347, 0.0000285117329, -0.0000180513946, -0.0000198603350, 0.00000745779905, 0.0000320817435);

const LOOK21_: mat3x3f = mat3x3f(0.000128434678, 0.0000133525888, 0.0000457327950, -0.0000285421805, 0.000126851199, 0.0000431203446, -0.0000381460889, -0.0000499572673, 0.000121714396);

const LOOK23_: mat3x3f = mat3x3f(0.000325388065, 0.0000428347996, 0.0000583000717, -0.0000479468937, 0.000328841105, 0.0000259948934, -0.0000541739218, -0.0000337612062, 0.000327164299);

const LOOK24_: mat3x3f = mat3x3f(0.00113198589, 0.000525773180, 0.0000683410794, -0.000451277306, 0.00104003032, -0.000526484304, -0.000278310497, 0.000452105621, 0.00113165532);

const LOOK25_: mat3x3f = mat3x3f(0.00332639571, 0.00330093508, -0.00239577758, -0.00202201162, 0.00401945605, 0.00273061772, 0.00354222976, -0.000805376745, 0.00380851778);

const LOOK35_: mat3x3f = mat3x3f(-0.000365788767, -0.000213593571, -0.00136432866, 0.00134389886, 0.000269670078, -0.000402529771, 0.000317727471, -0.00138653242, 0.000131884110);

var<private> byShore_: f32 = 1.0;

var<private> whole_: f32 = 0.0;

var<private> mean_: f32 = 0.0;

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

// (How steep the crest read last still is there, 0 on its rounded top's line to 1 past it: its slope's share, for reliefSlope.)
var<private> crestTop_: f32 = 1.0;

// (reliefOf's and reliefOf2's lattices, each read in one of two loops, its body compiled once, not a dozen times: copied out, Windows' compiler took
// most of a minute over the land's shader, 2026-12-11. At the point: its hills, its warp's three, its hills' two finer, its finest crest; at the
// warped point: the uplands' two crests, the massif's, its spurs', its finer crests'. Each only where the land has it.)






// Its hills, uplands and massifs (relief.ts heldRelief: the same), as mountainous and as cut as land has it, faded by px, its hills by their own,
// each size held by the slopes of the larger ones (HOLD: docs/LAND_UP_CLOSE_PLAN.md phase 2); their slopes² summed kept for its finest bumps (fineOf).
// (Its sizes under a kilometre's rise about their means: what a valley's floor smooths, floored.)
var<private> slopes_: f32;

var<private> fineRise_: f32;

// What a place's wet ground goes by, set before its covers are chosen (wetGround.ts WetHere; dry as it is here).
var<private> wetLow_: f32 = 1000.0;

var<private> wetSoft_: f32 = 0.0;

var<private> wetTan_: f32 = 10.0;

var<private> wetFloor_: f32 = 0.0;

var<private> wetTide_: f32 = 0.0;

var<private> wetRun_: f32 = 0.0;

// Its craters' height there, m (relief.ts cratersOf): a world without water's high ground and plains told by its ground as it lies under them; only where
// its height is near the ones that part them (craterNear: farther, its craters change nothing of it but on a big one's rim).
var<private> craterUnder_: f32 = 0.0;

// How fresh its ground is there, 0 to 1 (relief.ts craterFresh): a young crater's bowl, ejecta and rays.
var<private> craterFresh_: f32 = 0.0;

// Each cover's share of the spot, one float each (the card keeps them as it keeps any other, not as an array): cw0_ ice to cw9_ desert, COVERS' order.
var<private> cw0_: f32;

var<private> cw1_: f32;

var<private> cw2_: f32;

var<private> cw3_: f32;

var<private> cw4_: f32;

var<private> cw5_: f32;

var<private> cw6_: f32;

var<private> cw7_: f32;

var<private> cw8_: f32;

var<private> cw9_: f32;

var<private> cw10_: f32;

var<private> cw11_: f32;

var<private> cw12_: f32;

var<private> cw13_: f32;

var<private> cw14_: f32;

var<private> cw15_: f32;

var<private> cw16_: f32;

var<private> cw17_: f32;

var<private> cw18_: f32;

var<private> cw19_: f32;

var<private> cw20_: f32;

var<private> cw21_: f32;

var<private> cw22_: f32;

var<private> cw23_: f32;

var<private> cw24_: f32;

var<private> cw25_: f32;

var<private> cw26_: f32;

var<private> cw27_: f32;

var<private> cw28_: f32;

var<private> cw29_: f32;

var<private> cw30_: f32;

var<private> cw31_: f32;

// (The terrain lit pixel by pixel, by its own height and its own star's height there (globeGlsl.ts starLitAt), its woods and stones too:
// docs/real-sky-plan/05 phase 3. All else by the eye's, u_direct and u_ambient.)
var<private> landDirect_: vec3f;

var<private> landAmbient_: vec3f;

var<private> landGround_: vec3f;

// Of its ground, how much is bare for its water's sake, its salt's crust, its gravel, its shore's wet edge, its water and its ice (nearWaterPaint.ts).
var<private> bared_: f32 = 0.0;

var<private> saltK_: f32 = 0.0;

var<private> gravelK_: f32 = 0.0;

var<private> dampK_: f32 = 0.0;

var<private> waterK_: f32 = 0.0;

var<private> riverK_: f32 = 0.0;

var<private> filmK_: f32 = 0.0;

var<private> iceK_: f32 = 0.0;

// Its wet ground's mud, bare at its water's edge, and a bog's pools (wetGround.ts).
var<private> mudK_: f32 = 0.0;

var<private> poolK_: f32 = 0.0;

// 1 where its sea does not reach (terrain.ts sealess).
var<private> sealess_: f32 = 0.0;

// Its own place's climate (docs/LAND_UP_CLOSE_PLAN.md phase 1: no country of the gate's): its warmth at the sea's level and its rain, its patch's
// (terrainGlsl.ts pass 0), its seasons' swing and its rain's season, its first level's: its summer so high (m over the gate's ground), what grows by it
// (land.ts woodedAt, the trees: their climate the same, globe.ts climateAt).
// Where it lies (terrainGlsl.ts pass 0): a valley's floor, a ridge, a closed hollow's depth, m (to 64).
// Its climate's year and the way north (TERRAIN_VS, at its vertices: read aside as the trees' is, globe.ts climateAt). (B: G's, glLandOnce.ts.)
var<private> v_fires: i32;

var<private> v_climate: vec2f;

var<private> v_shape: vec3f;

var<private> v_k: vec3f;

var<private> v_north: vec3f;

var<private> own_: vec4f;

var<private> k_: vec3f;

// Which of them reach what is drawn here, a bit each (glTerrain.ts): the rest not asked.
var<private> fireMask_: i32 = -1;

var<private> fireYears_: f32 = 1000000000.0;

var<private> fireEdge_: f32 = 0.0;

var<private> fireThick_: f32 = 0.0;

var<private> fireMolten_: f32 = -1e5;

var<private> fireAsh_: f32 = 0.0;

var<private> fireAshYears_: f32 = 1000000000.0;

var<private> fireField_: f32 = -1e5;

var<private> firePool_: f32 = -1e5;

var<private> firePoolWide_: f32 = 1.0;

// Where it is from the nearest of them, its east and its north, m.
var<private> firePlace_: vec2f = vec2f(0.0);

var<private> burnt_: f32 = 0.0;

var<private> burntAsh_: f32 = 0.0;

// Its covers here (cover.ts: one a spot, a pixel wide at their borders) and their tones now, mixed by their shares: its open ground's plants, its woods'
// canopy, its soil, how wooded (docs/LAND_UP_CLOSE_PLAN.md phase 3); the season's warmth now over its year's (its north's or its south's).
var<private> grassC_: vec3f;

var<private> leafC_: vec3f;

// How much of the north's year a place has (its woods' crowns, canopy.ts crownNorth_).
var<private> north_: f32 = 1.0;

var<private> soilC_: vec3f;

var<private> woodedC_: f32;

// How much of it its crowns hide, seen from above (cover.ts CROWNS_GLSL): what is painted where no tree is drawn.
var<private> crownsC_: f32;

// How its trees stand there, where it lies (cover.ts standHere, biomeKit.ts stand).
var<private> standC_: vec3f;

// How many firs are among its woods' trees (cover.ts firShare).
var<private> firsC_: f32;

var<private> seasonC_: f32;

// The field that breaks its covers' borders there (and its snow's: none of its ice's, nearWaterPaint.ts).
var<private> fieldC_: f32;

var<private> snowNow_: f32;

// How much of it a river's water hides, worked out by each pixel (riverPixels.ts).
var<private> shareK_: f32 = 0.0;

// How much of it is sinter, a pool; the light it gives of its own, lit by what is molten.
var<private> sinterK_: f32 = 0.0;

var<private> springK_: f32 = 0.0;

var<private> fireGlow_: vec3f = vec3f(0.0);

var<private> crownNorth_: f32 = 1.0;

// The eye's height over the level there (its sine); how many firs among its trees; its crowns' colour; how much of what is painted there is crowns.
var<private> crownUp_: f32 = 0.0;

var<private> firs_: f32 = 0.0;

var<private> crown_: vec3f = vec3f(0.0);

var<private> canopy_: f32 = 0.0;

// How much of the place is wooded covers' (none: its crowns have no colour); its crowns' light.
var<private> crownedBy_: f32 = 0.0;

var<private> crownLit_: vec3f = vec3f(0.0);

// How much of its visible ground is its woods' floor: in their shade, where no map of the sun's has it.
var<private> floor_: f32 = 0.0;

// How much of what is seen there is its woods' crowns, how thick they stand.
// How high its land stands there as the near land has it, m over the gate's ground (glTrial.ts): what its climate goes by. Its own relief's noise, made for its coasts,
// had drawn a net of snow over every high country from 1,000 km up (2026-12-16).
var<private> landHigh_: f32 = 0.0;

// How steeply its ground is looked down on there, its own slope's way up (the sine).
var<private> grazes_: f32 = 1.0;

var<private> canopyFar_: f32 = 0.0;

var<private> woodsFar_: f32 = 0.0;

// The colours the far land and the ground at one's feet share (docs/land-up-close-plan/10 R1): its trees' tops' lumps (and its soil's patches), its
// meadow's grass, its rock in bands by height (its bare rock's, its cover's too).
// (Worked out once a pixel, before either is drawn and out of their branches (basesAt): their derivatives taken where every pixel takes them, each
// read once. Within the branches, copied into both, they had doubled the land's compile on Windows, 2026-12-11.)
var<private> tops_: f32;

var<private> meadow_: vec3f;

var<private> stone_: vec3f;

var<private> soil_: f32;

var<private> standsC_: f32 = 0.0;

var<private> lines_: vec2f;

// (What its textures are chosen by, docs/land-up-close-plan/10 phase 2: the ground at one's feet's grass and litter, the far land's woods; 0 where
// that one isn't drawn.)
var<private> grown_g: f32 = 0.0;

var<private> under_g: f32 = 0.0;

var<private> woods_g: f32 = 0.0;

// The ground at one's feet (docs/land-up-close-plan/10-one-ground-at-every-distance.md R1): the far land's own colours (its meadow, its soil, its woods
// where its cover is woods, its cover's rock and snow, its snow lying now, its lines), each with its detail round it, its mean theirs, so that as it
// fades into the far land's nothing changes but the detail: blades over its grass, litter under the trees, grit and stones over rock, snow a little
// uneven. steep and lines by its big forms, as the far land's.
const plantsOn_: bool = true;

fn slopesRaw(v: vec2u) -> vec4f {
  return vec4f(f32(v.x & 65535u), f32(v.x >> 16u), f32(v.y & 65535u), f32(v.y >> 16u));
}

fn slopesFrom(raw: vec4f) -> vec4f {
  return raw * 0.00003051850947599719 - 1.000030518509476;
}

fn cratersKept() -> bool {
  return world_.kit_.x > 0.5 && world_.craterRule_.x > 0.0;
}

fn cratersFrom(v: u32) -> vec2f {
  return vec2f(((f32(v >> 8u) - 8388608.0)) / 256.0, f32(v & 255u) / 255.0);
}

fn waterKept() -> bool {
  return world_.kit_.x < 0.5;
}

// Its gravel, and whether its sea does not reach there, from the last of the four (mixed between its places).
fn gravelOf(w: f32) -> f32 {
  return max(0.0, select(w, -1.0 - w, w < -0.5));
}

fn sealess(w: f32) -> f32 {
  return step(w, -0.5);
}

fn waterFrom(v: u32) -> vec4f {
  let root: f32 = f32(v >> 19u) * 0.002930045171529728 + -8.0;
  return vec4f(root * abs(root), f32(((v >> 12u)) & 127u) / 127.0, ((f32(((v >> 5u)) & 127u) - 63.0)) / 63.0, select(f32(v & 15u) / 15.0, -1.0 - f32(v & 15u) / 15.0, ((v & 16u)) != 0u));
}

fn slopesAt(slot: i32, t: vec2f) -> vec4f {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let f: vec2f = clamp(t, vec2f(0.0), vec2f(64.0));
  let i: vec2i = min(vec2i(f), vec2i(63));
  let w: vec2f = f - vec2f(i);
  let a_: vec4u = fetch_u_slopes(base + i, 0);
  let b_: vec4u = fetch_u_slopes(base + i + vec2i(1, 0), 0);
  let c_: vec4u = fetch_u_slopes(base + i + vec2i(0, 1), 0);
  let e_: vec4u = fetch_u_slopes(base + i + vec2i(1, 1), 0);
  if (waterKept()) {
    var by_: vec4u = vec4u(a_.z, b_.z, c_.z, e_.z);
    if (any((by_ & vec4u(262144u)) != vec4u(0u))) {
      riversBy_ = true;
    }
    by_ &= vec4u(~507904u);
    pieceWater_ = mix(mix(waterFrom(by_.x), waterFrom(by_.y), w.x), mix(waterFrom(by_.z), waterFrom(by_.w), w.x), w.y);
  } else if (cratersKept()) {
    pieceCraters_ = mix(mix(cratersFrom(a_.z), cratersFrom(b_.z), w.x), mix(cratersFrom(c_.z), cratersFrom(e_.z), w.x), w.y);
  }
  let a: vec2u = a_.xy;
  let b: vec2u = b_.xy;
  let c: vec2u = c_.xy;
  let e: vec2u = e_.xy;
  return slopesFrom(mix(mix(slopesRaw(a), slopesRaw(b), w.x), mix(slopesRaw(c), slopesRaw(e), w.x), w.y));
}

// A point's two rivers, the first at its place, the second beside it (riverPixels.ts secondAt), and its water's number, which has the rest of which they are.
fn riversAt(slot: i32, p: vec2i) -> vec3u {
  let base: vec2i = vec2i(slot % 32, slot / 32) * 65;
  let one: vec2u = fetch_u_slopes(base + 2 * p, 0).wz;
  return vec3u(one.x, fetch_u_slopes(base + select(vec2i(2 * ((p.y % 32)) + 1, select(3, 1, p.y < 32)), 2 * p + vec2i(1, 0), p.x < 32), 0).w, one.y);
}

fn bankOf(W: f32) -> f32 {
  return min(2.5, 0.5 * min(1.0, W / 1.5) + 0.008 * W);
}

fn deepOf(W: f32) -> f32 {
  return min(12.0, 0.5 * min(1.0, W / 1.5) + 0.035 * W);
}

fn bedOf(W: f32, threads: f32) -> f32 {
  return W * ((1.0 + 1.5 * max(0.0, threads) + 1.3 * max(0.0, -threads)));
}

fn ownOf(W: f32, threads: f32) -> f32 {
  return W * ((1.0 - 0.58 * max(0.0, threads) - 0.6 * max(0.0, -threads)));
}

fn barOf(off: f32, a: f32, wide: f32) -> f32 {
  return select(max(-0.7, -0.06 * max(0.0, min(off, a - wide))), 1.0 * ((1.0 - (a / wide) * ((a / wide)))), a < wide);
}

fn riverBed(off: f32, W: f32, threads: f32, lies: vec2f, bank: f32) -> f32 {
  let braids: f32 = max(0.0, threads);
  let branches: f32 = max(0.0, -threads);
  let s: f32 = abs(off);
  let own: f32 = ownOf(W, threads);
  let a: f32 = select(abs(off - 0.45 * braids * lies.x * W), min(s, min(abs(off - 1.3 * branches * lies.x * W), abs(off - 1.3 * branches * lies.y * W))), branches > 0.0);
  let wide: f32 = bank / 0.35;
  var t1_: f32;
  if (a < own) {
    t1_ = bank + deepOf(own) * ((1.0 - (a / own) * ((a / own))));
  } else {
    t1_ = max(0.0, bank * ((1.0 - ((a - own)) / wide)));
  }
  var z: f32 = t1_;
  if (braids > 0.0) {
    z = max(z, ((bank + barOf(a - own, abs(off - ((0.45 * braids * lies.x + 1.7 * lies.y)) * W), 0.3 * W) * braids)) * clamp(1.0 - ((s - bedOf(W, braids))) / wide, 0.0, 1.0) * min(1.0, 2.0 * braids));
  }
  return z;
}

// How much of a river's water is there beside the one it runs into, that so far off, lies where its threads lie (known false: to its middle), foot how wide what looks is.
fn keepBy(side: f32, off: f32, W: f32, threads: f32, lies: vec2f, known: bool, foot: f32) -> f32 {
  if (W <= 0.0) {
    return 1.0;
  }
  let braids: f32 = select(0.0, max(0.0, threads), known);
  let branches: f32 = select(0.0, max(0.0, -threads), known);
  let main_: f32 = 0.45 * braids * lies.x;
  let two: vec2f = side * 1.3 * branches * lies;
  let first: f32 = select(max(side * main_, side * ((main_ + select(0.0, 1.7 * lies.y, braids > 0.0)))), max(0.0, max(two.x, two.y)), branches > 0.0);
  return 1.0 - smoothstep(0.0, W * ((1.0 - 0.58 * braids - 0.6 * branches)) + foot, first * W - side * off);
}

fn bankMet(own: f32, off: f32, W: f32, threads: f32) -> f32 {
  var t1_: f32;
  if (W <= 0.0) {
    t1_ = own;
  } else {
    t1_ = mix(own, bankOf(W), 1.0 - smoothstep(0.0, 220.0, abs(off) - bedOf(W, threads)));
  }
  return t1_;
}

fn between_(v: vec4f, at: vec2f) -> f32 {
  return mix(mix(v.x, v.y, at.x), mix(v.z, v.w, at.x), at.y);
}

fn fourAt(slot: i32, g_in: vec2f) -> Four_ {
  var g = g_in;
  var q: Four_;
  g = clamp(g, vec2f(0.0), vec2f(32.0));
  let i: vec2i = min(vec2i(g), vec2i(31));
  q.at = g - vec2f(i);
  let p0: vec3u = riversAt(slot, i);
  let p1: vec3u = riversAt(slot, i + vec2i(1, 0));
  let p2: vec3u = riversAt(slot, i + vec2i(0, 1));
  let p3: vec3u = riversAt(slot, i + 1);
  let a: vec4u = vec4u(p0.x, p1.x, p2.x, p3.x);
  let b: vec4u = vec4u(p0.y, p1.y, p2.y, p3.y);
  let rest: vec4u = vec4u(p0.z, p1.z, p2.z, p3.z) >> vec4u(14);
  for (var k: i32 = 0; k < 2; k++) {
    let v: vec4u = select(b, a, k == 0);
    q.W[k] = 0.25 * exp(vec4f(((v >> vec4u(11))) & vec4u(63u)) * 0.13808753568587606);
    q.u[k] = sinh(((vec4f(v & vec4u(2047u)) - 1024.0)) * 0.008785138647396846) * q.W[k];
    q.t[k] = ((vec4f(((v >> vec4u(20))) & vec4u(7u)) - 3.0)) / 3.0;
    q.id[k] = ((((v >> vec4u(17))) & vec4u(7u))) | (((select(rest >> vec4u(2), rest, k == 0) & vec4u(3u)) << vec4u(3)));
    q.runs[k] = v >> vec4u(30);
  }
  q.lies = vec2f(between_(vec4f(((a >> vec4u(23))) & vec4u(127u)), q.at), between_(vec4f(((b >> vec4u(23))) & vec4u(127u)), q.at)) / 63.0 - 1.0;
  return q;
}

fn riverIn(q: Four_, id: u32, off: f32, j: i32, apart: f32) -> River_ {
  let a: vec4f = vec4f((q.id[0] == vec4u(id)));
  let b: vec4f = vec4f((q.id[1] == vec4u(id))) * ((1.0 - a));
  var u: vec4f = a * q.u[0] + b * q.u[1];
  var W: vec4f = a * q.W[0] + b * q.W[1];
  var t: vec4f = a * q.t[0] + b * q.t[1];
  let from_: vec4f = apart * select(select(select(select(vec4f(1.4143, 1.0, 1.0, 0.0), vec4f(1.0, 1.4143, 0.0, 1.0), j == 2), vec4f(1.0, 0.0, 1.4143, 1.0), j == 1), vec4f(0.0, 1.0, 1.0, 1.4143), j == 0), vec4f(1.4143), j < 0);
  let k: vec4f = ((a + b)) * step(abs(u - off), 1.1 * from_ + min(0.5 * from_, vec4f(250.0)) + 0.03 * abs(off) + 0.1 * W + 0.1);
  let n: f32 = dot(k, vec4f(1.0));
  if (id == 0u || n < 0.5) {
    return River_(vec4f(1e7, 0.0, 0.0, 0.0), 0.0, 0.0);
  }
  // (A point that does not keep it, by the three that do; by fewer, farther off it than they are: two others are nearer there.)
  let m: f32 = dot(k, u) / n;
  u = mix(select(vec4f(m + select(1.0, -1.0, m < 0.0) * apart), vec4f(u.y + u.z - u.w, u.x + u.w - u.z, u.x + u.w - u.y, u.y + u.z - u.x), n > 2.5), u, k);
  W = mix(vec4f(dot(k, W) / n), W, k);
  t = mix(vec4f(dot(k, t) / n), t, k);
  var t1_: f32;
  if (n > 2.5) {
    t1_ = 1.0;
  } else {
    t1_ = smoothstep(0.0, 0.5, between_(k, q.at));
  }
  let known: f32 = t1_;
  return River_(vec4f(between_(u, q.at), mix(u.y - u.x, u.w - u.z, q.at.y), mix(u.z - u.x, u.w - u.y, q.at.x), between_(W, q.at)), between_(t, q.at), known);
}

fn hides_(deep: f32) -> f32 {
  let d: f32 = 1.6 * deep;
  return 1.0 - 1.0 / ((1.0 + 0.67 * d + 0.14 * d * d));
}

fn over_(x: f32, w: f32, c: f32, h: f32) -> f32 {
  return clamp(((min(x + 0.5 * w, c + h) - max(x - 0.5 * w, c - h))) / w, 0.0, 1.0);
}

fn thread_(x: f32, w: f32, c: f32, h: f32, deep: f32) -> f32 {
  let share: f32 = over_(x, w, c, h);
  if (share <= 0.0) {
    return 0.0;
  }
  let t: f32 = ((0.5 * ((max(x - 0.5 * w, c - h) + min(x + 0.5 * w, c + h))) - c)) / h;
  return share * mix(1.0 - exp(-1.6 * deep * max(0.0, 1.0 - t * t)), hides_(deep), smoothstep(0.3, 1.5, w / h));
}

// A river in a pixel (riverLook, shownDepth): how deep, how much of it its water hides, how much is its bare bed.
fn riverLook(off: f32, w: f32, W: f32, threads: f32, lies: vec2f, bank: f32, keep: f32) -> vec3f {
  let braids: f32 = max(0.0, threads);
  let branches: f32 = max(0.0, -threads);
  let own: f32 = ownOf(W, threads);
  let bed: f32 = bedOf(W, threads);
  let deep: f32 = deepOf(own);
  let far: f32 = abs(off) - bed;
  var depth: f32 = riverBed(off, W, threads, lies, bank) * keep - bank - 0.04 * max(0.0, far - bank / 0.35) - 60.0 * ((1.0 - keep));
  let c: f32 = 0.45 * braids * lies.x * W;
  var share: vec2f = vec2f(thread_(off, w, c, own, deep), over_(off, w, c, own));
  let parted: f32 = braids * 1.0 - bank * ((1.0 - braids));
  let half_: f32 = select(0.0, 0.3 * W * sqrt(parted / max(1e-3, braids * 1.0)), parted > 0.0);
  if (half_ > 0.0) {
    let at: f32 = c + 1.7 * lies.y * W;
    share = max(share, vec2f(thread_(off, w, at, half_, parted), over_(off, w, at, half_)));
  }
  if (branches > 0.0) {
    for (var k: i32 = 0; k < 2; k++) {
      let at: f32 = 1.3 * branches * select(lies.y, lies.x, k == 0) * W;
      share = max(share, vec2f(thread_(off, w, at, own, deep), over_(off, w, at, own)));
    }
  }
  if (threads != 0.0) {
    let lapped: f32 = select(((1.0 + 2.0 * branches)) * ((1.0 - 0.2 * branches)), 1.0 - 0.14 * braids, braids > 0.0);
    share = mix(share, vec2f(own * hides_(deep) + half_ * hides_(max(0.0, parted)), own + half_) * lapped / bed * over_(off, w, 0.0, bed), smoothstep(0.3, 1.0, w / W));
  }
  let bare: f32 = mix(1.0 - smoothstep(-0.1 * W, bank / 0.35, far), over_(off, w, 0.0, bed + 0.5 * ((bank / 0.35 - 0.1 * W))), smoothstep(0.1, 0.4, w / bed));
  share *= keep;
  if (share.y >= 0.85) {
    depth = -log(max(1e-4, 1.0 - share.x)) / 1.6;
  } else {
    depth = mix(depth, min(depth, select(-bank - 0.01 * w, -0.35, braids > 0.5)), smoothstep(0.3, 1.0, w / select(bank / 0.35, 5.0, braids > 0.5)));
  }
  return vec3f(depth, share.x, smoothstep(0.3, 0.6, braids) * bare * keep);
}

// What its rivers make of a piece's water at a pixel (pieceWater_, as its points have it before). slot, ab: its piece and where on it (its points); parent, abp, k: its parent, the same there, how far it has turned into it;
// dx, dy: how far ab moves in a pixel; apart: how far apart its points are, m.
fn riversOver(slot: i32, ab: vec2f, parent: i32, abp: vec2f, k: f32, dx: vec2f, dy: vec2f, apart: f32) {
  let q: Four_ = fourAt(slot, ab);
  let j: i32 = select(0, 1, q.at.x > 0.5) + select(0, 2, q.at.y > 0.5);
  let id0: u32 = q.id[0][j];
  let id1: u32 = q.id[1][j];
  if (id0 + id1 == 0u) {
    return;
  }
  var one: River_ = riverIn(q, id0, q.u[0][j], j, apart);
  var two: River_ = riverIn(q, select(id1, 0u, id1 == id0), q.u[1][j], j, apart);
  var lies: vec2f = q.lies;
  if (parent >= 0 && k > 0.0) {
    let p: Four_ = fourAt(parent, abp);
    let a: River_ = riverIn(p, id0, one.r.x, -1, 2.0 * apart);
    let b: River_ = riverIn(p, select(id1, 0u, id1 == id0), two.r.x, -1, 2.0 * apart);
    // (As far as its parent knows of it.)
    one = River_(vec4f(mix(one.r.x, a.r.x, k * a.known), one.r.yz, mix(one.r.w, a.r.w, k * a.known)), mix(one.t, a.t, k * a.known), one.known * mix(1.0, a.known, k));
    two = River_(vec4f(mix(two.r.x, b.r.x, k * b.known), two.r.yz, mix(two.r.w, b.r.w, k * b.known)), mix(two.t, b.t, k * b.known), two.known * mix(1.0, b.known, k));
    lies = mix(lies, p.lies, k);
  }
  let off: vec2f = vec2f(one.r.x, two.r.x);
  let foot: vec2f = vec2f(length(vec2f(dot(one.r.yz, dx), dot(one.r.yz, dy))), length(vec2f(dot(two.r.yz, dx), dot(two.r.yz, dy)))) + 1e-4;
  var depth: f32 = -60.0;
  var share: f32 = 0.0;
  var bare: f32 = 0.0;
  var held: f32 = 0.0;
  var wide: f32 = 1.0;
  for (var i: i32 = 0; i < 2; i++) {
    let W: f32 = select(two.r.w, one.r.w, i == 0);
    let known: f32 = select(two.known, one.known, i == 0);
    if (known <= 0.0 || W <= 0.0) {
      continue;
    }
    let t: f32 = select(two.t, one.t, i == 0);
    let runs: u32 = q.runs[i][j];
    var bank: f32 = bankOf(W);
    var keep: f32 = 1.0;
    let other: f32 = select(one.known, two.known, i == 0);
    if (runs > 0u && other > 0.0) {
      let M: f32 = select(one.r.w, two.r.w, i == 0);
      let tm: f32 = select(one.t, two.t, i == 0);
      let om: f32 = select(off.x, off.y, i == 0);
      keep = mix(1.0, keepBy(select(-1.0, 1.0, runs == 1u), om, M, tm, lies, true, select(foot.x, foot.y, i == 0)), other);
      bank = mix(bank, bankMet(bank, om, M, tm), other);
    }
    let x: f32 = select(off.y, off.x, i == 0);
    let w: f32 = select(foot.y, foot.x, i == 0);
    var look: vec3f = riverLook(x, w, W, t, lies, bank, keep);
    look.x -= 3.0 * ((1.0 - known));
    let t1_: vec2f = vec2f(known);
    look.y *= t1_.x;
    look.z *= t1_.y;
    if (look.x > depth) {
      depth = look.x;
      held = smoothstep(2.8, 6.0, 2.0 * W / apart);
    }
    if (look.z > bare) {
      wide = w / bedOf(W, t);
    }
    share = max(share, look.y);
    bare = max(bare, look.z);
  }
  let was: vec4f = pieceWater_;
  // (None of it in a lake's water, over it.)
  let lake: f32 = select(0.0, smoothstep(0.0, 0.3, was.x - max(depth, 0.0)), was.y <= 0.0);
  pieceWater_.x = mix(max(was.x, depth), was.x, held);
  pieceWater_.y = 0.023622 * select(min(1.0, was.y / 0.023622), 1.0, depth >= was.x) + 0.976378 * share * ((1.0 - held)) * ((1.0 - lake));
  // (Its bare bed as its gravel is painted, by how much of the pixel it takes: nearWaterPaint.ts gravelK_.)
  let stones: f32 = select(0.0, mix(bare, 0.2 + 0.3 * ((0.5 - sin(asin(1.0 - 2.0 * min(1.0, bare)) / 3.0))), smoothstep(0.1, 0.4, wide)), bare > 0.0);
  let dry: bool = was.w < -0.5;
  let g: f32 = max(select(was.w, -1.0 - was.w, dry), stones);
  pieceWater_.w = select(g, -1.0 - g, dry);
}

fn shadowAt_sunMap2(q: vec3f, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap2(vec3f(q.xy + ((vec2f(f32(i & 1), f32(i >> 1u)) - 0.5)) * texel, q.z - bias));
  }
  return sum;
}

fn shadowAt_sunMap(q: vec3f, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap(vec3f(q.xy + ((vec2f(f32(i & 1), f32(i >> 1u)) - 0.5)) * texel, q.z - bias));
  }
  return sum;
}

fn shadowAt_sunMap3(q: vec3f, texel: f32, bias: f32) -> f32 {
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_sunMap3(vec3f(q.xy + ((vec2f(f32(i & 1), f32(i >> 1u)) - 0.5)) * texel, q.z - bias));
  }
  return sum;
}

fn openAt(at: vec3f, n: vec3f) -> f32 {
  var open_: f32 = 1.0;
  mapped_ = 0.0;
  if (fr.u_shaded < 0.5) {
    return open_;
  }
  let q: vec3f = (fr.u_sunsee * vec4f(at + n * 0.03, 1.0)).xyz * 0.5 + 0.5;
  let in1: f32 = smoothstep(0.0, 0.06, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y))) * step(q.z, 1.0);
  if (in1 < 1.0) {
    let q2: vec3f = (fr.u_sunsee2 * vec4f(at + n * 0.15, 1.0)).xyz * 0.5 + 0.5;
    let in2: f32 = smoothstep(0.0, 0.08, min(min(q2.x, q2.y), min(1.0 - q2.x, 1.0 - q2.y))) * step(q2.z, 1.0);
    if (in2 > 0.0) {
      open_ = mix(1.0, shadowAt_sunMap2(q2, 1.0 / 2048.0, 0.0012), in2);
    }
    mapped_ = in2;
  }
  mapped_ = max(mapped_, in1);
  if (in1 > 0.0) {
    open_ = mix(open_, shadowAt_sunMap(q, 1.0 / 4096.0, 0.00012), in1);
  }
  let q3: vec3f = (fr.u_sunsee3 * vec4f(at + n * 0.02, 1.0)).xyz * 0.5 + 0.5;
  if (all((q3 > vec3f(0.01))) && all((q3 < vec3f(0.99)))) {
    open_ = min(open_, shadowAt_sunMap3(q3, 1.0 / 1024.0, 0.0003));
  }
  return open_;
}

fn landOpen(rel: vec3f, n: vec3f) -> f32 {
  if (fr.u_landShaded <= 0.0) {
    return 1.0;
  }
  let q: vec3f = (fr.u_landSee * vec4f(rel + n * 30.0, 1.0)).xyz * 0.5 + 0.5;
  let inside: f32 = smoothstep(0.0, 0.05, min(min(q.x, q.y), min(1.0 - q.x, 1.0 - q.y)));
  if (inside <= 0.0 || q.z >= 1.0) {
    return 1.0;
  }
  var sum: f32 = 0.0;
  for (var i: i32 = 0; i < 4; i++) {
    sum += 0.25 * shade_u_landMap(vec3f(q.xy + ((vec2f(f32(i & 1), f32(i >> 1u)) - 0.5)) / 2048.0, q.z - 0.0002));
  }
  return mix(1.0, sum, inside * fr.u_landShaded);
}

fn gMixed(v_in: vec3u) -> u32 {
  var v = v_in;
  v = v * 1664525u + 1013904223u;
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  v ^= v >> vec3u(16u);
  v.x += v.y * v.z;
  v.y += v.z * v.x;
  v.z += v.x * v.y;
  return (v.x ^ v.y) ^ v.z;
}

// Where in the texture the hexagon round corner shows from (repeats), for material m at size s.
fn gPart(corner: vec2i, s: i32, m: i32) -> vec2f {
  let h: u32 = gMixed(vec3u(vec2u(corner), u32(s * 11 + m)));
  let r: vec2f = vec2f(f32(h & 0xffffu), f32(h >> 16u)) / 65536.0;
  // (Snow's and sand's ripples along their crests alone: as groundPaint.ts PAINT_FS draws them, so many a layer, slanted so much.)
  if (s == 0 && m == 5) {
    return r.x * vec2f(1.0, -1.0 / 14.0);
  }
  if (s == 0 && m == 6) {
    return r.x * vec2f(1.0, -2.0 / 18.0);
  }
  return r;
}

// One plane's reading of material m at size s, p its place on that plane (m), dx and dy its steps a pixel: its brightness's step from its mean
// (vec3.x) and its slope along the plane's two axes (vec3.yz).
fn groundRead(m: i32, s: i32, p: vec2f, dx: vec2f, dy: vec2f) -> vec3f {
  let c: f32 = cos(tables.G_TURN[s].x);
  let sn: f32 = sin(tables.G_TURN[s].x);
  let r: mat2x2f = mat2x2f(c, sn, -sn, c);
  let k: f32 = 1.0 / tables.G_REPEAT[s].x;
  let layer: i32 = m * 2 + select(s & 1, min(s, 1), m == 5 || m == 6);
  let uv: vec2f = r * p * k;
  let gx: vec2f = r * dx * k;
  let gy: vec2f = r * dy * k;
  // (The triangle of the hexagons' grid uv is in: its corners, each a hexagon's middle, and how near each is.)
  let sk: vec2f = G_HEX * vec2f(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);
  let base: vec2i = vec2i(floor(sk));
  let t: vec2f = fract(sk);
  let z: f32 = 1.0 - t.x - t.y;
  let up: i32 = select(0, 1, z < 0.0);
  let s2: f32 = f32(2 * up - 1);
  let w: vec3f = max(vec3f(-z * s2, f32(up) - t.y * s2, f32(up) - t.x * s2), vec3f(0.0));
  // (Sharpened: most of each hexagon its own part alone.)
  var sharp: vec3f = w * w * w;
  sharp *= sharp * w;
  sharp /= sharp.x + sharp.y + sharp.z;
  var sum: vec3f = vec3f(0.0);
  var total: f32 = 0.0;
  // (Its three corners written out, not looped: the card fetches them together, not one after another; none indexed (a GPU keeps no array
  // it indexes as it runs in its registers). Where two meet, the higher shapes over the lower.)
  if (sharp.x >= 0.02) {
    let tx: vec4f = lookBy_u_ground(vec3f(uv + gPart(base + vec2i(up, up), s, m), f32(layer)), gx, gy);
    let kx: f32 = sharp.x * ((0.5 + tx.y));
    sum += kx * vec3f(tx.x, tx.zw);
    total += kx;
  }
  if (sharp.y >= 0.02) {
    let ty: vec4f = lookBy_u_ground(vec3f(uv + gPart(base + vec2i(up, 1 - up), s, m), f32(layer)), gx, gy);
    let ky: f32 = sharp.y * ((0.5 + ty.y));
    sum += ky * vec3f(ty.x, ty.zw);
    total += ky;
  }
  if (sharp.z >= 0.02) {
    let tz: vec4f = lookBy_u_ground(vec3f(uv + gPart(base + vec2i(1 - up, up), s, m), f32(layer)), gx, gy);
    let kz: f32 = sharp.z * ((0.5 + tz.y));
    sum += kz * vec3f(tz.x, tz.zw);
    total += kz;
  }
  sum /= max(total, 1e-6);
  let mean: vec4f = fr.u_groundMeans[layer];
  // (Its bumps faded where its texels are magnified, each spanning many pixels: BUMP_MAGNIFIED.)
  let texel: f32 = tables.G_REPEAT[s].x / 512.0 / max(length(dx), 1e-5);
  let bump: f32 = tables.G_BUMP[m * 3 + s].x * ((1.0 - smoothstep(4.0, 16.0, texel)));
  return vec3f(tables.G_TONE[m * 3 + s].x * ((sum.x / max(mean.x, 0.05) - 1.0)), bump * 2.0 * ((transpose(r) * ((sum.yz - mean.zw)))));
}

fn groundHeight(m: i32, p: vec2f, px: f32) -> f32 {
  let s: i32 = select(1, 0, m == 6);
  let c: f32 = cos(tables.G_TURN[s].x);
  let sn: f32 = sin(tables.G_TURN[s].x);
  let uv: vec2f = mat2x2f(c, sn, -sn, c) * p / tables.G_REPEAT[s].x;
  let layer: i32 = m * 2 + select(s & 1, min(s, 1), m == 5 || m == 6);
  let lod: f32 = max(0.0, log2(px * 512.0 / tables.G_REPEAT[s].x));
  let sk: vec2f = G_HEX * vec2f(uv.x - 0.57735027 * uv.y, 1.15470054 * uv.y);
  let base: vec2i = vec2i(floor(sk));
  let t: vec2f = fract(sk);
  let z: f32 = 1.0 - t.x - t.y;
  let up: i32 = select(0, 1, z < 0.0);
  let s2: f32 = f32(2 * up - 1);
  let w: vec3f = max(vec3f(-z * s2, f32(up) - t.y * s2, f32(up) - t.x * s2), vec3f(0.0));
  var sharp: vec3f = w * w * w;
  sharp *= sharp * w;
  sharp /= sharp.x + sharp.y + sharp.z;
  var sum: f32 = 0.0;
  var total: f32 = 0.0;
  if (sharp.x >= 0.02) {
    let hx: f32 = look_u_ground(vec3f(uv + gPart(base + vec2i(up, up), s, m), f32(layer)), lod).y;
    let kx: f32 = sharp.x * ((0.5 + hx));
    sum += kx * hx;
    total += kx;
  }
  if (sharp.y >= 0.02) {
    let hy: f32 = look_u_ground(vec3f(uv + gPart(base + vec2i(up, 1 - up), s, m), f32(layer)), lod).y;
    let ky: f32 = sharp.y * ((0.5 + hy));
    sum += ky * hy;
    total += ky;
  }
  if (sharp.z >= 0.02) {
    let hz: f32 = look_u_ground(vec3f(uv + gPart(base + vec2i(1 - up, up), s, m), f32(layer)), lod).y;
    let kz: f32 = sharp.z * ((0.5 + hz));
    sum += kz * hz;
    total += kz;
  }
  return sum / max(total, 1e-6);
}

// A place's two materials (mats, their shares; untextured: the share of what has none, a far wood's canopy) at all their sizes there (at, the
// chart's metres; dx and dy its steps a pixel; planes the planes' shares: the ground's, then the walls' facing x and z; px a pixel's width):
// their brightness against their mean, then how they tilt the ground's normal (x, y, z).
fn groundOf(mats: vec2i, shares: vec2f, untextured: f32, at: vec3f, dx: vec3f, dy: vec3f, planes: vec3f, px: f32) -> vec4f {
  var tone: vec2f = vec2f(1.0);
  var tiltA: vec3f = vec3f(0.0);
  var tiltB: vec3f = vec3f(0.0);
  for (var s: i32 = 0; s < 3 + fr.u_zero; s++) {
    // (Its shapes gone under the pixel: left unread, their mean.)
    let keep: f32 = 1.0 - smoothstep(tables.G_REPEAT[s].x / 24.0, tables.G_REPEAT[s].x / 12.0, px);
    if (keep <= 0.0) {
      continue;
    }
    var g: vec2f = vec2f(0.0);
    // (Each material, each plane in turn, chosen, not indexed: j a material, pl a plane.)
    for (var i: i32 = 0; i < 6 + fr.u_zero; i++) {
      let first: bool = i < 3;
      let pl: i32 = select(i - 3, i, first);
      let wp: f32 = select(select(planes.z, planes.y, pl == 1), planes.x, pl == 0);
      if (wp <= 0.02 || select(shares.y, shares.x, first) <= 0.0) {
        continue;
      }
      let pp: vec2f = select(select(at.xy, at.zy, pl == 1), at.xz, pl == 0);
      let px_: vec2f = select(select(dx.xy, dx.zy, pl == 1), dx.xz, pl == 0);
      let py_: vec2f = select(select(dy.xy, dy.zy, pl == 1), dy.xz, pl == 0);
      let r: vec3f = groundRead(select(mats.y, mats.x, first), s, pp, px_, py_);
      let t: vec3f = keep * wp * select(select(vec3f(r.y, r.z, 0.0), vec3f(0.0, r.z, r.y), pl == 1), vec3f(r.y, 0.0, r.z), pl == 0);
      if (first) {
        g.x += wp * r.x;
        tiltA += t;
      } else {
        g.y += wp * r.x;
        tiltB += t;
      }
    }
    tone *= 1.0 + keep * g;
  }
  let all_: f32 = shares.x + shares.y + untextured;
  return vec4f(((tone.x * shares.x + tone.y * shares.y + untextured)) / all_, ((tiltA * shares.x + tiltB * shares.y)) / all_);
}

// The planes' shares by the land's normal n: the ground's (its own up), the walls' where it is steep, sharply (seldom more than one read).
fn groundPlanes(n: vec3f) -> vec3f {
  let a: vec3f = pow(abs(vec3f(n.y, n.x, n.z)), vec3f(6.0));
  return a / ((a.x + a.y + a.z));
}

fn bulgeOne(i: i32, j: i32) -> f32 {
  var h: u32 = (((u32(i) * 374761393u)) ^ ((u32(j) * 668265263u))) ^ 0x2545f491u;
  h = ((h ^ ((h >> 13u)))) * 1274126177u;
  return f32(h ^ ((h >> 16u))) / 4294967296.0;
}

fn bulgeSmooth(p: vec2f, size: f32) -> f32 {
  let u: vec2f = p / size + world_.bulgeShift_;
  let i: vec2f = floor(u);
  var fr: vec2f = u - i;
  fr = fr * fr * ((3.0 - 2.0 * fr));
  let k: vec2i = vec2i(i);
  let a: f32 = mix(bulgeOne(k.x, k.y), bulgeOne(k.x + 1, k.y), fr.x);
  let b: f32 = mix(bulgeOne(k.x, k.y + 1), bulgeOne(k.x + 1, k.y + 1), fr.x);
  return mix(a, b, fr.y);
}

fn bulgeBump(d: f32, wide: f32) -> f32 {
  return select(exp(-(d / wide) * ((d / wide))), 0.0, d > 3.0 * wide);
}

fn offFeet(p: vec2f) -> f32 {
  var d: f32 = 1e9;
  var inside: bool = true;
  for (var i: i32 = 0; i < 12; i++) {
    let a: vec2f = tables.DHD_FEET[i].xy;
    let e: vec2f = tables.DHD_FEET[((i + 1)) % 12].xy - a;
    let w: vec2f = p - a;
    let t: f32 = clamp(dot(w, e) / dot(e, e), 0.0, 1.0);
    d = min(d, length(w - e * t));
    if (((e.x * w.y - e.y * w.x)) * 1.0 < 0.0) {
      inside = false;
    }
  }
  return select(d, 0.0, inside);
}

fn contactShade(d: f32) -> f32 {
  return min(1.0, exp(-d / 0.035) + 0.25 * exp(-d / 0.16));
}

fn contactAt(p: vec2f) -> f32 {
  if (length(p) > 3.006072 && length(p - vec2f(-4.1, 4.6)) > 0.89) {
    return 0.0;
  }
  let dz: f32 = max(0.0, abs(p.y) - 0.23595);
  let leg: f32 = min(length(vec2f(max(0.0, max(1.431474 + p.x, -p.x - 2.516072)), dz)), length(vec2f(max(0.0, max(1.431474 - p.x, p.x - 2.516072)), dz)));
  return max(contactShade(leg), 0.85 * contactShade(offFeet(p)));
}

fn bulgeAt(p: vec2f) -> f32 {
  if (length(p) > 3.006072 && length(p - vec2f(-4.1, 4.6)) > 0.89) {
    return 0.0;
  }
  let ragged: f32 = 1.0 + world_.bulgeLook_.x * ((bulgeSmooth(p, world_.bulgeLook_.y) - 0.5));
  let dz: f32 = max(0.0, abs(p.y) - 0.23595);
  let lean: f32 = 1.0 + world_.bulgeLook_.w * sign(p.y);
  var most: f32 = 0.0;
  for (var s: i32 = 0; s < 2; s++) {
    let side: f32 = select(1.0, -1.0, s == 0);
    let dx: f32 = max(0.0, max(world_.bulgeLook_.z * ((1.431474 - side * p.x)), side * p.x - 2.516072));
    most = max(most, world_.bulge_.x * lean * bulgeBump(length(vec2f(dx, dz)), world_.bulge_.y));
  }
  most = max(most, world_.bulge_.z * bulgeBump(offFeet(p), world_.bulge_.w));
  return most * ragged;
}

fn moundsNear(p: vec2f) -> vec4i {
  let g: vec2f = ((p - mounds_.moundsAt_.xy)) / mounds_.moundsAt_.z;
  if (mounds_.moundsAt_.w < 0.5 || g.x < 0.0 || g.y < 0.0 || g.x >= 16.0 || g.y >= 16.0) {
    return vec4i(0);
  }
  let c: vec2i = vec2i(g);
  return mounds_.moundCell_[c.y * 16 + c.x];
}

fn moundOne(k: i32, p: vec2f) -> f32 {
  if (k == 0) {
    return 0.0;
  }
  let m: vec4f = mounds_.mound_[k - 1];
  let w: f32 = 0.5625 * m.z + 0.03;
  let d: f32 = max(0.0, length(p - m.xy) - m.z);
  return select(m.w * exp(-(d / w) * ((d / w))), 0.0, d > 3.0 * w);
}

fn moundAt(p: vec2f, near: vec4i) -> f32 {
  return max(max(moundOne(near.x, p), moundOne(near.y, p)), max(moundOne(near.z, p), moundOne(near.w, p)));
}

fn dithered(c: vec3f) -> vec3f {
  let n: vec3f = fract(52.9829189 * fract(gl_FragCoord.x * vec3f(0.06711056, 0.00583715, 0.04113713) + gl_FragCoord.y * vec3f(0.00583715, 0.06711056, 0.07193321)));
  return c + ((n - 0.5)) / 255.0;
}

fn lookHash_(i: vec3i, n: i32) -> f32 {
  var h: u32 = ((((u32(i.x) * 374761393u)) ^ ((u32(i.y) * 668265263u))) ^ ((u32(i.z) * 2246822519u))) ^ ((u32(n) * 1274126177u));
  h = ((h ^ ((h >> 13u)))) * 1103515245u;
  return f32(h ^ ((h >> 16u))) / 4294967296.0;
}

fn lookAt_(i: i32, m: mat3x3f, q: vec3f, n: i32) -> f32 {
  let p: vec3f = fr.u_lookIn[i] + m * q;
  let cell: vec3f = floor(p);
  let c: vec3i = fr.u_lookCell[i] + vec3i(cell);
  var f: vec3f = p - cell;
  f = f * f * ((3.0 - 2.0 * f));
  var a: vec4f = vec4f(lookHash_(c, n), lookHash_(c + vec3i(1, 0, 0), n), lookHash_(c + vec3i(0, 1, 0), n), lookHash_(c + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(lookHash_(c + vec3i(0, 0, 1), n), lookHash_(c + vec3i(1, 0, 1), n), lookHash_(c + vec3i(0, 1, 1), n), lookHash_(c + vec3i(1, 1, 1), n));
  a = mix(a, b, f.z);
  return 0.5 + 1.16 * ((mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y) - 0.5));
}

fn mix_(x: i32, y: i32, n: i32) -> u32 {
  var h: u32 = (((u32(x) * 374761393u)) ^ ((u32(y) * 668265263u))) ^ ((u32(n) * 1274126177u));
  h = ((h ^ ((h >> 13u)))) * 1103515245u;
  return h ^ ((h >> 16u));
}

fn one(i: vec2i, n: i32) -> f32 {
  return f32(mix_(i.x, i.y, n)) / 4294967296.0;
}

fn same(p: vec2f, n: i32) -> f32 {
  // (One floor for the cell and the place in it: globeGlsl.ts same3.)
  let cell: vec2f = floor(p);
  let i: vec2i = vec2i(cell);
  var f: vec2f = p - cell;
  f = f * f * ((3.0 - 2.0 * f));
  return mix(mix(one(i, n), one(i + vec2i(1, 0), n), f.x), mix(one(i + vec2i(0, 1), n), one(i + vec2i(1, 1), n), f.x), f.y);
}

// The woods, one pattern from space to the gate (the owner, 2026-12-10: the levels' seams; before, the near land's groves, the far land's broad woods
// and the planet's were three patterns, swapped one for the next as one came down): wooded country over some hundreds of metres (broadAt: woods
// where it is over 0.4, as the far land had them), groves and glades in it (38 and 15 m, as the near land had them), each lost, as it grows too small
// to see, into how much of the land it covers (WOODS_COVER, measured). px: a pixel's width there, m; soft: how gradual a wood's edge is. land.ts
// wood: the same, nothing lost. Where a cover's trees stand under one roof (biomeKit.ts stand, docs/biomes-plan/10), its gaps in place of all that:
// where their noise is over m.z (cover.ts standHere), of the groves' two noises or, m.y, the finer jungle's, lost into how much of the land they leave
// (GAPS, measured) as they grow too small to see. land.ts woodBy: the same.
fn fades(px: f32, size: f32) -> f32 {
  return smoothstep(0.22, 0.8, px / size);
}

// (Of q, the planet's point there as a step from the eye's: look.ts, the same wherever the chart is centred.)
fn broadAt(q: vec3f, px: f32) -> f32 {
  return mix(lookAt_(0, LOOK0_, q, 90), 0.5, fades(px, 420.0)) * 0.6 + mix(lookAt_(1, LOOK1_, q, 91), 0.5, fades(px, 150.0)) * 0.4;
}

fn woodsBy(q: vec3f, px: f32, soft: f32, m: vec3f) -> f32 {
  var groves: f32 = 0.0;
  if (m.x < 1.0) {
    let t: f32 = 0.50 - 3.0 * ((broadAt(q, px) - 0.40));
    let close: f32 = lookAt_(2, LOOK2_, q, 5) * 0.75 + mix(lookAt_(3, LOOK3_, q, 6), 0.5, fades(px, 15.0)) * 0.25;
    let share: f32 = mix(smoothstep(t - soft, t + soft, close), 1.0 - smoothstep(0.14, 0.86, t), fades(px, 38.0));
    // (Its country lost too, from very high: the share of all of it.)
    groves = mix(share, 0.72, fades(px, 420.0));
  }
  var closed: f32 = 0.0;
  if (m.x > 0.0) {
    let g: f32 = mix(0.5 * lookAt_(2, LOOK2_, q, 5) + 0.5 * lookAt_(3, LOOK3_, q, 6), 0.6 * lookAt_(3, LOOK3_, q, 6) + 0.4 * lookAt_(11, LOOK11_, q, 41), m.y);
    closed = mix(1.0 - smoothstep(m.z - 0.02, m.z + 0.02, g), smoothstep(0.17, 0.83, m.z), fades(px, 20.0));
  }
  return mix(groves, closed, m.x);
}

fn woodAt_1(q: vec3f, p: vec2f, m: vec3f) -> f32 {
  return smoothstep(24.0, 62.0, length(p - fr.u_gateAt - vec2f(0.0, 4.0))) * woodsBy(q, 0.0, 0.11, m);
}

fn woodAt_2(q: vec3f, p: vec2f) -> f32 {
  return woodAt_1(q, p, vec3f(0.0, 0.0, 1.0));
}

// How much grass grows there, how much of it is a wood's floor, how tall the grass is, how dry (q the planet's point, p the chart's).
fn turfAt(q: vec3f, p: vec2f) -> vec4f {
  let g: vec2f = p - fr.u_gateAt;
  let off: f32 = length(g - vec2f(0.0, 4.0));
  let wood: f32 = woodAt_2(q, p);
  let ragged: f32 = lookAt_(4, LOOK4_, q, 33);
  // (Worn by those who came through, out of the gate and to the DHD.)
  var way: f32 = length(vec2f(g.x + 0.6 * sin(g.y * 0.35), g.y - clamp(g.y, 0.5, 15.0)));
  way = min(way, 0.6 + length(g - vec2f(-3.6, 5.9)));
  let worn: f32 = 1.0 - smoothstep(0.5, 2.3, way + 1.5 * ((ragged - 0.5)));
  let bare: f32 = smoothstep(0.66, 0.84, lookAt_(5, LOOK5_, q, 32) * 0.62 + ragged * 0.38);
  let grass: f32 = ((1.0 - max(worn * 0.85, bare * 0.8))) * ((1.0 - 0.8 * wood));
  let tall: f32 = ((0.45 + 0.55 * smoothstep(0.35, 0.7, lookAt_(6, LOOK6_, q, 34)))) * mix(0.62, 1.0, smoothstep(6.0, 20.0, off)) * ((0.55 + 0.45 * grass));
  return vec4f(grass, wood, tall, lookAt_(7, LOOK7_, q, 31) * 0.7 + lookAt_(8, LOOK8_, q, 35) * 0.3);
}

fn grassAt(grass: vec3f, dry: f32) -> vec3f {
  return grass * mix(vec3f(0.78, 0.93, 0.8), vec3f(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, dry));
}

fn asSeen(x_in: vec3f) -> vec3f {
  var x = x_in;
  x = max(x, vec3f(0.0));
  let cd: f32 = select(1e9, dot(x, vec3f(0.2126, 0.7152, 0.0722)) * fr.u_adapted.y, fr.u_adapted.y > 0.0);
  // (None at all from 10^0.5 cd/m² up, where the cones see alone: no logarithm worked out a pixel by day.)
  if (cd < 3.1623) {
    let rods: f32 = 0.85 * ((1.0 - smoothstep(-2.5, 0.5, log(max(cd, 1e-9)) * 0.4342945)));
    // (What the rods see of it, blue-green the most, as a blue-grey.)
    x = mix(x, dot(x, vec3f(0.02, 0.55, 0.43)) * vec3f(0.75, 1.02, 1.55), rods);
  }
  let m: f32 = max(x.x, max(x.y, x.z));
  let kept: vec3f = x * ((((1.0 - exp(-m))) / max(m, 1e-6)));
  // (What is very bright, the sun and the moon, its aureole, goes white as it does in the eye.)
  let t: vec3f = clamp(mix(kept, 1.0 - exp(-x), 0.25 + 0.6 * smoothstep(2.0, 14.0, m)), vec3f(0.0), vec3f(1.0));
  // (Made for the screen as it takes it, sRGB (IEC 61966-2-1), by its usual fit of three roots, within 0.007 of it: the light itself is linear, the
  // screen's numbers are not; shown as they were, every colour came out darker and more saturated than it is (docs/real-sky-plan/05 phase 2).)
  let s1: vec3f = sqrt(t);
  let s2: vec3f = sqrt(s1);
  return clamp(0.662002687 * s1 + 0.68412206 * s2 - 0.323583601 * sqrt(s2) - 0.022541147 * t, vec3f(0.0), vec3f(1.0));
}

fn glareAt(d: vec3f) -> vec3f {
  let off: f32 = max(0.3, degrees(acos(clamp(dot(d, fr.u_glareWay), -1.0, 1.0))));
  var g: vec3f = fr.u_glare.xyz * fr.u_glare.w * ((10.0 / ((off * off * off)) + 0.6 / ((off * off))));
  // (Its other suns' too, each as bright as it is.)
  for (var i: i32 = 0; i < 2; i++) {
    if (i >= fr.u_sunCount) {
      break;
    }
    let o: f32 = max(0.3, degrees(acos(clamp(dot(d, fr.u_suns[i].xyz), -1.0, 1.0))));
    g += fr.u_sunsGlare[i].xyz * ((10.0 / ((o * o * o)) + 0.6 / ((o * o))));
  }
  return g;
}

fn skyAt(d: vec3f) -> vec2f {
  let e: f32 = asin(clamp(d.y, -1.0, 1.0)) / 1.5707963;
  return vec2f(atan2(d.x, d.z) / 6.2831853 + 0.5, 0.5 + 0.5 * sign(e) * sqrt(abs(e)));
}

fn mistAlong(off: f32, rise: f32) -> vec2f {
  if (fr.u_mist.x + fr.u_mist.z <= 0.0) {
    return vec2f(0.0);
  }
  let high: vec2f = vec2f(fr.u_mist.y, fr.u_mist.w);
  let k: vec2f = clamp(rise / high, vec2f(-8.0), vec2f(30.0));
  let thick: vec2f = mix(high * ((1.0 - exp(-k))) / max(abs(rise), 1e-3) * sign(rise), vec2f(1.0), step(abs(k), vec2f(1e-3)));
  return vec2f(fr.u_mist.x, fr.u_mist.z) * thick * off;
}

fn mistVeil(high: f32, direct: ptr<function, vec3f>, ambient: ptr<function, vec3f>, sine: f32) {
  if (fr.u_mist.x + fr.u_mist.z <= 0.0) {
    return;
  }
  let hh: vec2f = vec2f(fr.u_mist.y, fr.u_mist.w);
  let tau: vec2f = vec2f(fr.u_mist.x, fr.u_mist.z) * hh * exp(clamp(-(high - fr.u_mistEye) / hh, vec2f(-30.0), vec2f(8.0))) / max(sine, 0.05);
  let lost: vec2f = 1.0 - exp(-tau);
  let down: vec2f = 1.0 - tau * vec2f(0.15, 0.3) / ((2.0 + tau * vec2f(0.15, 0.3)));
  let gone: vec3f = (*direct) * max(sine, 0.0);
  *direct *= ((1.0 - lost.x)) * ((1.0 - lost.y));
  *ambient += gone * ((lost.x * down.x + ((1.0 - lost.x)) * lost.y * down.y * vec3f(0.97, 0.85, 0.6)));
}

// The sky's light along a way as it is, before the eye's curve: its picture's (SKY_GLSL skyAlong); on a card that draws in no floats, its curve undone
// as near as it can be (its night sight aside).
fn skyLight_(d: vec3f) -> vec3f {
  let c: vec3f = look_u_skyView(skyAt(d), 0.0).xyz;
  if (fr.u_skyHdr.x > 0.5) {
    return fr.u_skyHdr.y * c;
  }
  let t: vec3f = min(pow(c, vec3f(2.2)), vec3f(0.999));
  return -log(1.0 - t);
}

// The air between the eye and a place (docs/real-sky-plan/05 phase 6): what it leaves of the light from it, by colour (Beer's law, all the air along
// the way, as thick as it is at each height, the way straight from the eye's height to the place's over the planet's round: its fall over so far
// undone; the mist low in the valleys with it, mist: as much as there is of it, none without air), in through; what it adds of its own, before the eye's curve: the
// light the air scatters towards the eye along the way, as much as it takes from behind (Koschmieder's law by colour: the air's own light along a
// way to the horizon, the sky's there, as the land far enough fades into it; the weather's fog and dust with it, each its own light, by how much each
// takes: MIST_GLSL), and the sun's glare in the eye; in its fourth how much it takes on
// the whole (what glows, drawn as it is seen, reads it). Before, the land seen was mixed towards the sky's colour as the eye sees it, by one share for
// every colour, the glare laid over as a screen.
fn airAt(at: vec3f, way: vec3f, off: f32, mist: f32, through: ptr<function, vec3f>) -> vec4f {
  let behind: vec3f = skyLight_(normalize(vec3f(way.x, max(0.015, way.y * 0.5), -way.z)));
  let h0: f32 = max(-2000.0, fr.u_hazeEye);
  let h1: f32 = max(-2000.0, at.y + off * off / world_.twiceR_);
  let e0: vec3f = exp(-h0 / fr.u_hazeHigh);
  let thick: vec3f = select(fr.u_hazeHigh * ((e0 - exp(-h1 / fr.u_hazeHigh))) / ((h1 - h0)), e0, abs(h1 - h0) < 1.0);
  let low: f32 = select(0.0, mist * exp(-max(0.0, at.y + 110.0) / 120.0), fr.u_hazeGas.z > 0.0);
  let clear: vec3f = ((fr.u_hazeGas * thick.x + fr.u_hazeDust * thick.y + fr.u_hazeHaze * thick.z)) * off + max(0.0, off - 220.0) * low / 4200.0;
  let weather: vec2f = mistAlong(off, h1 - h0);
  let all_: vec3f = clear + weather.x + weather.y;
  *through = exp(-all_);
  let own: vec3f = ((behind * clear + fr.u_mistFog * weather.x + fr.u_mistDust * weather.y)) / max(all_, vec3f(1e-7));
  return vec4f(own * ((1.0 - (*through))) + glareAt(vec3f(way.x, way.y, -way.z)), 1.0 - dot((*through), vec3f(0.2126, 0.7152, 0.0722)));
}

// How thick the gas, the dust, the haze and the ozone are so high up (radii; under the gate's ground, thicker).
fn densities(high: f32) -> vec4f {
  let h: f32 = max(high, -0.0006);
  return vec4f(exp(-h / fr.u_airs.x), exp(-h / fr.u_airs.y), exp(-h / fr.u_airs2.x), max(0.0, 1.0 - abs(h - fr.u_airs2.y) / fr.u_airs2.z));
}

fn takesAt(n: vec4f) -> vec3f {
  return fr.u_gasTakes * n.x + fr.u_dustTakes * n.y + fr.u_hazeTakes * n.z + fr.u_ozoneTakes * n.w;
}

// How much of the sun's light is left so high up, at that height of it (its sine): its table holds the air's optical depth and how much of its disc shows.
fn sunThrough(high: f32, sun: f32) -> vec3f {
  // (An airless world's top 0: every height its ground's.)
  let at: vec2f = vec2f(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(fr.u_airs.z, 1e-9), 0.0, 1.0)));
  let t: vec4f = look_u_through(((at * vec2f(255.0, 63.0) + 0.5)) / vec2f(256.0, 64.0), 0.0);
  return t.w * exp(-t.xyz);
}

// The light scattered many times there, per unit of scattering; without its table, a little, as it was.
fn manyTimes(high: f32, sun: f32) -> vec3f {
  if (fr.u_manyOn < 0.5) {
    return 0.0035 * smoothstep(-0.16, 0.25, sun) * vec3f(0.7, 0.85, 1.0);
  }
  let at: vec2f = vec2f(0.5 + 0.5 * sun, clamp(high / fr.u_airs.z, 0.0, 1.0));
  return look_u_manyTimes(((at * 31.0 + 0.5)) / 32.0, 0.0).xyz;
}

fn phaseR(c: f32) -> f32 {
  return 0.0596831 * ((1.0 + c * c));
}

fn phaseCS(g: vec3f, c: f32) -> vec3f {
  let g2: vec3f = g * g;
  return 0.1193662 * ((1.0 - g2)) * ((1.0 + c * c)) / ((((2.0 + g2)) * pow(max(vec3f(1e-4), 1.0 + g2 - 2.0 * g * c), vec3f(1.5))));
}

// (1 - exp(-x)) / x, as x goes to nothing too.
fn within(x: vec3f) -> vec3f {
  return mix(1.0 - 0.5 * x, ((1.0 - exp(-x))) / max(x, vec3f(1e-6)), step(vec3f(1e-3), x));
}

// How long the way o + d t, from t0 to t1, is inside the ball of radius r round the planet's middle.
fn inBall(o: vec3f, d: vec3f, t0: f32, t1: f32, r: f32) -> f32 {
  let b: f32 = dot(o, d);
  let s: f32 = b * b - dot(o, o) + r * r;
  if (s <= 0.0) {
    return 0.0;
  }
  let q: f32 = sqrt(s);
  return max(0.0, min(t1, -b + q) - max(t0, -b - q));
}

// The air from o (its place, from the planet's middle) the way d, between t0 and t1 (radii): what it lets through, and the light it sends to the eye (the star's
// light scattered, the moon's, its own glow: linear). lean: its steps closer together towards t0 (over 1), towards t1 (under -1), or even (1).
fn airLight(o: vec3f, d: vec3f, t0: f32, t1: f32, steps: i32, lean: f32, through: ptr<function, vec3f>, light: ptr<function, vec3f>) {
  let c: f32 = dot(d, fr.u_sunAt);
  let gasPhase: vec3f = vec3f(phaseR(c));
  let dustPhase: vec3f = phaseCS(fr.u_dustG, c);
  let hazePhase: vec3f = phaseCS(vec3f(fr.u_airs2.w), c);
  // (Each other body's phases along this way, once: as many as are there.)
  var gasPhaseM: array<vec3f, 6>;
  var dustPhaseM: array<vec3f, 6>;
  var hazePhaseM: array<vec3f, 6>;
  var moons: i32 = 0;
  for (var m: i32 = 0; m < 6; m++) {
    if (fr.u_bodyLight[m].w <= 0.0) {
      break;
    }
    let cm: f32 = dot(d, fr.u_bodyAt[m]);
    gasPhaseM[m] = vec3f(phaseR(cm));
    dustPhaseM[m] = phaseCS(fr.u_dustG, cm);
    hazePhaseM[m] = phaseCS(vec3f(fr.u_airs2.w), cm);
    moons = m + 1;
  }
  var thr: vec3f = vec3f(1.0);
  var sum: vec3f = vec3f(0.0);
  var before: f32 = 0.0;
  let k: f32 = abs(lean);
  for (var i: i32 = 0; i < steps + fr.u_zero; i++) {
    let u: f32 = ((f32(i) + 1.0)) / f32(steps);
    // (Never pow(0.0, k): Direct3D's may give NaN, which its min() turns white. The last step ends at t1 exactly.)
    let p: f32 = pow(max(select(1.0 - u, u, lean >= 0.0), 1e-6), k);
    let to: f32 = select(select(1.0 - p, p, lean >= 0.0), 1.0, i == steps - 1);
    let dt: f32 = ((to - before)) * ((t1 - t0));
    let at: vec3f = o + d * ((t0 + 0.5 * ((before + to)) * ((t1 - t0))));
    before = to;
    let r: f32 = length(at);
    let high: f32 = r - 1.0;
    let n: vec4f = densities(high);
    let sg: vec3f = fr.u_gasScatters * n.x;
    let sd: vec3f = fr.u_dustScatters * n.y;
    let sh: vec3f = fr.u_hazeScatters * n.z;
    let scatter: vec3f = sg + sd + sh;
    let ext: vec3f = takesAt(n);
    let w: vec3f = within(ext * dt) * dt;
    let h0: f32 = max(high, 0.0);
    let sun: f32 = dot(at, fr.u_sunAt) / r;
    var S: vec3f = sunThrough(h0, sun) * ((sg * gasPhase + sd * dustPhase + sh * hazePhase)) + manyTimes(h0, sun) * scatter;
    for (var m: i32 = 0; m < 6; m++) {
      if (m >= moons) {
        break;
      }
      let mu: f32 = dot(at, fr.u_bodyAt[m]) / r;
      S += fr.u_bodyLight[m].xyz * ((sunThrough(h0, mu) * ((sg * gasPhaseM[m] + sd * dustPhaseM[m] + sh * hazePhaseM[m])) + manyTimes(h0, mu) * scatter));
    }
    sum += thr * S * w;
    thr *= exp(-ext * dt);
  }
  *through = thr;
  // The air's own glow: a thin shell as bright as its layer is in all (its half width times the root of pi), as long as the way is in it, never sampled
  // (its steps made rings of it); seen through the air under it from below it, through none from above.
  let wide: f32 = 0.8862269 * fr.u_glowAt.y;
  let inGlow: f32 = inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x + wide) - inBall(o, d, t0, t1, 1.0 + fr.u_glowAt.x - wide);
  *light = fr.u_star * sum + fr.u_airglow * inGlow * select(vec3f(1.0), thr, length(o) < 1.0 + fr.u_glowAt.x);
}

// Where a way from the eye comes to a ball round the planet's middle (high: over the ground): the nearer and the farther; none: x > y.
fn meets(up: vec3f, d: vec3f, high: f32) -> vec2f {
  let r: f32 = 1.0 + fr.u_globe.y;
  let b: f32 = r * dot(up, d);
  let c: f32 = ((fr.u_globe.y - high)) * ((r + 1.0 + high));
  var s: f32 = b * b - c;
  if (s < 0.0) {
    return vec2f(1.0, -1.0);
  }
  s = sqrt(s);
  // (Never two near numbers taken from one another.)
  let q: f32 = select(-b + s, -b - s, b > 0.0);
  return select(vec2f(c / q, q), vec2f(q, c / q), b > 0.0);
}

// Its light so, as a share of a white matte ground's lit straight on: Lommel and Seeliger's (`mu0` the light's cosine on the ground, `mu` the eye's),
// darkened by its phase as its law has it over theirs (heavens.ts moonPhase over dustPhase: `a` the phase angle, radians), twice its ground's own
// (its geometric albedo an eighth of its single scattering's). As the other pages' ball of it lights it.
fn dustLit(mu0: f32, mu: f32, a_in: f32) -> f32 {
  var a = a_in;
  a = clamp(a, 1e-3, 3.1405927);
  let deg_: f32 = degrees(a);
  let dust_: f32 = 1.0 - sin(0.5 * a) * tan(0.5 * a) * log(1.0 / tan(0.25 * a));
  return 2.0 * max(mu0, 0.0) / ((max(mu0, 0.0) + max(mu, 1e-3))) * pow(10.0, -0.4 * ((fr.u_dust.x * deg_ + fr.u_dust.y * deg_ * deg_ * deg_ * deg_))) / max(dust_, 1e-4);
}

fn skyLightAt(high: f32, sun: f32) -> vec3f {
  let at: vec2f = vec2f(0.5 + 0.5 * sign(sun) * sqrt(min(1.0, abs(sun))), sqrt(clamp(high / max(fr.u_airs.z, 1e-9), 0.0, 1.0)));
  return look_u_skyLight(((at * vec2f(63.0, 15.0) + 0.5)) / vec2f(64.0, 16.0), 0.0).xyz;
}

fn reflects(c_in: vec3f) -> vec3f {
  var c = c_in;
  c = clamp(c, vec3f(0.0), vec3f(1.0));
  return c * ((c * ((c * 0.305306011 + 0.682171111)) + 0.012522878));
}

// How far past bare rock's slope a slope is whose up is ny, so high over the gate's ground (relief.ts STEEP_ROCK: by its height over the sea, the
// planet viewer's too, system/surface.ts).
fn steepOver(ny: f32, high: f32) -> f32 {
  return 0.81 - ny + 0.00003 * ((high - fr.u_sea - 1000.0));
}

fn one3(i: vec3i, n: i32) -> f32 {
  var h: u32 = ((((u32(i.x) * 374761393u)) ^ ((u32(i.y) * 668265263u))) ^ ((u32(i.z) * 2246822519u))) ^ ((u32(n) * 1274126177u));
  h = ((h ^ ((h >> 13u)))) * 1103515245u;
  return f32(h ^ ((h >> 16u))) / 4294967296.0;
}

// (p counted from a whole cell of its lattice, c: worked out so from a place near by, p stays small, exact however far the lattice goes.)
fn same3In(c: vec3i, p: vec3f, n: i32) -> f32 {
  // (One floor for the cell and the place in it: the card's fract() and floor() could disagree on a point all but on a cell's edge, and the noise
  // jumped a whole cell there: the map read 110 km aside, the owner's spikes, 2026-12-10.)
  let cell: vec3f = floor(p);
  let i: vec3i = c + vec3i(cell);
  var f: vec3f = p - cell;
  f = f * f * ((3.0 - 2.0 * f));
  var a: vec4f = vec4f(one3(i, n), one3(i + vec3i(1, 0, 0), n), one3(i + vec3i(0, 1, 0), n), one3(i + vec3i(1, 1, 0), n));
  let b: vec4f = vec4f(one3(i + vec3i(0, 0, 1), n), one3(i + vec3i(1, 0, 1), n), one3(i + vec3i(0, 1, 1), n), one3(i + vec3i(1, 1, 1), n));
  a = mix(a, b, f.z);
  return mix(mix(a.x, a.y, f.x), mix(a.z, a.w, f.x), f.y);
}

fn same3(p: vec3f, n: i32) -> f32 {
  return same3In(vec3i(0), p, n);
}

// Its map read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight (globeMap.ts aside); q in the map's frame.
fn asideOf(q: vec3f) -> vec3f {
  let k: vec3f = q * world_.warpK_;
  let aside: vec3f = vec3f(same3(k, 72), same3(k + 7.0, 73), same3(k + 15.0, 74)) - 0.5;
  return normalize(q + 0.03 * aside);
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

// The same for what tints a whole country, sooner (look.ts COUNTRY_GOES): never specks.
fn blurred(px: f32, size: f32) -> f32 {
  return smoothstep(0.08, 0.28, px / size);
}

fn bySea_(over: f32, whole: f32, deep: f32) -> f32 {
  return select(smoothstep(0.0, deep, -over), min(1.0, over / whole), over > 0.0);
}

fn rolled(over: f32) -> f32 {
  return bySea_(over, 600.0, 1000.0);
}

fn hilled(over: f32) -> f32 {
  return bySea_(over, 150.0, 3000.0);
}

fn shored(over: f32, mid: f32, relief: f32, mean: f32) -> f32 {
  let own: f32 = relief - mean;
  let off: f32 = 0.04 * max(0.0, 1.0 - abs(over) / select(12.0, 40.0, over > 0.0)) * own;
  let o: f32 = over + off;
  let x: f32 = rolled(o) * mid + hilled(o) * select(own, relief, o > 0.0);
  let adds: f32 = off + select(x, -o - o * o / ((4.0 * x)), o > 0.0 && x < -0.5 * o);
  let h: f32 = over + adds;
  return adds + select((4.0 * h) / ((1.0 - h)), 0.8 * min(1.0, h / 0.06) * max(0.0, 1.0 - h / 40.0), h > 0.0);
}

// Its rolling uplands and lowlands over some tens of km, m (globe.ts midAt); over: how high over the sea the map has it there; px: a pixel there, m.
fn midAt(d: vec3f, px: f32, over: f32) -> f32 {
  var sum: f32 = 0.0;
  var k: f32 = world_.midK_;
  var a: f32 = 700.0;
  // (Its loops to so many + u_zero: kept loops, their bodies compiled once, lib/glProgram.ts ZERO_GLSL; copied out, the land's shader took a minute.)
  for (var i: i32 = 0; i < 4 + fr.u_zero; i++) {
    let gone: f32 = lost(px, world_.R_ / k);
    if (gone >= 1.0) {
      break;
    }
    sum += a * ((same3(d * k + world_.midAt_, 60 + i) - 0.5)) * ((1.0 - gone));
    k *= 2.1;
    a *= 0.5;
  }
  return sum;
}

// How much the land the way d is cut into hills and valleys, 0 to 1 (globe.ts ruggedAt); m: its map there.
// (Where its land is read: how much of its relief it has there, by how high it stands over its sea, is kept for what reads its relief's slopes next.)
fn cutBy(noise: f32, m: vec4f) -> f32 {
  byShore_ = hilled(m.x);
  return min(1.0, smoothstep(0.42, 0.68, noise) + 0.5 * smoothstep(500.0, 2000.0, m.x));
}

fn ruggedAt(d: vec3f, m: vec4f) -> f32 {
  return cutBy(same3(d * world_.cutK_ + 4.4, 76), m);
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

fn reliefOf(q: vec3f, land: vec2f, px: f32, hills: f32) -> f32 {
  var Q: array<vec4f, 7>;
  readsQ_(q, land, px, hills, &Q);
  let hk: f32 = 0.45 + 0.55 * smoothstep(0.0, 0.6, land.x);
  mean_ = 0.0;
  let A: vec4f = softFrom_(Q[0], 1900.0, hills);
  var h: f32 = hk * 400.0 * ((A.x - 0.34));
  var sq: f32 = sq_(hk * 400.0, A.yzw);
  var r: f32 = 0.0;
  var s: f32 = 0.0;
  var w: vec3f = q;
  var J: mat3x3f = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0);
  var C: vec4f = vec4f(0.0);
  var S: vec4f = vec4f(0.0);
  if (land.x > 0.0 || land.y > 0.0) {
    let w0: vec4f = softFrom_(Q[1], 3900.0, px);
    let w1: vec4f = softFrom_(Q[2], 3900.0, px);
    let w2: vec4f = softFrom_(Q[3], 3900.0, px);
    w = q + 2600.0 * ((vec3f(w0.x, w1.x, w2.x) - 0.5));
    // (Its slope back from the warped point: J^T g, J's rows the warps' slopes.)
    J = mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0) + 2600.0 * transpose(mat3x3f(w0.yzw, w1.yzw, w2.yzw));
  }
  var W: array<vec4f, 5>;
  readsW_(w, land, px, &W);
  if (land.x > 0.0 || land.y > 0.0) {
    if (land.y > 0.0) {
      let a: vec4f = crestFrom_(W[0], 9000.0, px, J);
      let b: vec4f = crestFrom_(W[1], 3700.0, px, J);
      mean_ = land.y * 420.0 * ((0.6 * a.x + 0.4 * b.x - 0.648));
      h += mean_;
      // (Each crest's own slope², never their sum's: its way turns at one's crest and not the other's, and the hold stepped there.)
      sq += sq_(land.y * 420.0 * 0.6, transpose(J) * a.yzw) + sq_(land.y * 420.0 * 0.4, transpose(J) * b.yzw);
    }
    if (land.x > 0.0) {
      C = crestFrom_(W[2], 5200.0, px, J);
      r = C.x;
      h += land.x * 2500.0 * ((0.17 + 0.38 * r * r));
      sq += sq_(land.x * 2500.0 * 0.76 * r, transpose(J) * C.yzw);
      S = crestFrom_(W[3], 2100.0, px, J);
      s = S.x;
      var k: f32 = held_(sq);
      let sK: f32 = 0.648 + k * ((s - 0.648));
      h += land.x * 2500.0 * 0.25 * ((0.3 + 0.7 * r)) * sK;
      sq += sq_(land.x * 2500.0 * 0.25 * 0.7 * sK, transpose(J) * C.yzw) + sq_(land.x * 2500.0 * 0.25 * ((0.3 + 0.7 * r)) * k, transpose(J) * S.yzw);
    }
  }
  // (The finer sizes from the largest down, each held by those larger than it only: relief.ts heldRelief.)
  var B: vec4f = vec4f(0.0);
  var k: f32 = 1.0;
  fineRise_ = 0.0;
  if (land.x > 0.0) {
    B = crestFrom_(W[4], 860.0, px, J);
    k = held_(sq);
    let tK: f32 = 0.648 + k * ((B.x - 0.648));
    h += land.x * 2500.0 * 0.14 * ((0.2 + 0.8 * s)) * tK;
    fineRise_ += land.x * 2500.0 * 0.14 * ((0.2 + 0.8 * s)) * k * ((B.x - 0.648));
    sq += sq_(land.x * 2500.0 * 0.14 * 0.8 * tK, transpose(J) * S.yzw) + sq_(land.x * 2500.0 * 0.14 * ((0.2 + 0.8 * s)) * k, transpose(J) * B.yzw);
  }
  B = softFrom_(Q[4], 620.0, hills);
  k = held_(sq);
  h += hk * 120.0 * k * ((B.x - 0.5));
  fineRise_ += hk * 120.0 * k * ((B.x - 0.5));
  sq += sq_(hk * 120.0 * k, B.yzw);
  if (land.x > 0.0) {
    B = crestFrom_(Q[5], 340.0, px, mat3x3f(1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0));
    k = held_(sq);
    h += land.x * 2500.0 * 0.06 * ((0.648 + k * ((B.x - 0.648))));
    fineRise_ += land.x * 2500.0 * 0.06 * k * ((B.x - 0.648));
    sq += sq_(land.x * 2500.0 * 0.06 * k, B.yzw);
  }
  B = softFrom_(Q[6], 210.0, hills);
  k = held_(sq);
  h += hk * 34.0 * k * ((B.x - 0.5));
  fineRise_ += hk * 34.0 * k * ((B.x - 0.5));
  sq += sq_(hk * 34.0 * k, B.yzw);
  slopes_ = sq;
  // (What it adds to its map's height, less near its sea: shored, which needs what it rises about: reliefAbout.)
  whole_ = h;
  mean_ += hk * 64.0 + max(0.0, land.x) * 1444.0;
  return h;
}

// (As its slopes are drawn: less of it near its sea.)
fn reliefAt(q: vec3f, land: vec2f, px: f32) -> f32 {
  return byShore_ * reliefOf(q, land, px, 3.0 * px);
}

// Its map the way d (globe.ts mapHere): read a little aside, by a noise of some of its cells, so that none of its cells' edges runs straight; its finer levels
// over it round where one is, each within its reach, as lod.ts Lod.at has them; its water there in w, read the same way.
fn mapAt(d: vec3f, w: ptr<function, vec4f>) -> vec4f {
  let q: vec3f = asideOf(fr.u_toMap * d);
  var m: vec4f = look_u_map(q, 0.0);
  *w = look_u_water(q, 0.0);
  let off: f32 = length(q - fr.u_mapFocus);
  if (fr.u_levelReach.x <= 0.0 || off >= 0.85 * fr.u_levelReach.x) {
    return m;
  }
  // (Which face of the cube it is on, where on it: globeMap.ts wayFace.)
  let a: vec3f = abs(q);
  var face: i32;
  var st: vec2f;
  if (a.x >= a.y && a.x >= a.z) {
    face = select(1, 0, q.x > 0.0);
    st = vec2f(select(q.z, -q.z, q.x > 0.0), -q.y) / a.x;
  } else if (a.y >= a.z) {
    face = select(3, 2, q.y > 0.0);
    st = vec2f(q.x, select(-q.z, q.z, q.y > 0.0)) / a.y;
  } else {
    face = select(5, 4, q.z > 0.0);
    st = vec2f(select(-q.x, q.x, q.z > 0.0), -q.y) / a.z;
  }
  st = st * 0.5 + 0.5;
  for (var l: i32 = 0; l < 4; l++) {
    let r: f32 = fr.u_levelReach[l];
    let w_: f32 = select(0.0, ((1.0 - smoothstep(0.55 * r, 0.85 * r, off))) * fr.u_levelSeen[l], r > 0.0);
    if (w_ <= 0.0) {
      break;
    }
    let size: f32 = 96.0 * exp2(2.0 * f32(l + 1));
    // (To its face's very edge: a tile's cells one more all round are the next face's there, lod.ts Lod.at.)
    let x: vec2f = st * size - 0.5;
    let tile: vec2i = clamp(vec2i(floor(x / 64.0)), vec2i(0), vec2i(i32(size) / 64 - 1));
    let slot: u32 = fetch_u_where(vec3i(tile, l * 6 + face), 0).x;
    if (slot == 0u) {
      continue;
    }
    let at: vec2f = x - vec2f(tile) * 64.0 + 1.0;
    let st3: vec3f = vec3f(((at + 0.5)) / 66.0, f32(slot - 1u));
    let s_: i32 = i32(slot) - 1;
    let k: f32 = w_ * fr.u_fade[s_ >> 2u][s_ & 3];
    m = mix(m, look_u_tiles(st3, 0.0), k);
    *w = mix((*w), look_u_tiles(st3 + vec3f(0.0, 0.0, 128.0), 0.0), k);
  }
  return m;
}

// How high over the gate's ground its land stands the way d, at the flat place p, m, over its relief as it was last read (reliefAt: the sum of the two is land.ts farHeight, less of it
// near its sea: relief.ts shored).
fn overAt(d: vec3f, p: vec2f, m: vec4f, px: f32) -> f32 {
  return m.x + fr.u_land.x + shored(m.x, midAt(d, px, m.x), whole_, mean_) - byShore_ * whole_;
}

// Its sea's colour where its floor lies so far over it, m (coasts.ts seaAt: the same).
fn seaAt(over: f32) -> vec3f {
  let down: f32 = max(0.0, -over);
  let water: vec3f = mix(vec3f(0.025, 0.085, 0.17), vec3f(0.05, 0.19, 0.28), 1.0 - smoothstep(40.0, 260.0, down));
  return mix(water, vec3f(0.62, 0.66, 0.52), exp(-vec3f(0.32, 0.068, 0.059) * ((down + 1.5))));
}

fn side_(m: f32, field: f32, s: f32) -> f32 {
  return smoothstep(-s, s, m + field);
}

fn tideOf(country: f32, low: f32) -> f32 {
  return max(smoothstep(0.5, 0.56, country), 1.0 - smoothstep(2.0, 5.0, low));
}

fn seasOwn(low: f32, above: f32) -> bool {
  return abs(low - above) < 0.15;
}

fn wateredBy(wets: f32, share: f32) -> f32 {
  return wets + share * max(0.0, 3.0 - wets);
}

fn poolOf(groves: f32, tops: f32, tan_: f32) -> f32 {
  return smoothstep(0.658, 0.678, mix(tops, groves, 0.6)) * ((1.0 - smoothstep(0.05, 0.08, tan_)));
}

// (So high over its sea, m, for its covers; sealess: 1 where that does not reach, cover.ts inland.)
fn overSea(above: f32, sealess: f32) -> f32 {
  return select(above, abs(above) + 1.8, sealess > 0.5);
}

fn craterNear(above: f32) -> bool {
  return abs(above - world_.kit_.w) < 600.0 || abs(world_.oldSea_ - above) < 600.0;
}

// Each cover's share of the spot (cover.ts coverWeights): summer, year and winter warmth so high, rain over the dry edge, the growing season's warmth,
// what the driest month lacks (mm), how mountainous; the choosing field, -1 to 1; how soft its borders are (a pixel's worth of its margins).
// (Its last, above: so high over its sea's level, m: a world without water's old high ground over its plains.)
fn coverWeights(summer: f32, warm: f32, winter: f32, wets: f32, growing: f32, dry: f32, term: f32, belts: f32, field: f32, s_in: f32, above: f32) {
  var s = s_in;
  cw0_ = 0.0;
  cw1_ = 0.0;
  cw2_ = 0.0;
  cw3_ = 0.0;
  cw4_ = 0.0;
  cw5_ = 0.0;
  cw6_ = 0.0;
  cw7_ = 0.0;
  cw8_ = 0.0;
  cw9_ = 0.0;
  cw10_ = 0.0;
  cw11_ = 0.0;
  cw12_ = 0.0;
  cw13_ = 0.0;
  cw14_ = 0.0;
  cw15_ = 0.0;
  cw16_ = 0.0;
  cw17_ = 0.0;
  cw18_ = 0.0;
  cw19_ = 0.0;
  cw20_ = 0.0;
  cw21_ = 0.0;
  cw22_ = 0.0;
  cw23_ = 0.0;
  cw24_ = 0.0;
  cw25_ = 0.0;
  cw26_ = 0.0;
  cw27_ = 0.0;
  cw28_ = 0.0;
  cw29_ = 0.0;
  cw30_ = 0.0;
  cw31_ = 0.0;
  s = max(s, 1e-6);
  // (A world without water's, by its caps, its old seas' floors and its high ground alone, at once: nothing of what follows is of one. The same as above.)
  if (world_.kit_.x > 0.5) {
    let caps: f32 = side_(((world_.kit_.z - summer)) / 1.5, field, s);
    let sea: f32 = side_(((world_.oldSea_ - ((above - craterUnder_)))) / 150.0, field, s);
    let high: f32 = side_(((above - craterUnder_ - world_.kit_.w)) / 150.0, field, s);
    cw0_ = caps;
    cw14_ = ((1.0 - caps)) * sea;
    cw11_ = ((1.0 - caps)) * ((1.0 - sea)) * high;
    cw12_ = ((1.0 - caps)) * ((1.0 - sea)) * ((1.0 - high));
    return;
  }
  let lw: f32 = log(max(wets, 1e-6));
  let W: f32 = 0.1823215567939546;
  var rest: f32 = 1.0;
  var k: f32 = side_(((-1.0 - summer)) / 1.5, field, s);
  cw0_ = k;
  rest *= 1.0 - k;
  k = side_(((3.0 - summer)) / 1.5, field, s);
  let polar_: f32 = side_(((1100.0 - above)) / 300.0, field, s);
  cw17_ = rest * k * polar_;
  cw1_ = rest * k * ((1.0 - polar_));
  rest *= 1.0 - k;
  let wetE_: f32 = max(0.06, wetSoft_);
  if (wetTide_ > 0.0) {
    k = wetTide_ * smoothstep(-wetE_, wetE_, 1.2 - above) * smoothstep(-wetE_, wetE_, above - -0.6) * ((1.0 - smoothstep(0.03, 0.06, wetTan_))) * ((1.0 - side_(((-0.6931471805599453 - lw)) / W, field, s)));
    let hot_: f32 = side_(((winter - 18.0)) / 1.5, field, s);
    cw27_ = rest * k * hot_;
    cw28_ = rest * k * ((1.0 - hot_));
    rest *= 1.0 - k;
  }
  k = smoothstep(-0.4, 0.4, 1.0 - above);
  cw16_ = rest * k;
  rest *= 1.0 - k;
  // (Nothing of it on a slope, nor on dry ground far from its water.)
  if (wetTan_ < 0.2 && ((wetLow_ < 10.2 || wets > 1.5))) {
    let ribbon_: f32 = side_(-lw / W, field, s);
    let boggy_: f32 = side_(((3.0 - warm)) / 1.5, field, s);
    let trees_: f32 = side_(((lw - 0.6312717768418578)) / W, field, s);
    let swamp_: f32 = ((1.0 - boggy_)) * side_(((warm - 14.0)) / 1.5, field, s) * trees_ * ((1.0 - wetRun_));
    let top_: f32 = mix(mix(1.25 + 0.95 * field, 0.3 + 0.25 * field, wetRun_) + 0.8 * swamp_, 6.0 + 2.2 * field, ribbon_);
    let deep_: f32 = mix(mix(mix(-2.0, -0.2, boggy_), -0.25, wetRun_), -0.3, ribbon_);
    k = smoothstep(-wetE_, wetE_, top_ - wetLow_) * smoothstep(-wetE_, wetE_, wetLow_ - deep_) * ((1.0 - smoothstep(0.12, 0.2, wetTan_))) * mix(1.0, side_(((growing - 6.4)) / 1.5, field, s), ribbon_);
    cw29_ = rest * k * ribbon_;
    // (A river's none: RUNS.)
    let bogged_: f32 = boggy_ * ((1.0 - wetRun_));
    cw26_ = rest * k * ((1.0 - ribbon_)) * bogged_;
    cw25_ = rest * k * ((1.0 - ribbon_)) * swamp_;
    cw24_ = rest * k * ((1.0 - ribbon_)) * ((1.0 - bogged_ - swamp_));
    rest *= 1.0 - k;
    let rainy_: f32 = wets * max(0.02, 0.02 * warm + term);
    let raised_: f32 = boggy_ * side_(((wetFloor_ - 0.85)) / 0.1 - 0.3, field, s) * ((1.0 - smoothstep(0.04, 0.08, wetTan_)));
    let blanket_: f32 = side_(((rainy_ - 1.2)) / 0.15, field, s) * side_(((15.0 - summer)) / 1.5, field, s) * side_(((12.0 - warm)) / 1.5, field, s) * side_(((warm - 3.0)) / 1.5, field, s) * ((1.0 - smoothstep(0.1, 0.18, wetTan_)));
    k = trees_ * ((1.0 - ((1.0 - raised_)) * ((1.0 - blanket_)))) * side_(((summer - 5.0)) / 1.5, field, s);
    cw26_ += rest * k;
    rest *= 1.0 - k;
  }
  k = side_(((-0.6931471805599453 - lw)) / W, field, s);
  let sand_: f32 = side_(((-2.4651040224918206 - lw)) / W, 0.0, 3.0 * s);
  cw15_ = rest * k * sand_;
  let cold_: f32 = side_(((12.0 - warm)) / 1.5, field, s);
  cw18_ = rest * k * ((1.0 - sand_)) * cold_;
  cw9_ = rest * k * ((1.0 - sand_)) * ((1.0 - cold_));
  rest *= 1.0 - k;
  let mass: f32 = 1.95 * clamp(belts, 0.0, 1.0);
  let forest: f32 = side_(min(((growing + mass - 6.4)) / 1.5, ((lw - 0.6312717768418578)) / W), field, s);
  let rain_: f32 = wets * max(0.02, 0.02 * warm + term);
  let drySummer_: f32 = side_(((0.07 - term)) / 0.02, field, s);
  let rainDry_: f32 = drySummer_ * side_(((warm - 3.0)) / 1.5, field, s) * side_(((13.0 - warm)) / 1.5, field, s) * side_(((rain_ - 0.8)) / 0.15, field, s);
  let rainWet_: f32 = side_(((rain_ - 1.5)) / 0.15, field, s) * side_(((23.0 - summer)) / 1.5, field, s) * side_(((11.0 - ((summer - warm)))) / 1.5, field, s);
  k = drySummer_ * side_(((winter - -3.0)) / 1.5, field, s) * side_(((18.0 - winter)) / 1.5, field, s) * side_(((summer - 17.0)) / 1.5, field, s) * side_(((lw - -0.2876820724517809)) / W, field, s) * ((1.0 - forest * rainDry_));
  cw21_ += rest * k;
  rest *= 1.0 - k;
  if (forest > 0.0) {
    let r: f32 = rest * forest;
    let taiga: f32 = side_(((-1.0 - warm)) / 1.5, field, s);
    let tropical: f32 = side_(((winter - 18.0)) / 1.5, field, s);
    let jungle: f32 = side_(-dry / 10.0, field, s);
    let evergreen_: f32 = side_(((winter - 4.0)) / 1.5, field, s);
    let heath_: f32 = side_(((9.0 - ((summer - warm)))) / 1.5, field, s) * side_(((16.5 - summer)) / 1.5, field, s) * side_(((warm - 3.0)) / 1.5, field, s) * side_(((rain_ - 0.9)) / 0.15, field, s) * side_(0.001, field, s);
    var mild_: f32 = r * ((1.0 - taiga)) * ((1.0 - tropical));
    cw3_ += r * taiga;
    cw8_ += r * ((1.0 - taiga)) * tropical * jungle;
    cw7_ += r * ((1.0 - taiga)) * tropical * ((1.0 - jungle));
    let rainforest_: f32 = 1.0 - ((1.0 - rainWet_)) * ((1.0 - rainDry_));
    let cloud_: f32 = side_(((2.5 - ((summer - warm)))) / 1.5, field, s) * side_(((warm - 9.0)) / 1.5, field, s) * side_(((above - 900.0)) / 300.0, field, s);
    cw4_ += mild_ * cloud_;
    mild_ *= 1.0 - cloud_;
    cw22_ += mild_ * heath_;
    cw23_ += mild_ * ((1.0 - heath_)) * rainforest_;
    cw20_ += mild_ * ((1.0 - heath_)) * ((1.0 - rainforest_)) * evergreen_;
    cw4_ += mild_ * ((1.0 - heath_)) * ((1.0 - rainforest_)) * ((1.0 - evergreen_));
    rest *= 1.0 - forest;
  }
  k = side_(((8.0 - summer)) / 1.5, field, s);
  let moor_: f32 = side_(((6.0 - ((summer - warm)))) / 1.0, field, s) * side_(lw / W, field, s);
  cw19_ += rest * k * moor_;
  cw2_ += rest * k * ((1.0 - moor_));
  rest *= 1.0 - k;
  let dry_: f32 = side_(max(-lw / W, ((winter - 18.0)) / 1.5), field, s);
  let hot: f32 = side_(((warm - 18.0)) / 1.5, field, s);
  cw7_ += rest * dry_ * hot;
  cw6_ += rest * dry_ * ((1.0 - hot));
  cw5_ += rest * ((1.0 - dry_));
  // (What the world can have, kit.ts, worldGlsl.ts kit_ and oldSea_: no plants, their place badlands, frost-broken stone where cold; no water, no ice
  // but its caps, its ground by its past.)
  if (world_.kit_.y > 0.5) {
    cw13_ += cw2_;
    cw2_ = 0.0;
    cw13_ += cw3_;
    cw3_ = 0.0;
    cw10_ += cw4_;
    cw4_ = 0.0;
    cw10_ += cw5_;
    cw5_ = 0.0;
    cw10_ += cw6_;
    cw6_ = 0.0;
    cw10_ += cw7_;
    cw7_ = 0.0;
    cw10_ += cw8_;
    cw8_ = 0.0;
    cw13_ += cw19_;
    cw19_ = 0.0;
    cw10_ += cw20_;
    cw20_ = 0.0;
    cw10_ += cw21_;
    cw21_ = 0.0;
    cw10_ += cw22_;
    cw22_ = 0.0;
    cw10_ += cw23_;
    cw23_ = 0.0;
    cw10_ += cw24_;
    cw24_ = 0.0;
    cw10_ += cw25_;
    cw25_ = 0.0;
    cw13_ += cw26_;
    cw26_ = 0.0;
    cw10_ += cw27_;
    cw27_ = 0.0;
    cw10_ += cw28_;
    cw28_ = 0.0;
    cw10_ += cw29_;
    cw29_ = 0.0;
    cw10_ += cw31_;
    cw31_ = 0.0;
  }
}

// A spot's summer warmth and rain, shifted by where it lies and how sunny its slope is (cover.ts shiftedBy).
fn shiftedBy(summer: f32, rain: f32, floor_: f32, ridge: f32, hollow: f32, sunny: f32) -> vec2f {
  return vec2f(summer - 2.0 * min(1.0, hollow / 30.0) + 3.0 * sunny, rain * ((1.0 + 0.35 * floor_ - 0.25 * ridge)) * ((1.0 - 0.4 * sunny)));
}

// How the trees stand there (cover.ts standOf): how closed their roof, how fine its gaps, what they open over, moved by where it lies and how sunny.
fn standHere(floor_: f32, ridge: f32, sunny: f32) -> vec3f {
  return vec3f(1.0 * cw3_ + 1.0 * cw4_ + 1.0 * cw7_ + 1.0 * cw8_ + 1.0 * cw20_ + 1.0 * cw21_ + 1.0 * cw22_ + 1.0 * cw23_ + 1.0 * cw25_ + 1.0 * cw26_ + 1.0 * cw27_ + 1.0 * cw29_, 1.0 * cw8_, cw0_ * 1.0 + cw1_ * 1.0 + cw2_ * 1.0 + cw3_ * ((0.78 - 0.1 * ((ridge - floor_)) - -0.15 * sunny)) + cw4_ * ((0.74 - 0.12 * ((ridge - floor_)) - 0.2 * sunny)) + cw5_ * 1.0 + cw6_ * 1.0 + cw7_ * 2.0 + cw8_ * ((0.76 - 0.06 * ((ridge - floor_)) - 0.05 * sunny)) + cw9_ * 1.0 + cw10_ * 1.0 + cw11_ * 1.0 + cw12_ * 1.0 + cw13_ * 1.0 + cw14_ * 1.0 + cw15_ * 1.0 + cw16_ * 1.0 + cw17_ * 1.0 + cw18_ * 1.0 + cw19_ * 1.0 + cw20_ * ((0.74 - 0.12 * ((ridge - floor_)) - 0.2 * sunny)) + cw21_ * ((0.7 - 0.3 * ((ridge - floor_)) - 0.3 * sunny)) + cw22_ * ((0.5 - 0.6 * ((ridge - floor_)))) + cw23_ * ((0.78 - 0.1 * ((ridge - floor_)))) + cw24_ * 1.0 + cw25_ * 0.72 + cw26_ * 0.6 + cw27_ * 0.8 + cw28_ * 1.0 + cw29_ * 0.62 + cw30_ * 1.0 + cw31_ * 1.0);
}

// How much of it is wet ground (wetGround.ts WET_COVERS).
fn wetGround() -> f32 {
  return cw24_ + cw25_ + cw26_ + cw27_ + cw28_ + cw29_;
}

// How much of it its plants have all the water they need on (cover.ts wateredShare).
fn watered() -> f32 {
  return cw24_ + cw25_ + cw27_ + cw28_ + cw29_;
}

// How far within its woods' limits (cover.ts forestMargin), wholly grown from THIN.within: 0 to 1.
fn grownIn(growing: f32, belts: f32, wets_in: f32, field: f32) -> f32 {
  var wets = wets_in;
  wets = wateredBy(wets * ((1.0 + 1.5066666666666664 * cw21_)), watered());
  let m: f32 = min(((growing + 1.95 * clamp(belts, 0.0, 1.0) - 6.4)) / 1.5, ((log(max(wets, 1e-6)) - 0.6312717768418578)) / 0.1823215567939546) + field;
  return smoothstep(0.0, 2.0, m);
}

// How many of its woods' trees are firs, before their groves (cover.ts firShare).
fn firShare(warm: f32, field: f32) -> f32 {
  return ((9.0 - warm)) / 12.0 + 0.35 * field;
}

// The growing season's warmth (cover.ts growingWarmth).
fn growingWarmth(mean: f32, half_: f32) -> f32 {
  let a: f32 = max(0.01, abs(half_));
  let c: f32 = ((0.9 - mean)) / a;
  if (c <= -1.0) {
    return mean;
  }
  if (c >= 1.0) {
    return -4.1;
  }
  let t0: f32 = acos(c);
  return mean + a * sin(t0) / t0;
}

// The choosing field at q (cover.ts choiceAt; look.ts, read from the eye).
// (Its finest size, 190 m, its mean where a pixel there is wider than a fifth of it: none of it seen, nothing grows by it so far off.)
fn choiceAt(q: vec3f, px: f32) -> f32 {
  let k: f32 = smoothstep(40.0, 120.0, px);
  var t1_: f32;
  if (k < 1.0) {
    t1_ = mix(lookAt_(25, LOOK25_, q, 2093), 0.5, k);
  } else {
    t1_ = 0.5;
  }
  let fine: f32 = t1_;
  return clamp(2.4 * ((0.55 * lookAt_(23, LOOK23_, q, 2093) + 0.3 * lookAt_(24, LOOK24_, q, 2093) + 0.15 * fine - 0.5)), -1.0, 1.0);
}

// What the driest moment lacks of being wet enough, mm (cover.ts coverClimate; climate.ts wetEnough).
fn dryOf(rain: f32, driest: f32) -> f32 {
  return min(60.0, 100.0 - rain * 40.0) - rain * driest * 1000.0 / 12.0;
}

// A cover's tone now (0 its plants, 1 its canopy, 2 its soil), north (h 0) or south (h 1).
// Its north's and its south's by how far north it is (north: 1; near the equator between them: no line along it).
// Every cover's tone t (0 its plants, 1 its canopy, 2 its soil) summed by its share, the hemisphere h's (0 the north's, N_COVERS the south's).
fn tonesOf(h: i32, t: i32) -> vec3f {
  return cw0_ * fr.u_tones[((h + 0)) * 3 + t] + cw1_ * fr.u_tones[((h + 1)) * 3 + t] + cw2_ * fr.u_tones[((h + 2)) * 3 + t] + cw3_ * fr.u_tones[((h + 3)) * 3 + t] + cw4_ * fr.u_tones[((h + 4)) * 3 + t] + cw5_ * fr.u_tones[((h + 5)) * 3 + t] + cw6_ * fr.u_tones[((h + 6)) * 3 + t] + cw7_ * fr.u_tones[((h + 7)) * 3 + t] + cw8_ * fr.u_tones[((h + 8)) * 3 + t] + cw9_ * fr.u_tones[((h + 9)) * 3 + t] + cw10_ * fr.u_tones[((h + 10)) * 3 + t] + cw11_ * fr.u_tones[((h + 11)) * 3 + t] + cw12_ * fr.u_tones[((h + 12)) * 3 + t] + cw13_ * fr.u_tones[((h + 13)) * 3 + t] + cw14_ * fr.u_tones[((h + 14)) * 3 + t] + cw15_ * fr.u_tones[((h + 15)) * 3 + t] + cw16_ * fr.u_tones[((h + 16)) * 3 + t] + cw17_ * fr.u_tones[((h + 17)) * 3 + t] + cw18_ * fr.u_tones[((h + 18)) * 3 + t] + cw19_ * fr.u_tones[((h + 19)) * 3 + t] + cw20_ * fr.u_tones[((h + 20)) * 3 + t] + cw21_ * fr.u_tones[((h + 21)) * 3 + t] + cw22_ * fr.u_tones[((h + 22)) * 3 + t] + cw23_ * fr.u_tones[((h + 23)) * 3 + t] + cw24_ * fr.u_tones[((h + 24)) * 3 + t] + cw25_ * fr.u_tones[((h + 25)) * 3 + t] + cw26_ * fr.u_tones[((h + 26)) * 3 + t] + cw27_ * fr.u_tones[((h + 27)) * 3 + t] + cw28_ * fr.u_tones[((h + 28)) * 3 + t] + cw29_ * fr.u_tones[((h + 29)) * 3 + t] + cw30_ * fr.u_tones[((h + 30)) * 3 + t] + cw31_ * fr.u_tones[((h + 31)) * 3 + t];
}

fn toneOf(north: f32, cover: i32, tone: i32) -> vec3f {
  return mix(fr.u_tones[((32 + cover)) * 3 + tone], fr.u_tones[cover * 3 + tone], north);
}

// The sun's light on the land so high over its sea (radii), as much as the air leaves; on a world without water setting at the land's own horizon (air.ts
// sunOnLand: the same): its heights are over its lowest land, no sea.
fn sunOnLand(up: f32, sun: f32) -> vec3f {
  let left: vec3f = sunThrough(up, sun);
  return select(left, left * clamp(sun / 0.0094 + 0.5, 0.0, 1.0), world_.kit_.x > 0.5);
}

fn starLitAt(d: vec3f, high: f32, direct: ptr<function, vec3f>, ambient: ptr<function, vec3f>, from_: ptr<function, vec3f>) {
  let up: f32 = max(0.0, high - fr.u_land.x) / world_.R_;
  let sun: vec3f = carried(fr.u_sunAt, d, fr.u_chart[1]) * fr.u_chart;
  let star: vec3f = fr.u_star * ((fr.u_eye / 3.1415927));
  let sunDirect: vec3f = star * fr.u_sunShows * sunOnLand(up, sun.y);
  *ambient = star * fr.u_sunShows * skyLightAt(up, sun.y);
  *direct = sunDirect;
  *from_ = sun;
  // (Its other bodies' (light.ts starLight): by day only the bright (a second sun, a lit giant), a moon's a hundred-thousandth of the sun's or less. Each
  // through the air its own way; the strongest down its way, one within 3 degrees of it with it (a close pair's: one shadow), the rest as they light level
  // ground.)
  for (var m: i32 = 0; m < 6; m++) {
    if (fr.u_bodyLight[m].w <= 0.0) {
      break;
    }
    if (fr.u_bodyLight[m].w < 1.5 && sun.y >= 0.1) {
      continue;
    }
    let body: vec3f = carried(fr.u_bodyAt[m], d, fr.u_chart[1]) * fr.u_chart;
    if (body.y <= -0.1) {
      continue;
    }
    let bodyLight: vec3f = star * fr.u_bodyLight[m].xyz;
    let bodyDirect: vec3f = bodyLight * sunOnLand(up, body.y);
    *ambient += bodyLight * skyLightAt(up, body.y);
    let now: f32 = dot((*direct), vec3f(0.2126, 0.7152, 0.0722));
    if (now > 0.0 && dot(body, (*from_)) > 0.9986295) {
      *direct += bodyDirect;
    } else if (dot(bodyDirect, vec3f(0.2126, 0.7152, 0.0722)) > now) {
      *ambient += (*direct) * max(0.0, (*from_).y);
      *direct = bodyDirect;
      *from_ = body;
    } else {
      *ambient += bodyDirect * max(0.0, body.y);
    }
  }
  // (Through the weather's fog and dust over it: its direct light dimmed, the shade given what they scatter on down; docs/real-sky-plan/05 phase 6.)
  mistVeil(high, direct, ambient, (*from_).y);
  // (And the night's own light, the airglow's and the stars', as the sky's: docs/real-sky-plan/05 phase 5.)
  *ambient += fr.u_night * ((fr.u_eye / 3.1415927));
}

// (The light the land's functions read: the eye's, but in a program that lights pixel by pixel (glTrial.ts's terrain: its own LIGHT_DIRECT, LIGHT_AMBIENT).)
fn edge(v: f32, w: f32) -> f32 {
  let e: f32 = max(fwidth(v), w);
  return smoothstep(-e, e, v);
}

fn stone(at: vec3f, eye: vec3f, c: vec3f, n: vec3f, open_: f32, sky_: f32) -> vec3f {
  let to: vec3f = normalize(vec3f(eye.x - at.x, 0.0, eye.z - at.z));
  let sky: vec3f = normalize(to * 0.6 + vec3f(-0.2 * to.z, 0.8, 0.2 * to.x));
  let shade: f32 = clamp(1.04 + 0.95 * ((dot(n, sky) - 0.6)), 0.45, 1.35);
  let sun: f32 = clamp(1.0 + 1.0 * ((dot(n, fr.u_sunTo) - 0.62)), 0.55, 1.4);
  // (Its shade the sky's light alone, blue as the air makes it; the sun's added where it falls, as much as faces it straight at most: docs/real-sky-plan/05
  // phase 2. Before, the 2D's: the shade lit by all of the light, sun too, tinted blue by hand.)
  // (And the sunlit ground's, as much as it faces the ground: on an airless world all the shade has.)
  let shaded: vec3f = landAmbient_ * shade * sky_ + landGround_ * ((0.5 - 0.5 * n.y));
  return c * ((shaded + landDirect_ * 0.725 * sun * open_ * edge(dot(n, fr.u_sunTo) - 0.04, 0.02)));
}

// How much of the event horizon whoever walks hides from there: its light is broad, their shadow softer and fainter the farther it falls.
fn hidden(at: vec3f) -> f32 {
  let to: vec3f = vec3f(0.0, gate_.gateOn_.w, 0.0) - at;
  let far: vec2f = fr.u_stands.xz - at.xz;
  if (at.y - fr.u_stands.y > 0.5 && length(far) < 0.6) {
    return 0.0;
  }
  let k: f32 = clamp(dot(far, to.xz) / max(dot(to.xz, to.xz), 0.01), 0.0, 1.0);
  let off: f32 = length(far - to.xz * k);
  let soft: f32 = 0.05 + length(to.xz) * k * 2.6 / max(length(fr.u_stands.xz), 2.0);
  let high: f32 = at.y + to.y * k - fr.u_stands.y;
  return min(0.85, 0.3 / ((0.2 + soft))) * ((1.0 - smoothstep(0.24 - soft, 0.24 + soft, off))) * ((1.0 - smoothstep(1.75 - soft, 1.75 + soft, high))) * step(-0.5, high);
}

// The event horizon's waves, thrown from it, broader the farther: about 1 (as the 2D game's, lib/glSpill.ts).
fn shimmer(p: vec3f) -> f32 {
  let wide: f32 = 1.0 + abs(p.z) / 3.0;
  var q: vec2f = vec2f(p.x, p.y - gate_.gateOn_.w) / ((2.600 * wide));
  let by: f32 = gate_.gateOn_.y * 0.72 * min(1.0, abs(p.z) / 1.6) / ((1.0 + abs(p.z) / 22.0)) * ((1.0 - smoothstep(0.7, 2.1, length(q))));
  q.y += 0.721 * log(wide);
  return 1.0 + by * ((2.0 * look_u_gateWaves(q / 4.0 + 0.5, 0.0).x - 1.0));
}

fn gateOn(at: vec3f, n: vec3f, blue: ptr<function, vec3f>, orange: ptr<function, vec3f>) {
  *blue = vec3f(0.0);
  *orange = vec3f(0.0);
  let off: f32 = length(at);
  if (gate_.gateOn_.x < 0.5 || off > 100.0) {
    return;
  }
  // (The disc: what of it is over what it stands on, each point of it as bright, both its faces; on a face as square as it is to it, as square as the disc
  // is to the way between them, over the square of their distance. At most as much as a sky of it would give.)
  var e: f32 = 0.0;
  for (var i: i32 = 0; i < 12; i++) {
    let r: f32 = sqrt(((f32(i) + 0.5)) / 12.0) * gate_.gateDisc_.w;
    let a: f32 = f32(i) * 2.39996;
    var v: vec3f = vec3f(cos(a) * r, gate_.gateOn_.w + sin(a) * r, 0.0);
    let shows: f32 = step(gate_.gateOn_.z, v.y);
    v -= at;
    let d2: f32 = dot(v, v) + 0.5;
    e += shows * max(0.0, dot(n, v)) * abs(v.z) / ((d2 * d2));
  }
  *blue = gate_.gateDisc_.xyz * min(3.1415927, e * 3.1415927 * gate_.gateDisc_.w * gate_.gateDisc_.w / 12.0);
  // (The kawoosh: a big soft ball of the same light, a little round what faces away; the ring and its disc hide half of it from behind them.)
  if (gate_.gatePlume_.y > 0.0) {
    var v: vec3f = vec3f(0.0, gate_.gateOn_.w, gate_.gatePlume_.x) - at;
    let d2: f32 = dot(v, v);
    let faces: f32 = max(0.0, ((dot(n, v) / sqrt(d2 + 0.01) + 0.25)) / 1.25);
    *blue += gate_.gatePlumeLight_.xyz * faces * 3.1415927 * gate_.gatePlume_.y * gate_.gatePlume_.y / ((gate_.gatePlume_.y * gate_.gatePlume_.y + d2)) * select(1.0, 0.5, at.z < 0.0);
  }
  *blue *= ((1.0 - hidden(at))) * ((1.0 - smoothstep(60.0, 100.0, off)));
  // (Each lit chevron: a small lamp, its candela over the square of the distance.)
  for (var i: i32 = 0; i < 9; i++) {
    if (f32(i) >= gate_.gateChevrons_.w) {
      break;
    }
    var v: vec3f = gate_.gateLamps_[i].xyz - at;
    let d2: f32 = dot(v, v);
    *orange += gate_.gateChevrons_.xyz * max(0.0, dot(n, v) / sqrt(d2 + 0.01)) / ((d2 + 0.05));
  }
}

fn torchOn(rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  if (torch_.torchAt_.w <= 0.0) {
    return vec3f(0.0);
  }
  let v: vec3f = rel - torch_.torchAt_.xyz;
  let d2: f32 = dot(v, v);
  if (d2 >= torch_.torchTo_.w * torch_.torchTo_.w) {
    return vec3f(0.0);
  }
  let d: f32 = sqrt(d2);
  let l: vec3f = v / max(d, 1e-4);
  let a: f32 = dot(l, torch_.torchTo_.xyz);
  let cone: f32 = torch_.torchMore_.x * smoothstep(torch_.torchCone_.x, torch_.torchCone_.y, a) + ((1.0 - torch_.torchMore_.x)) * smoothstep(torch_.torchCone_.z, torch_.torchCone_.w, a);
  let faces: f32 = clamp(((wrap - dot(n, l))) / ((1.0 + wrap)), 0.0, 1.0);
  let lit: vec3f = torch_.torchLight_.xyz * ((cone * faces * ((1.0 - smoothstep(0.5 * torch_.torchTo_.w, torch_.torchTo_.w, d))) * smoothstep(0.15, 0.4, d) / ((d2 + torch_.torchAt_.w))));
  return lit;
}

fn lampsOn_1(rel: vec3f, n: vec3f, wrap: f32, gate: vec3f) -> vec3f {
  return torchOn(rel, n, wrap) + gate;
}

fn gateLight_2(at: vec3f, n: vec3f) -> vec3f {
  if (gate_.gateOn_.x < 0.5 || length(at) > 100.0) {
    return vec3f(0.0);
  }
  var blue: vec3f;
  var orange: vec3f;
  gateOn(at, n, &blue, &orange);
  return blue * shimmer(at) + orange;
}

fn lampsOn_2(at: vec3f, rel: vec3f, n: vec3f, wrap: f32) -> vec3f {
  return lampsOn_1(rel, n, wrap, gateLight_2(at, n));
}

fn tone(v: f32, w: f32) -> f32 {
  let e: f32 = max(fwidth(v), w);
  return smoothstep(-e, e, v);
}

fn ownClimate() {
  k_ = v_k;
  own_ = vec4f(v_climate.x + fr.u_land.z * fr.u_land.x + k_.x, v_climate.y, k_.y, k_.x);
}

fn fireMix(n: u32) -> u32 {
  var h: u32 = ((n ^ ((n >> 15u)))) * 0x2c1b3c6du;
  h = ((h ^ ((h >> 12u)))) * 0x297a2d39u;
  return h ^ ((h >> 15u));
}

fn rag(p: vec2f, size: f32, s: f32) -> f32 {
  return 0.5 * sin(p.x / size + 1.9 * sin(p.y / ((1.7 * size)) + s) + s) + 0.5 * sin(p.y / ((0.83 * size)) + 1.7 * sin(p.x / ((1.3 * size)) - s) + 2.1 * s);
}

fn fireAt(q: vec3f, px: f32) {
  fireYears_ = 1000000000.0;
  fireAsh_ = 0.0;
  fireThick_ = fireAsh_;
  fireEdge_ = fireThick_;
  firePool_ = -1e5;
  fireField_ = firePool_;
  fireMolten_ = fireField_;
  fireAshYears_ = 1000000000.0;
  var nearest_: f32 = 1e30;
  for (var n: i32 = 0; n < fr.u_fireCount; n++) {
    if (((fireMask_ & ((1 << u32(n))))) == 0) {
      continue;
    }
    let o: i32 = 21 * n;
    let A: vec4f = fr.u_fires[o];
    let to: vec3f = q - A.xyz;
    let foot: f32 = abs(A.w);
    let B: vec4f = fr.u_fires[o + 1];
    let C: vec4f = fr.u_fires[o + 2];
    let p: vec2f = vec2f(dot(to, B.xyz), dot(to, C.xyz));
    let r: f32 = length(p);
    if (r > 1.35 * foot + 900.0 || ((r > 1000.0 && dot(to, to) > 1.1 * r * r))) {
      continue;
    }
    let live_: bool = A.w > 0.0;
    let D: vec4f = fr.u_fires[o + 3];
    let ash_: vec4f = fr.u_fires[o + 4];
    let crater: f32 = abs(C.w) - 1.0;
    // (Nothing of it near: none of its noise worked out: fireAt.)
    var by_: bool = r < 4.2 * max(crater, select(0.0, ash_.x, C.w > 0.0)) || (D.z > 0.0 && length(p - D.xy) < 1.3 * D.z + 130.0);
    for (var i: i32 = 0; !by_ && i < i32(D.w); i++) {
      let H: vec4f = fr.u_fires[o + 5 + 2 * i];
      let F: vec4f = fr.u_fires[o + 6 + 2 * i];
      let along: f32 = dot(p, F.xy) - H.x;
      by_ = along > -H.z - 130.0 && along < H.y + H.z + 130.0 && abs(p.y * F.x - p.x * F.y) < 0.115 * H.y + 1.6 * H.z + 130.0;
    }
    if (!by_) {
      continue;
    }
    if (r < nearest_) {
      nearest_ = r;
      firePlace_ = p;
    }
    let at: f32 = B.w;
    let wide: f32 = rag(p, 230.0, at) * 0.6 + rag(p, 87.0, at + 4.1) * 0.4;
    let fray: f32 = rag(p, 41.0, at + 1.3) * 0.6 + rag(p, 13.0, at + 2.9) * 0.4;
    for (var i: i32 = 0; i < i32(D.w); i++) {
      let H: vec4f = fr.u_fires[o + 5 + 2 * i];
      let F: vec4f = fr.u_fires[o + 6 + 2 * i];
      let along: f32 = dot(p, F.xy) - H.x;
      let long_: f32 = H.y;
      let half_: f32 = H.z;
      if (along < -half_ || along > long_ + half_) {
        continue;
      }
      let years: f32 = H.w;
      let first_: f32 = floor(F.w / 4096.0);
      let sways: vec2f = vec2f(first_, F.w - 4096.0 * first_) * 0.0015339807878856412;
      let t: f32 = clamp(along / long_, 0.0, 1.0);
      let off: f32 = p.y * F.x - p.x * F.y - long_ * t * ((0.09 * sin(along / ((0.23 * long_)) + sways.x) + 0.02 * sin(along / ((0.071 * long_)) + sways.y)));
      let w: f32 = half_ * ((0.28 + 0.72 * smoothstep(0.0, 0.75, t))) * ((1.0 + 0.5 * wide));
      let k: f32 = max(max(((along - ((long_ - 1.5 * w)))) / ((1.5 * w)), -along / w), 0.0);
      let e: f32 = w * sqrt(max(0.0, 1.0 - k * k)) - abs(off) + 12.0 * fray;
      if (years == 0.0) {
        fireMolten_ = max(fireMolten_, e);
      }
      if (e <= 0.0) {
        continue;
      }
      let high: f32 = F.z * smoothstep(0.0, max(22.0, 2.0 * px), e);
      fireThick_ = max(fireThick_, high + 0.45 * smoothstep(0.0, 10.0, e) * ((1.0 - smoothstep(1.5, 5.0, px))) * ((0.6 * rag(p, 3.1, sways.x) + 0.4 * rag(p, 1.3, sways.x + 4.0))));
      if (years < fireYears_) {
        fireYears_ = years;
        fireEdge_ = e;
      }
    }
    if (live_ && ash_.w == 0.0 && crater > 0.0) {
      let e: f32 = 0.45 * crater * ((1.0 + 0.12 * wide)) - r;
      fireMolten_ = max(fireMolten_, e);
      if (e > 0.0) {
        fireYears_ = 0.0;
        fireEdge_ = e;
      }
    }
    if (live_ && C.w > 0.0) {
      let far: f32 = ash_.x * ((1.0 + 0.25 * wide));
      let to2: vec2f = ash_.yz;
      let down: f32 = dot(p, to2);
      let plume: f32 = length(vec3f(max(0.0, down) / 2.6, ((p.y * to2.x - p.x * to2.y)) / 0.5, min(0.0, down) * 3.0)) / far;
      let ash: f32 = 1.0 - smoothstep(0.75, 1.0, min(r / far, plume) + 0.06 * fray);
      if (ash > fireAsh_) {
        fireAsh_ = ash;
        fireAshYears_ = ash_.w;
      }
    }
    if (D.z > 0.0) {
      let s: vec2f = p - D.xy;
      let e: f32 = D.z * ((1.0 + 0.14 * rag(p, 37.0, at))) - length(s);
      if (e > fireField_) {
        fireField_ = e;
        for (var i: i32 = 0; e > -30.0 && i < 8; i++) {
          let two_: vec4f = fr.u_fires[o + 17 + ((i >> 1u))];
          let one_: vec2f = select(two_.zw, two_.xy, ((i & 1)) == 0);
          let w: f32 = one_.y;
          let east_: f32 = floor(one_.x / 4096.0);
          let off: f32 = length(s - ((vec2f(east_, one_.x - 4096.0 * east_) - 2048.0)) * 0.125);
          if (w * 1.14 - off < firePool_) {
            continue;
          }
          let in_: f32 = w * ((1.0 + 0.13 * rag(s, 0.55 * w, f32(i)))) - off;
          if (in_ > firePool_) {
            firePool_ = in_;
            firePoolWide_ = w;
          }
        }
      }
    }
  }
}

// Bare lava, lava its first plants are on, bare ash (fireShares), by its climate, the choosing field and whether nothing grows there.
fn fireShares(warm: f32, wets: f32, field: f32, noPlants: f32) -> vec3f {
  let lava: bool = fireYears_ < 1000000000.0 && fireEdge_ > 0.0;
  if (!lava && fireAsh_ <= 0.0) {
    return vec3f(0.0);
  }
  let back: f32 = 150.0 * exp2(max(0.0, ((24.0 - warm)) / 6.0)) * ((1.0 + 6.0 * ((1.0 - smoothstep(0.3, 1.2, wets))))) * ((1.0 + 0.5 * field));
  let stage: f32 = select(fireYears_ / back, 0.0, noPlants > 0.5);
  var o: vec3f = select(vec3f(0.0), select(select(vec3f(0.0), vec3f(0.0, 1.0, 0.0), stage < 1.0), vec3f(1.0, 0.0, 0.0), stage < 0.18), lava);
  let ashes: f32 = select(fireAshYears_ / ((0.5 * back)), 0.0, noPlants > 0.5);
  if (fireAsh_ > 0.5 && !(lava && fireYears_ <= fireAshYears_)) {
    if (ashes < 0.18) {
      o = vec3f(0.0, 0.0, 1.0);
    } else if (ashes < 1.0 && o.x == 0.0) {
      o = vec3f(0.0, 1.0, 0.0);
    }
  }
  return o;
}

fn fired(warm: f32, wets: f32, field: f32, above: f32) {
  burntAsh_ = 0.0;
  burnt_ = burntAsh_;
  if (above <= 0.0 && world_.kit_.x < 0.5) {
    return;
  }
  let laid: vec3f = fireShares(warm, wets, field, world_.kit_.y);
  let all_: f32 = laid.x + laid.y + laid.z;
  if (all_ <= 0.0) {
    return;
  }
  let k: f32 = select(1.0 - cw0_, 1.0, min(fireYears_, fireAshYears_) < 80.0);
  burnt_ = k * all_;
  cw0_ *= 1.0 - burnt_;
  cw1_ *= 1.0 - burnt_;
  cw2_ *= 1.0 - burnt_;
  cw3_ *= 1.0 - burnt_;
  cw4_ *= 1.0 - burnt_;
  cw5_ *= 1.0 - burnt_;
  cw6_ *= 1.0 - burnt_;
  cw7_ *= 1.0 - burnt_;
  cw8_ *= 1.0 - burnt_;
  cw9_ *= 1.0 - burnt_;
  cw10_ *= 1.0 - burnt_;
  cw11_ *= 1.0 - burnt_;
  cw12_ *= 1.0 - burnt_;
  cw13_ *= 1.0 - burnt_;
  cw14_ *= 1.0 - burnt_;
  cw15_ *= 1.0 - burnt_;
  cw16_ *= 1.0 - burnt_;
  cw17_ *= 1.0 - burnt_;
  cw18_ *= 1.0 - burnt_;
  cw19_ *= 1.0 - burnt_;
  cw20_ *= 1.0 - burnt_;
  cw21_ *= 1.0 - burnt_;
  cw22_ *= 1.0 - burnt_;
  cw23_ *= 1.0 - burnt_;
  cw24_ *= 1.0 - burnt_;
  cw25_ *= 1.0 - burnt_;
  cw26_ *= 1.0 - burnt_;
  cw27_ *= 1.0 - burnt_;
  cw28_ *= 1.0 - burnt_;
  cw29_ *= 1.0 - burnt_;
  cw30_ *= 1.0 - burnt_;
  cw31_ *= 1.0 - burnt_;
  cw30_ += k * ((laid.x + laid.z));
  burntAsh_ = k * laid.z;
  cw31_ += k * laid.y;
}

fn crownsLess(wets: f32, fire: f32) -> f32 {
  return cw7_ * 0.2125 * ((1.0 - smoothstep(0.38, 0.62, fire))) + cw20_ * 0.5 * ((1.0 - smoothstep(2.2, 3.2, wets)));
}

fn crownsGrown(grown: f32) -> f32 {
  let wide: f32 = mix(0.35, 1.0, grown);
  return mix(0.2, 1.0, grown) * wide * wide;
}

// How sunny its slope n (the chart's frame at its origin) is: facing the equator, by the sine of its slope (cover.ts SHIFTS); none near the equator.
fn sunnyOf(n: vec3f) -> f32 {
  return -sign(v_north.z) * smoothstep(0.05, 0.3, abs(v_north.z)) * dot(n.xz, v_north.xy);
}

fn coversHere(q: vec3f, high: f32, n: vec3f, px: f32) {
  // (Where it lies and how its slope faces: docs/LAND_UP_CLOSE_PLAN.md phase 4.)
  let sr: vec2f = shiftedBy(own_.x - fr.u_land.z * high, own_.y, v_shape.x, v_shape.y, v_shape.z, sunnyOf(n));
  let summer: f32 = sr.x;
  let rainHere: f32 = sr.y;
  let half_: f32 = own_.w;
  let warm: f32 = summer - half_;
  let wets: f32 = rainHere / max(0.02, 0.02 * warm + own_.z);
  let field: f32 = choiceAt(q, px);
  // (Its borders a pixel wide: how much its margins change across one.)
  let s: f32 = 0.6 * ((fwidth(field) + fwidth(summer) / 1.5)) + 0.002;
  let growing: f32 = growingWarmth(warm, half_);
  // (How wet it is there, by its own water, its sea's apart: wetGround.ts, land.ts sharesAt.)
  let above_: f32 = overSea(high - fr.u_land.x, sealess_);
  wetLow_ = select(-pieceWater_.x, 1000.0, !waterKept() || pieceWater_.x < -59.0 || pieceWater_.z > 0.05 || gravelOf(pieceWater_.w) > 0.45 || ((pieceWater_.y < 0.0118 && seasOwn(-pieceWater_.x, high - fr.u_land.x))));
  wetSoft_ = 0.6 * fwidth(pieceWater_.x);
  wetRun_ = step(0.0118, pieceWater_.y);
  // (n as the chart's origin has it, its up y: sunnyOf.)
  let up_: f32 = clamp(n.y, 1e-3, 1.0);
  wetTan_ = sqrt(1.0 - up_ * up_) / up_;
  wetFloor_ = v_shape.x;
  var t1_: f32;
  if (abs(above_) < 2.4 && wetTan_ < 0.06 && waterKept()) {
    t1_ = tideOf(lookAt_(20, LOOK20_, q, 97), wetLow_);
  } else {
    t1_ = 0.0;
  }
  wetTide_ = t1_;
  coverWeights(summer, warm, warm - half_, wets, growing, dryOf(rainHere, k_.z), own_.z, 0.0, field, s, above_);
  // (What fire laid over them, by its live volcanoes: fire.ts.)
  if ((fr.u_fireCount > 0 && fireMask_ != 0)) {
    fireAt(v_q, px);
    fired(warm, wets, field, above_);
  }
  let north: f32 = smoothstep(-0.05, 0.05, v_north.z);
  north_ = north;
  // (One cover a spot but at its borders: that one's tones alone; one hemisphere's but near the equator.)
  var top: i32 = 0;
  var most: f32 = cw0_;
  if (cw1_ > most) {
    most = cw1_;
    top = 1;
  }
  if (cw2_ > most) {
    most = cw2_;
    top = 2;
  }
  if (cw3_ > most) {
    most = cw3_;
    top = 3;
  }
  if (cw4_ > most) {
    most = cw4_;
    top = 4;
  }
  if (cw5_ > most) {
    most = cw5_;
    top = 5;
  }
  if (cw6_ > most) {
    most = cw6_;
    top = 6;
  }
  if (cw7_ > most) {
    most = cw7_;
    top = 7;
  }
  if (cw8_ > most) {
    most = cw8_;
    top = 8;
  }
  if (cw9_ > most) {
    most = cw9_;
    top = 9;
  }
  if (cw10_ > most) {
    most = cw10_;
    top = 10;
  }
  if (cw11_ > most) {
    most = cw11_;
    top = 11;
  }
  if (cw12_ > most) {
    most = cw12_;
    top = 12;
  }
  if (cw13_ > most) {
    most = cw13_;
    top = 13;
  }
  if (cw14_ > most) {
    most = cw14_;
    top = 14;
  }
  if (cw15_ > most) {
    most = cw15_;
    top = 15;
  }
  if (cw16_ > most) {
    most = cw16_;
    top = 16;
  }
  if (cw17_ > most) {
    most = cw17_;
    top = 17;
  }
  if (cw18_ > most) {
    most = cw18_;
    top = 18;
  }
  if (cw19_ > most) {
    most = cw19_;
    top = 19;
  }
  if (cw20_ > most) {
    most = cw20_;
    top = 20;
  }
  if (cw21_ > most) {
    most = cw21_;
    top = 21;
  }
  if (cw22_ > most) {
    most = cw22_;
    top = 22;
  }
  if (cw23_ > most) {
    most = cw23_;
    top = 23;
  }
  if (cw24_ > most) {
    most = cw24_;
    top = 24;
  }
  if (cw25_ > most) {
    most = cw25_;
    top = 25;
  }
  if (cw26_ > most) {
    most = cw26_;
    top = 26;
  }
  if (cw27_ > most) {
    most = cw27_;
    top = 27;
  }
  if (cw28_ > most) {
    most = cw28_;
    top = 28;
  }
  if (cw29_ > most) {
    most = cw29_;
    top = 29;
  }
  if (cw30_ > most) {
    most = cw30_;
    top = 30;
  }
  if (cw31_ > most) {
    most = cw31_;
    top = 31;
  }
  if (most > 0.999) {
    grassC_ = toneOf(north, top, 0);
    leafC_ = toneOf(north, top, 1);
    soilC_ = toneOf(north, top, 2);
  } else {
    let h: i32 = select(32, 0, north > 0.5);
    grassC_ = tonesOf(h, 0);
    leafC_ = tonesOf(h, 1);
    soilC_ = tonesOf(h, 2);
    if (north > 0.001 && north < 0.999) {
      let o: i32 = 32 - h;
      let k: f32 = select(north, 1.0 - north, north > 0.5);
      grassC_ = mix(grassC_, tonesOf(o, 0), k);
      leafC_ = mix(leafC_, tonesOf(o, 1), k);
      soilC_ = mix(soilC_, tonesOf(o, 2), k);
    }
  }
  woodedC_ = 1.00 * cw3_ + 1.00 * cw4_ + 0.25 * cw7_ + 1.00 * cw8_ + 0.10 * cw16_ + 1.00 * cw20_ + 0.35 * cw21_ + 0.02 * cw22_ + 1.00 * cw23_ + 0.50 * cw24_ + 0.70 * cw25_ + 0.12 * cw26_ + 1.00 * cw27_ + 0.60 * cw29_ + 0.40 * cw31_;
  // (Its woods thinning towards their limit as their trees do: land.ts woodedAt, docs/LAND_UP_CLOSE_PLAN.md phase 5.)
  // (A marsh's trees a step above its water alone: wetGround.ts MARSH_TREES.)
  woodedC_ -= 0.50 * cw24_ * ((1.0 - smoothstep(0.75, 0.95, wetLow_)));
  let grown_: f32 = grownIn(growing, 0.0, wets, field);
  crownsC_ = max(0.0, woodedC_ - crownsLess(wets, mix(lookAt_(35, LOOK35_, q, 2091), 0.5, fades(px, 700.0)))) * crownsGrown(grown_);
  woodedC_ *= 0.20 + 0.80 * grown_;
  standC_ = standHere(v_shape.x, v_shape.y, sunnyOf(n));
  firsC_ = firShare(warm, field);
  // (Its season now: its winter's warmth at its year's coldest, the field making its snow's edge ragged.)
  seasonC_ = warm + half_ * mix(-fr.u_season, fr.u_season, north) + 1.5 * field;
  fieldC_ = field;
  // (None on a world without water but a Mars's frost, where it is as cold then as its caps are all summer: kit.ts, worldGlsl.ts kit_.)
  snowNow_ = tone(mix(-1.0, world_.kit_.z, world_.kit_.x) - seasonC_, 0.3);
  // (None lies on a hot springs' warm ground, nor on a flow still hot: docs/biomes-plan/04.)
  if ((fr.u_fireCount > 0 && fireMask_ != 0)) {
    snowNow_ *= ((1.0 - smoothstep(-28.0, -6.0, fireField_))) * select(1.0, 1.0 - clamp(fireEdge_, 0.0, 1.0), fireYears_ < 4.0);
  }
}

// Its ground by its water: before its colours are mixed (soilC_, woodedC_: coversHere's), its salt's, its gravel's and its shore's where they lie. (dD: how much its
// depth changes across a pixel; px: the pixel, m; ny: how far up its big forms face.)
fn groundByWater(q: vec3f, px: f32, dD: f32, ny: f32) {
  let w: vec4f = pieceWater_;
  let stones: f32 = gravelOf(w.w);
  let wet_: f32 = wetGround();
  // (A bog's pools of brown water, their share alone where a pixel is too wide to see them; none under its snow.)
  let bog_: f32 = cw26_ * ((1.0 - snowNow_));
  if (bog_ > 0.01) {
    poolK_ = bog_ * mix(poolOf(lookAt_(13, LOOK13_, q, 43), lookAt_(11, LOOK11_, q, 41), wetTan_), 0.15 * ((1.0 - smoothstep(0.05, 0.08, wetTan_))), smoothstep(6.0, 30.0, px));
    filmK_ = 0.8 * poolK_;
  }
  if (w.x <= -59.0 && w.y <= 0.0 && w.z == 0.0 && stones <= 0.0) {
    return;
  }
  let n: f32 = mix(0.6 * lookAt_(11, LOOK11_, q, 41) + 0.4 * lookAt_(13, LOOK13_, q, 43), 0.5, smoothstep(8.0, 60.0, px)) - 0.5;
  saltK_ = smoothstep(0.18, 0.48, w.z * ((1.0 + 1.2 * n))) * smoothstep(0.91, 0.97, ny);
  // (Its wet season's film of still water: nearWater.ts FILM.)
  if (saltK_ > 0.0) {
    let turn: f32 = mix(-fr.u_season, fr.u_season, north_);
    filmK_ = max(filmK_, smoothstep(0.35, 0.6, w.z) * smoothstep(0.6, 0.8, 0.5 + 0.5 * turn * clamp(((own_.z - 0.14)) / 0.14, -1.0, 1.0) + 0.3 * n));
  }
  // (What grows out of wet ground's water stands in black mud, where a bare bank has its gravel: wetGround.ts.)
  gravelK_ = ((1.0 - wet_)) * 0.9 * smoothstep(0.2, 0.5, stones + 0.3 * n * step(0.04, stones));
  // (Its shore's as wide as a pixel sees it.)
  let soft: f32 = 0.5 * dD;
  var shore: f32 = ((1.0 - wet_)) * smoothstep(-1.3 - soft, -0.15 + soft, w.x + 1.6 * n);
  dampK_ = smoothstep(-0.3 - soft, -0.02 + soft, w.x + 0.15 * n);
  mudK_ = wet_ * smoothstep(-0.4 - soft, -0.04 + soft, w.x + 0.5 * n);
  riverK_ = smoothstep(0.3, 0.7, w.y / 0.023622047244094488);
  shareK_ = clamp(((w.y - 0.023622047244094488)) / 0.9763779527559056, 0.0, 1.0);
  // (The bed a river lies on, some of it seen through: bare and wet under as much of a pixel as its water takes, however little.)
  shore = max(shore, min(1.0, 1.7 * shareK_));
  dampK_ = max(dampK_, min(1.0, mix(1.7, 2.9, gravelK_) * shareK_));
  waterK_ = max(smoothstep(-soft - 1e-4, soft + 1e-4, w.x), shareK_);
  // (Still and dark under its trees and its reeds, the sky on it: as a salt flat's film has it.)
  filmK_ = max(filmK_, 0.85 * waterK_ * wet_ * ((1.0 - smoothstep(0.7, 1.9, w.x))) * ((1.0 - smoothstep(0.3, 0.7, snowNow_))));
  bared_ = max(max(saltK_, gravelK_), max(shore, waterK_));
  let gravel: vec3f = mix(vec3f(0.600, 0.570, 0.500), soilC_, 0.35);
  soilC_ = mix(soilC_, gravel, max(gravelK_, 0.7 * shore));
  soilC_ = mix(soilC_, vec3f(0.880, 0.860, 0.800), saltK_);
  // (Its loess, a pale silt, most where little grows on it.)
  soilC_ = mix(soilC_, vec3f(0.720, 0.640, 0.440), 0.5 * clamp(-w.z, 0.0, 1.0));
  grassC_ = mix(grassC_, vec3f(0.720, 0.640, 0.440), 0.4 * clamp(-w.z, 0.0, 1.0));
  woodedC_ *= 1.0 - bared_;
  crownsC_ *= 1.0 - bared_;
}

// Its water over its ground c: its bed seen through its shallows, then its own colour by how deep it is; its ice in its cold (frozen all year where its summer
// stays cold; its season's now over its year's). As the planet has it from afar.
fn waterOver(c_in: vec3f, q: vec3f, high: f32, px: f32) -> vec3f {
  var c = c_in;
  let w: vec4f = pieceWater_;
  let deep: f32 = max(0.0, w.x);
  let salt: f32 = clamp(w.z, 0.0, 1.0);
  c *= mix(vec3f(1.0), vec3f(0.62, 0.62, 0.66), dampK_ * ((1.0 - 0.5 * saltK_))) * ((1.0 - 0.18 * filmK_));
  c = mix(c, vec3f(0.085, 0.060, 0.040), 0.92 * poolK_);
  if (waterK_ <= 0.0) {
    return c;
  }
  // (A river's, narrow and its bed dark under it, a lake's as the sea's: by how deep each is.)
  let still: vec3f = mix(seaAt(-deep), vec3f(0.200, 0.460, 0.480), 0.7 * salt);
  var own: vec3f = mix(still, vec3f(0.060, 0.160, 0.240), riverK_);
  // (Black in a swamp, brown in a bog, over the peat and the leaves that stain it: docs/biomes-plan/04.)
  // (Not a river's where most of its pixel is its bank: near one its water runs clear between its reeds.)
  own = mix(own, vec3f(0.100, 0.100, 0.070), ((1.0 - riverK_ * step(w.x, 0.0))) * ((1.0 - smoothstep(0.7, 1.9, deep))) * clamp(0.9 * ((cw25_ + cw26_)) + 0.5 * cw24_, 0.0, 1.0));
  own = mix(c, own, max(1.0 - exp(-1.6 * deep), shareK_ / max(waterK_, 1e-3)));
  let sooner: f32 = 1.5 * smoothstep(-300.0, 0.0, -deep);
  let ice: f32 = max(smoothstep(2.0, -1.0, own_.x - fr.u_land.z * high - sooner), smoothstep(-1.0, 1.0, ((-1.0 - ((seasonC_ - 1.5 * fieldC_)) + sooner)) / 0.3));
  iceK_ = waterK_ * ice;
  if (ice > 0.0) {
    let blown: f32 = mix(0.5 * lookAt_(13, LOOK13_, q, 43) + 0.5 * lookAt_(11, LOOK11_, q, 41), 0.5, smoothstep(8.0, 60.0, px));
    own = mix(own, mix(vec3f(0.660, 0.770, 0.820), fr.u_snow * 0.97, clamp(0.3 + 0.9 * blown, 0.0, 1.0)), ice);
  }
  return mix(c, own, waterK_);
}

fn fireHash(c: vec2f) -> f32 {
  return f32(fireMix(u32(i32(c.x) * 73856093) ^ u32(i32(c.y) * 19349663)) & 0xffffu) / 65535.0;
}

// Plates of crust (cells round scattered middles): how near the crack between two (0 on it), its own number.
fn platesAt(p: vec2f) -> vec2f {
  let c: vec2f = floor(p);
  var a: f32 = 9.0;
  var b: f32 = 9.0;
  var own: f32 = 0.0;
  for (var k: i32 = 0; k < 9 + fr.u_zero; k++) {
    let o: vec2f = c + vec2f(f32(k % 3 - 1), f32(k / 3 - 1));
    let h: f32 = fireHash(o);
    let d: f32 = length(o + vec2f(h, fireHash(o + 57.0)) - p) * ((0.75 + 0.5 * fireHash(o + 113.0)));
    if (d < a) {
      b = a;
      a = d;
      own = h;
    } else if (d < b) {
      b = d;
    }
  }
  return vec2f(b - a, own);
}

// Before its colours are mixed: its springs' ground, bare and white (no grass, no wood, its crust's texture).
fn groundByFire(px: f32) {
  // (None under its sea nor in its lakes.)
  if (fireField_ < -20.0 || (v_at.y - fr.u_land.x < 0.3 && sealess_ < 0.5) || (pieceWater_.x > 0.0 && waterKept())) {
    return;
  }
  sinterK_ = smoothstep(-5.0, 5.0, fireField_);
  // (Its pools shrink as its ground steepens, to nothing.)
  firePool_ -= 2.0 * firePoolWide_ * smoothstep(0.1, 0.18, wetTan_);
  springK_ = smoothstep(0.0, 0.15 + px, firePool_);
  soilC_ = mix(soilC_, vec3f(0.870, 0.850, 0.790), sinterK_);
  saltK_ = max(saltK_, sinterK_);
  bared_ = max(bared_, sinterK_);
  filmK_ = max(filmK_, 0.75 * springK_);
  woodedC_ *= 1.0 - sinterK_;
}

// Its colour c once mixed, px the pixel, m.
// What fire laid there, as the covers' shares have it now: its fresh flows, its old ones, its ash; their colours over the ground c where a pixel is too wide for
// anything finer (fireOver's means).
fn fireLaid() -> vec3f {
  return vec3f(max(0.0, cw30_ - burntAsh_), cw31_, burntAsh_);
}

fn fireFar(c_in: vec3f, laid: vec3f) -> vec3f {
  var c = c_in;
  let rock: vec3f = mix(vec3f(0.170, 0.165, 0.170), vec3f(0.300, 0.285, 0.280), smoothstep(10.0, 1200.0, fireYears_));
  c = mix(c, rock * mix(1.0, clamp(dot(c, vec3f(0.3, 0.5, 0.2)) / 0.3, 0.6, 1.5), 0.35), laid.x);
  c = mix(c, mix(rock * 0.85, vec3f(0.500, 0.530, 0.380), 0.22), laid.y * 0.75 * 0.4);
  c = mix(c, vec3f(0.265, 0.262, 0.268), 0.85 * laid.z);
  return mix(c, vec3f(0.265, 0.262, 0.268), 0.45 * ((1.0 - burnt_)) * smoothstep(0.1, 0.5, fireAsh_) * ((1.0 - smoothstep(15.0, 120.0, fireAshYears_))));
}

fn fireOver(c_in: vec3f, px: f32) -> vec3f {
  var c = c_in;
  let p: vec2f = firePlace_;
  if (sinterK_ > 0.0) {
    let life: f32 = 1.0 - world_.kit_.y;
    let out_: f32 = -firePool_ * mix(2.0, 1.0, life) * ((1.0 + 0.45 * rag(p, 1.9, 3.0) + 0.3 * rag(p, 0.7, 5.0))) * 9.0 / ((4.0 + firePoolWide_));
    let by: f32 = 0.35 + 0.5 * px;
    var ring: vec3f = mix(mix(vec3f(0.860, 0.820, 0.550), vec3f(0.820, 0.740, 0.260), life), mix(vec3f(0.760, 0.700, 0.550), vec3f(0.800, 0.470, 0.160), life), smoothstep(0.7 - by, 0.7 + by, out_));
    ring = mix(ring, mix(vec3f(0.680, 0.640, 0.580), vec3f(0.500, 0.300, 0.180), life), smoothstep(1.9 - by, 1.9 + by, out_));
    c = mix(c, ring * ((0.96 + 0.08 * rag(p, 0.45, 2.0))), sinterK_ * 0.9 * ((1.0 - smoothstep(3.8, 6.0, out_))));
    let water: vec3f = mix(vec3f(0.360, 0.680, 0.660), vec3f(0.060, 0.340, 0.520), smoothstep(0.15, 0.6, firePool_ / firePoolWide_));
    c = mix(c, water, springK_);
  }
  let fresh: f32 = max(0.0, cw30_ - burntAsh_);
  let old: f32 = cw31_;
  let ash: f32 = burntAsh_;
  if (fresh + old + ash > 0.001) {
    var t1_: vec2f;
    if (px < 0.9 && fresh + old > 0.0) {
      t1_ = platesAt(p / 1.7 + 0.22 * vec2f(rag(p, 0.6, 1.0), rag(p, 0.5, 4.0)));
    } else {
      t1_ = vec2f(1.0, 0.5);
    }
    let near: vec2f = t1_;
    var t2_: vec2f;
    if (px < 5.0 && fresh + old > 0.0) {
      t2_ = platesAt(p / 9.0 + 0.2 * vec2f(rag(p, 2.1, 1.0), rag(p, 1.7, 4.0)));
    } else {
      t2_ = vec2f(1.0, 0.5);
    }
    let wide: vec2f = t2_;
    let seenNear: f32 = 1.0 - smoothstep(0.3, 0.9, px);
    let seenWide: f32 = 1.0 - smoothstep(1.6, 5.0, px);
    let cracks: f32 = max(seenNear * ((1.0 - smoothstep(0.02, 0.04 + 0.08 * near.y + 0.5 * px, near.x))), seenWide * ((1.0 - smoothstep(0.01, 0.02 + 0.06 * wide.y + 0.1 * px, wide.x))));
    var rock: vec3f = mix(vec3f(0.170, 0.165, 0.170), vec3f(0.300, 0.285, 0.280), smoothstep(10.0, 1200.0, fireYears_));
    rock *= ((0.86 + 0.28 * mix(0.5, wide.y, seenWide))) * ((0.9 + 0.2 * mix(0.5, near.y, seenNear))) * ((1.0 - 0.42 * cracks));
    let own: f32 = dot(c, vec3f(0.3, 0.5, 0.2));
    c = mix(c, rock * mix(1.0, clamp(own / 0.3, 0.6, 1.5), 0.35), fresh * ((1.0 - snowNow_)));
    // (An old flow's rock shows between its plants, grey with moss and lichen.)
    let shows: f32 = mix(0.4, smoothstep(0.1, 0.5, rag(p, 5.3, 2.0) * 0.6 + rag(p, 2.2, 6.0) * 0.4 + 0.15), 1.0 - smoothstep(1.0, 5.0, px));
    c = mix(c, mix(rock * 0.85, vec3f(0.500, 0.530, 0.380), 0.22), old * 0.75 * shows * ((1.0 - snowNow_)));
    c = mix(c, vec3f(0.265, 0.262, 0.268), 0.85 * ash * ((1.0 - snowNow_)));
    // Molten: its crust's plates black, its cracks glowing; open melt in pools among them.
    let melt: f32 = smoothstep(0.0, 4.0 + px, fireMolten_) * fresh;
    if (melt > 0.0) {
      let pools: f32 = 0.5 * rag(p, 23.0, 2.0) + 0.5 * rag(p, 8.0, 7.0);
      let open: f32 = smoothstep(0.2, 0.55, pools + 0.15 * wide.y);
      let hot: f32 = max(open, mix(0.12, cracks * ((0.35 + 0.65 * smoothstep(-0.5, 0.3, pools))), seenWide));
      // (As bright as it is hot; at night, the eye wide open, never so far past what it bears that all of it goes one white: the hotter, the more it may.)
      let bright: f32 = mix(1200.0, 16000.0, hot * hot) * hot * gate_.lavaOn_.y / 127000.0;
      let most: f32 = 0.05 + 1.9 * hot * hot;
      let glow: vec3f = mix(vec3f(1.0, 0.09, 0.005), vec3f(1.0, 0.4, 0.07), hot * ((2.0 - hot))) * ((bright * most / ((bright + most))));
      // (Too far to tell its pools from its crust: their mean.)
      let all_: f32 = 3000.0 * gate_.lavaOn_.y / 127000.0;
      fireGlow_ += mix(glow, vec3f(1.0, 0.3, 0.04) * ((all_ * 0.6 / ((all_ + 0.6)))), smoothstep(4.0, 14.0, px)) * melt;
    }
  }
  // (A thin fall of ash dusts what still grows round it.)
  c = mix(c, vec3f(0.265, 0.262, 0.268), 0.45 * ((1.0 - burnt_)) * smoothstep(0.1, 0.5, fireAsh_) * ((1.0 - smoothstep(15.0, 120.0, fireAshYears_))) * ((1.0 - snowNow_)));
  // What is molten lights the ground by it.
  if (fireMolten_ > -90.0) {
    fireGlow_ += reflects(c) * vec3f(1.0, 0.36, 0.08) * min(1.6, 0.28 * 3000.0 * gate_.lavaOn_.y / 127000.0) * ((1.0 - smoothstep(0.0, 5.0, fireMolten_))) * ((1.0 - smoothstep(50.0, 90.0, -fireMolten_))) / ((1.0 + pow(max(0.0, -fireMolten_) / 8.0, 2.0)));
  }
  return c;
}

// (The ground at one's feet: the far land's own covers under its detail, its snow lying now among them, docs/land-up-close-plan/10 R1.)
// (By how much of it their crowns cover: few and small, towards their woods' limit, they stand in grass, not in a wood's litter.)
// Its bare soil among its plants: a desert's and every cover's without grass (biomeKit.ts), a tundra's patches by its trees' tops' noise (the far land's
// and the ground's at one's feet alike).
// (Its patches lost into their mean as they grow too small to see: globeGlsl.ts TUNDRA_SOIL.)
fn soilOf(tops: f32, px: f32) -> f32 {
  return cw3_ + cw8_ + cw9_ + cw10_ + cw11_ + cw12_ + cw13_ + cw14_ + cw15_ + cw16_ + cw17_ + cw18_ + cw19_ + cw25_ + cw27_ + cw30_ + cw2_ * mix(0.35 * tone(tops - 0.62, 0.03), 0.08, fades(px, 11.0));
}

fn summerOwn(high: f32) -> f32 {
  return own_.x - fr.u_land.z * high;
}

// Bare rock over the trees and where it is too steep for soil; snow where it lies all year (summer under -1 °C): by its place's climate so high, ragged.
// The far land's lines, and the ground's at one's feet (docs/LAND_UP_CLOSE_PLAN.md phase 1: rock and snow underfoot where they are seen from afar).
fn linesAt(q: vec3f, high: f32, n: vec3f) -> vec2f {
  let rough: f32 = 260.0 * ((lookAt_(15, LOOK15_, q, 45) - 0.5)) + 120.0 * ((lookAt_(16, LOOK16_, q, 46) - 0.5));
  // (A world without water has neither its snow line nor its bare rock over its trees' line: its ground by its past, its caps, kit.ts.)
  let bare: f32 = max(tone(3.0 - summerOwn(high + rough), 12.0 * fr.u_land.z) * ((1.0 - world_.kit_.x)), tone(steepOver(n.y, high), 0.035));
  return vec2f(bare, tone(-1.0 - summerOwn(high + 0.7 * rough - 900.0 * max(0.0, 0.78 - n.y)), 14.0 * fr.u_land.z) * ((1.0 - world_.kit_.x)));
}

// Its woods as their trees are seen from afar, lit as they are (canopy.ts, docs/land-up-close-plan/12-the-trees.md).
// (The light the land's functions read: the eye's, but in a program that lights pixel by pixel (glTrial.ts's terrain: its own LIGHT_DIRECT, LIGHT_AMBIENT).)
// (Before its colour is made a little richer: as many times brighter as col is, each of its three numbers apart.)
// (d: how much of the sun it has by how it faces it, litFacing.)
fn litFacing(facing: f32, foliage: f32) -> f32 {
  return select(smoothstep(-0.05, 0.6, facing), smoothstep(-0.25, 0.75, facing), foliage > 0.5);
}

fn litLight(col: vec3f, d: f32, up: f32, foliage: f32, ao: f32, through: f32, open_: f32) -> vec3f {
  // (As much as it faces the light, whatever the sun's height: docs/real-sky-plan/05 phase 2. Before, more of it under a low sun.)
  let boost: f32 = 0.8;
  let light: vec3f = landAmbient_ * ((0.9 + 0.16 * up)) * mix(0.5, 1.0, ao) + landDirect_ * d * open_ * boost * mix(0.75, 1.0, ao);
  var c: vec3f = col * light;
  // (Sunlit leaves glow yellow-green: the Witness's.)
  c = mix(c, c * vec3f(1.12, 1.14, 0.7) + col * landDirect_ * vec3f(0.06, 0.08, 0.0), 0.4 * foliage * d * open_);
  c += col * landDirect_ * open_ * foliage * 0.45 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground's from below, as much as it faces it, less in its own shade: light.ts groundLight. Before, the grass's colour as it is shown, three
  // times what it reflects.)
  return c + col * landGround_ * ((0.5 - 0.5 * up)) * ((0.4 + 0.6 * open_));
}

fn richer(c: vec3f) -> vec3f {
  return max(mix(vec3f(dot(c, vec3f(0.3, 0.59, 0.11))), c, 1.1), vec3f(0.0));
}

// How steeply a way goes up over ground whose own way up is n (its tangent).
fn steepOn(n: vec3f, to: vec3f) -> f32 {
  let s: f32 = clamp(dot(n, to), 0.0, 0.999);
  return s / sqrt(1.0 - s * s);
}

// A wood's crowns together, seen that way (to the eye), the sun that way: how much of what is seen of them it reaches.
fn crownsLit(n: vec3f, thick: f32, eye: vec3f, sun: vec3f) -> f32 {
  let k: f32 = 1.0 / max(thick, 0.02);
  return 1.0 - exp(-k * steepOn(n, sun) * length(vec2f(2.1, 1.15 / max(0.02, k * steepOn(n, eye)))));
}

fn crownTone(g: i32) -> vec4f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  return mix(fr.u_crowns[g + i], fr.u_crowns[g + i + 1], x - f32(i));
}

fn coverCrown(cover: i32, g: i32) -> vec3f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  let n: i32 = ((cover * 2 + g)) * 4 + i;
  let s: i32 = n + 80;
  return mix(mix(fr.u_coverCrowns[s].xyz, fr.u_coverCrowns[s + 1].xyz, x - f32(i)), mix(fr.u_coverCrowns[n].xyz, fr.u_coverCrowns[n + 1].xyz, x - f32(i)), crownNorth_);
}

fn coverBloom(cover: i32) -> vec4f {
  return mix(fr.u_coverBlooms[cover + 10], fr.u_coverBlooms[cover], crownNorth_);
}

fn crownWay(g: i32) -> vec2f {
  let x: f32 = crownUp_ * 3.0;
  let i: i32 = min(i32(x), 2);
  return mix(fr.u_crownWays[g + i].xy, fr.u_crownWays[g + i + 1].xy, x - f32(i));
}

// Two colours side by side, too small to tell apart (k: the second's share): their light's mean, not their screen's numbers', darker by far where one is dark.
fn among(a: vec3f, b: vec3f, k: f32) -> vec3f {
  return sqrt(mix(a * a, b * b, k));
}

// Its crowns' colour: as many firs as its woods have there (firs: cover.ts firShare; the taiga's TAIGA_FIRS), stand by stand (groves: the noise there; three
// trees in four their stand's kind, treePlaces.ts ONE_KIND), lost into their share as a pixel grows too big to see them (fine 1 to 0); none in the jungle
// and the savanna (treePlaces.ts kindOf); the others' leaves its covers' canopies' now (leaf: their tone, cover.ts tonesNow).
fn firsBy(share: f32, groves: f32, fine: f32) -> f32 {
  let stood: f32 = 1.0 - smoothstep(share - 0.02, share + 0.02, smoothstep(0.03, 0.97, groves));
  return mix(share, 0.75 * stood + 0.25 * share, fine);
}

// Each wooded cover its own trees (CROWN_SHARES, coverCrowns): its broadleaves under its canopy's leaves now, its conifers a fir's, its flowers over them.
fn crownsHere(firs: f32, groves: f32, fine: f32, leaf: vec3f) -> vec3f {
  let some: f32 = firsBy(clamp(firs, 0.04, 0.96), groves, fine);
  var broad: vec3f = vec3f(0.0);
  var con: vec3f = vec3f(0.0);
  var bloom: vec3f = vec3f(0.0);
  var all_: f32 = 0.0;
  var fir: f32 = 0.0;
  var blooms: f32 = 0.0;
  {
    let w: f32 = cw3_;
    if (w > 0.0) {
      let s: f32 = firsBy(0.9, groves, fine);
      let b_: vec3f = coverCrown(0, 0);
      let c_: vec3f = coverCrown(0, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(0);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw4_;
    if (w > 0.0) {
      let s: f32 = some;
      let b_: vec3f = coverCrown(1, 0);
      let c_: vec3f = coverCrown(1, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(1);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw7_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[2].x;
      let b_: vec3f = coverCrown(2, 0);
      let c_: vec3f = coverCrown(2, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(2);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw8_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[3].x;
      let b_: vec3f = coverCrown(3, 0);
      let c_: vec3f = coverCrown(3, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(3);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw20_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[4].x;
      let b_: vec3f = coverCrown(4, 0);
      let c_: vec3f = coverCrown(4, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(4);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw21_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[5].x;
      let b_: vec3f = coverCrown(5, 0);
      let c_: vec3f = coverCrown(5, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(5);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw22_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[6].x;
      let b_: vec3f = coverCrown(6, 0);
      let c_: vec3f = coverCrown(6, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(6);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw23_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[7].x;
      let b_: vec3f = coverCrown(7, 0);
      let c_: vec3f = coverCrown(7, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(7);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw25_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[8].x;
      let b_: vec3f = coverCrown(8, 0);
      let c_: vec3f = coverCrown(8, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(8);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw29_;
    if (w > 0.0) {
      let s: f32 = fr.u_coverFirs[9].x;
      let b_: vec3f = coverCrown(9, 0);
      let c_: vec3f = coverCrown(9, 1);
      broad += w * ((1.0 - s)) * b_ * b_;
      con += w * s * c_ * c_;
      fir += w * s;
      all_ += w;
      let b: vec4f = coverBloom(9);
      bloom += w * b.w * b.xyz * b.xyz;
      blooms += w * b.w;
    }
  }
  {
    let w: f32 = cw16_ + cw24_ + cw26_ + cw27_ + cw31_;
    let b_: vec3f = crownTone(4).xyz;
    let c_: vec3f = crownTone(0).xyz;
    broad += w * ((1.0 - some)) * b_ * b_;
    con += w * some * c_ * c_;
    fir += w * some;
    all_ += w;
  }
  crownedBy_ = all_;
  all_ = max(all_, 1e-4);
  firs_ = fir / all_;
  // (Their light's mean, as among's: summed as their squares.)
  let of_: vec3f = leaf / vec3f(0.228, 0.353, 0.173);
  crown_ = ((broad * of_ * of_ + con * fr.u_leaves[12] * fr.u_leaves[12])) / all_;
  crown_ = sqrt(mix(crown_, bloom / max(blooms, 1e-4), blooms / all_));
  return crown_;
}

// Their light, over their colour: as a far tree is lit (forest.ts dotFs), by its crown's mean face to the eye (way: from the eye there; sun: the way to it), as
// the ground there has its axes.
fn crownLight(way: vec3f, sun: vec3f, open_: f32) -> vec3f {
  let ao: f32 = mix(crownTone(4).w, crownTone(0).w, firs_);
  let n: vec2f = mix(crownWay(4), crownWay(0), firs_);
  let flat_: f32 = sqrt(max(1e-4, 1.0 - crownUp_ * crownUp_));
  let to: f32 = -dot(way, sun);
  let facing: f32 = n.x * ((sun.y - crownUp_ * to)) / flat_ + n.y * to;
  // (Their faces round, not one flat: some turned more to the sun than the whole, some less.)
  let d: f32 = ((litFacing(0.8 * facing - 0.4, 1.0) + litFacing(0.8 * facing, 1.0) + litFacing(0.8 * facing + 0.4, 1.0))) / 3.0;
  return richer(litLight(crown_, d, n.x * flat_ + n.y * crownUp_, 1.0, ao, max(-to, 0.0), open_)) / max(crown_, vec3f(0.02));
}

fn woodGaps(full: f32, up: f32, hides: f32) -> f32 {
  return pow(1.0 - hides * min(full, 1.0), 1.0 / max(up, 0.08));
}

fn crownsShown(full: f32, up: f32, off: f32) -> f32 {
  let gone: f32 = select(1.0, smoothstep(0.84, 1.0, off / fr.u_treesTo), fr.u_treesTo > 0.0);
  let all_: f32 = woodGaps(full, up, 0.95);
  var t1_: f32;
  if (gone >= 1.0) {
    t1_ = all_;
  } else {
    t1_ = all_ / mix(woodGaps(full, up, 0.65), 1.0, gone);
  }
  return 1.0 - t1_;
}

fn floorShare(wood: f32, soil: f32) -> f32 {
  return smoothstep(0.15, 0.6, wood) * ((1.0 - ((1.0 - soil)) * smoothstep(0.3, 0.55, 0.9 * ((1.0 - 0.8 * wood)))));
}

fn shadeOnFloor(full: f32, sun: f32) -> f32 {
  return floor_ * ((1.0 - woodGaps(full, sun, 0.65)));
}

// What grass makes of the open ground's colour own there, its covers' shares being what they are, seen so steeply (up, the sine), so much of it under its trees (wood): grassSeen.ts.
fn grassed(own: vec3f, up: f32, summer: f32, wood: f32) -> vec3f {
  let a: f32 = clamp(((up - 0.19)) / 0.41, 0.0, 1.0);
  let b: f32 = clamp(((up - 0.6)) / 0.4, 0.0, 1.0);
  let cool_: f32 = 1.0 - smoothstep(8.0, 11.0, summer);
  var s: vec2f = vec2f(1.0, 0.0);
  s += ((cw2_ + cw22_ + cw26_)) * ((vec2f(-0.112, 0.1) + a * vec2f(-0.011, 0.013) + b * vec2f(0.021, -0.017)));
  s += ((((1.0 - wood)) * cw4_ + ((1.0 - wood)) * cw20_)) * ((vec2f(-0.485, 0.504) + a * vec2f(-0.004, 0.002) + b * vec2f(0.049, -0.039)));
  s += (((1.0 - cool_)) * cw5_) * ((vec2f(-0.364, 0.384) + a * vec2f(-0.008, 0.007) + b * vec2f(0.047, -0.036)));
  s += (cool_ * cw5_) * ((vec2f(-0.191, 0.184) + a * vec2f(-0.017, 0.023) + b * vec2f(0.036, -0.02)));
  s += ((cw6_ + cw21_ + cw31_)) * ((vec2f(-0.158, 0.15) + a * vec2f(-0.01, 0.011) + b * vec2f(0.012, -0.007)));
  s += cw7_ * ((vec2f(-0.537, 0.549) + a * vec2f(-0.004, 0.005) + b * vec2f(0.044, -0.029)));
  s += ((cw24_ + cw29_)) * ((vec2f(-0.262, 0.266) + a * vec2f(0.0, -0.001) + b * vec2f(0.053, -0.048)));
  s += cw28_ * ((vec2f(-0.33, 0.342) + a * vec2f(-0.01, 0.013) + b * vec2f(0.058, -0.047)));
  return own * s.x + vec3f(0.6, 0.55, 0.38) * s.y;
}

// What it is made of the way d, at the flat place p, so high (m, over the gate's ground), on ground facing n, m its map there: its colour; a: how much of it is
// sea. Its biomes as the land near one has them (the biomes plan's phase 1: one rule on foot, at the gate, on the maps and from space): its covers by
// their chain (cover.ts), each in its own tones now, its woods standing as the near land's (turf.ts woodsAt); bare rock and snow up its mountains.
// (The 3D planet viewer's From space paints by these same rules, system/surface.ts: a change to one is a change to the other.)
fn groundAt(d: vec3f, q: vec3f, high: f32, n: vec3f, px: f32, home: f32, m: vec4f, w: vec4f) -> vec4f {
  // Its sea and its lakes: wherever the ground lies under their surface (docs/TERRAIN_PLAN.md phase 5): the sea's (its surface 0, its level) as it is
  // drawn; a lake's, or none (its surface far under any ground), as its map has it, under the noise drawn over it. (Its shore as sharp as its land rises within a pixel there: hardly on
  // a plain or over a shelf, where the colours of its land showed kilometres out through the shallows, 2026-12-12.)
  let surface: f32 = w.x + fr.u_land.x;
  let lakes: f32 = smoothstep(1.0, 3.0, abs(w.x));
  let sea: f32 = mix(1.0 - smoothstep(-1.0, 1.0, ((high - surface)) / ((0.2 + px * mix(0.005, 0.05, min(1.0, 2.0 * m.w))))), 1.0 - smoothstep(-1.0, 1.0, ((m.x - w.x)) / ((1.0 + 0.01 * px))), lakes);
  // Its warmth there over the year: its place's on the map, cooler as it stands higher than the map has it; its rain. The same climate everywhere, the
  // gate's country too, as its trees have it (globe.ts climateAt; docs/LAND_UP_CLOSE_PLAN.md phase 1, the owner's D4: no noise of its own over it).
  let warm: f32 = m.y - fr.u_land.z * ((landHigh_ - m.x - fr.u_land.x));
  let rain: f32 = m.z;
  // Its climate there (climate.ts, its first level's): half its year's swing, what its rain's season adds to its dry edge, its driest moment. Its
  // summer's warmth (what trees, snow and sea ice go by), its coldest season's; its rain over Köppen's dry edge.
  let k: vec4f = look_u_climate(fr.u_toMap * d, 0.0);
  let summer: f32 = warm + k.x;
  let winter: f32 = warm - k.x;
  let wets: f32 = rain / max(0.02, 0.02 * warm + k.y);
  let country: f32 = 0.6 * mix(lookAt_(20, LOOK20_, q, 97), 0.5, blurred(px, 26000.0)) + 0.4 * mix(lookAt_(21, LOOK21_, q, 98), 0.5, blurred(px, 7300.0));
  // Its covers there, by the chain the land near one goes by (cover.ts coverWeights; biomes.ts biomeAt names them by it): the field that breaks their
  // borders lost where a pixel is wider than a fifth of its largest size (3 km), their borders as wide as a pixel's worth of their margins, and once the
  // field is lost, as wide as it would have broken them (a band some 0.4 of their tolerance each way: what its ragged borders average to over a wide
  // pixel, never a line along the climate); each in its own tones now (cover.ts tonesNow, the near land's), its north's or its south's. (The near land
  // keeps its own shares in the same numbers: given back.)
  let was0_: f32 = cw0_;
  let was1_: f32 = cw1_;
  let was2_: f32 = cw2_;
  let was3_: f32 = cw3_;
  let was4_: f32 = cw4_;
  let was5_: f32 = cw5_;
  let was6_: f32 = cw6_;
  let was7_: f32 = cw7_;
  let was8_: f32 = cw8_;
  let was9_: f32 = cw9_;
  let was10_: f32 = cw10_;
  let was11_: f32 = cw11_;
  let was12_: f32 = cw12_;
  let was13_: f32 = cw13_;
  let was14_: f32 = cw14_;
  let was15_: f32 = cw15_;
  let was16_: f32 = cw16_;
  let was17_: f32 = cw17_;
  let was18_: f32 = cw18_;
  let was19_: f32 = cw19_;
  let was20_: f32 = cw20_;
  let was21_: f32 = cw21_;
  let was22_: f32 = cw22_;
  let was23_: f32 = cw23_;
  let was24_: f32 = cw24_;
  let was25_: f32 = cw25_;
  let was26_: f32 = cw26_;
  let was27_: f32 = cw27_;
  let was28_: f32 = cw28_;
  let was29_: f32 = cw29_;
  let was30_: f32 = cw30_;
  let was31_: f32 = cw31_;
  let lost_: f32 = smoothstep(600.0, 2000.0, px);
  let field: f32 = mix(choiceAt(q, px), 0.0, lost_);
  let growing: f32 = growingWarmth(warm, k.x);
  // (Its wet ground, by its lakes and on its quiet coasts: wetGround.ts, as the land near one has it.)
  let above_: f32 = overSea(high - fr.u_land.x, step(w.x, -0.5));
  wetLow_ = select(1000.0, high - surface, lakes > 0.5 && w.x > -1000.0);
  wetSoft_ = 0.1 + 0.01 * px;
  wetRun_ = 0.0;
  let up_: f32 = clamp(n.y, 1e-3, 1.0);
  wetTan_ = sqrt(1.0 - up_ * up_) / up_;
  wetFloor_ = 0.0;
  var t1_: f32;
  if (abs(above_) < 2.4 && wetTan_ < 0.06) {
    t1_ = tideOf(mix(lookAt_(20, LOOK20_, q, 97), 0.5, blurred(px, 26000.0)), wetLow_);
  } else {
    t1_ = 0.0;
  }
  wetTide_ = t1_;
  coverWeights(summer, warm, winter, wets, growing, dryOf(rain, k.z), k.y, 0.0, field, mix(0.002 + 0.6 * px / 1500.0, 0.4, lost_), above_);
  // (What fire laid over them, as the near land has read it for this pixel: fire.ts.)
  if ((fr.u_fireCount > 0 && fireMask_ != 0)) {
    fired(warm, wets, field, above_);
  }
  // (Along its rivers in a dry land, its green ribbon, some 130 m either side: so much of a pixel or of its map's cell.)
  let green_: f32 = ((1.0 - world_.kit_.y)) * 0.75 * smoothstep(0.004, 0.012, w.y) * ((1.0 - smoothstep(0.8, 1.2, wets))) * smoothstep(4.9, 7.9, growing) * min(1.0, 260.0 / max(px, 1.0)) * ((1.0 - smoothstep(0.12, 0.2, wetTan_)));
  if (green_ > 0.0) {
    cw0_ *= 1.0 - green_;
    cw1_ *= 1.0 - green_;
    cw2_ *= 1.0 - green_;
    cw3_ *= 1.0 - green_;
    cw4_ *= 1.0 - green_;
    cw5_ *= 1.0 - green_;
    cw6_ *= 1.0 - green_;
    cw7_ *= 1.0 - green_;
    cw8_ *= 1.0 - green_;
    cw9_ *= 1.0 - green_;
    cw10_ *= 1.0 - green_;
    cw11_ *= 1.0 - green_;
    cw12_ *= 1.0 - green_;
    cw13_ *= 1.0 - green_;
    cw14_ *= 1.0 - green_;
    cw15_ *= 1.0 - green_;
    cw16_ *= 1.0 - green_;
    cw17_ *= 1.0 - green_;
    cw18_ *= 1.0 - green_;
    cw19_ *= 1.0 - green_;
    cw20_ *= 1.0 - green_;
    cw21_ *= 1.0 - green_;
    cw22_ *= 1.0 - green_;
    cw23_ *= 1.0 - green_;
    cw24_ *= 1.0 - green_;
    cw25_ *= 1.0 - green_;
    cw26_ *= 1.0 - green_;
    cw27_ *= 1.0 - green_;
    cw28_ *= 1.0 - green_;
    cw29_ *= 1.0 - green_;
    cw30_ *= 1.0 - green_;
    cw31_ *= 1.0 - green_;
    cw29_ += green_;
  }
  let north: f32 = smoothstep(-0.05, 0.05, (fr.u_toMap * d).y);
  let grass: vec3f = mix(tonesOf(32, 0), tonesOf(0, 0), north);
  let leaf: vec3f = mix(tonesOf(32, 1), tonesOf(0, 1), north);
  let soil: vec3f = mix(tonesOf(32, 2), tonesOf(0, 2), north);
  // How much of it is wooded, its woods thinning towards their limit (land.ts woodedAt), its trees standing as the near land's do (turf.ts woodsAt); how
  // much of its open ground is bare soil (no grass: a desert's, the bare grounds', a tundra's patches as they average out).
  let grown_: f32 = grownIn(growing, 0.0, wets, field);
  let trees_: f32 = 1.0 * cw3_ + 1.0 * cw4_ + 0.25 * cw7_ + 1.0 * cw8_ + 0.1 * cw16_ + 1.0 * cw20_ + 0.35 * cw21_ + 0.02 * cw22_ + 1.0 * cw23_ + 0.5 * cw24_ + 0.7 * cw25_ + 0.12 * cw26_ + 1.0 * cw27_ + 0.6 * cw29_ + 0.4 * cw31_;
  let wooded: f32 = max(0.0, trees_ - crownsLess(wets, 0.5)) * crownsGrown(grown_);
  // (Standing as its covers' trees stand, under one roof or in groves (biomeKit.ts stand); where it lies is too small to see from here.)
  let stood_: f32 = woodsBy(q, px, 0.03, standHere(0.0, 0.0, 0.0));
  let woods: f32 = crownsShown(stood_ * wooded, grazes_, 1e9);
  let bareSoil: f32 = cw3_ + cw8_ + cw9_ + cw10_ + cw11_ + cw12_ + cw13_ + cw14_ + cw15_ + cw16_ + cw17_ + cw18_ + cw19_ + cw25_ + cw27_ + cw30_;
  floor_ = floorShare(stood_ * wooded, bareSoil);
  let tundra_: f32 = 0.08 * cw2_;
  let dry: f32 = cw9_;
  // (Its meadows as the near land's on average (glTrial.ts basesAt: MEADOW_MEAN), under their grass as it is seen past its last tufts (grassSeen.ts); its
  // woods their own trees' crowns (canopy.ts), as they are painted where no tree is drawn; its rock the near land's, its bands' mean.)
  var open: vec3f = mix(grassed(grass * vec3f(0.865, 0.9425, 0.8275), crownUp_, summer, stood_ * trees_ * mix(0.2, 1.0, grown_)), soil, bareSoil);
  open = among(among(open, soil, tundra_), fr.u_floor, floor_);
  // (Its crowns' colour, and their light in litGround, the near land's own for this pixel, worked out already (glTrial.ts farLand): a second copy of either had made the land's
  // programs 80 % longer to compile. Where the near land has no wood, its canopy's leaves.)
  var c: vec3f = among(open, select(leaf, crown_, crownedBy_ > 0.0), woods);
  let stone: vec3f = fr.u_rock * 0.98;
  // Its bare rock and its ice as covers, as near one (glTrial.ts farLand); what fire laid.
  c = mix(c, stone, cw1_);
  c = mix(c, fr.u_snow, cw0_);
  var t2_: vec3f;
  if ((fr.u_fireCount > 0 && fireMask_ != 0)) {
    t2_ = fireLaid();
  } else {
    t2_ = vec3f(0.0);
  }
  let burnt: vec3f = t2_;
  canopyFar_ = woods * ((1.0 - cw1_)) * ((1.0 - cw0_));
  woodsFar_ = wooded;
  cw0_ = was0_;
  cw1_ = was1_;
  cw2_ = was2_;
  cw3_ = was3_;
  cw4_ = was4_;
  cw5_ = was5_;
  cw6_ = was6_;
  cw7_ = was7_;
  cw8_ = was8_;
  cw9_ = was9_;
  cw10_ = was10_;
  cw11_ = was11_;
  cw12_ = was12_;
  cw13_ = was13_;
  cw14_ = was14_;
  cw15_ = was15_;
  cw16_ = was16_;
  cw17_ = was17_;
  cw18_ = was18_;
  cw19_ = was19_;
  cw20_ = was20_;
  cw21_ = was21_;
  cw22_ = was22_;
  cw23_ = was23_;
  cw24_ = was24_;
  cw25_ = was25_;
  cw26_ = was26_;
  cw27_ = was27_;
  cw28_ = was28_;
  cw29_ = was29_;
  cw30_ = was30_;
  cw31_ = was31_;
  let rough: f32 = 260.0 * ((mix(lookAt_(15, LOOK15_, q, 45), 0.5, lost(px, 900.0)) - 0.5)) + 120.0 * ((mix(lookAt_(16, LOOK16_, q, 46), 0.5, lost(px, 230.0)) - 0.5));
  // (Its lines as wide as its land rises within a pixel, by its slope there and by how mountainous it is, what is too fine to see of it; and as ragged as its noise had
  // them, once that is lost. Half a pixel's width whatever its land, snow lay thin over every bare height from space; by its slope alone, its lines were a map's.)
  let soft: f32 = 14.0 + length(vec2f(0.5 * px * max(min(wetTan_, 1.0), 0.03 + 0.12 * m.w), 90.0 * lost(px, 900.0)));
  // Bare rock over the trees and on what is too steep for soil, snow over the snow line: by its warmth there (the gate's country by its own).
  let steep: f32 = smoothstep(-0.02, 0.02, steepOver(n.y, landHigh_));
  let bare: f32 = max(smoothstep(-1.0, 1.0, ((3.0 - summer + 0.006 * rough)) / ((0.1 + 0.004 * soft))) * ((1.0 - world_.kit_.x)), steep);
  c = mix(c, stone, bare);
  var ice: f32 = smoothstep(-1.0, 1.0, ((-1.0 - summer - 5.0 * max(0.0, 0.78 - n.y) + 0.005 * rough)) / ((0.1 + 0.004 * soft)));
  // (Without water, its caps alone: where even its summer stays colder than its coldest land's, kit.ts.)
  ice = mix(ice, smoothstep(-1.0, 1.0, ((world_.kit_.z - summer)) / 1.5), world_.kit_.x);
  c = mix(c, fr.u_snow, ice);
  if ((fr.u_fireCount > 0 && fireMask_ != 0)) {
    c = fireFar(c, burnt);
  }
  // (Its plants are in the season it is now already, as near one: their covers' tones are.)
  let lushWoods: f32 = woods * ((1.0 - bare)) * ((1.0 - ice));
  // And its snow, where its warmth now is under freezing: ragged, less of it on its steep ground, less of it seen on its woods.
  let now: f32 = warm + k.x * mix(fr.u_turned[1].w, fr.u_turned[0].w, north);
  let edge: f32 = 0.3 + 0.004 * soft;
  // (Without water, a Mars's frost alone, where it is as cold now as its caps are all summer: its year, kit.ts.)
  let lies: f32 = smoothstep(-1.0, 1.0, ((mix(-1.0, world_.kit_.z, world_.kit_.x) - now - 5.0 * max(0.0, 0.78 - n.y) + 0.005 * rough)) / edge);
  c = mix(clamp(c, vec3f(0.0), vec3f(1.0)), fr.u_snow * 0.97, lies * ((1.0 - 0.45 * min(1.0, lushWoods))));
  // Bare gravel: a braided river's bed, a dry fan (docs/TERRAIN_PLAN.md phase 7).
  let gravel: f32 = clamp(w.w, 0.0, 1.0);
  c = mix(c, mix(vec3f(0.6, 0.57, 0.5), soil, 0.35), gravel);
  // A salt lake's white shores and its flats, where the water has gone.
  let salt: f32 = clamp(w.z, 0.0, 1.0);
  c = mix(c, vec3f(0.88, 0.86, 0.8), 0.85 * salt * smoothstep(0.35, 0.9, salt));
  // Its loess (its water's third number under 0: marks.ts): a pale yellow-brown silt, most where little grows on it.
  c = mix(c, vec3f(0.72, 0.64, 0.44), 0.5 * clamp(-w.z, 0.0, 1.0) * ((1.0 - 0.6 * woods * ((1.0 - dry)))) * ((1.0 - ice)));
  // The sea and the lakes: by how deep they are (seaAt), a salt lake's paler and greener; frozen where it is cold all year.
  let under: f32 = mix(high - surface, m.x - w.x, lakes);
  var water: vec3f = seaAt(under);
  water = mix(water, vec3f(0.2, 0.46, 0.48), 0.7 * salt);
  // Its rivers, as wide as they are: over a pixel wider than them, so much of it. Its ice where its water's summer stays under freezing (the map's
  // warmth over water is its surface's: never colder for its depth), its shallows a little sooner.
  let river: f32 = clamp(w.y, 0.0, 1.0) * ((1.0 - sea));
  let sooner: f32 = 1.5 * smoothstep(-300.0, 0.0, under) - 3.0 * ((country - 0.5));
  var floes: f32 = smoothstep(2.0, -1.0, summer - sooner);
  // (And its winter's, where it is cold enough now: the sea's salt water later than a lake's.)
  floes = max(floes, 0.97 * smoothstep(-1.0, 1.0, ((-1.0 - now + sooner - 2.2 * ((1.0 - lakes)))) / edge));
  let still: vec3f = mix(water, fr.u_snow, floes);
  c = mix(c, mix(vec3f(0.06, 0.16, 0.24), fr.u_snow, floes), river);
  canopyFar_ *= ((1.0 - bare)) * ((1.0 - ice)) * ((1.0 - min(1.0, burnt.x + burnt.y + burnt.z))) * ((1.0 - gravel)) * ((1.0 - salt)) * ((1.0 - river)) * ((1.0 - sea)) * ((1.0 - lies * ((1.0 - 0.45 * min(1.0, lushWoods)))));
  return vec4f(mix(c, still, sea), ((sea + river)) * ((1.0 - floes)));
}

// The ground or the sea the way d as it is lit (starLitAt), as the eye has it before its curve (asSeen): what it reflects times its light; open_: how much
// of the light reaches it (the land's own shadow, where it is worked out: 1 from the sky's shader).
fn litGround(d: vec3f, q: vec3f, high: f32, n_in: vec3f, px: f32, home: f32, m: vec4f, w: vec4f, look_in: vec3f, open_: f32) -> vec3f {
  var n = n_in;
  var look = look_in;
  look = carried(fr.u_eyeTurn * look, d, fr.u_chart[1]) * fr.u_chart;
  // (Its grass and its crowns by how steeply one looks down on them there.)
  crownUp_ = clamp(look.y, 0.0, 1.0);
  grazes_ = clamp(dot(n, look), 0.0, 1.0);
  let g: vec4f = groundAt(d, q, high, n, px, home, m, w);
  if (fr.u_albedo > 0.5) {
    return g.xyz;
  }
  n = normalize(mix(n, vec3f(0.0, 1.0, 0.0), g.w));
  var direct: vec3f;
  var ambient: vec3f;
  var from_: vec3f;
  starLitAt(d, high, &direct, &ambient, &from_);
  // (In the near land's bands (glTrial.ts, docs/land-up-close-plan/10 R2): as much of the light as it faces, level ground lit as it faces it; the sunlit
  // ground round it lighting what is turned to it, by its own colour. No clouds' shade: none in Play in 3D for now, the owner's request, 2026-12-11.)
  let facing: f32 = dot(n, from_);
  var lit: f32 = max(0.0, 0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.18) + 0.3 * smoothstep(-0.05, 0.05, facing - 0.5)) * 0.75;
  // (An airless world from high up as its dust is, as the other pages' ball of it: docs/real-sky-plan/11 phase 5.)
  if (fr.u_dust.z > 0.0) {
    lit = mix(lit, dustLit(facing, dot(n, look), acos(clamp(dot(look, from_), -1.0, 1.0))), fr.u_dust.z);
  }
  var light: vec3f = ambient + direct * lit * open_ * ((1.0 - shadeOnFloor(woodsFar_, facing))) + direct * g.xyz * 0.5 * ((0.5 - 0.5 * n.y)) * ((0.4 + 0.6 * open_));
  // (Its woods their trees' light, as the near land's: glTrial.ts.)
  if (canopyFar_ > 0.0 && canopy_ > 0.0 && fr.u_dust.z <= 0.0) {
    light = mix(light, crownLit_, canopyFar_);
  }
  var c: vec3f = reflects(g.xyz) * light;
  // The star in the sea: its light off the water as off a mirror a little rough (Blinn's, as much light as comes in; Schlick's share of it reflected,
  // 2 % straight down, all of it grazing).
  let sun: vec3f = carried(fr.u_sunAt, d, fr.u_chart[1]) * fr.u_chart;
  if (g.w > 0.0 && sun.y > 0.0) {
    let half_: vec3f = normalize(look + sun);
    let shine: f32 = max(0.0, half_.y);
    let reflected: f32 = 0.02 + 0.98 * pow(1.0 - max(dot(look, half_), 0.0), 5.0);
    let up: f32 = max(0.0, high - fr.u_land.x) / world_.R_;
    let starLit: vec3f = fr.u_star * fr.u_sunShows * ((fr.u_eye / 3.1415927)) * sunThrough(up, sun.y);
    c += g.w * reflected * starLit * sun.y * ((6.1 * pow(max(shine, 1e-4), 90.0) + 56.8 * pow(max(shine, 1e-4), 900.0)));
  }
  return c;
}

// off: how far it is, m; px: a pixel there, m. (Its patches of grass and its rock's bands lost into their mean as they grow too small to see.)
fn basesAt(q: vec3f, n: vec3f, off: f32, px: f32) {
  tops_ = lookAt_(11, LOOK11_, q, 41) * 0.6 + lookAt_(12, LOOK12_, q, 42) * 0.4;
  meadow_ = mix(grassC_ * vec3f(0.8, 0.9, 0.78), grassAt(grassC_, mix(lookAt_(14, LOOK14_, q, 44), 0.5, fades(px, 47.0))), 0.5);
  // (How its woods stand there, read once for its grass and its crowns.)
  standsC_ = woodsBy(q, px, 0.03, standC_);
  // (Under its grass, where its tufts are drawn no more: as they melt into the same, grassCards.ts cardVs.)
  let gone_: f32 = smoothstep(0.5 * fr.u_grassReach, max(0.95 * fr.u_grassReach, 1.0), off);
  if (gone_ > 0.0) {
    meadow_ = mix(meadow_, grassed(meadow_, crownUp_, summerOwn(v_at.y), standsC_ * woodedC_), gone_);
  }
  stone_ = fr.u_rock * ((0.9 + 0.16 * mix(tone(lookAt_(17, LOOK17_, q + vec3f(0.0, v_at.y * 2.4, 0.0), 47) - 0.5, 0.03), 0.5, fades(px, 190.0))));
  soil_ = mix(soilOf(tops_, px), 1.0, max(bared_, mudK_));
  lines_ = linesAt(q, v_at.y, n);
}

// The far land's colour: woods, with the tops of their trees, and meadows; higher, bare rock, then snow where it can lie: as its place's climate has them
// so high (land.ts woodedAt, its trees).
fn farLand(q: vec3f, off: f32, up: f32) -> vec3f {
  let p: vec2f = v_at.xz;
  let px: f32 = max(length(fwidth(p)), 0.01);
  // (Their tops: lumps, lost as they get too small to see.)
  let tops: f32 = tops_;
  let groves: f32 = lookAt_(13, LOOK13_, q, 43);
  let small: f32 = 1.0 - smoothstep(12.0, 50.0, px);
  let lumps: f32 = 0.85 + 0.3 * mix(0.5, tone(tops - 0.5, 0.03), 1.0 - smoothstep(2.0, 9.0, px));
  let stone: vec3f = stone_;
  // (By its covers there, their tones now: cover.ts. The woods as the near land and the planet have them, turf.ts woodsAt, where its cover is woods.)
  // (Where its trees are drawn, their floor between them, as the ground at one's feet has it: forest.ts crownsShown, floorShare.)
  let stood_: f32 = standsC_;
  let woods: f32 = crownsShown(stood_ * crownsC_, up, off);
  woods_g = woods;
  floor_ = floorShare(stood_ * crownsC_, soil_);
  let open: vec3f = among(among(meadow_, soilC_, soil_), fr.u_floor, floor_);
  // (Its trees' own colour, all their crowns together, as they are seen from there: canopy.ts; they stand on it as far as they are drawn.)
  crownNorth_ = north_;
  var c: vec3f = among(open, crownsHere(firsC_, groves, small, leafC_) * lumps, woods);
  c = mix(c, stone, cw1_);
  c = mix(c, fr.u_snow, cw0_);
  // (Snow lying in its cold season, where its warmth now is under freezing: less of it seen on its woods' canopy.)
  let lies_: f32 = snowNow_ * mix(1.0, 0.55, woods);
  c = mix(c, fr.u_snow * 0.97, lies_);
  canopy_ = woods * ((1.0 - cw1_)) * ((1.0 - cw0_)) * ((1.0 - lies_)) * ((1.0 - lines_.x)) * ((1.0 - lines_.y));
  c = mix(c, stone, lines_.x);
  return mix(c, fr.u_snow, lines_.y);
}

// Small flat shapes strewn about, one in each square of a grid turned its own way: how much of one is here, its chance, which half of it.
fn strewn(p_in: vec2f, size: f32, narrow: f32, n: i32, px: f32) -> vec3f {
  var p = p_in;
  let t: f32 = f32(n);
  p = vec2f(p.x * cos(t) - p.y * sin(t), p.x * sin(t) + p.y * cos(t)) / size;
  let i: vec2i = vec2i(floor(p));
  let r: vec3f = vec3f(one(i, n), one(i, n + 50), one(i, n + 90));
  var q: vec2f = fract(p) - 0.5 - 0.34 * ((r.xy - 0.5));
  let a: f32 = r.z * 6.283;
  q = vec2f(q.x * cos(a) + q.y * sin(a), q.y * cos(a) - q.x * sin(a));
  let w: f32 = narrow * ((1.0 - pow(abs(q.x) / ((0.2 + 0.12 * r.x)), 1.6)));
  let e: f32 = px / size;
  return vec3f(smoothstep(-e, e, w - abs(q.y)) * ((1.0 - smoothstep(narrow * 0.7, narrow * 2.4, e))), r.x * 0.5 + r.y * 0.5, step(0.0, q.y));
}

fn nearGround(q: vec3f, p: vec2f, steep: f32, px: f32, lines: vec2f, wood: ptr<function, f32>) -> vec3f {
  var turf: vec4f = vec4f(0.0);
  if (plantsOn_) {
    turf = turfAt(q, p);
    // (Its woods where its cover is woods, standing as the far land's and the trees' (biomeKit.ts stand): none over the tree line, its grass grown back there.)
    let wild: f32 = turf.y;
    turf.y = woodAt_1(q, p, standC_) * crownsC_;
    turf.x *= ((1.0 - 0.8 * turf.y)) / max(1.0 - 0.8 * wild, 0.2) * ((1.0 - bared_));
    turf.x *= ((1.0 - lines.x)) * ((1.0 - lines.y));
    turf.y *= ((1.0 - lines.x)) * ((1.0 - lines.y));
  }
  *wood = turf.y;
  // (Its grass the far land's meadow, drier and greener patch by patch round it: their mean the meadow's.)
  let grass: vec3f = meadow_ * mix(vec3f(0.78, 0.93, 0.8), vec3f(1.08, 1.04, 0.95), smoothstep(0.3, 0.7, turf.w)) / vec3f(0.93, 0.985, 0.875);
  // Earth, darker where it is damp; under the trees, needles and dead leaves.
  let grain: f32 = lookAt_(9, LOOK9_, q, 37);
  let earth: vec3f = soilC_ * ((0.9 + 0.2 * grain));
  let under_: f32 = smoothstep(0.15, 0.6, (*wood));
  under_g = under_;
  let under: vec3f = mix(earth, fr.u_floor * ((0.9 + 0.2 * lookAt_(10, LOOK10_, q, 38))), under_);
  // (None where its covers grow none: under a thin taiga's trees it had grown all the same, 2026-12-16.)
  let grown: f32 = turf.x * ((1.0 - smoothstep(0.1, 0.3, steep))) * ((1.0 - smoothstep(0.5, 1.0, soil_)));
  grown_g = grown;
  let a: vec3f = strewn(p, 0.25, 0.1, 61, px);
  let b: vec3f = strewn(p, 0.16, 0.11, 62, px);
  let d: vec3f = strewn(p + 3.1, 0.1, 0.13, 63, px);
  // (Its grass under its blades and its blades, by how much of it they cover: STREWN_COVER, their mean the grass's.)
  var c: vec3f = mix(under, grass * 0.9758, smoothstep(0.3, 0.55, grown + 0.35 * ((same(p / 0.31, 39) - 0.5))));
  // (Where one becomes the other, leaf by leaf and blade by blade: never an outline.)
  for (var i: i32 = 0; i < 3; i++) {
    let s: vec3f = select(select(d, b, i == 1), a, i == 0);
    let chance: f32 = fract(s.y * 9.7);
    let blade: vec3f = grass * 1.1347 * ((0.74 + 0.36 * s.y + 0.07 * s.z));
    let litter: vec3f = mix(fr.u_floor * ((0.72 + 0.75 * s.y)), vec3f(0.56, 0.38, 0.17), step(0.86, chance) * 0.7) * ((0.92 + 0.12 * s.z));
    let grit: vec3f = mix(soilC_ * ((0.78 + 0.5 * s.y)), fr.u_rock * 0.9, step(0.8, chance));
    c = mix(c, select(select(grit, litter, (*wood) > 0.3 * chance + 0.12), blade, chance < grown * 1.15), s.x * step(0.25, s.y));
  }
  // (Its bare soil, as the far land's open ground has it.)
  c = mix(c, earth, soil_ * ((1.0 - under_)));
  if (cw1_ + cw0_ + snowNow_ + lines.x + lines.y > 0.0) {
    let stone: vec3f = stone_;
    var rock: vec3f = stone * ((0.9 + 0.2 * grain));
    for (var i: i32 = 0; i < 2; i++) {
      let s: vec3f = select(d, a, i == 0);
      rock = mix(rock, stone * ((0.62 + 0.6 * s.y)), s.x * step(0.3, s.y));
    }
    let snow: vec3f = fr.u_snow * ((1.0 + 0.06 * ((grain - 0.5)))) * ((1.0 - 0.06 * b.x * step(0.6, b.y)));
    // (In the far land's order: its cover's rock, its cover's snow, its snow lying now (less of it under the trees), its lines.)
    c = mix(c, rock, cw1_);
    c = mix(c, snow, cw0_);
    c = mix(c, snow * 0.97, snowNow_ * mix(1.0, 0.55, (*wood)));
    c = mix(c, rock, lines.x);
    c = mix(c, snow, lines.y);
  }
  return c;
}

// Whoever walks, as the game lights the characters (lib/character/glPerson.ts): four even tones, creases, the sky's edge of light, glints.
fn person(n: vec3f, eye: vec3f, all_: vec3f, open_: f32) -> vec3f {
  let own: vec3f = reflects(mix(v_paint.xyz, v_color, tone(v_paint.w - 0.5, 0.002)));
  let strong: f32 = clamp(dot(fr.u_direct, vec3f(1.0)) / max(dot(all_, vec3f(1.0)), 1e-4) / 0.44, 0.0, 1.0);
  let from_: vec3f = normalize(mix(vec3f(0.0, 1.0, 0.0) + 0.25 * vec3f(eye.x, 0.0, eye.z), fr.u_sunTo * 1.6, strong));
  let dark: f32 = v_look.x;
  let facing: f32 = dot(n, from_);
  let seen_: f32 = facing - 0.7 * dark;
  let lit: f32 = ((0.5 * tone(seen_ + 0.02, 0.002) + 0.5 * tone(seen_ - 0.3, 0.002))) * mix(1.0, open_, strong);
  let high: f32 = tone(seen_ - 0.8, 0.002) * lit;
  let deep: f32 = tone(dark - 0.62 - 0.2 * facing, 0.002);
  let gloss: f32 = v_look.y;
  let low: f32 = 0.76 - 0.14 * strong;
  // (Its shade the sky's light, as blue as the air makes it: docs/real-sky-plan/05 phase 2; the 2D's was a share of all the light, tinted by hand.)
  // (In the shade the sky's light, and the sunlit ground's as much as he faces it: light.ts groundLight.)
  let dim: vec3f = mix(all_ * vec3f(low, low + 0.015, low + 0.06), fr.u_ambient + fr.u_groundLight * ((0.5 - 0.5 * n.y)), strong);
  let shade: vec3f = dim * select(vec3f(1.0), vec3f(1.14, 0.98, 0.9), abs(gloss - 0.15) < 0.05);
  var light: vec3f = mix(shade * ((1.0 - 0.3 * deep)), all_ * ((1.0 + 0.07 * high)), lit * ((1.0 - 0.45 * deep)));
  let rim: f32 = 1.0 - dot(n, eye);
  light += ((all_ - dim)) * 0.55 * ((1.0 - lit)) * tone(rim - 0.62 - 0.35 * dark + min(0.0, n.y * 0.5 + 0.1), 0.002) * ((1.0 - deep));
  let glint: f32 = tone(dot(n, normalize(from_ + eye)) - mix(0.93, 0.972, gloss), 0.002) * smoothstep(0.1, 0.9, gloss) * ((1.0 - dark)) * step(0.0, facing + 0.15) * mix(1.0, open_, strong);
  // (The gate's light on him as on all else: the place's lamps, after this.)
  return own * light + ((own * 0.9 + 0.12 + 0.5 * step(0.9, gloss))) * all_ * glint * 0.6;
}

fn main_() {
  var n: vec3f = normalize(v_out);
  var c: vec3f = v_color;
  let off: f32 = length(v_rel);
  let px: f32 = max(length(fwidth(v_at.xz)) * 0.7, 0.0005);
  // (The planet's point there, a step from the eye's: what its look is read by, look.ts.)
  let q_: vec3f = v_q;
  fireMask_ = v_fires;
  ownClimate();
  // (What the land is, rock or soil by how steep: by its mesh's slopes, as it was; the finer ones light it only.)
  var mesh: vec3f = n;
  // (Its patch's slopes, kept at twice its mesh's resolution, as far as it has turned into its parent its parent's: docs/PLANET_TERRAIN_PLAN.md
  // phase 7, terrain.ts patchSlopes and slopeOf.)
  // (How far along its piece a pixel goes: its rivers' width in it. Taken before any branch.)
  let ab_: vec4f = vec4f(dpdx(v_abk.xy), dpdy(v_abk.xy));
  if (v_slots.x >= 0) {
    var s: vec4f = slopesAt(v_slots.x, 2.0 * v_abk.xy);
    if (v_slots.y >= 0 && v_abk.z > 0.0) {
      let craters: vec2f = pieceCraters_;
      let water: vec4f = pieceWater_;
      s = mix(s, slopesAt(v_slots.y, vec2f(v_slots.zw) * 32.0 + v_abk.xy), v_abk.z);
      pieceCraters_ = mix(craters, pieceCraters_, v_abk.z);
      pieceWater_ = mix(water, pieceWater_, v_abk.z);
    }
    if (riversBy_) {
      riversOver(v_slots.x, v_abk.xy, select(-1, v_slots.y, v_abk.z > 0.0), 0.5 * ((vec2f(v_slots.zw) * 32.0 + v_abk.xy)), v_abk.z, ab_.xy, ab_.zw, world_.spacing_ / exp2(v_depth));
    }
    let d: vec3f = normalize(v_way);
    let e1: vec3f = normalize(v_along - d * dot(d, v_along));
    let e2: vec3f = cross(d, e1);
    let back_: mat3x3f = transpose(fr.u_origin);
    n = normalize(back_ * carried(s.x * e1 + s.y * e2 + sqrt(max(0.0, 1.0 - dot(s.xy, s.xy))) * d, d, fr.u_origin[1]));
    mesh = normalize(back_ * carried(s.z * e1 + s.w * e2 + sqrt(max(0.0, 1.0 - dot(s.zw, s.zw))) * d, d, fr.u_origin[1]));
  }
  let mapRead: bool = false;
  var d_: vec3f = vec3f(0.0, 1.0, 0.0);
  var m_: vec4f = vec4f(0.0);
  var w_: vec4f = vec4f(0.0);
  var t1_: f32;
  if (waterKept()) {
    t1_ = sealess(pieceWater_.w);
  } else {
    t1_ = 0.0;
  }
  sealess_ = t1_;
  // (Its covers after its slopes, by its big forms' (mesh): the same seen from any distance, docs/land-up-close-plan/10 R1.)
  // (A world without water's high ground and plains told by its ground under its craters: cover.ts craterUnder_, as land.ts craterHeight.)
  if (world_.kit_.x > 0.5 && world_.craterRule_.x > 0.0) {
    // (Only where its height is near the one that parts its high ground from its plains: cover.ts craterNear.)
    if (craterNear(v_at.y - fr.u_land.x)) {
      craterUnder_ = pieceCraters_.x;
    }
    // (Its fresh craters' ground bright, an airless world's alone: relief.ts craterFresh, rule 2.11. Both as its pieces keep them, made once each
    // (terrain.ts CRATERS_KEPT_GLSL); from 3 km up worked out here, the smallest, a few pixels there, finer than its pieces keep them.)
    craterFresh_ = pieceCraters_.y;
  }
  coversHere(q_, v_at.y, mesh, px);
  // (Its ground by its lakes, its rivers and its salt: nearWaterPaint.ts. How fast its depth changes taken where every pixel takes it.)
  let dDeep_: f32 = fwidth(pieceWater_.x);
  if (waterKept()) {
    groundByWater(q_, px, dDeep_, mesh.y);
  }
  if ((fr.u_fireCount > 0 && fireMask_ != 0)) {
    groundByFire(px);
  }
  let way: vec3f = normalize(v_rel);
  // (Its light here, at its own height and its own star's height: the same as the planet's far off, globeGlsl.ts starLitAt.)
  var from_: vec3f;
  var t2_: vec3f;
  var t3_: vec3f;
  starLitAt(normalize(v_way), v_at.y, &t2_, &t3_, &from_);
  landDirect_ = t2_;
  landAmbient_ = t3_;
  // (The way to the eye there, as its ground has its axes.)
  let look_: vec3f = carried(fr.u_eyeTurn * -way, normalize(v_way), fr.u_chart[1]) * fr.u_chart;
  landGround_ = fr.u_around * ((landDirect_ * max(from_.y, 0.0) + landAmbient_));
  let facing: f32 = dot(n, from_);
  // (Level ground lit as it faces the light, as all else: a low sun lights it little, and the eye opens for it, as for the sky. Before, it had the
  // light as it was whatever the sun's height, what was turned to a low sun more of it: docs/real-sky-plan/05 phase 2.)
  let level: f32 = 1.0;
  var t5_: f32;
  if (v_kind == 6) {
    t5_ = min(1.7, max(0.0, facing) / level);
  } else {
    var t4_: f32;
    if (v_kind == 4) {
      t4_ = ((0.5 * smoothstep(-0.1, 0.9, facing) + 0.3 * tone(facing - 0.18, 0.015) + 0.3 * tone(facing - 0.5, 0.015))) * min(1.5, 0.75 / max(level, 0.45));
    } else {
      t4_ = ((0.55 * tone(facing - 0.02, 0.012) + 0.45 * tone(facing - 0.42, 0.012))) * min(1.6, 0.85 / max(level, 0.4));
    }
    t5_ = t4_;
  }
  var lit: f32 = t5_;
  // (One light at every distance, docs/land-up-close-plan/10-one-ground-at-every-distance.md R2: its big forms (mesh, terrain.ts BIG_FORMS) in the far
  // land's bands, what is finer (its slopes near, the relief a pixel sees far) softly over them, as steep as the bands are on the whole: nothing
  // switches as one nears it. Before, the ground within some 300 m had a light of its own, plain, crossfaded into the bands. Its shadows the
  // sun's maps' near and its own far, its sky dimmed under the trees near: ground_, as before.)
  let ground_: f32 = 1.0 - smoothstep(fr.u_nearGround.y, fr.u_nearGround.y * 1.25, off);
  // (By its star's way there, not the eye's: on a small moon 400 km off it stands 12 degrees higher or lower, and the country round the eye was lit past the
  // day's edge, a bright disc on the land: seen flying down to one, 2026-12-15.)
  let big_: f32 = dot(mesh, from_);
  lit = max(0.0, 0.5 * smoothstep(-0.1, 0.9, big_) + 0.3 * tone(big_ - 0.18, 0.050) + 0.3 * tone(big_ - 0.5, 0.050) + 1.10 * ((facing - big_))) * min(1.5, 0.75 / max(level, 0.45));
  // (An airless world from high up lit as its dust is, as the ball the other pages draw of it (globeGlsl.ts dustLit, docs/real-sky-plan/11 phase 5).)
  if (fr.u_dust.z > 0.0) {
    lit = mix(lit, dustLit(big_, dot(mesh, look_), acos(clamp(dot(from_, look_), -1.0, 1.0))), fr.u_dust.z);
  }
  var sky: f32 = select(1.0, 0.92 + 0.14 * n.y, v_kind == 1);
  // (The ground: its fine colours near, the far land's beyond, their mean the same (R1), by its big forms' normal (mesh).)
  {
    let nrm: vec3f = mesh;
    crownUp_ = clamp(look_.y, 0.0, 1.0);
    basesAt(q_, nrm, off, px);
    var wood: f32 = 0.0;
    if (off < fr.u_nearGround.y) {
      c = nearGround(q_, v_at.xz, 1.0 - nrm.y, px, lines_, &wood);
    }
    if (off > fr.u_nearGround.x) {
      let far_: f32 = smoothstep(fr.u_nearGround.x, fr.u_nearGround.y, off);
      c = mix(c, farLand(q_, off, clamp(dot(nrm, look_), 0.0, 1.0)), far_);
      canopy_ *= far_;
      floor_ *= far_;
    }
    sky *= 1.0 - 0.28 * wood;
    // (Its fresh craters' ground, as bright as it is young: relief.ts craterFresh.)
    c *= 1.0 + 0.50 * craterFresh_;
  }
  let dryLit_: f32 = lit;
  let gdx: vec3f = dpdx(v_at);
  let gdy: vec3f = dpdy(v_at);
  if (fr.u_groundOn > 0.5 && px < 2.58) {
    let gNear: f32 = select(0.0, 1.0 - smoothstep(fr.u_nearGround.x, fr.u_nearGround.y, off), off < fr.u_nearGround.y);
    // (In the order its colours are laid, farLand: its cover's rock, its cover's snow and the season's, then its lines, the bare rock's over the
    // snow. The snow's first, as it was, a plateau of bare rock had the snow's texture, 2026-12-12.)
    let gSnow: f32 = mix(((1.0 - ((1.0 - cw0_)) * ((1.0 - snowNow_)))) * ((1.0 - lines_.x)), 1.0, lines_.y);
    let gRock: f32 = mix(cw1_ * ((1.0 - cw0_)) * ((1.0 - snowNow_)), 1.0, lines_.x) * ((1.0 - lines_.y));
    let gOpen: f32 = max(0.0, 1.0 - gSnow - gRock);
    let gCanopy: f32 = ((1.0 - gNear)) * woods_g * gOpen;
    let gGround: f32 = gOpen - gCanopy;
    // (Sand on a desert, its sand seas' dunes and a beach.)
    let gSand: f32 = select(0.0, clamp(((cw9_ + cw15_ + cw16_)) / soil_, 0.0, 1.0) * ((1.0 - bared_)), soil_ > 0.001);
    // (No grass's where its cover grows none: its near ground's had ignored it, and a desert was blotched like a meadow, 2026-12-12, then dunes, beaches and
    // every other bare ground (the owner, 2026-12-15: "do it for living worlds too"). Their share of its ground but its rock and its ice, apart above.)
    // (Its grass over its litter where its colour has it so (nearGround: grass wherever it is grown over a half, whatever wood stands over it). Its litter's weight
    // there under a colour that was all grass, a thin wood's ground came out half as bright again up close, 2026-12-16.)
    let gOver: f32 = smoothstep(0.3, 0.55, grown_g);
    let gGrass: f32 = mix(1.0 - soil_, grown_g * ((1.0 - under_g * ((1.0 - gOver)))), gNear) * ((1.0 - clamp(((cw9_ + cw10_ + cw11_ + cw12_ + cw13_ + cw14_ + cw15_ + cw16_ + cw17_ + cw18_ + cw30_)) / max(1.0 - cw0_ - cw1_, 0.001), 0.0, 1.0)));
    // (Wet ground's mud under its reeds and its trees, where a wood's has its litter: wetGround.ts.)
    let gMarsh: f32 = clamp(cw24_ + cw25_ + cw27_ + cw28_ + 0.4 * cw26_, 0.0, 1.0);
    let gLitter: f32 = gNear * under_g * ((1.0 - gOver)) * ((1.0 - 0.85 * gMarsh));
    let gBare: f32 = max(0.0, 1.0 - gGrass - gLitter);
    let gSteep: f32 = smoothstep(0.25, 0.45, 1.0 - mesh.y);
    // (Its bare ground by its covers, docs/land-up-close-plan/16 phase 4: dark humus where things rot (a jungle's, a taiga's, a wood's, a moor's), gravel on
    // steppes and highlands, a crust on dry ground, the rest earth; mud on its flat ground where its climate is wet.)
    let gBareE: f32 = gGround * gBare * ((1.0 - gSand));
    var gHum: f32 = clamp(cw8_ + 0.5 * cw3_ + 0.5 * cw4_ + 0.6 * cw20_ + 0.4 * cw2_ + cw19_ + cw22_ + cw23_ + cw26_, 0.0, 1.0);
    var gGrav: f32 = clamp(0.5 * cw6_ + 0.6 * cw21_ + cw10_ + cw11_ + cw13_ + 0.6 * cw18_ + 0.6 * cw17_ + 0.5 * cw12_ + cw30_ + 0.5 * cw31_, 0.0, 1.0);
    var gCrust: f32 = clamp(cw9_ + cw14_ + 0.4 * cw18_ + 0.4 * cw17_ + 0.3 * cw7_, 0.0, 1.0);
    // (Each in patches some metres wide, soft at their edges, never everywhere at once: their shares where each patch is, faded into their mean as a
    // patch gets small on the screen, PATCHES.)
    gHum *= mix(0.456, smoothstep(0.42, 0.62, same(v_at.xz / 6.5, 91)), 1.0 - smoothstep(0.271, 0.542, px));
    gGrav *= mix(0.504, smoothstep(0.38, 0.60, same(v_at.xz / 8.0, 92)), 1.0 - smoothstep(0.333, 0.667, px));
    gCrust *= mix(0.544, smoothstep(0.35, 0.58, same(v_at.xz / 9.5, 93)), 1.0 - smoothstep(0.396, 0.792, px));
    let gKinds: f32 = max(1.0, gHum + gGrav + gCrust);
    gHum /= gKinds;
    gGrav /= gKinds;
    gCrust /= gKinds;
    // (Its salt's crust, its shores' and its rivers' gravel: nearWaterPaint.ts.)
    gCrust = mix(gCrust, 1.0, saltK_);
    gGrav = mix(gGrav, 1.0, bared_ * ((1.0 - saltK_)));
    gHum *= 1.0 - bared_;
    gGrav *= 1.0 - saltK_;
    gCrust *= 1.0 - bared_ * ((1.0 - saltK_));
    let gEarth: f32 = max(0.0, 1.0 - gHum - gGrav - gCrust);
    // (How wet its climate is, by its rain, m a year: the wet look and its mud by it, WET.)
    let gRainy: f32 = smoothstep(1.10, 3.00, own_.y) * ((1.0 - gSnow));
    var gMud: f32 = 0.35 * gRainy * ((1.0 - gSteep)) * ((gEarth + gHum));
    gMud = max(gMud, gMarsh * ((1.0 - gSteep)) * ((gEarth + gHum)));
    // (The two strongest, in groundPaint.ts MATERIALS' order; each chosen, not indexed: no array a GPU would keep out of its registers.)
    var gA: i32 = 0;
    var gB: i32 = 0;
    var gWa: f32 = -1.0;
    var gWb: f32 = -1.0;
    for (var i: i32 = 0; i < 11; i++) {
      let w: f32 = select(select(select(select(select(select(select(select(select(select(gBareE * gMud, gBareE * gCrust, i == 9), gBareE * gGrav, i == 8), gBareE * gHum * ((1.0 - gMud)), i == 7), gGround * gBare * gSand, i == 6), gSnow, i == 5), gRock * ((1.0 - gSteep)), i == 4), gRock * gSteep, i == 3), gGround * gLitter, i == 2), gBareE * gEarth * ((1.0 - gMud)), i == 1), gGround * gGrass, i == 0);
      if (w > gWa) {
        gWb = gWa;
        gB = gA;
        gWa = w;
        gA = i;
      } else if (w > gWb) {
        gWb = w;
        gB = i;
      }
    }
    let gPlanes: vec3f = groundPlanes(mesh);
    // (Its relief in depth near, docs/land-up-close-plan/16 phases 2 and 3: its two materials' heights (groundPaint.ts DEPTHS, their smallest size) under its
    // surface, and over it what stands up from the ground near (the berm round the gate's legs and the DHD, bulges.ts; the lips round the rocks, mounds.ts),
    // followed along the view from as high as those reach till the view meets them, where its textures are read: stones, grit and ripples standing out
    // where they are painted, the berm and the lips over the ground, hiding what lies behind them as one moves (parallax), the slopes of what stands up lit
    // as such. Within u_parallax m (detail.ts parallax), on its ground's plane alone; no farther sideways than PARALLAX.side at a grazing view; its hollows
    // a little darker. Never the mesh moved: "pure displacement should be avoided as it tanks framerate", the owner, 2026-12-13.)
    var gAt: vec3f = v_at;
    var gN: vec3f = n;
    // (Its two materials' heights where the view met them, by the parallax; else read there, where they meet.)
    var gHa: f32 = -1.0;
    var gHb: f32 = -1.0;
    var gHollow: f32 = 0.0;
    var gShadow: f32 = 0.0;
    let gDeep: f32 = select(0.0, 1.0 - smoothstep(0.6 * fr.u_parallax, fr.u_parallax, off), fr.u_parallax > 0.0);
    let gDown: f32 = -dot(way, n);
    if (gDeep > 0.0 && gPlanes.x > 0.5 && gDown > 0.05) {
      var gbS: f32 = select(0.0, gWb, gWb > 0.30);
      let gaS: f32 = gWa / max(gWa + gbS, 1e-6);
      gbS = 1.0 - gaS;
      let gAlong: vec2f = way.xz / gDown;
      let gAmp: f32 = min(gDeep * ((gaS * tables.G_DEPTH[gA].x + gbS * tables.G_DEPTH[gB].x)), 0.50 / max(length(gAlong), 1e-4));
      // (How high what stands up may be round here: the berm's highest on this world (its block's numbers), a lip's; none, and it is as before.)
      let gGate: vec2f = v_at.xz - fr.u_gateAt;
      let gBerm: bool = length(gGate) < 3.31 || length(gGate - vec2f(-4.10, 4.60)) < 1.19;
      let gLips: vec4i = moundsNear(v_at.xz);
      var gTop: f32 = max(select(0.0, max(world_.bulge_.x * ((1.0 + abs(world_.bulgeLook_.w))), world_.bulge_.z) * ((1.0 + 0.5 * world_.bulgeLook_.x)), gBerm), select(0.0, 0.10, gLips.x > 0));
      gTop = min(gDeep * gTop, 0.50 / max(length(gAlong), 1e-4));
      // (The view's steps, fewer the more it looks down (shorter there); then the sun's from where the view met the relief, back up through it: what stands
      // between takes the sun from it, the sky's light left, the shade of the Witness-like look (docs/LOOK_RULES.md). Both in one loop, one reading of the
      // relief: a shader's call is copied where it is written, and the land's program is compiled at every load.)
      // (And none finer than the pixels it moves what is seen by: two or three steps where that is two.)
      let gSteps: i32 = min(i32(mix(14.0, 6.0, gDown)), 2 + i32(length(gAlong) * ((gAmp + gTop)) / px));
      let gSpan: f32 = gAmp + gTop;
      let gStep: f32 = gSpan / f32(gSteps);
      let gSunUp: f32 = dot(fr.u_sunTo, n);
      let gSunAlong: vec2f = fr.u_sunTo.xz / max(gSunUp, 0.05);
      let gLong: f32 = min(gSpan, 0.50 / max(length(gSunAlong), 1e-4));
      let gSun: i32 = select(0, min(6, 1 + i32(length(gSunAlong) * gLong / px)), gSunUp > 0.05);
      let gRise: f32 = gLong / f32(max(gSun, 1));
      var gWas: f32 = 0.0;
      var gHit: f32 = gAmp;
      var gI: i32 = 0;
      var gLooking: bool = true;
      for (var j: i32 = 0; j <= gSteps + gSun + fr.u_zero; j++) {
        let t: f32 = select(-gHit + f32(j - gI) * gRise, f32(gI) * gStep - gTop, gLooking);
        var o: vec2f = select(gAt.xz + gSunAlong * ((f32(j - gI) * gRise)), v_at.xz + gAlong * t, gLooking);
        let hA: f32 = groundHeight(gA, o, px);
        var t6_: f32;
        if (gbS > 0.0) {
          t6_ = groundHeight(gB, o, px);
        } else {
          t6_ = hA;
        }
        let hB: f32 = t6_;
        var h: f32 = gaS * hA + gbS * hB;
        if (gLooking) {
          gHa = hA;
          gHb = hB;
        }
        var t8_: f32;
        if (gTop > 0.0) {
          var t7_: f32;
          if (gBerm) {
            t7_ = bulgeAt(o - fr.u_gateAt);
          } else {
            t7_ = 0.0;
          }
          t8_ = gDeep * max(t7_, moundAt(o, gLips));
        } else {
          t8_ = 0.0;
        }
        let up: f32 = t8_;
        // (How high the relief stands there over the ground's surface, m.)
        let surface: f32 = up - gAmp * ((1.0 - h));
        if (gLooking) {
          let gap: f32 = t + surface;
          if (gap >= 0.0 || gI == gSteps) {
            gHit = select(select(t - gStep * gap / ((gap - gWas)), t, gI == 0), gAmp, gap < 0.0);
            let t9_: vec2f = v_at.xz + gAlong * gHit;
            gAt.x = t9_.x;
            gAt.z = t9_.y;
            gLooking = false;
            if (gSun == 0) {
              break;
            }
          } else {
            gWas = gap;
            gI++;
          }
        } else {
          // (Over the sun's line there by so much of the relief's height: so much of the sun taken, softly.)
          gShadow = max(gShadow, clamp(((surface - t)) / max(0.25 * gSpan, 1e-4), 0.0, 1.0));
        }
      }
      gHollow = select(0.0, max(0.0, gHit) / gAmp, gAmp > 0.0);
      gShadow *= gDeep;
      // (What stands up there lit by its slopes.)
      if (gTop > 0.0) {
        let q: vec2f = gAt.xz;
        var t10_: f32;
        if (gBerm) {
          t10_ = bulgeAt(q - fr.u_gateAt);
        } else {
          t10_ = 0.0;
        }
        let u0: f32 = max(t10_, moundAt(q, gLips));
        var t11_: f32;
        if (gBerm) {
          t11_ = bulgeAt(q + vec2f(0.02, 0.0) - fr.u_gateAt);
        } else {
          t11_ = 0.0;
        }
        var t12_: f32;
        if (gBerm) {
          t12_ = bulgeAt(q + vec2f(0.0, 0.02) - fr.u_gateAt);
        } else {
          t12_ = 0.0;
        }
        let du: vec2f = vec2f(max(t11_, moundAt(q + vec2f(0.02, 0.0), gLips)) - u0, max(t12_, moundAt(q + vec2f(0.0, 0.02), gLips)) - u0) / 0.02;
        gN = normalize(n - gDeep * vec3f(du.x, 0.0, du.y));
      }
    }
    // (Where its two materials meet, the higher of them shows, by their heights there and their shares (height blending, BLEND): sand between the stones,
    // soil between the grass's clumps, never a blur of both. Their colours so, its own detail kept: the ratio of the blend by heights to the plain one.)
    if (gHa < 0.0 && gWb > 0.01) {
      gHa = groundHeight(gA, v_at.xz, px);
      gHb = groundHeight(gB, v_at.xz, px);
    }
    let gLin: f32 = gWa / max(gWa + max(gWb, 0.0), 1e-5);
    var gBy: f32 = gLin;
    if (gWb > 0.01 && gHa >= 0.0) {
      let ha: f32 = gHa + gLin;
      let hb: f32 = gHb + 1.0 - gLin;
      let top: f32 = max(ha, hb) - 0.20;
      gBy = max(ha - top, 0.0) / max(max(ha - top, 0.0) + max(hb - top, 0.0), 1e-5);
      let colA: vec3f = select(select(select(select(select(select(select(select(select(select(soilC_ * 0.62, soilC_ * 1.08, gA == 9), mix(soilC_, stone_, 0.4), gA == 8), soilC_ * 0.58, gA == 7), soilC_ * 1.05, gA == 6), fr.u_snow, gA == 5), mix(stone_, soilC_, 0.35), gA == 4), stone_, gA == 3), fr.u_floor, gA == 2), soilC_, gA == 1), meadow_, gA == 0);
      let colB: vec3f = select(select(select(select(select(select(select(select(select(select(soilC_ * 0.62, soilC_ * 1.08, gB == 9), mix(soilC_, stone_, 0.4), gB == 8), soilC_ * 0.58, gB == 7), soilC_ * 1.05, gB == 6), fr.u_snow, gB == 5), mix(stone_, soilC_, 0.35), gB == 4), stone_, gB == 3), fr.u_floor, gB == 2), soilC_, gB == 1), meadow_, gB == 0);
      c *= mix(colB, colA, gBy) / max(mix(colB, colA, gLin), vec3f(0.02));
    }
    // (Its bare ground's own colour: humus darker, gravel greyer, a crust paler, mud darker.)
    c *= mix(select(select(select(select(vec3f(1.0), vec3f(0.74, 0.72, 0.7), gB == 10), mix(vec3f(1.1, 1.08, 1.04), vec3f(1.0), saltK_), gB == 9), mix(vec3f(1.0), stone_ / max(soilC_, vec3f(0.02)), 0.4 * ((1.0 - bared_))), gB == 8), vec3f(0.76, 0.73, 0.7), gB == 7), select(select(select(select(vec3f(1.0), vec3f(0.74, 0.72, 0.7), gA == 10), mix(vec3f(1.1, 1.08, 1.04), vec3f(1.0), saltK_), gA == 9), mix(vec3f(1.0), stone_ / max(soilC_, vec3f(0.02)), 0.4 * ((1.0 - bared_))), gA == 8), vec3f(0.76, 0.73, 0.7), gA == 7), gBy);
    let gT: vec4f = groundOf(vec2i(gA, gB), vec2f(gBy, select(0.0, 1.0 - gBy, gWb > 0.01)) * ((gWa + max(gWb, 0.0))), gCanopy + 0.0001, gAt, gdx, gdy, gPlanes, px);
    // (Each size faded into its mean by GROUND_GLSL before GROUND_PX: nothing ends at a line.)
    c *= gT.x * ((1.0 - 0.15 * gHollow * gDeep));
    // (Shut in where it meets the gate's legs and the DHD's feet: darker against them, bulges.ts contactAt.)
    c *= 1.0 - 0.55 * contactAt(gAt.xz - fr.u_gateAt);
    // (Its tone and warmth over a few sizes, broad and soft, their mean as before (VARY): damper and drier patches, warmer and cooler; faded as its textures
    // fade, so that nothing ends at a line.)
    let gKeep: f32 = 1.0 - smoothstep(1.29, 2.58, px);
    let gV1: f32 = same(v_at.xz / 2.6, 81);
    let gV2: f32 = same(v_at.xz / 11.0, 82);
    let gV3: f32 = same(v_at.xz / 29.0, 83);
    c *= 1.0 + gKeep * 0.16 * ((0.4 * ((gV1 - 0.5)) + 0.6 * ((gV2 - 0.5))));
    c *= mix(vec3f(1.0), mix(vec3f(0.96, f32(1), 1.04), vec3f(1.04, f32(1), 0.96), gV3), gKeep);
    // (Wetter ground darker, its hollows first, by its climate's rain and its material (WET: mud, humus and earth the most, snow none), a soft glint of
    // the sun on the wettest.)
    let gSoaks: f32 = select(select(select(0.7, 0.4, gA == 3 || gA == 4 || gA == 6 || gA == 8), 0.0, gA == 5), 1.0, gA == 10 || gA == 7 || gA == 1);
    let gLow: f32 = select(0.5, 1.0 - smoothstep(0.25, 0.6, mix(gHb, gHa, gBy)), gHa >= 0.0);
    let gWet: f32 = clamp(gRainy * gSoaks * ((0.20 + ((1.0 - 0.20)) * gLow)) + gMud * ((1.0 - gBy * f32(gA != 10))), 0.0, 1.0) * gKeep;
    c *= mix(vec3f(1.0), vec3f(0.76, 0.76, 0.8), gWet);
    // (Their bumps: the light as on its finer slopes, R2.)
    let gFacing: f32 = dot(normalize(gN - gT.yzw), fr.u_sunTo);
    lit = max(0.0, lit + 1.10 * ((gFacing - facing)) * min(1.5, 0.75 / max(level, 0.45)));
    lit *= 1.0 - 0.85 * gShadow;
    lit += 0.30 * gWet * gWet * pow(max(dot(reflect(way, gN), fr.u_sunTo), 0.0), 24.0) * ((1.0 - gShadow));
  }
  // (Its water over it, level: nearWaterPaint.ts.)
  if (waterKept() && waterK_ + dampK_ + filmK_ > 0.0) {
    c = waterOver(c, q_, v_at.y, px);
    lit = mix(lit, dryLit_, max(waterK_, filmK_));
  }
  // (Its lava, its ash, its springs: firePaint.ts.)
  if ((fr.u_fireCount > 0 && fireMask_ != 0) && ((fireYears_ < 1e8 || fireAsh_ > 0.0 || fireField_ > -20.0 || fireMolten_ > -90.0))) {
    c = fireOver(c, px);
  }
  // What stands in the way of the light.
  var t13_: f32;
  if (ground_ > 0.0) {
    t13_ = mix(1.0, openAt(v_at, n), ground_);
  } else {
    t13_ = 1.0;
  }
  var open_: f32 = t13_;
  // (No clouds in Play in 3D for now, nor their shadows: the owner's request, 2026-12-11.)
  open_ *= landOpen(v_rel, n);
  // (Its woods' floor in their shade, where no map of the sun's has it.)
  let openOver_: f32 = open_;
  if (floor_ > 0.0) {
    open_ *= 1.0 - shadeOnFloor(crownsC_, dot(mesh, from_)) * ((1.0 - select(0.0, ground_ * mapped_, ground_ > 0.0)));
  }
  var light: vec3f = landAmbient_ * sky + landDirect_ * lit * open_;
  // A leaf or a blade between the eye and the light lets it through.
  var through: f32 = max(dot(way, fr.u_sunTo), 0.0);
  light += landDirect_ * open_ * v_thin * 0.75 * through * through * through * vec3f(1.05, 1.1, 0.6);
  // (The sunlit ground lights what is turned to it.)
  // (The land's by its own colour there, the ground round it as its own: a snowfield's white, a meadow's green. Before, the gate's grass's
  // everywhere, and a peak's snow in the shade came out olive up close, docs/land-up-close-plan/10 R1.)
  // (Its light on level ground, as much as it faces the ground: light.ts groundLight. Before, the colour as it is shown, three times what it reflects.)
  light += reflects(c) * ((landDirect_ * max(from_.y, 0.0) + landAmbient_)) * ((0.5 - 0.5 * n.y)) * ((0.4 + 0.6 * open_));
  // (Its woods their trees' light, what they shade of one another where no map of the sun's has it: nothing changes where they end.)
  if (canopy_ > 0.0) {
    crownLit_ = crownLight(-look_, from_, openOver_ * mix(crownsLit(mesh, min(1.0, crownsC_), look_, from_), 1.0, select(0.0, ground_ * mapped_, ground_ > 0.0)));
    light = mix(light, crownLit_, canopy_);
  }
  let own_: vec3f = c;
  // (What it reflects, lit by its star and the sky through its air, seen through the eye's curve as the sky is: docs/real-sky-plan/05 phase 2. The 2D's
  // low sun's wash gone with its light.)
  if (v_kind == 3) {
    c = stone(v_at, fr.u_eyeAt, reflects(c), n, open_, 1.0);
  } else if (v_kind == 2) {
    c = person(n, -way, fr.u_ambient + fr.u_direct, open_);
  } else {
    c = reflects(c) * light;
  }
  if (fr.u_albedo > 0.5) {
    c = own_;
  }
  // Elsewhere on the planet, and from high up: its own seas and climates (globeGlsl.ts), as the sky's shader has them beyond.
  // (By where it is, never by how high the eye is: docs/PLANET_TERRAIN_PLAN.md phase 4. Its sea, wherever it is.)
  // (The near land's country round where the chart is centred, the gate's near it: one walks in it wherever one is, docs/PLANET_TERRAIN_PLAN.md phase 6.)
  let middle_: vec3f = fr.u_origin[1];
  let home: f32 = 1.0 - smoothstep(210000.0, 400000.0, world_.R_ * angleOf(length(cross(normalize(v_way), middle_)), dot(normalize(v_way), middle_)));
  // (From high up, where a pixel is some hundreds of metres, the planet's own colours, lit as the near land is: no disc of the gate's country seen from space.)
  // (Under its sea's level: its sea, but in a hollow that does not reach.)
  let planet: f32 = max(max(1.0 - home, ((1.0 - step(fr.u_land.x + 0.5, v_at.y))) * ((1.0 - sealess_))), smoothstep(300.0, 3000.0, px));
  if (planet > 0.0) {
    if (!mapRead) {
      d_ = normalize(v_way);
      m_ = mapAt(d_, &w_);
    }
    var h: f32 = reliefAt(v_q, vec2f(m_.w * fr.u_land.y, ruggedAt(d_, m_)), px);
    // (Its coasts finer than the mesh.)
    h += overAt(d_, v_at.xz, m_, px);
    landHigh_ = v_at.y;
    // (Its light the same as the near land's (starLitAt): only which land's colours and relief are drawn changes, no disc.)
    c = mix(c, litGround(d_, v_q, h, n, px, home, m_, w_, -way, open_), planet);
  }
  if (fr.u_albedo > 0.5) {
    o = vec4f(c, 1.0);
    return;
  }
  // (The star in its water, as in the sea: globeGlsl.ts litGround.)
  // (And a salt flat's film of still water, as much of the sky as its slant gives back: its light all round, no air being dead calm.)
  if (filmK_ > 0.0) {
    c = mix(c, landAmbient_, filmK_ * ((1.0 - planet)) * ((0.12 + 0.8 * pow(1.0 - clamp(-way.y, 0.0, 1.0), 5.0))));
  }
  if (waterK_ + filmK_ > 0.0 && from_.y > 0.0) {
    let half_: vec3f = normalize(look_ + from_);
    let shine: f32 = max(half_.y, 1e-4);
    let reflected: f32 = 0.02 + 0.98 * pow(1.0 - max(dot(look_, half_), 0.0), 5.0);
    c += max(waterK_ * ((1.0 - min(iceK_, 1.0))), filmK_) * ((1.0 - planet)) * reflected * open_ * landDirect_ * from_.y * ((6.1 * pow(shine, 90.0) + 56.8 * pow(shine, 900.0)));
  }
  // The place's lamps (lamps.ts: his flashlight, the gate's light with the event horizon's waves thrown over it), on what it reflects, with the sun's and
  // the sky's; through what is thin, a little from behind. (The gate's worked out here, or at the corners for what is drawn by the thousand.)
  c += reflects(min(own_, vec3f(1.0))) * lampsOn_2(v_at, v_rel, n, 0.6 * v_thin);
  // (What is molten, as bright as it is; what it lights: firePaint.ts.)
  c += fireGlow_ * ((1.0 - planet));
  // (The mist of its valleys is the gate country's, not the sea's.)
  var through_: vec3f;
  let v_air: vec4f = airAt(v_at, way, off, home, &through_);
  let v_shine: vec4f = vec4f(through_, 1.0);
  let lin_: vec3f = c;
  // The air between, as it is: what it leaves of the light by colour, what it adds of its own, before the eye's curve (glsl.ts airAt).
  c = asSeen(c * v_shine.xyz + v_air.xyz);
  if (fr.u_globe.x > 0.0) {
    var through: vec3f;
    var inAir: vec3f;
    let to: vec3f = fr.u_frame * way;
    // (From where the way comes into the air, from above it: from orbit, all of its steps in the air.)
    let into: f32 = max(0.0, meets(fr.u_frame[1], to, fr.u_airs.z).x);
    airLight(fr.u_frame[1] * ((1.0 + fr.u_globe.y)), to, min(into, off / world_.R_), off / world_.R_, 8, select(-1.7, 1.7, fr.u_globe.y < fr.u_airs.z), &through, &inAir);
    // (The land as it is lit, what the air lets through of its light and what it adds, through the eye's curve at once: docs/real-sky-plan/05 phase 3.
    // Before, its colour seen through the air greyed, the air's light laid over as a screen.)
    // (The gate's light and the flashlight's in it, before its curve as the star's.)
    c = mix(c, asSeen(lin_ * through + fr.u_globe.z * inAir), fr.u_globe.x);
  }
  if (fr.u_tintLevels > 0.0) {
    c = mix(c, clamp(abs(fract(v_depth / 6.0 + vec3f(0.0, 2.0, 1.0) / 3.0) * 6.0 - 3.0) - 1.0, vec3f(0.0), vec3f(1.0)), 0.5);
  }
  if (fr.u_gridShown > 0.0 && v_slots.x >= 0) {
    let g_: vec2f = abs(fract(v_abk.xy + 0.5) - 0.5) / max(fwidth(v_abk.xy), vec2f(1e-6));
    let e_: vec2f = min(v_abk.xy, 32.0 - v_abk.xy) / max(fwidth(v_abk.xy), vec2f(1e-6));
    c = mix(c, vec3f(0.02), 0.45 * ((1.0 - clamp(min(g_.x, g_.y), 0.0, 1.0))));
    c = mix(c, vec3f(0.9, 0.2, 0.1), 1.0 - clamp(min(e_.x, e_.y) - 0.5, 0.0, 1.0));
  }
  o = vec4f(dithered(c), 1.0);
}

struct In {
  @builtin(position) at: vec4f,
  @location(2) v_at: vec3f,
  @location(9) v_out: vec3f,
  @location(4) v_color: vec3f,
  @location(11) v_rel: vec3f,
  @location(5) v_depth: f32,
  @location(13) @interpolate(flat) v_slots: vec4i,
  @location(0) v_abk: vec3f,
  @location(1) @interpolate(flat) v_along: vec3f,
  @location(10) v_q: vec3f,
  @location(14) v_way: vec3f,
  @location(6) @interpolate(flat) v_fires: i32,
  @location(3) v_climate: vec2f,
  @location(12) v_shape: vec3f,
  @location(7) v_k: vec3f,
  @location(8) v_north: vec3f,
}

struct Out {
  @location(0) o: vec4f,
}

@fragment
fn fs(in: In) -> Out {
  gl_FragCoord = in.at;
  v_at = in.v_at;
  v_out = in.v_out;
  v_color = in.v_color;
  v_rel = in.v_rel;
  v_depth = in.v_depth;
  v_slots = in.v_slots;
  v_abk = in.v_abk;
  v_along = in.v_along;
  v_q = in.v_q;
  v_way = in.v_way;
  v_fires = in.v_fires;
  v_climate = in.v_climate;
  v_shape = in.v_shape;
  v_k = in.v_k;
  v_north = in.v_north;
  main_();
  return Out(o);
}
