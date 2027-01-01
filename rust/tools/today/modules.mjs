// The game's own shaders of a view written out (writeOut.mjs), put into WGSL (toWgsl.mjs) and cut into modules: one for each of the game's files a function
// comes from, each thing once, what differs from pass to pass in its pass's own. From rust/: node tools/today/modules.mjs [worlds/1km]
// Writes draw/shaders/made/. What a rule of world/rules tells already is left to it.
import { mkdirSync, readFileSync, readdirSync, rmSync, writeFileSync } from 'node:fs';
import { join, resolve } from 'node:path';
import { blockText, laidOut } from './blocks.mjs';
import { items } from './items.mjs';
import { translated } from './toWgsl.mjs';
import { leant } from './lean.mjs';

const root = resolve(import.meta.dirname, '../..');
const dir = resolve(process.argv[2] ?? join(root, 'worlds/1km'));
const made = join(root, 'draw/shaders/made');
const ruled = join(root, 'world/rules/made');
mkdirSync(ruled, { recursive: true });
const frame = JSON.parse(readFileSync(join(dir, 'frame.json'), 'utf8'));
/** Told apart from today's, though they are with the rules. */
const SHARED = ['kit.wgsl', 'kit_airless.wgsl', 'fires.wgsl'];
const rules = new Set(readdirSync(join(root, 'world/rules')).filter((f) => f.endsWith('.wgsl') && !SHARED.includes(f) && !/^(?:tile|cube|noise|placeLists|boundLists|places|roof|under|lies|ground)/.test(f)).flatMap((f) => [...items(readFileSync(join(root, 'world/rules', f), 'utf8')).keys()]));

const draws = {};
for (const d of frame.draws) draws[d.kind === 'land' ? ('u_ground' in d.textures ? 'near' : 'far') : d.kind] ??= d;
const STAGES = { pack: 'vf', classify: 'f', relief: 'f', colour: 'f', near: 'f', far: 'vf', copy: 'vf', sky: 'vf', air: 'f', grown: 'f', roof: 'f', under: 'f', lies: 'f', maker: 'f', many: 'f', skylight: 'f', skyview: 'f', aurora: 'f', paint: 'f', trees: 'vf', bake: 'vf', afar: 'vf', dots: 'vf', shady: 'vf', shadow: 'vf', things: 'vf', plant: 'vf', painter: 'vf', sprigged: 'vf', specks: 'vf', rockshade: 'v', plantshade: 'vf', tufts: 'v', blades: 'vf', cards: 'vf', gate: 'vf', gateLines: 'vf', dhd: 'vf', horizon: 'f', horizonPhase: 'f', sheet: 'vf', foam: 'f', smear: 'f', puffs: 'vf', tripTube: 'vf', tripStreak: 'vf', tripSlit: 'vf', tripStar: 'vf', tripLight: 'f', tripShown: 'f', tripPicture: 'f', person: 'vf', personShade: 'v', ship: 'vf' };
/** Put together by places.ts; the others are as a view was drawn with them. */
const TOLD = ['grown', 'roof', 'under', 'lies', 'maker', 'many', 'skylight', 'skyview', 'aurora', 'paint'];
/** The forest's programs, as the game compiles them (shots.mjs writes their texts): a tree's corners, in full or at its middle level. */
const FOREST = { trees: 'forest-mesh', bake: 'forest-baker', afar: 'forest-impostor', dots: 'forest-dot', shady: 'forest-mesh-depth', shadow: 'forest-impostor-depth', things: 'things-model', plant: 'things-plant', painter: 'things-painter', sprigged: 'things-plant-picture', specks: 'things-speck', rockshade: 'things-model-depth', plantshade: 'things-plant-depth', tufts: 'things-tufts', blades: 'things-blades', cards: 'things-cards', gate: 'gate-faces', gateLines: 'gate-lines', dhd: 'dhd', horizon: 'horizon', horizonPhase: 'horizon-phase', sheet: 'vortex-seen', foam: 'vortex-disc', smear: 'horizon-blur', puffs: 'vortex-puffs', tripTube: 'trip-tube', tripStreak: 'trip-streak', tripSlit: 'trip-slit', tripStar: 'trip-star', tripLight: 'trip-light', tripShown: 'trip-shown', tripPicture: 'trip-picture', person: 'person', personShade: 'person-depth', ship: 'ship' };
/** What a tree's draw is told of its own (forest.ts drawMeshes): in a block of its own, `tr`. */
const TREE = ['u_fit', 'u_leafA', 'u_leafB', 'u_leafC', 'u_barkA', 'u_barkB', 'u_barkC', 'u_bark', 'u_crown', 'u_crownSize', 'u_toneAs', 'u_toneBs', 'u_shares', 'u_blooms', 'u_fruits', 'u_budsOf', 'u_early'];
/** What a picture of a tree is told as it is made (glTrees.ts bakeImpostor): in a block of its own, `bk`. */
const BAKE = ['u_land', 'u_view', 'u_pass', 'u_sunWorld', 'u_offset', 'u_turn', 'u_size', 'u_lean', 'u_lies', 'u_sun', 'u_shown', 'u_centre', 'u_radius', 'u_frameRight', 'u_frameUp', 'u_frameBack', 'u_squash', 'u_toneA', 'u_toneB', 'u_leaves', 'u_bloom', 'u_fruit', 'u_buds'];
const OWN_OF = { u_see: 'dr', ...Object.fromEntries(TREE.map((n) => [n, 'tr'])) };
/** (The pictures' program names some of the frame's numbers for its own: by pass.) */
const OWN_BY = { bake: { ...OWN_OF, ...Object.fromEntries(BAKE.map((n) => [n, 'bk'])) } };
/** What the trees drawn by their pictures are told (forest.ts drawImpostors): each of the pool's ball, layer and stretch, each kind's year; in a block, `fa`. */
const AFAR = ['u_spheres', 'u_pool', 'u_squashes', 'u_looks', 'u_kindYears', 'u_zoom', 'u_reach', 'u_toSun', 'u_albedo'];
OWN_BY.afar = { ...OWN_OF, ...Object.fromEntries(AFAR.map((n) => [n, 'fa'])) };
/** The trees seen as dots are told the same, and these of their own (forest.ts draw): in a block, `dts`. */
const DOTS = ['u_window', 'u_cut', 'u_groupPage', 'u_kindTones'];
OWN_BY.shadow = OWN_BY.afar;
/** What a thing's picture is told as it is made (glThings.ts paint): how it is seen flat from one way, and its kind's own; in a block, `pn`. */
const PAINT = ['u_view', 'u_right', 'u_up', 'u_pair', 'u_bush', 'u_rocky', 'u_wide', 'u_scale', 'u_meanLeaf', 'u_toneA', 'u_toneB', 'u_leaves', 'u_bloom', 'u_fruit', 'u_buds'];
OWN_BY.painter = OWN_BY.sprigged = { ...OWN_OF, ...Object.fromEntries(PAINT.map((n) => [n, 'pn'])) };
/** What the things seen by their pictures are told (glThings.ts draw): the plants' looks now, how far they are drawn, the window; in a block, `sp`. */
const SPECKS = ['u_plantLooks', 'u_window', 'u_smooth'];
OWN_BY.specks = { ...OWN_OF, ...Object.fromEntries(SPECKS.map((n) => [n, 'sp'])) };
/** Whether the tufts worked out are the far cards', each its own: told by who runs the pass (shaders/tufts.wgsl), `tf`. */
OWN_BY.tufts = { ...OWN_OF, u_far: 'tf' };
/** What a ring of the far grass's cards is told (grassCards.ts FarGrass.draw): where it comes and goes, its pictures, how deep its patches; `crd`,
 *  set by who draws them from the ring each card is of (shaders/tufts.wgsl). */
const CARDS = ['u_ring', 'u_picture', 'u_deep', 'u_cut'];
OWN_BY.cards = { ...OWN_OF, ...Object.fromEntries(CARDS.map((n) => [n, 'crd'])) };
/** What the gate's faces and its engraved lines are told of their own (gate3d/glGate3d.ts draw, camera/gateWorld.ts): its pose, its stone, its lights; in a block, `gt`. */
const GATE = ['u_from', 'u_stone', 'u_first', 'u_swung', 'u_bulge', 'u_star', 'u_place', 'u_turn', 'u_slid', 'u_own', 'u_disc', 'u_low', 'u_plume', 'u_plumeLight', 'u_lamps', 'u_lampCount', 'u_orange', 'u_shares', 'u_patina', 'u_patch', 'u_mottle', 'u_light', 'u_from2', 'u_relief2', 'u_weight2', 'u_carved', 'u_veil', 'u_sector', 'u_lit', 'u_back', 'u_hole', 'u_down', 'u_lights', 'u_glass', 'u_wash', 'u_foot', 'u_aged', 'u_moss', 'u_px', 'u_worn', 'u_side', 'u_cut', 'u_size'];
/** What the DHD is told of its own (camera/gateWorld.ts drawDhd): where it is put, its keys' lights and places, its dome, its light; in a block, `dh`. */
const DHD = ['u_sun', 'u_put', 'u_keys', 'u_place', 'u_dome', 'u_eye', 'u_from', 'u_light', 'u_shade', 'u_horizon', 'u_shine', 'u_lights', 'u_cast', 'u_veil', 'u_shadow', 'u_under', 'u_world', 'u_ring', 'u_foot', 'u_aged', 'u_moss'];
OWN_BY.dhd = { ...OWN_OF, ...Object.fromEntries(DHD.map((n) => [n, 'dh'])) };
/** What the event horizon's picture is told of its own (lib/glHorizon.ts, its surface's program), in a block, `hzn`; and what its sheet is, the
 *  picture laid on a bent, waved disc in the gate (lib/glVortex.ts `disc`), in a block, `sht`. Its phase map's program is told nothing. */
const HORIZON = ['u_alpha', 'u_behindClock', 'u_curve', 'u_drift', 'u_glints', 'u_glow', 'u_glowSize', 'u_halo', 'u_middle', 'u_px', 'u_reach', 'u_ringCount', 'u_rings', 'u_ripples', 'u_small', 'u_soft', 'u_stretch', 'u_time', 'u_water', 'u_waveLength', 'u_waveSpeed', 'u_waveStrength', 'u_waveTurb', 'u_white', 'u_over', 'u_sheen', 'u_spill', 'u_bent', 'u_body', 'u_core', 'u_deep', 'u_gather', 'u_glintColor', 'u_speck', 'u_stir', 'u_tint', 'u_behind', 'u_flakes', 'u_froth', 'u_ring', 'u_specks', 'u_swell', 'u_veil', 'u_waves', 'u_whiten'];
const SHEET = ['u_gain', 'u_solid', 'u_centre', 'u_bent', 'u_swell', 'u_backwash', 'u_waves', 'u_ripple', 'u_whirl', 'u_whirled', 'u_calm', 'u_waveSpeed', 'u_waveTurb', 'u_waveLength', 'u_waveStrength', 'u_water', 'u_curve', 'u_small', 'u_rings', 'u_ringCount', 'u_drift'];
OWN_BY.horizon = { ...OWN_OF, ...Object.fromEntries(HORIZON.map((n) => [n, 'hzn'])) };
OWN_BY.sheet = { ...OWN_OF, ...Object.fromEntries(SHEET.map((n) => [n, 'sht'])) };
/** What the foam of the opening is told (the picture's too, laid over the surface: lib/glHorizon.ts, its `FOAM_SHADER`), in a block, `fom`; and
 *  what smears the picture as the opening grows (lib/glBlur.ts), in a block, `blr`. */
const FOAM = ['u_time', 'u_px', 'u_alpha', 'u_patch', 'u_seed', 'u_side', 'u_middle', 'u_long', 'u_mask', 'u_white', 'u_azure', 'u_flecks', 'u_form', 'u_churn', 'u_fleck', 'u_fleckLong', 'u_veil'];
const SMEAR = ['u_size', 'u_grows', 'u_disc', 'u_soft', 'u_edge'];
OWN_BY.foam = { ...OWN_OF, ...Object.fromEntries(FOAM.map((n) => [n, 'fom'])) };
OWN_BY.smear = { ...OWN_OF, ...Object.fromEntries(SMEAR.map((n) => [n, 'blr'])) };
/** What the kawoosh is told of its own (lib/glVortex.ts `VortexBody.draw`, camera/gateWorld.ts `drawVortex`), in a block, `pff`. */
const PUFFS = ['u_puffs', 'u_merge', 'u_reach', 'u_flux', 'u_shape', 'u_lean', 'u_centre', 'u_cap', 'u_tufts', 'u_base', 'u_uneven', 'u_shell', 'u_spikes', 'u_spiked', 'u_sides', 'u_sidesEnd', 'u_sharp', 'u_bent', 'u_torn', 'u_pass', 'u_look', 'u_deep', 'u_white', 'u_melts', 'u_foam', 'u_spray', 'u_steel', 'u_back', 'u_fine', 'u_veil', 'u_behind', 'u_behindClock', 'u_over'];
/** The kawoosh's too: seen from the eye; whether it draws its puffs a whole number, as a block holds no yes or no. */
const GIVEN_PUFFS = [[/vec4 seen\(vec3 at\) \{ return u_see \* vec4\(at, 1\.0\); \}/, 'vec4 seen(vec3 at) { return u_see * vec4(at - u_eyeAt, 1.0); }'], [/\bturb\b/g, 'stirred'], [/\btuft\(/g, 'tufted('], [/\bu_puffs\b/g, '(u_puffs != 0)'], [/uniform bool \(u_puffs != 0\);/, 'uniform int u_puffs;']];
/** The tunnel of a trip through the gate (lib/wormhole/glWormhole.ts, its sources written out by rust/out/trip/dump.ts): what its seven programs are told,
 *  in one block, `trp`; the two named as a picture of the gate's water is (`u_drawn`, `u_picture`) under names of their own, as the way's rings are (`u_rings`: a planet's). */
const TRIP = ['u_across', 'u_at', 'u_band', 'u_bands', 'u_closer', 'u_dpr', 'u_drawn', 'u_edge', 'u_eye', 'u_fast', 'u_flat', 'u_flood', 'u_gain', 'u_glow', 'u_goes', 'u_gone', 'u_has', 'u_left', 'u_light', 'u_long', 'u_much', 'u_open', 'u_own', 'u_picture', 'u_px', 'u_reach', 'u_ribs', 'u_rim', 'u_seen', 'u_shape', 'u_shell', 'u_shift', 'u_since', 'u_size', 'u_slid', 'u_slow', 'u_smear', 'u_stream', 'u_thick', 'u_tilt', 'u_time', 'u_top', 'u_trail', 'u_travelled', 'u_upright', 'u_white', 'u_wide'].map((n) => ({ u_drawn: 'u_drawnFor', u_picture: 'u_pictured' })[n] ?? n);
const GIVEN_TRIP = [[/\bu_drawn\b/g, 'u_drawnFor'], [/\bu_picture\b/g, 'u_pictured'], [/\bu_rings\b/g, 'u_ways']];
for (const n of ['tripTube', 'tripStreak', 'tripSlit', 'tripStar', 'tripLight', 'tripShown', 'tripPicture']) OWN_BY[n] = { ...OWN_OF, ...Object.fromEntries(TRIP.map((u) => [u, 'trp'])) };
/** What the person is told of his own (lib/character/glPerson.ts drawModel, glTrial.ts): his bones' places, the chart's shift, how much of him there is; in a block, `prs`. */
const PERSON = ['u_bones', 'u_from', 'u_there'];
/** What the jumper is told of its own (tuner/ships/glShip.ts WORLD_VS, WORLD_FS; forms::jumper::told): in a block, `shp`. */
const SHIP = ['u_turn', 'u_place', 'u_pass', 'u_away', 'u_view', 'u_lid', 'u_sun', 'u_shipEye', 'u_park', 'u_lift', 'u_power', 'u_panels', 'u_dials', 'u_door', 'u_head', 'u_drive', 'u_glow', 'u_right', 'u_up', 'u_direct', 'u_ambient', 'u_groundLight', 'u_cd', 'u_light'];
/** Its own picture of the sun's depth, `u_lit`, is a gate's number here: `u_sunDeep`; what it calls `painted` is a function of the ground's: `coated`. */
const GIVEN_SHIP = [[/\bu_lit\b/g, 'u_sunDeep'], [/\bpainted\b/g, 'coated']];
OWN_BY.ship = { ...OWN_OF, ...Object.fromEntries(SHIP.map((n) => [n, 'shp'])) };
/** Seen from the eye, as the DHD is. */
const GIVEN_PERSON = [[/gl_Position = u_see \* vec4\(v_at, 1\.0\);/, 'gl_Position = u_see * vec4(v_at - u_eyeAt, 1.0);']];
OWN_BY.person = OWN_BY.personShade = { ...OWN_OF, ...Object.fromEntries(PERSON.map((n) => [n, 'prs'])) };
OWN_BY.puffs = { ...OWN_OF, ...Object.fromEntries(PUFFS.map((n) => [n, 'pff'])) };
/** The sheet's too: seen from the eye, as the gate is. */
/** (A thing of theirs named `turb`, as a rule of the sky's is: named anew.) */
const GIVEN_HORIZON = [[/\bturb\b/g, 'stirred']];
const GIVEN_SHEET = [...GIVEN_HORIZON, [/vec4 seen\(vec3 at\) \{ return u_see \* vec4\(at, 1\.0\); \}/, 'vec4 seen(vec3 at) { return u_see * vec4(at - u_eyeAt, 1.0); }']];
OWN_BY.gate = OWN_BY.gateLines = { ...OWN_OF, ...Object.fromEntries(GATE.map((n) => [n, 'gt'])) };
OWN_BY.dots = { ...OWN_BY.afar, ...Object.fromEntries(DOTS.map((n) => [n, 'dts'])) };
/** A tree standing is told to the card by the processor here (world/src/woods.rs), not read by the card off its own lists: what today's text reads of
 *  `a_tree` is given whole, and what is no longer asked for is left out of the text (its lists, its windows). */
const GIVEN = [[/layout\(location = 4\) in uvec3 a_tree;/, 'in vec4 a_place; in vec4 a_how; in vec4 a_ground; in float a_which;'], [/treeKind\(a_tree\)/g, 'int(a_which + 0.5)'], [/treeTurn\(a_tree\)/g, 'a_how.xyz'], [/treeSize\(a_tree\)/g, 'a_place.w'],
  [/treeSeen\(a_tree\)/g, 'a_place.xyz'], [/treeGround\(a_tree\)/g, 'a_ground.xyz'], [/treeThick\(a_tree\)/g, 'a_how.w'], [/treeSouth\(a_tree\)/g, '(int(a_ground.w + 0.5) & 1)'], [/int\(\(a_tree\.z >> 24\) & 7u\)/g, '(int(a_ground.w + 0.5) >> 1)'], [/u_block\[3\]\.z/g, '1.0'],
  // (Its depth: where it is seen from; the wrapper makes the card's depth of it.)
  [/treeAt\(a_tree\)/g, 'a_place.xyz'], [/gl_FragDepth = [^;]*;/, 'o_clip = clip;'], [/^(layout\(location = 0\) )?out vec4 o;/m, 'out vec4 o; out vec4 o_clip;']];
/** By its pictures a tree is drawn off the larger ones, whose layer is its second number here; the first, its layer of the small ones, a dot's. */
const GIVEN_AFAR = [[/int\(u_pool\[kind\]\.x\)/, 'int(u_pool[kind].y)'],
  // (Seen from the eye, as our own `u_see` takes it.)
  [/vec4 clip = u_see \* vec4\(at, 1\.0\);/, 'vec4 clip = u_see * vec4(at - u_eyeAt, 1.0);']];
/** The far trees' shadows: their small pictures turned to the sun, as they are, seen as the sun's map sees (`u_see` its own, on the chart). */
const GIVEN_SHADOW = [[/\bu_colours\b/g, 'u_farColours'], [/\bu_surfaces\b/g, 'u_farSurfaces'], [/u_squashes\[kind\]/, 'vec3(1.0)'], [/u_toSun > 0\.5/g, 'true']];
/** A dot is a point as wide as its tree in today's game: here a square of our own, its size and where a pixel is on it told by the wrapper; its pictures,
 *  the small ones, under names of their own. */
const GIVEN_DOTS = [[/gl_PointSize = 1\.0;/, 'v_px = 1.0;'], [/gl_PointSize = /, 'v_px = '], [/^flat out uvec4 v_its;/m, 'flat out uvec4 v_its; flat out float v_px;'], [/gl_PointCoord/g, 'v_on'], [/^flat in uvec4 v_its;/m, 'flat in uvec4 v_its; in vec2 v_on;'],
  [/\bu_colours\b/g, 'u_farColours'], [/\bu_surfaces\b/g, 'u_farSurfaces'],
  // (A table of whole numbers: our checker of the texts knows no table of yes and no.)
  [/^const bool CONIFER_OF\[31\] = bool\[31\]\(([^)]*)\);/m, (_, list) => `const int CONIFER_OF[31] = int[31](${list.replace(/true/g, '1').replace(/false/g, '0')});`], [/CONIFER_OF\[kind \/ 7\] \? 1 : 0/, 'CONIFER_OF[kind / 7]'],
  // (A column cactus is gathered with cacti, pictures of ours after the woods': desk/src/groups.rs CACTI, ticket 301.)
  [/^(const int GROUP_COVER\[\d+\] = int\[\]\()([^)]*)\);/m, (_, head, list) => `${head}${list.split(', ').map((c, k) => (k % 31 === 12 ? '10' : c)).join(', ')});`],
  // (Seen from the eye, as our own `u_see` takes it.)
  [/u_see \* vec4\(centre, 1\.0\)/, 'u_see * vec4(centre - u_eyeAt, 1.0)'], [/u_see \* vec4\(centre \+ cross\(toward, side\) \* r, 1\.0\)/, 'u_see * vec4(centre + cross(toward, side) * r - u_eyeAt, 1.0)'],
  // (Thinned and gathered by degrees, not at a step: here, its squares' sizes in the wrapper, draw/shaders/pass/dots_corners.wgsl; part 11, step 3, C4.)
  [/^bool leftAt\(float far, float chance\) \{ return chance \* standsFor\(far\) < 1\.0; \}$/m, `bool leftAt(float far, float chance) { return chance * standsFor(far) < 1.0; }
// (Thinned and gathered by degrees, not at a step: a tree past its own chance's reach fades (v_kept) over FADES_ octaves of how many it stands for; one
// going from a level of groups to the next is drawn at both over a band of picks (v_upper), its upper level by a square of its own (a_copy 1), each as
// much as it covers (the wrapper). Those left, in part, stand for as many more as the fading keeps back; as many at the upper level as keep the wood's
// cover, over every pick. FADES_ is the tiles' too: desk/src/afield.rs FADES.)
in float a_copy;
out float v_kept;
out float v_upper;
const float FADES_ = 0.5;
const float BAND_ = 0.5;
float standsNow(float n) { float a = min(n, exp2(FADES_)); return n / (a - (a * log2(a) - (a - 1.0) / log(2.0)) / FADES_); }
int lowerOf(float m) { return m >= 64.0 ? 2 : m >= 16.0 ? 1 : m >= 4.0 ? 0 : -1; }
float upperOf(float m, float pick) {
  int k = lowerOf(m);
  if (k >= 2) return 0.0;
  float low = k < 0 ? 1.0 : k == 0 ? 4.0 : 16.0;
  float p = (m - low) / (3.0 * low);
  float a = p + 0.5 * BAND_;
  if (p < 0.5 * BAND_) a = sqrt(2.0 * BAND_ * p);
  else if (p > 1.0 - 0.5 * BAND_) a = 1.0 + BAND_ - sqrt(2.0 * BAND_ * (1.0 - p));
  return clamp((a - pick) / BAND_, 0.0, 1.0);
}
bool leftNow(float far, float chance, float pick, float seen) {
  float n = standsFor(far);
  v_kept = clamp(1.0 - log2(max(chance * n, 1e-9)) / FADES_, 0.0, 1.0);
  v_upper = seen < 400.0 ? 0.0 : upperOf(standsNow(n), pick);
  if (v_kept <= 0.0) return false;
  return a_copy > 0.5 ? 0.0 < v_upper : 1.0 > v_upper;
}
int groupNow(float far, float pick) { int k = lowerOf(standsNow(standsFor(far))); return a_copy > 0.5 ? min(k + 1, 2) : k; }`],
  [/if \(!leftAt\(far_, own\.z\)\) return;/, 'if (!leftNow(far_, own.z, fract(own.z * 91.7 + own.y * 13.1), off * u_zoom / big_)) return;'], [/groupOf\(far_, /, 'groupNow(far_, ']];
/** A thing far off is told to the card by the processor (world/src/strewn.rs), as a thing near is: its foot and size, its turn, light and ground's slope,
 *  its kind, cover and year's warmth, then its chance, how thick its wood is and how far its like are drawn. A speck is a square of our own, as a dot is; its depth, its ball's near
 *  side's: how far that is, told in the place of today's depth. Seen from the eye, as our own `u_see` takes it. */
const GIVEN_SPECKS = [[/layout\(location = 4\) in uvec4 a_thing;/, 'in vec4 a_place; in vec4 a_how; in vec4 a_own; in vec4 a_more;'], [/int kind = int\(a_thing\.y >> 24\);/, 'int kind = int(a_own.x + 0.5);'],
  [/float size = sized\.x \+ sized\.y \* float\(\(a_thing\.y >> 16\) & 255u\) \/ 255\.0;/, 'float size = a_place.w;'], [/treeAt\(a_thing\.xyz\)/g, 'a_place.xyz'], [/treeSeen\(a_thing\.xyz\)/g, 'a_place.xyz'],
  [/treeTurn\(a_thing\.xyz\)/g, 'vec3(a_how.x, a_how.y, a_more.x)'], [/treeGround\(a_thing\.xyz\)/g, 'normalize(vec3(-a_how.z, 1.0, -a_how.w))'], [/treeThick\(a_thing\.xyz\)/g, 'a_more.y'],
  [/float south = float\(\(a_thing\.z >> 29\) & 1u\);/, 'int where = int(a_own.y + 0.5); float south = float((where >> 5) & 1);'], [/int cover = int\(\(a_thing\.z >> 24\) & 31u\);/, 'int cover = where & 31;'],
  [/warmNow\(float\(a_thing\.w & 1023u\) \/ 8\.0 \+ -64\.0, float\(\(a_thing\.w >> 10\) & 255u\) \/ 8\.0, south\)/, 'warmNow(a_own.z, a_own.w, south)'], [/int\(\(a_thing\.w >> 18\) & 3u\)/, '(where >> 6)'],
  // (How far they are drawn: the big ones and the small ones each their own, told with each.)
  [/^uniform float u_reach;\n/m, ''], [/\bu_reach\b/g, 'a_more.z'],
  [/gl_PointSize = 1\.0;/, 'v_px = 1.0;'], [/gl_PointSize = /, 'v_px = '], [/^flat out vec3 v_centre;/m, 'flat out vec3 v_centre; flat out float v_px;'], [/gl_PointCoord/g, 'v_on'], [/^flat in vec3 v_centre;/m, 'flat in vec3 v_centre; in vec2 v_on;'],
  [/near\.z \/ max\(near\.w, 0\.01\) \* clip\.w/, 'max(near.w, 0.01)'], [/u_see \* vec4\(([^,()]+(?:\([^()]*\))?[^,()]*), 1\.0\)/g, 'u_see * vec4($1 - u_eyeAt, 1.0)']];
/** In the sun's maps a thing is its model however far the eye is: today's game tells its depth programs no focal. */
const GIVEN_SHADE = [[/^uniform float u_focal;\n/m, ''], [/\bu_focal\b/g, '0.0']];
/** A tuft's numbers are worked out by a pass of their own here, not by a vertex that is drawn nowhere: it has no place nor size. */
const GIVEN_TUFTS = [[/^ *gl_Position = vec4\(0\.0\);\n/m, ''], [/^ *gl_PointSize = 1\.0;\n/m, ''],
  // (A grid's two ways from four numbers, said by its columns: our translator takes one argument for a number down the diagonal.)
  [/mat2\(a_toGrid\)/, 'mat2(a_toGrid.xy, a_toGrid.zw)']];
/** The gate's place is four columns of three (where it stands and how it is turned): a whole matrix here, its fourth row plain. How deep it is carved, `u_relief`, is `u_carved` here (the rocks' grain has the name). And it is seen from the eye, as all is here (`dr.u_see` turns and narrows; today's also brings the eye to the middle). */
/** The DHD's too: where it is put a whole matrix, and seen from the eye (today's `u_view` is the view's matrix times where it is put). */
const GIVEN_DHD = [[/uniform mat4x3 u_put;/g, 'uniform mat4 u_put;'], [/u_put \* vec4\(((?:[^()]|\((?:[^()]|\([^()]*\))*\))*), 1\.0\)/g, '(u_put * vec4($1, 1.0)).xyz'], [/uniform mat4 u_view;/, 'uniform mat4 u_see;'], [/gl_Position = u_view \* vec4\(at, 1\.0\);/, 'gl_Position = u_see * vec4(v_world - u_eyeAt, 1.0);']];
const GIVEN_GATE = [[/\bu_relief\b/g, 'u_carved'], [/uniform mat4x3 u_place;/g, 'uniform mat4 u_place;'], [/vec4 seen\(vec3 at\) \{ return u_see \* vec4\(at, 1\.0\); \}/, 'uniform vec3 u_eyeAt;\nvec4 seen(vec3 at) { return u_see * vec4(at - u_eyeAt, 1.0); }'], [/u_place \* vec4\(((?:[^()]|\((?:[^()]|\([^()]*\))*\))*), 1\.0\)/g, '(u_place * vec4($1, 1.0)).xyz']];
const given = (text, more) => {
  let t = [...GIVEN, ...more].reduce((t, [a, b]) => t.replace(a, b), text);
  // Each function told at the head of a line, to its closing brace; those `main` never comes to, and then the uniforms nothing names, left out.
  const lines = t.split('\n'), at = [];
  for (let i = 0; i < lines.length; i++) {
    const m = /^(?:\w+ )+(\w+)\([^)]*\) *\{/.exec(lines[i]);
    if (!m) continue;
    let to = i;
    if ((lines[i].match(/\{/g) ?? []).length !== (lines[i].match(/\}/g) ?? []).length) while (lines[to] !== '}') to++;
    at.push({ name: m[1], text: lines.slice(i, to + 1).join('\n') });
    i = to;
  }
  const used = new Set(['main']);
  for (let n = 0; n !== used.size;) { n = used.size; for (const f of at) if (used.has(f.name)) for (const w of f.text.match(/\b[A-Za-z_]\w*/g)) used.add(w); }
  for (const f of at) if (!used.has(f.name)) t = t.replace(f.text, '');
  const body = at.filter((f) => used.has(f.name)).map((f) => f.text).join('\n') + t.split('\n').filter((l) => /^const |^#define /.test(l)).join('\n');
  return t.split('\n').filter((l) => { const u = /^uniform [\w ]+ (\w+)(?:\[\w+\])?;/.exec(l); return !u || new RegExp(`\\b${u[1]}\\b`).test(body); }).join('\n');
};
/** What the processor works out too: these, and all they use, go with the rules (world/rules/made). */
const PLACES = ['grown', 'roof', 'under', 'lies'];
/** A pass's text as the game has it, by its name and its stage. */
const textOf = (name, s) =>
  readFileSync(name === 'air' ? airText() : FOREST[name] ? join(root, 'worlds/places', `${FOREST[name]}.${s === 'v' ? 'vert' : 'frag'}`) : TOLD.includes(name) ? join(root, 'worlds/places', `${name}.frag`) : join(dir, `program${draws[name].program}.${s === 'v' ? 'vert' : 'frag'}`), 'utf8')
    // (Two of today's share a name: the rings' of a giant, and the map's round a place.)
    .replace(/\bringAt(?=\(float rho)|(?<=vec2 ringAt\(float rho[\s\S]*)\bringAt\b/g, 'ringsAt')
    .replace(/^[\s\S]*$/, (t) => (name === 'afar' ? given(t, GIVEN_AFAR) : name === 'dots' ? given(t, GIVEN_DOTS) : name === 'shadow' ? given(t, GIVEN_SHADOW) : name === 'specks' ? given(t, GIVEN_SPECKS) : /^(?:rock|plant)shade$/.test(name) ? GIVEN_SHADE.reduce((t, [a, b]) => t.replace(a, b), t) : name === 'tufts' ? GIVEN_TUFTS.reduce((t, [a, b]) => t.replace(a, b), t) : /^gate/.test(name) ? GIVEN_GATE.reduce((t, [a, b]) => t.replace(a, b), t) : name === 'dhd' ? GIVEN_DHD.reduce((t, [a, b]) => t.replace(a, b), t) : name === 'puffs' ? GIVEN_PUFFS.reduce((t, [a, b]) => t.replace(a, b), t) : name === 'person' ? GIVEN_PERSON.reduce((t, [a, b]) => t.replace(a, b), t) : name === 'ship' ? GIVEN_SHIP.reduce((t, [a, b]) => t.replace(a, b), t) : /^trip/.test(name) ? GIVEN_TRIP.reduce((t, [a, b]) => t.replace(a, b), t) : name === 'sheet' ? GIVEN_SHEET.reduce((t, [a, b]) => t.replace(a, b), t) : name === 'horizon' ? GIVEN_HORIZON.reduce((t, [a, b]) => t.replace(a, b), t) : t));
const passOf = (name, s, text) => ({ name: `${name}${s === 'v' ? '_corners' : ''}`, stage: s === 'v' ? 'vertex' : 'fragment', t: translated(text, { stage: s === 'v' ? 'vertex' : 'fragment', frame: 'fr', perDraw: OWN_BY[name] ?? OWN_OF }) });
const passes = Object.entries(STAGES).filter(([name]) => !FOREST[name]).flatMap(([name, stages]) => [...stages].map((s) => passOf(name, s, textOf(name, s))));
// The forest's, after the others: what one of its texts names as another's and tells otherwise (a corner's `landOpen` reads the land's shadow a point at a
// time; the trees' own noises) is told under a name of its own, so that what the land's passes share stays as it is.
{
  const known = new Map();
  for (const p of passes) for (const [n, i] of items(p.t.code)) known.set(n, (known.get(n) ?? new Set()).add(i.text));
  const inner = (n) => /^(?:a_|p_|main_$|o$|gl_)/.test(n);
  // (And what it names as the land's passes name some number of their own, `h`, `cut`, `year`: who uses whom is told by names.)
  const words = new Set(passes.flatMap((p) => p.t.code.replace(/\/\/[^\n]*/g, '').match(/\b[A-Za-z_]\w*/g) ?? []));
  // (And what our own modules name: a sampler is `paint` there, as a function of the trees' own viewer is.)
  for (const f of readdirSync(join(root, 'draw/shaders')).filter((f) => f.endsWith('.wgsl'))) for (const n of items(readFileSync(join(root, 'draw/shaders', f), 'utf8')).keys()) words.add(n);
  for (const [name, stages] of Object.entries(STAGES).filter(([name]) => FOREST[name])) {
    const first = [...stages].map((s) => passOf(name, s, textOf(name, s)));
    const other = new Set();
    // (Again till none is left: what calls one told anew is another too.)
    for (;;) {
      const more = first.flatMap((p) => [...items(p.t.code)].filter(([n, i]) => !inner(n) && !n.endsWith(`_${name}`) && (known.has(n) ? !known.get(n).has(i.text) : words.has(n))).map(([n]) => n)).filter((n) => !other.has(n));
      if (!more.length) break;
      const own = (text) => more.reduce((t, n) => t.replace(new RegExp(`(?<![.\\w])${n}\\b`, 'g'), `${n}_${name}`), text);
      for (const p of first) {
        p.t.code = own(p.t.code);
        for (const i of p.t.inputs) if (more.includes(i.name)) i.name = `${i.name}_${name}`;
      }
      for (const n of more) other.add(n);
    }
    passes.push(...first);
    // (The next of the forest's is told apart from this one too.)
    for (const p of first) {
      for (const [n, i] of items(p.t.code)) known.set(n, (known.get(n) ?? new Set()).add(i.text));
      for (const w of p.t.code.replace(/\/\/[^\n]*/g, '').match(/\b[A-Za-z_]\w*/g) ?? []) words.add(w);
    }
    console.log(`${name}: told under their own names: ${[...other].join(' ')}`);
  }
}
function airText() {
  const at = readdirSync(join(root, 'worlds')).map((d) => join(root, 'worlds', d, 'air.frag'));
  return at.find((f) => { try { return readFileSync(f).length; } catch { return false; } });
}

// What each pass tells, and whether they all tell it alike.
const all = new Map();
for (const p of passes)
  for (const [n, i] of items(p.t.code)) {
    if (!all.has(n)) all.set(n, { notes: i.notes, texts: new Map() });
    const { texts } = all.get(n);
    texts.set(i.text, [...(texts.get(i.text) ?? []), p.name]);
  }

/** Told another way, so that a kind of world or of tile may leave it out by a module of its own. */
const told = (t) => t
  .replace(/fr\.u_in\[(\w+)\]/g, 'lattices.within[$1].xyz').replace(/fr\.u_cell\[(\w+)\]/g, 'lattices.cell[$1].xyz')
  .replaceAll('* fr.u_nearGround.y * 1.25 > 1.0', '* fr.u_nearTo > 1.0')
  .replaceAll('(fr.u_fireCount > 0 && fireMask_ != 0)', 'burns()')
  // (Our depth grows towards the eye, 0 where nothing is: piece.wgsl `placed`.)
  // (A hair under 0 where the star is right behind the eye: a power of it has no value.)
  .replace(/pow\(1\.0 - max\((dot\(\w+, \w+\)), 0\.0\)/g, 'pow(1.0 - clamp($1, 0.0, 1.0)')
  .replaceAll('+ 2.3842e-7', '+ 1e-6 * z_').replaceAll('own_ < 1.0', 'own_ > 0.0').replaceAll(', d < 1.0)', ', d > 0.0)')
  // (Which of a piece's three steps: pass/make.wgsl.)
  .replaceAll('fr.u_pass', 'step_')
  // (Which of a tree's two passes: its program's own, shaders/trees.wgsl.)
  .replaceAll('tr.u_early', 'isEarly_()')
  .replaceAll('world_.kit_.x', 'isDry()').replaceAll('world_.kit_.y', 'isBare()');

/** The air's two loops over the bodies that light it, each turn of theirs told by its own number. */
function writtenOut(t) {
  const six = (of) => [0, 1, 2, 3, 4, 5].map(of).join('\n');
  const turns = (text, stop, left) => {
    const at = text.indexOf('for (var m: i32 = 0; m < 6; m++) {');
    if (at < 0) throw new Error('airLight: no loop over its bodies');
    let end = text.indexOf('{', at) + 1;
    for (let deep = 1; deep > 0; end++) deep += { '{': 1, '}': -1 }[text[end]] ?? 0;
    const body = text.slice(text.indexOf('{', at) + 1, end - 1).replace(stop, '');
    return text.slice(0, at) + six((m) => `if (${left(m)}) {${body.replace(/\bm\b/g, String(m))}}`) + text.slice(end);
  };
  const first = turns(t, /\s*if \([^)]*\) \{\s*break;\s*\}/, (m) => `moons == ${m} && fr.u_bodyLight[${m}].w > 0.0`).replace(/moons = (\d) \+ 1;/g, (_, m) => `moons = ${Number(m) + 1};`);
  return turns(first, /\s*if \([^)]*\) \{\s*break;\s*\}/, (m) => `${m} < moons`);
}

/** The far colours over the near ones, by a function of their own (shaders/planet.wgsl). */
const parted = (n, p, t) => {
  // (The air's picture is divided by what its readers multiply it by: one number for both.)
  if (n === 'main_' && p === 'air') return t.replace('fr.u_farAir.z * light', 'light / max(fr.u_farAir.z, 1e-6)');
  // (What the relief's pass made, its pieces' pages have: pass/pack.wgsl.)
  if (n === 'fromG' && p === 'colour') return t.replace('octTo(fetch_u_onceN(p, 0).x)', 'octTo(select(d.x, fetch_u_onceN(p, 0).x, fetch_u_onceN(p, 0).x != 0u))');
  if (n !== 'main_' || p !== 'colour') return t;
  const out = t.replace(/ {2}if \(planet > 0\.0\) \{[\s\S]*?\n {2}\}\n/, '  if (planet > 0.0) {\n    c = farColours(c, n, px, home, way, open_, planet);\n  }\n');
  if (out === t) throw new Error('colour: no far colours to part');
  const fresh = out.replace(/craterFresh_ = craterFresh\([^;]*;/, 'let far_: vec4u = fetch_u_onceN(vec2i(gl_FragCoord.xy), 0);\n      craterFresh_ = bitcast<f32>(select(fetch_u_g(vec3i(vec2i(gl_FragCoord.xy), 1), 0).y, far_.y, far_.x != 0u));');
  if (fresh === out) throw new Error('colour: no fresh craters');
  return fresh;
};

const C = resolve(root, '../web/src/tuner/camera');
const L = resolve(root, '../web/src/lib');
const sources = [C, L].flatMap((d) => readdirSync(d).filter((f) => f.endsWith('.ts')).map((f) => [f.replace('.ts', ''), readFileSync(join(d, f), 'utf8')]));
const OWN = { airAt: 'airNear', airTo: 'airFar', airLight: 'airFar', plantsOn_: 'plants' };
/** Files whose things belong with others'. */
const WITH = { forest: 'crowns', canopy: 'crowns', riverPixels: 'rivers', nearWater: 'rivers', glLandOnce: 'inputs', terrainGlsl: 'pieces', terrain: 'pieces', gateWorld: 'lamps', lamps: 'lamps', torch: 'lamps', skyLight: 'air', air: 'air', coasts: 'cover', glSky360: 'sky', planetAir: 'sky', glRock: 'sky', glAurora: 'sky', glTrial: 'ground', glsl: 'light', landParts: 'plants', grassSeen: 'turf', mounds: 'bulges', globeGlsl: 'globe' };
const moduleOf = (n) => {
  if (OWN[n]) return OWN[n];
  if (/^LOOK/.test(n)) return 'look';
  const re = new RegExp(`\\b(?:float|int|uint|bool|void|[iub]?vec\\d|mat\\d|struct|const \\w+|Four_|River_)\\s+${n.replace(/_\d$/, '')}\\b`);
  const hit = sources.find(([, t]) => re.test(t))?.[0];
  return hit ? WITH[hit] ?? hit : 'inputs';
};

const modules = new Map();
const put = (m, n, notes, text) => void modules.set(m, [...(modules.get(m) ?? []), { n, notes, text: told(text) }]);
for (const [n, { notes, texts }] of all) {
  if (rules.has(n)) continue;
  const inner = /^(?:a_|main_$|o$|g[0-4w]$|gl_)/.test(n);
  // (The air's: written out. In lists read by an index its bodies' shares were in the card's slow memory.)
  const own = (t) => (n === 'airLight' ? writtenOut(t) : t);
  // (What the forest's passes alone tell is theirs: no module of the land's or of the rules' takes it in.)
  const forest = [...texts.values()].flat().every((p) => FOREST[p.replace('_corners', '')]);
  // (What only the trees' pictures are drawn with, apart: it reads them, and the program that makes them must not.)
  const afar = [...texts.values()].flat().every((p) => p.startsWith('afar'));
  const dots = [...texts.values()].flat().every((p) => p.startsWith('dots'));
  const shadow = [...texts.values()].flat().every((p) => p.startsWith('shadow'));
  // (What only the things among the trees are drawn with, apart: their rocks' grain is theirs alone.)
  const things = [...texts.values()].flat().every((p) => /^(?:things|painter|specks|rockshade)/.test(p));
  // (What only their pictures are made with, or only drawn with: each reads its own block.)
  const painted = [...texts.values()].flat().every((p) => /^(?:painter|sprigged)/.test(p));
  const specked = [...texts.values()].flat().every((p) => p.startsWith('specks'));
  // (What only the grass is worked out and drawn with.)
  const grassy = [...texts.values()].flat().every((p) => /^(?:tufts|blades|cards)/.test(p));
  if (texts.size === 1 && !inner) put(afar ? 'afar' : dots ? 'dots' : shadow ? 'shadow' : painted ? 'painted' : specked ? 'specked' : grassy ? 'grassy' : things ? 'strewn' : forest ? 'flora' : moduleOf(n), n, notes, own([...texts.keys()][0]));
  else for (const [text, who] of texts) for (const p of who) put(`pass/${p}`, n, notes, parted(n, p, text));
}

// The frame's numbers, all the passes' in one block; the game's own blocks.
const uniforms = new Map(passes.flatMap((p) => p.t.uniforms.filter((u) => !(p.name.startsWith('gate') && GATE.includes(u.name)) && !(p.name.startsWith('dhd') && DHD.includes(u.name)) && !(p.name.startsWith('horizon') && HORIZON.includes(u.name)) && !(p.name.startsWith('sheet') && SHEET.includes(u.name)) && !(p.name.startsWith('foam') && FOAM.includes(u.name)) && !(p.name.startsWith('puffs') && PUFFS.includes(u.name)) && !(p.name.startsWith('smear') && SMEAR.includes(u.name)) && !(p.name.startsWith('trip') && TRIP.includes(u.name)) && !(p.name.startsWith('person') && PERSON.includes(u.name)) && !(p.name.startsWith('ship') && SHIP.includes(u.name)) && !(p.name.startsWith('bake') && BAKE.includes(u.name)) && !(/^(?:afar|dots|shadow)/.test(p.name) && [...AFAR, ...DOTS].includes(u.name)) && !(/^(?:painter|sprigged)/.test(p.name) && PAINT.includes(u.name)) && !(p.name.startsWith('specks') && SPECKS.includes(u.name)) && !(p.name.startsWith('tufts') && u.name === 'u_far') && !(p.name.startsWith('cards') && CARDS.includes(u.name)))).filter((u) => !['u_see', 'u_in', 'u_cell', ...TREE].includes(u.name)).map((u) => [u.name, u]));
// (Ours: as far as the ground's textures are laid, m, whatever its edges: today's game draws its land another way low down, glTrial.ts ONCE_FROM.)
uniforms.set('u_nearTo', { ...uniforms.get('u_parallax'), name: 'u_nearTo' });
const struct = laidOut('Frame', [...uniforms.values()].sort((a, b) => a.name.localeCompare(b.name))).text;
const blocks = new Map(passes.flatMap((p) => p.t.blocks).filter((b) => b.name !== 'World_').map((b) => [b.name, b]));
put('blocks', 'Frame', '', struct);
// (A tree's own: bound by shaders/trees.wgsl.)
const ofTree = new Map(passes.filter((p) => !/^(?:gate|dhd|horizon|sheet|foam|smear|puffs|trip|person|ship)/.test(p.name)).flatMap((p) => p.t.uniforms).filter((u) => TREE.includes(u.name) && u.name !== 'u_early').map((u) => [u.name, u]));
put('blocks', 'Tree', '', laidOut('Tree', [...ofTree.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofDots = new Map(passes.filter((p) => p.name.startsWith('dots')).flatMap((p) => p.t.uniforms).filter((u) => DOTS.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Dots', '', laidOut('Dots', [...ofDots.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofAfar = new Map(passes.filter((p) => /^(?:afar|dots|shadow)/.test(p.name)).flatMap((p) => p.t.uniforms).filter((u) => AFAR.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Afar', '', laidOut('Afar', [...ofAfar.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
// (A picture's own: bound by shaders/bake.wgsl; which of the pool it is of, with it.)
const ofGate = new Map(passes.filter((p) => p.name.startsWith('gate')).flatMap((p) => p.t.uniforms).filter((u) => GATE.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Gate', '', laidOut('Gate', [...ofGate.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofDhd = new Map(passes.filter((p) => p.name.startsWith('dhd')).flatMap((p) => p.t.uniforms).filter((u) => DHD.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Dhd', '', laidOut('Dhd', [...ofDhd.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofHorizon = new Map(passes.filter((p) => p.name.startsWith('horizon')).flatMap((p) => p.t.uniforms).filter((u) => HORIZON.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Horizon', '', laidOut('Horizon', [...ofHorizon.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofSheet = new Map(passes.filter((p) => p.name.startsWith('sheet')).flatMap((p) => p.t.uniforms).filter((u) => SHEET.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Sheet', '', laidOut('Sheet', [...ofSheet.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofFoam = new Map(passes.filter((p) => p.name.startsWith('foam')).flatMap((p) => p.t.uniforms).filter((u) => FOAM.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Foam', '', laidOut('Foam', [...ofFoam.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofSmear = new Map(passes.filter((p) => p.name.startsWith('smear')).flatMap((p) => p.t.uniforms).filter((u) => SMEAR.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Smear', '', laidOut('Smear', [...ofSmear.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofPuffs = new Map(passes.filter((p) => p.name.startsWith('puffs')).flatMap((p) => p.t.uniforms).filter((u) => PUFFS.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Puffs', '', laidOut('Puffs', [...ofPuffs.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofTrip = new Map(passes.filter((p) => p.name.startsWith('trip')).flatMap((p) => p.t.uniforms).filter((u) => TRIP.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Trip', '', laidOut('Trip', [...ofTrip.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofPerson = new Map(passes.filter((p) => p.name.startsWith('person')).flatMap((p) => p.t.uniforms).filter((u) => PERSON.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Person', '', laidOut('Person', [...ofPerson.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofShip = new Map(passes.filter((p) => p.name.startsWith('ship')).flatMap((p) => p.t.uniforms).filter((u) => SHIP.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Ship', '', laidOut('Ship', [...ofShip.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
const ofBake = new Map(passes.filter((p) => p.name.startsWith('bake')).flatMap((p) => p.t.uniforms).filter((u) => BAKE.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Bake', '', laidOut('Bake', [...ofBake.values()].sort((a, b) => a.name.localeCompare(b.name))).text.replace(/\n\}/, '\n  which: u32,\n}'));
// (A thing's picture's own: bound by shaders/painted.wgsl; which kind it is of, with it. The specks' own: by shaders/specks.wgsl.)
const ofPaint = new Map(passes.filter((p) => /^(?:painter|sprigged)/.test(p.name)).flatMap((p) => p.t.uniforms).filter((u) => PAINT.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Painted', '', laidOut('Painted', [...ofPaint.values()].sort((a, b) => a.name.localeCompare(b.name))).text.replace(/\n\}/, '\n  which: u32,\n}'));
const ofSpecks = new Map(passes.filter((p) => p.name.startsWith('specks')).flatMap((p) => p.t.uniforms).filter((u) => SPECKS.includes(u.name)).map((u) => [u.name, u]));
put('blocks', 'Specks', '', laidOut('Specks', [...ofSpecks.values()].sort((a, b) => a.name.localeCompare(b.name))).text);
put('blocks', 'fr', '', '@group(0) @binding(0) var<uniform> fr: Frame;');
[...blocks.values()].sort((a, b) => a.name.localeCompare(b.name)).forEach((b) => {
  put('blocks', b.name, '', blockText(b));
  put('blocks', b.name.toLowerCase(), '', `@group(0) @binding(${{ Gate_: 2, Torch_: 3, Mounds_: 4 }[b.name]}) var<uniform> ${b.name.toLowerCase()}: ${b.name};`);
});

// Who uses whom, by name.
const home = new Map();
for (const [m, list] of modules) if (!m.startsWith('pass/')) for (const i of list) home.set(i.n, `made/${m}`);
for (const f of readdirSync(join(root, 'world/rules')).filter((f) => f.endsWith('.wgsl') && !/^(?:tile|cube|noise|boundLists|kit_airless|places|roof|under|lies|ground|sums_card)/.test(f))) for (const n of items(readFileSync(join(root, 'world/rules', f), 'utf8')).keys()) home.set(n, f.replace('.wgsl', ''));
for (const f of readdirSync(join(root, 'draw/shaders')).filter((f) => f.endsWith('.wgsl'))) for (const n of items(readFileSync(join(root, 'draw/shaders', f), 'utf8')).keys()) if (['bound', 'planet', 'afar', 'dots', 'things', 'specks', 'painted', 'plants', 'tufts', 'dhd', 'horizon', 'trip', 'ship'].includes(f.replace('.wgsl', ''))) home.set(n, f.replace('.wgsl', ''));
// (The grass's, ours since 2026-12-22 (draw/shaders/grass, TAKEN): what its passes share. A pass's body, which tells its main_, is that pass's own, as a made one's.)
for (const f of readdirSync(join(root, 'draw/shaders/grass')).filter((f) => f.endsWith('.wgsl'))) {
  const told = items(readFileSync(join(root, 'draw/shaders/grass', f), 'utf8'));
  if (!told.has('main_')) for (const n of told.keys()) home.set(n, `grass/${f.replace('.wgsl', '')}`);
}

for (const d of [made, ruled]) for (const f of readdirSync(d).filter((f) => f.endsWith('.wgsl'))) rmSync(join(d, f));
const usesOf = new Map([...modules].map(([m, list]) => [m, new Set(list.flatMap((i) => (i.text.replace(/\/\/[^\n]*/g, '').match(/(?<!\.)\b[A-Za-z_]\w*/g) ?? []).map((w) => home.get(w))).filter((h) => h && h !== `made/${m}`))]));
const withRules = new Set();
for (const todo = PLACES.map((p) => `pass/${p}`); todo.length; ) {
  const m = todo.pop();
  if (withRules.has(m) || !modules.has(m)) continue;
  withRules.add(m);
  for (const u of usesOf.get(m)) if (u.startsWith('made/')) todo.push(u.slice(5));
}
/** What the processor's passes reach, function by function. */
const run = new Set();
{
  const texts = new Map([...modules].filter(([m]) => !m.startsWith('pass/') || PLACES.includes(m.slice(5))).flatMap(([, list]) => list.map((i) => [i.n, i.text])));
  for (const todo = ['main_']; todo.length; ) {
    const n = todo.pop();
    if (run.has(n) || !texts.has(n)) continue;
    run.add(n);
    const all = n === 'main_' ? PLACES.map((p) => modules.get(`pass/${p}`).find((i) => i.n === n).text).join('\n') : texts.get(n);
    todo.push(...(all.match(/(?<!\.)\b[A-Za-z_]\w*/g) ?? []));
  }
}
const SUMS = /(?<![\w.])(exp2|exp|log|pow|sin|cos|sinh|asinh|tanh|atan2|acos|asin)\(/g;
/** Taken over by hand, and no longer written: the edges found without the near land (draw/shaders/pass/classify.wgsl); the four samples' pass, gone, but for its corners, which the land's shadow uses; the far land by its own triangles, gone with the edges' pass; the grass's, moved into draw/shaders/grass to be made anew (the plant maker's slice 1): what its passes share and their five bodies; what lies big kept clear, in world/rules/lies.wgsl since 2026-12-22 (the plant maker's slice 2: each world's own kinds' room). The things' own seven, gone since every plant and stone is its world's own (2026-12-23): draw/shaders/sown and stones draw them. */
const TAKEN = ['pass/classify', 'pass/copy', 'pass/far', 'pass/far_corners', 'grassy', 'pass/tufts_corners', 'pass/blades_corners', 'pass/blades', 'pass/cards_corners', 'pass/cards', 'pass/lies', 'pass/things', 'pass/things_corners', 'pass/plant_corners', 'pass/specks_corners', 'pass/painter', 'pass/rockshade_corners', 'pass/plantshade_corners'];
for (const [m, list] of modules) {
  if (TAKEN.includes(m)) continue;
  const uses = usesOf.get(m);
  const missing = list.flatMap((i) => (i.text.match(/\b(?:look|lookBy|lookHere|fetch|shade|size)_u_\w+/g) ?? []).filter((w) => !home.has(w)));
  if (missing.length) throw new Error(`${m}: not in shaders/bound.wgsl: ${[...new Set(missing)]}`);
  // (What the processor runs: by the sums written out, world/rules/sums.)
  const ours = withRules.has(m);
  const own = (s, n) => (run.has(n) && (!m.startsWith('pass/') || PLACES.includes(m.slice(5))) ? s.replace(SUMS, '$1_(') : s);
  if (ours && list.some((i) => own(i.text, i.n) !== i.text)) uses.add('sums');
  const text = `// Made from the game's shaders by tools/today/modules.mjs.\n${uses.size ? `//! uses: ${[...uses].sort().join(', ')}\n` : ''}\n${list.map((i) => i.notes + own(i.text, i.n)).join('\n\n')}\n`;
  writeFileSync(join(withRules.has(m) ? ruled : made, `${m.replace('/', '_')}.wgsl`), leant(text));
}
writeFileSync(join(made, 'inputs.txt'), `${passes.map((p) => `${p.name} in ${p.t.inputs.map((i) => `${i.name}:${i.type}${i.flat ? ':flat' : ''}`).join(' ')}`).join('\n')}\n`);
console.log([...modules].map(([m, l]) => `${m} ${l.length}, ${l.reduce((n, i) => n + i.text.split('\n').length, 0)} lines`).join('; '));
// (The near land's colour from the packed picture follows the two it is made of.)
await import('./nearPacked.mjs');
