// The game's two people, sculpted (docs/CHARACTER_PLAN.md): an SG team member in olive fatigues, vest, pack, boots and cap,
// a man or a woman. Everything is laid out on someone of 1.80 m standing straight, arms down, facing the viewer (x to his
// left, y up, z ahead); sculpted with the arms and legs a little apart, so that cloth folds at a shoulder as it should.
// Each part is a surface of its own (skin, jacket, vest...), so its edge against the next is crisp, and the game can leave
// one out by its name.
import { RAD, add, clamp, ease, mix, mix3, scale, sub, times, turn, turnX, turnY, turnZ, unit, type V3 } from '../../lib/character/rig/math.ts';
import { BONE, BONES, REFERENCE, jointsOf, sided, type BoneName, type Joints } from '../../lib/character/rig/skeleton.ts';
import { along, badge, ball, block, both, box, calmed, chain, common, cone, cutAlong, egg, evened, flipped, fold, furthest, half, less, loft, melt, mesh, outward, pushed, put, simplified, sum, swell, type Field, type Section, type Shell } from './sculpt.ts';
import type { ExtraJoint, Part } from './write.ts';

type Rgb = V3;
const hex = (c: string): Rgb => [1, 3, 5].map((i) => parseInt(c.slice(i, i + 2), 16) / 255) as unknown as Rgb;

/** How a surface shines (glPerson.ts): cloth not at all, skin a little, then hair, leather, metal, the eye. */
const CLOTH = 0;
const SKIN = 0.15;
const HAIR = 0.3;
const LEATHER = 0.5;
const METAL = 0.75;
const EYE = 1;

type Face = { width: number; jaw: number; chin: number; cheek: number; brow: number; nose: number; lips: number; eye: number };
export type Look = {
  name: 'man' | 'woman';
  /** How tall, in 1.80 m. */
  size: number;
  /** How far aside the shoulder's joint is. */
  shoulder: number;
  /** Sections of the jacket over the body, of a sleeve and of a trouser leg about their own middle. */
  trunk: Section[];
  sleeve: Section[];
  leg: Section[];
  /** Neck, shoulders' mass, hands' and feet's size, in the man's. */
  neck: number;
  mass: number;
  hand: number;
  foot: number;
  face: Face;
  colors: { skin: Rgb; lips: Rgb; hair: Rgb; brow: Rgb; iris: Rgb };
};

const C = {
  jacket: hex('#757a54'),
  jacketSeam: hex('#5d6143'),
  trousers: hex('#6a6e4c'),
  trousersSeam: hex('#54573c'),
  tee: hex('#23251f'),
  vest: hex('#3b3e36'),
  vestEdge: hex('#272923'),
  pouch: hex('#4a4d42'),
  pouchFlap: hex('#565a4c'),
  pack: hex('#50543d'),
  packFlap: hex('#5d6147'),
  strap: hex('#2a2c27'),
  boot: hex('#352d27'),
  toeCap: hex('#2d2621'),
  sole: hex('#1c1917'),
  lace: hex('#15130f'),
  glove: hex('#34362f'),
  metal: hex('#4d5358'),
  steel: hex('#8b9196'),
  black: hex('#202226'),
  screen: hex('#86d0b4'),
  patch: hex('#1f2c4d'),
  gold: hex('#c9a857'),
  white: hex('#e9e2d6'),
  pupil: hex('#14100e'),
  cap: hex('#666b49'),
  capBand: hex('#5b6041'),
  capSeam: hex('#4f5338'),
};

const ARM_OUT = 42 * RAD;
const LEG_OUT = 5 * RAD;
const FINGERS_IN = 14 * RAD;
const HEAD_GROWN = 0;

// ------------------------------------------------------------------------------------------ the two

// (Their clothes over them: breadths, depths and girths are ANSUR II's for a fit man of 1.78 m and a fit woman of 1.66 m,
// and a centimetre or so of cloth; hers in shares of her height.)
const MAN: Look = {
  name: 'man',
  size: 1,
  // (A centimetre broader than the average man: his arms swing clear of his vest.)
  shoulder: 0.187,
  trunk: [[0.83, 0.188, 0.118, 0.137, 2.25], [0.87, 0.189, 0.118, 0.138, 2.25], [0.93, 0.186, 0.117, 0.133, 2.25], [1, 0.172, 0.116, 0.117, 2.25], [1.07, 0.16, 0.115, 0.105, 2.25], [1.14, 0.159, 0.117, 0.105, 2.3], [1.22, 0.166, 0.124, 0.115, 2.4], [1.3, 0.173, 0.129, 0.124, 2.4], [1.37, 0.172, 0.125, 0.127, 2.3], [1.43, 0.152, 0.104, 0.119, 2.15], [1.47, 0.12, 0.082, 0.104, 2], [1.505, 0.086, 0.066, 0.084, 2], [1.54, 0.062, 0.054, 0.066, 2]],
  sleeve: [[1.45, 0.048, 0.052, 0.054], [1.4, 0.06, 0.061, 0.063], [1.34, 0.061, 0.06, 0.062], [1.26, 0.057, 0.058, 0.057], [1.18, 0.052, 0.052, 0.055], [1.12, 0.053, 0.051, 0.054], [1.06, 0.053, 0.051, 0.05], [0.98, 0.046, 0.046, 0.045], [0.925, 0.041, 0.043, 0.042], [0.89, 0.042, 0.044, 0.043]],
  leg: [[0.96, 0.1, 0.103, 0.118], [0.88, 0.104, 0.106, 0.117], [0.8, 0.1, 0.104, 0.106], [0.7, 0.09, 0.096, 0.093], [0.6, 0.077, 0.083, 0.079], [0.53, 0.07, 0.077, 0.069], [0.46, 0.066, 0.067, 0.073], [0.38, 0.069, 0.062, 0.083], [0.3, 0.063, 0.057, 0.076], [0.262, 0.061, 0.06, 0.073], [0.225, 0.06, 0.061, 0.076], [0.198, 0.05, 0.05, 0.068]],
  neck: 1,
  mass: 1,
  hand: 1,
  foot: 1,
  face: { width: 1, jaw: 1, chin: 1, cheek: 1, brow: 1, nose: 1, lips: 1, eye: 1 },
  colors: { skin: hex('#cf9d7b'), lips: hex('#b87f69'), hair: hex('#3d2c21'), brow: hex('#33241b'), iris: hex('#4a3a26') },
};

const WOMAN: Look = {
  name: 'woman',
  size: 1.69 / 1.8,
  shoulder: 0.168,
  trunk: [[0.83, 0.201, 0.117, 0.15, 2.2], [0.87, 0.203, 0.117, 0.151, 2.2], [0.93, 0.195, 0.114, 0.142, 2.2], [1, 0.171, 0.108, 0.12, 2.2], [1.07, 0.149, 0.103, 0.1, 2.2], [1.13, 0.142, 0.104, 0.094, 2.2], [1.2, 0.146, 0.114, 0.1, 2.2], [1.265, 0.153, 0.133, 0.107, 2.2], [1.31, 0.156, 0.137, 0.111, 2.2], [1.36, 0.155, 0.12, 0.113, 2.2], [1.42, 0.14, 0.095, 0.108, 2.1], [1.46, 0.112, 0.076, 0.095, 2], [1.5, 0.077, 0.06, 0.075, 2], [1.54, 0.052, 0.047, 0.056, 2]],
  sleeve: [[1.45, 0.041, 0.045, 0.047], [1.4, 0.051, 0.052, 0.054], [1.34, 0.052, 0.051, 0.053], [1.26, 0.049, 0.05, 0.049], [1.18, 0.045, 0.045, 0.048], [1.12, 0.046, 0.044, 0.047], [1.06, 0.046, 0.044, 0.043], [0.98, 0.041, 0.041, 0.04], [0.925, 0.037, 0.039, 0.038], [0.89, 0.038, 0.04, 0.039]],
  leg: [[0.96, 0.108, 0.101, 0.126], [0.88, 0.111, 0.104, 0.124], [0.8, 0.105, 0.102, 0.111], [0.7, 0.092, 0.094, 0.094], [0.6, 0.077, 0.08, 0.078], [0.53, 0.068, 0.074, 0.067], [0.46, 0.064, 0.064, 0.071], [0.38, 0.067, 0.059, 0.081], [0.3, 0.06, 0.054, 0.072], [0.262, 0.059, 0.058, 0.071], [0.225, 0.058, 0.06, 0.075], [0.198, 0.049, 0.049, 0.067]],
  neck: 0.88,
  mass: 0.84,
  hand: 0.96,
  foot: 0.95,
  face: { width: 0.99, jaw: 0.87, chin: 0.84, cheek: 1.04, brow: 0.45, nose: 0.86, lips: 1.18, eye: 1.12 },
  colors: { skin: hex('#dcab8a'), lips: hex('#c27e6e'), hair: hex('#7a4b2e'), brow: hex('#553423'), iris: hex('#3f5a3c') },
};
export const LOOKS = { man: MAN, woman: WOMAN };

// ------------------------------------------------------------------------------------------ where everything is

/** Someone's joints, straight; and as sculpted, limbs apart. */
function skeleton(look: Look) {
  const x = look.shoulder;
  const arm = (b: 'UpperArm' | 'LowerArm' | 'Hand' | 'Thumb' | 'Fingers' | 'Fingertips'): V3 => [REFERENCE[b][0] - REFERENCE.UpperArm[0] + x, REFERENCE[b][1], REFERENCE[b][2]];
  const straight = { ...REFERENCE, UpperArm: arm('UpperArm'), LowerArm: arm('LowerArm'), Hand: arm('Hand'), Thumb: arm('Thumb'), Fingers: arm('Fingers'), Fingertips: arm('Fingertips') };
  const shoulder = straight.UpperArm;
  const hip = straight.UpperLeg;
  const armed = (p: V3) => add(turn(turnZ(ARM_OUT), sub(p, shoulder)), shoulder);
  const legged = (p: V3) => add(turn(turnZ(LEG_OUT), sub(p, hip)), hip);
  // (The feet stay flat: moved out, not turned.)
  const footBy = sub(legged(straight.Foot), straight.Foot);
  const made = {
    ...straight,
    LowerArm: armed(straight.LowerArm),
    Hand: armed(straight.Hand),
    Thumb: armed(straight.Thumb),
    Fingers: armed(straight.Fingers),
    Fingertips: armed(straight.Fingertips),
    LowerLeg: legged(straight.LowerLeg),
    Foot: add(straight.Foot, footBy),
    Toes: add(straight.Toes, footBy),
  };
  return { straight, made, joints: jointsOf(made) as Joints, shoulder, hip };
}

type Carry = [number, number][];
/** What a corner is carried by, and how it is painted: one colour, or a second past a crisp edge (under 0). */
type Dress = { bones: (p: V3) => Carry; paint: (p: V3, out: V3) => { a: Rgb; b?: Rgb; edge?: number }; gloss: number };

/** How much of what a surface's mesh asks to keep is kept: half of what he had at first, which nobody can see in the game (docs/CHARACTER_PLAN.md, "Light files"). */
const LIGHT = 0.36;
const EXTRA = ['HalfShoulder', 'HalfElbow', 'ForearmTwist', 'HalfHip', 'HalfKnee'] as const;
const extraNames = [...(['left', 'right'] as const).flatMap((s) => EXTRA.map((e) => `${s}${e}`)), 'pack', 'hair1', 'hair2'];
const extraAt = (name: string) => BONES.length + extraNames.indexOf(name);
const own = (e: (typeof EXTRA)[number], side: 0 | 1) => extraAt(`${side ? 'right' : 'left'}${e}`);

/** Sculpts someone: their parts, their joints. `fine`: how fine the mesh is (1: the game's). */
export function sculpt(look: Look, fine = 1): { parts: Part[]; joints: Joints; extra: ExtraJoint[] } {
  const { straight, made, joints, shoulder, hip } = skeleton(look);
  const f = look.face;
  const arm = (field: Field) => put(field, turnZ(ARM_OUT), shoulder);
  const leg = (field: Field) => put(field, turnZ(LEG_OUT), hip);
  const armed = (p: V3) => add(turn(turnZ(ARM_OUT), sub(p, shoulder)), shoulder);
  const legged = (p: V3) => add(turn(turnZ(LEG_OUT), sub(p, hip)), hip);
  /** A place of the sculpted arm or leg, straight again. */
  const unarmed = (p: V3) => add(turn(turnZ(-ARM_OUT), sub(p, shoulder)), shoulder);
  const unlegged = (p: V3) => add(turn(turnZ(-LEG_OUT), sub(p, hip)), hip);
  const left = (p: V3): V3 => [Math.abs(p[0]), p[1], p[2]];
  const sideOf = (p: V3) => (p[0] < 0 ? 1 : 0) as 0 | 1;

  // ---------------------------------------------------------------------------------------- what carries what

  const TRUNK: [number, BoneName][] = [[0.97, 'hips'], [1.1, 'spine'], [1.23, 'chest'], [1.38, 'upperChest']];
  const trunk = (y: number): Carry => {
    for (let i = 1; i < TRUNK.length; i++) {
      const [y0, a] = TRUNK[i - 1]!;
      const [y1, b] = TRUNK[i]!;
      if (y <= y0) return [[BONE[a], 1]];
      if (y < y1) {
        const t = ease((y - y0) / (y1 - y0));
        return [[BONE[a], 1 - t], [BONE[b], t]];
      }
    }
    return [[BONE.upperChest, 1]];
  };
  const share = (list: Carry, k: number): Carry => list.map(([b, w]) => [b, w * k]);
  /** Between two, over `t` 0 to 1, by what is halfway. */
  const through = (a: Carry, middle: number, b: Carry, t: number): Carry => (t <= 0 ? a : t >= 1 ? b : t < 0.5 ? [...share(a, 1 - 2 * t), [middle, 2 * t]] : [[middle, 2 - 2 * t], ...share(b, 2 * t - 1)]);
  const sleeved = (p: V3): Carry => {
    const side = sideOf(p);
    const s = unarmed(left(p));
    const elbow = straight.LowerArm[1];
    const bent = (elbow + 0.055 - s[1]) / 0.11;
    const fore = clamp((elbow - 0.06 - s[1]) / 0.16, 0, 1);
    return through([[sided('UpperArm', side), 1]], own('HalfElbow', side), [[sided('LowerArm', side), 1 - fore], [own('ForearmTwist', side), fore]], bent);
  };
  /** The trunk and the shoulder's own blade, then the arm. */
  const jacketed = (p: V3): Carry => {
    const side = sideOf(p);
    const q = left(p);
    const blade = ease((q[0] - 0.05) / 0.1) * ease((q[1] - 1.33) / 0.1) * 0.85;
    const body: Carry = [...share(trunk(p[1]), 1 - blade), [sided('Shoulder', side), blade]];
    // How far along the arm.
    const s = unarmed(q);
    const t = (shoulder[1] - s[1] + 0.035) / 0.115;
    const outside = ease((q[0] - (look.shoulder - 0.075)) / 0.05) * ease((0.125 - Math.hypot(s[0] - shoulder[0], s[2] - shoulder[2]) + 0.03 * clamp(1 - t, 0, 1)) / 0.04);
    return t <= 0 || outside <= 0 ? body : through(body, own('HalfShoulder', side), sleeved(p), Math.min(1, t) * outside);
  };
  const trousered = (p: V3): Carry => {
    const side = sideOf(p);
    const q = left(p);
    const s = unlegged(q);
    const t = (hip[1] + 0.02 - s[1]) / 0.15;
    const near = ease(q[0] / 0.045 + 0.1);
    const bent = (straight.LowerLeg[1] + 0.075 - s[1]) / 0.15;
    const below = through([[sided('UpperLeg', side), 1]], own('HalfKnee', side), [[sided('LowerLeg', side), 1]], bent);
    return s[1] > 0.7 ? through([[BONE.hips, 1]], own('HalfHip', side), below, t * mix(near, 1, clamp((0.83 - s[1]) / 0.08, 0, 1))) : below;
  };
  const booted = (p: V3): Carry => {
    const side = sideOf(p);
    const ankle = ease((p[1] - 0.085) / 0.075);
    const toes = ease((p[2] - 0.13) / 0.05);
    return [[sided('LowerLeg', side), ankle], [sided('Foot', side), (1 - ankle) * (1 - toes)], [sided('Toes', side), (1 - ankle) * toes]];
  };
  const handed = (p: V3): Carry => {
    const side = sideOf(p);
    const s = unarmed(left(p));
    const wrist = ease((straight.Hand[1] + 0.025 - s[1]) / 0.04);
    const thumb = ease((s[2] - 0.004) / 0.014) * ease((0.866 - s[1]) / 0.02);
    const fingers = ease((straight.Fingers[1] + 0.009 - s[1]) / 0.018) * (1 - thumb);
    const tips = ease((straight.Fingertips[1] + 0.007 - s[1]) / 0.014);
    return [[own('ForearmTwist', side), 1 - wrist], [sided('Hand', side), wrist * (1 - fingers - thumb)], [sided('Thumb', side), wrist * thumb], [sided('Fingers', side), fingers * (1 - tips)], [sided('Fingertips', side), fingers * tips]];
  };
  const headed = (p: V3): Carry => {
    // The neck bends between the collar and the jaw.
    const y = p[1] - clamp((p[2] - 0.02) * 0.5, -0.03, 0.03);
    const chest = 1 - ease((y - 1.475) / 0.05);
    const head = ease((y - 1.535) / 0.05);
    return [[BONE.upperChest, chest], [BONE.neck, (1 - chest) * (1 - head)], [BONE.head, (1 - chest) * head]];
  };
  const only = (bone: number) => (): Carry => [[bone, 1]];
  /** Over a shoulder: partly with its blade. */
  const slung = (p: V3): Carry => {
    const b = ease((left(p)[0] - 0.06) / 0.05) * ease((p[1] - 1.4) / 0.06) * 0.55;
    return [...share(trunk(p[1]), 1 - b), [sided('Shoulder', sideOf(p)), b]];
  };

  // ---------------------------------------------------------------------------------------- making parts

  const parts: Part[] = [];
  /** What keeps light from a place. */
  const solid: Field[] = [];
  const part = (name: string, shells: Shell[], dress: Dress) => {
    const p: Part = { name, vertices: [], triangles: [] };
    for (const one of shells) {
      const first = p.vertices.length;
      const { edges, ...s } = cutAlong(one, (at, out) => clamp(dress.paint(at, out).edge ?? 1, -1, 1));
      s.at.forEach((at, i) => {
        const { a, b = a } = dress.paint(at, s.out[i]!);
        p.vertices.push({ at, out: s.out[i]!, a, b, edge: edges[i]!, dark: 0, gloss: dress.gloss, bones: dress.bones(at) });
      });
      for (const t of s.triangles) p.triangles.push(t + first);
    }
    parts.push(p);
  };
  const shell = (field: Field, lo: V3, hi: V3, cell: number, kept = 0.28, keep?: (p: V3) => number): Shell => {
    const s = simplified(mesh(field, lo, hi, cell / fine), kept * LIGHT, keep);
    return evened({ ...s, out: s.at.map((p) => outward(field, p, Math.min(0.005, cell * 0.5))) }, cell > 0.0055 ? 4 : 2);
  };
  const plain = (a: Rgb) => () => ({ a });

  // ---------------------------------------------------------------------------------------- the jacket

  const k = look.mass;
  const nk = look.neck;
  const trunkField = loft(look.trunk, 0.008);
  const slopes = both(melt(0.03, chain([[0.03 * nk, 1.565, -0.04, 0.03 * nk], [0.075 * nk, 1.505, -0.04, 0.034 * k], [look.shoulder - 0.05, 1.455, -0.032, 0.036 * k]], 0.03), cone([look.shoulder - 0.05, 1.44, -0.027], [look.shoulder - 0.004, 1.421, -0.024], 0.045 * k, 0.051 * k)));
  const sleeve = loft(look.sleeve.map(([y, s, a, b]) => [y, s, a, b, 2, look.shoulder, shoulder[2]] as Section), 0.006);
  const [ex0, ey0, ez0] = straight.LowerArm;
  const atElbow = (x: number, y: number, z: number): V3 => [ex0 + x, ey0 + y, ez0 + z];
  /** Cloth bunched in the crook of the elbow, hanging at its back, drawn from the armpit. */
  const sleeveFolds = both(
    arm(
      sum(
        fold(atElbow(-0.05, 0.05, 0.01), atElbow(0.04, 0.02, 0.05), 0.02, 0.011, [0, -0.012, 0.02]),
        fold(atElbow(-0.05, -0.015, 0), atElbow(0.045, -0.03, 0.045), 0.02, 0.011, [0, 0.01, 0.02]),
        fold(atElbow(-0.04, 0.02, -0.045), atElbow(0.045, -0.01, -0.045), 0.022, 0.01, [0, -0.012, -0.01]),
        fold(atElbow(0.02, -0.16, 0.045), atElbow(0.04, -0.06, -0.03), 0.02, 0.009),
        fold(atElbow(-0.04, -0.19, -0.02), atElbow(0.03, -0.17, 0.05), 0.018, 0.009, [0.01, -0.01, 0.01]),
        fold(atElbow(0.05, 0.22, 0.03), atElbow(0.01, 0.1, 0.055), 0.022, 0.009),
        fold(atElbow(0.045, 0.2, -0.04), atElbow(0.02, 0.08, -0.055), 0.022, 0.009),
      ),
    ),
  );
  const skirtFolds = both(sum(fold([0.1, 0.84, 0.11], [0.06, 0.97, 0.11], 0.025, 0.007), fold([0.15, 0.84, 0.07], [0.15, 0.95, 0.08], 0.025, 0.007), fold([0.17, 0.84, -0.04], [0.16, 0.96, -0.04], 0.028, 0.007), fold([0.09, 0.84, -0.13], [0.07, 0.96, -0.12], 0.028, 0.007)));
  const jacketBody = pushed(melt(0.035, trunkField, slopes, both(arm(sleeve))), sum(sleeveFolds, skirtFolds));
  // Open at the neck.
  const neckHole = cone([0, 1.505, 0.008], [0, 1.62, 0.02], 0.055 * nk, 0.08 * nk);
  const throat = cone([0, 1.5, 0.06], [0, 1.44, 0.14], 0.02, 0.034);
  const jacket = less(0.006, jacketBody, neckHole, throat);
  solid.push(jacket);
  part('jacket', [shell(jacket, [-0.72, 0.82, -0.2], [0.72, 1.56, 0.2], 0.0105, 0.28)], {
    bones: jacketed,
    gloss: CLOTH,
    paint: (p) => {
      // (Its cuffs, turned up.)
      const s = unarmed(left(p));
      return { a: C.jacket, b: C.jacketSeam, edge: (left(p)[0] > look.shoulder + 0.1 ? s[1] - 0.932 : 1) / 0.03 };
    },
  });
  // The collar: two wings folded over, open at the throat; a black T-shirt in it.
  const collarAt = (y: number) => along([[1.43, 0.112], [1.465, 0.102], [1.5, 0.087], [1.53, 0.075], [1.552, 0.0705]], y, 1);
  const collar: Field = (x, y, z) => {
    // Round the neck's own line, which leans ahead going up.
    const cz = -0.024 + (y - 1.5) * 0.18;
    const ax2 = Math.abs(x);
    const r = Math.hypot(x, (z - cz) * 0.93);
    const R = collarAt(y) * nk;
    const front = clamp((z + 0.02) / 0.09, 0, 1);
    // Standing, then folded over it, wider below.
    const stands = Math.abs(r - R + 0.004) - 0.0042;
    const folds = Math.abs(r - R - 0.005 - Math.max(0, 1.53 - y) * 0.28) - 0.0046;
    const up = y - 1.556 + front * 0.034;
    const down = 1.497 - front * 0.052 - y;
    const open = 0.008 + Math.max(0, 1.535 - y) * 0.34 - ax2;
    const inFront = z > cz ? open : -1;
    return furthest(0.005, Math.min(stands, folds), up, down, inFront) * 0.85;
  };
  solid.push(collar);
  part('jacket', [shell(collar, [-0.14, 1.42, -0.14], [0.14, 1.575, 0.13], 0.0048, 0.22)], { bones: (p) => [[BONE.upperChest, 1 - ease((p[1] - 1.5) / 0.06) * 0.3], [BONE.neck, ease((p[1] - 1.5) / 0.06) * 0.3]], gloss: CLOTH, paint: plain(C.jacket) });
  const tee = less(0.003, melt(0.012, cone([0, 1.38, 0.004], [0, 1.47, 0], 0.085 * nk, 0.064 * nk), cone([0, 1.47, -0.004], [0, 1.49, -0.008], 0.064 * nk, 0.058 * nk)), half([0, 1.474, 0.06], [0, 1, 0.55]));
  part('jacket', [shell(tee, [-0.09, 1.4, -0.09], [0.09, 1.54, 0.1], 0.007)], { bones: only(BONE.upperChest), gloss: CLOTH, paint: plain(C.tee) });

  // ---------------------------------------------------------------------------------------- trousers

  const [kx, ky] = straight.LowerLeg;
  const trouserLeg = loft(look.leg.map(([y, s, a, b]) => [y, s, a, b, 2.1, hip[0], -0.002] as Section), 0.008);
  const legFolds = leg(
    sum(
      // Behind the knee, over it, and under it.
      fold([kx - 0.06, ky + 0.06, -0.04], [kx + 0.06, ky + 0.035, -0.04], 0.024, 0.013, [0, -0.025, -0.02]),
      fold([kx - 0.06, ky - 0.035, -0.045], [kx + 0.06, ky - 0.01, -0.045], 0.024, 0.012, [0, 0.02, -0.02]),
      fold([kx - 0.06, ky + 0.1, 0.03], [kx + 0.035, ky + 0.065, 0.07], 0.022, 0.01, [0, -0.012, 0.01]),
      fold([kx + 0.06, ky - 0.045, 0.03], [kx - 0.03, ky - 0.085, 0.06], 0.022, 0.011, [0, -0.012, 0.012]),
      fold([kx - 0.055, ky - 0.1, 0.02], [kx + 0.03, ky - 0.15, 0.055], 0.02, 0.008, [0, -0.01, 0.01]),
      fold([kx + 0.065, 0.36, -0.01], [kx - 0.02, 0.3, 0.06], 0.024, 0.01),
      // Bloused over the boots.
      fold([kx - 0.06, 0.293, 0.02], [kx + 0.055, 0.265, 0.04], 0.02, 0.014, [0, -0.014, 0.025]),
      fold([kx - 0.05, 0.285, -0.05], [kx + 0.06, 0.265, -0.045], 0.022, 0.013, [0, -0.012, -0.02]),
      fold([kx - 0.06, 0.24, 0.02], [kx + 0.06, 0.232, 0.03], 0.018, 0.011, [0, -0.006, 0.03]),
      // Drawn from the crotch.
      fold([0.02, 0.82, 0.08], [0.15, 0.9, 0.085], 0.026, 0.011, [0, -0.014, 0.01]),
      fold([0.015, 0.77, 0.065], [0.12, 0.83, 0.09], 0.026, 0.01, [0, -0.012, 0.01]),
      fold([0.02, 0.8, -0.085], [0.15, 0.86, -0.09], 0.028, 0.012, [0, -0.02, -0.01]),
      fold([0.03, 0.74, -0.075], [0.13, 0.79, -0.085], 0.026, 0.009, [0, -0.015, -0.01]),
    ),
  );
  const hipsWide = along(look.trunk, 0.9, 1) / 0.18;
  const hipsDeep = along(look.trunk, 0.9, 3) / 0.136;
  const seat = loft(([[0.82, 0.13, 0.09, 0.1], [0.86, 0.168, 0.11, 0.128], [0.93, 0.172, 0.112, 0.126], [1.01, 0.162, 0.108, 0.112]] as const).map(([y, s, a, b]): Section => [y, s * hipsWide, a, b * hipsDeep, 2.2]), 0.02);
  const trousers = melt(0.03, seat, both(pushed(leg(trouserLeg), legFolds)));
  solid.push(trousers);
  part('trousers', [shell(trousers, [-0.26, 0.15, -0.2], [0.26, 0.99, 0.18], 0.0115, 0.33, (p) => (p[1] < 0.285 ? 8 : 1))], { bones: trousered, gloss: CLOTH, paint: plain(C.trousers) });
  // Cargo pockets, with their flaps, on the outside of each thigh.
  const pocketAt = legged([hip[0] + along(look.leg, 0.67, 1) + 0.004, 0.675, 0.004]);
  const pocketTilt = turnZ(LEG_OUT + 6 * RAD);
  for (const side of [0, 1] as const)
    for (const [s, color] of [[block(pocketAt, [0.013, 0.082, 0.066], 0.007, pocketTilt), C.trousers], [block(add(pocketAt, turn(pocketTilt, [0.004, 0.06, 0])), [0.0135, 0.027, 0.069], 0.005, pocketTilt), C.trousersSeam]] as const)
      part('trousers', [side ? flipped(s) : s], { bones: only(sided('UpperLeg', side)), gloss: CLOTH, paint: plain(color) });

  // ---------------------------------------------------------------------------------------- boots

  const [ax, , az] = made.Foot;
  const w = look.foot;
  // As combat boots are: the outline from the side read off the owner's photograph (2026-12-08), in shares of its length. A low toe box, hardly rising; the instep curving up from it; a shaft a
  // third as deep as the boot is long, over its back half; the heel round behind it, in quickly over that, then straight up. The sole thin under the toes, thicker at the heel, a block of its own.
  /** A boot's outline about the ankle, `z` ahead (31 cm long): half as wide as this, as high as that, its middle this far in. */
  const BACK = -0.079;
  const LONG = 0.955;
  const wide = (z: number) => along([[BACK, 0.015], [-0.072, 0.025], [-0.06, 0.031], [-0.042, 0.034], [0, 0.034], [0.05, 0.036], [0.1, 0.043], [0.145, 0.047], [0.18, 0.045], [0.205, 0.038], [0.22, 0.027], [0.23, 0.013]], z, 1);
  const high = (z: number) => along([[BACK, 0.045], [-0.068, 0.065], [-0.05, 0.085], [0, 0.13], [0.03, 0.155], [0.045, 0.151], [0.055, 0.14], [0.07, 0.124], [0.086, 0.111], [0.109, 0.094], [0.135, 0.079], [0.161, 0.0705], [0.184, 0.0695], [0.2, 0.0675], [0.213, 0.063], [0.223, 0.056], [0.23, 0.046]], z, 1);
  const inward = (z: number) => along([[-0.08, 0], [0.05, 0.001], [0.14, 0.003], [0.23, -0.008]], z, 1);
  const vamp: Field = (x, y, z) => {
    const zz = clamp((z - az) / LONG, BACK, 0.23);
    const r = wide(zz) * w;
    const h = high(zz);
    const dx = Math.abs(x - ax - inward(zz)) / r;
    const dy = y > 0.026 ? (y - 0.026) / (h - 0.026) : 0;
    return Math.max(((dx ** 2.5 + dy ** 2.5) ** (1 / 2.5) - 1) * Math.min(r, h - 0.02) * 0.8, z - az - 0.23 * LONG, az + BACK * LONG - z);
  };
  const shaft = loft(([[0.025, 0.031, 0.04, 0.073], [0.046, 0.034, 0.042, 0.077], [0.06, 0.035, 0.043, 0.0765], [0.075, 0.0355, 0.044, 0.0735], [0.09, 0.0355, 0.044, 0.068], [0.105, 0.036, 0.044, 0.0635], [0.125, 0.037, 0.043, 0.0605], [0.155, 0.039, 0.041, 0.061], [0.185, 0.042, 0.04, 0.0645], [0.215, 0.042, 0.038, 0.063]] as const).map(([y, side, ahead, behind]): Section => [y, side * w, ahead, behind, 2.15, ax - Math.max(0, y - 0.13) * 0.04, az]), 0.005);
  const boot = both(melt(0.01, vamp, shaft));
  solid.push(boot);
  part('boots', [shell(less(0.002, boot, half([0, 0.022, 0], [0, 1, 0])), [-0.22, 0.012, -0.13], [0.22, 0.225, 0.25], 0.0062, 0.2)], { bones: booted, gloss: LEATHER, paint: (p) => ({ a: C.boot, b: C.toeCap, edge: (az + 0.157 - p[2] - (left(p)[0] - ax) ** 2 * 6) / 0.03 }) });
  // Laces from the toe box up the front, over their tongue.
  const laid = (from: V3, way: V3): V3 => {
    let p = from;
    for (let i = 0; i < 400 && boot(p[0], p[1], p[2]) > 0; i++) p = add(p, way, 0.0007);
    return p;
  };
  // (Each on the line from over the instep towards the ankle's middle.)
  const laces = Array.from({ length: 9 }, (_, i) => {
    const t = (24 + i * 8.6) * RAD;
    const out: V3 = [0, Math.sin(t), Math.cos(t)];
    const inner: V3 = [ax, 0.075 + i * 0.0075, az + 0.045 - i * 0.004];
    return laid(add(inner, out, 0.16), [0, -out[1], -out[2]]);
  });
  laces.forEach((at, i) => {
    const [low, up] = [laces[Math.max(0, i - 1)]!, laces[Math.min(laces.length - 1, i + 1)]!];
    const back = Math.atan2(low[2] - up[2], up[1] - low[1]);
    const one = block(at, [0.0155, 0.0032, 0.0035], 0.0015, times(turnX(-back), turnZ(i % 2 ? 0.16 : -0.16)));
    for (const s of [one, flipped(one)]) part('boots', [s], { bones: booted, gloss: CLOTH, paint: plain(C.lace) });
  });
  const sole = both((x, y, z) => {
    const zz = clamp((z - az) / LONG, BACK, 0.23);
    const d = z - az;
    const side = Math.abs(x - ax - inward(zz)) - (wide(zz) + 0.0045) * w;
    const end = Math.max(d - 0.235 * LONG, (BACK - 0.003) * LONG - d);
    // Its top: up from the toes to the heel. Under it: the heel's block, rounded behind; an arch; the toes rising.
    const top = along([[-0.09, 0.043], [-0.04, 0.042], [0, 0.036], [0.05, 0.029], [0.12, 0.026], [0.18, 0.027], [0.225, 0.03]], d, 1);
    const under = along([[-0.084, 0.007], [-0.07, 0.001], [-0.063, 0], [-0.018, 0], [-0.012, 0.009], [0.012, 0.011], [0.05, 0.001], [0.06, 0], [0.15, 0], [0.185, 0.003], [0.21, 0.009], [0.225, 0.015]], d, 1);
    return furthest(0.004, side, end, (y - top) * 0.95, (under - y) * 0.85);
  });
  part('boots', [shell(sole, [-0.22, -0.01, -0.13], [0.22, 0.054, 0.25], 0.0062, 0.4)], { bones: booted, gloss: CLOTH, paint: plain(C.sole) });

  // ---------------------------------------------------------------------------------------- hands

  const H = straight.Hand;
  const h = look.hand;
  const atHand = (x: number, y: number, z: number): V3 => [H[0] + x * h, H[1] + y * h, H[2] + z * h];
  /** A finger hanging from its knuckle, curling towards the palm (his right). */
  const finger = (z: number, y: number, long: number, r: number, curl: number): Field => {
    let p = atHand(0.002, y, z);
    const points: [number, number, number, number][] = [[...p, r * h]];
    let bend = FINGERS_IN;
    [0.44, 0.31, 0.25].forEach((piece, i) => {
      p = add(p, [-Math.sin(bend) * long * piece * h, -Math.cos(bend) * long * piece * h, 0]);
      points.push([...p, r * h * [0.96, 0.9, 0.8][i]!]);
      bend += curl * [1, 0.8, 0][i]!;
    });
    return chain(points, 0.002);
  };
  const palm = melt(0.016, egg(atHand(0, -0.045, 0.004), [0.0165 * h, 0.05 * h, 0.041 * h]), egg(atHand(0.001, -0.078, 0.002), [0.0145 * h, 0.022 * h, 0.041 * h]), cone(atHand(0, 0.03, 0), atHand(0, -0.02, 0.002), 0.027 * h, 0.023 * h), egg(atHand(-0.009, -0.045, 0.026), [0.013 * h, 0.032 * h, 0.018 * h]));
  const thumb = chain([[...atHand(-0.006, -0.026, 0.026), 0.0135 * h], [...atHand(-0.014, -0.056, 0.046), 0.0115 * h], [...atHand(-0.019, -0.083, 0.054), 0.0105 * h], [...atHand(-0.023, -0.105, 0.055), 0.0085 * h]], 0.003);
  const fingers = melt(0.0015, finger(0.031, -0.086, 0.083, 0.0092, 16 * RAD), finger(0.0105, -0.09, 0.092, 0.0097, 19 * RAD), finger(-0.0105, -0.088, 0.086, 0.0092, 22 * RAD), finger(-0.03, -0.082, 0.067, 0.0082, 25 * RAD));
  const hand = arm(melt(0.006, melt(0.01, palm, thumb), fingers));
  solid.push(both(hand));
  const handMade = shell(hand, [look.shoulder + 0.2, 0.75, -0.1], [look.shoulder + 0.56, 1.07, 0.07], 0.0042, 0.24);
  for (const s of [handMade, flipped(handMade)])
    part('hands', [s], {
      bones: handed,
      gloss: SKIN,
      // Gloves without fingertips.
      paint: (p) => {
        const q = unarmed(left(p));
        const cut = q[2] > H[2] + 0.034 * h && q[1] > H[1] - 0.1 * h ? q[1] - (H[1] - 0.066 * h) : q[1] - (H[1] - 0.108 * h);
        return { a: C.glove, b: look.colors.skin, edge: cut / 0.03 };
      },
    });

  // ---------------------------------------------------------------------------------------- the head

  const X = f.width;
  const neck = melt(0.024, chain([[0, 1.46, -0.04, 0.064 * nk], [0, 1.55, -0.03, 0.0565 * nk], [0, 1.62, -0.02, 0.054 * nk]], 0.02), both(cone([0.016, 1.472, 0.026 * nk], [0.05 * X, 1.635, -0.022], 0.0105 * nk, 0.013 * nk)), egg([0, 1.545, 0.022 * nk], [0.012 * mix(0.6, 1, (nk - 0.8) * 5), 0.018, 0.01 * nk]));
  const skull = melt(0.03, egg([0, 1.714, -0.02], [0.0765 * X, 0.086, 0.0955]), egg([0, 1.694, 0.012], [0.068 * X, 0.074, 0.0715]));
  const jaw = both(
    melt(
      0.03,
      // The cheeks down to the jaw's corner, along the jaw to the chin.
      egg([0.026 * X, 1.645, 0.026], [0.037 * X, 0.054, 0.05]),
      cone([0.053 * X * mix(1, f.jaw, 0.5), 1.645, -0.004], [0.049 * X * f.jaw, 1.618, 0.006], 0.0145, 0.0125),
      cone([0.049 * X * f.jaw, 1.618, 0.006], [0.014 * f.chin, 1.59, 0.065], 0.0125, 0.0135),
      egg([0, 1.59, 0.069], [0.0225 * f.chin, 0.0145, 0.0165]),
    ),
  );
  const cheekbones = both(egg([0.044 * X, 1.666, 0.04], [0.022, 0.016 * f.cheek, 0.026]));
  const browRidge = both(chain([[0.008, 1.705, 0.077, 0.009 + 0.002 * f.brow], [0.034 * X, 1.709, 0.069, 0.0085 + 0.002 * f.brow], [0.057 * X, 1.702, 0.046, 0.01]], 0.012));
  const muzzle = egg([0, 1.625, 0.063], [0.033, 0.029, 0.024]);
  const mask = melt(0.03, skull, jaw, cheekbones, muzzle);
  /** On the face at (x, y): a ball of `r`, its middle `off` m out from the skin. */
  const onFace = (x: number, y: number, off: number, r: number, skin: Field = mask): [number, number, number, number] => {
    let z = 0.13;
    while (z > -0.05 && skin(x, y, z) > 0) z -= 0.0004;
    return [x, y, z + off, r];
  };
  const n = f.nose;
  const nose = melt(0.007, chain([onFace(0, 1.703, -0.0035, 0.0068 * n), onFace(0, 1.682, 0.0045, 0.0068 * n), onFace(0, 1.6585, 0.0125 * mix(1, n, 0.5), 0.0088 * n)], 0.006), both(egg([0.0112 * n, 1.6535, onFace(0.0112, 1.6535, 0.0015, 0)[2]], [0.007 * n, 0.0074, 0.0105])));
  const ear = both(less(0.004, put(egg([0.075 * X, 1.672, -0.018], [0.0075, 0.031, 0.0185]), times(turnY(-20 * RAD), turnX(-10 * RAD)), [0.075 * X, 1.672, -0.018]), egg([0.085 * X, 1.674, -0.012], [0.009, 0.019, 0.0095])));
  const ey = 1.6875;
  const ex = 0.0315 * X;
  const sockets = both(egg([ex, ey + 0.001, 0.088], [0.0185 * f.eye, 0.0105 * f.eye, 0.016]));
  const lids = both(less(0.001, ball([ex, ey, 0.0605], 0.0155), egg([ex + 0.0005, ey - 0.0004, 0.078], [0.0118 * f.eye, 0.0052 * f.eye, 0.02])));
  const lip = f.lips;
  const mouth = melt(0.004, both(chain([onFace(0.0035, 1.626, 0.0016, 0.0027 * lip), onFace(0.0115, 1.6252, 0.0014, 0.0027 * lip), onFace(0.0245, 1.6212, 0, 0.0013)], 0.003)), both(chain([onFace(0, 1.6162, 0.0012, 0.0037 * lip), onFace(0.0105, 1.6168, 0.001, 0.0034 * lip), onFace(0.023, 1.6202, 0, 0.0013)], 0.003)));
  const mouthLine = both(chain([onFace(0, 1.6212, 0.0032, 0.0016), onFace(0.012, 1.6214, 0.0028, 0.0016), onFace(0.0258, 1.6204, 0.0006, 0.0018)], 0.001));
  const face0 = melt(0.012, less(0.016, melt(0.014, mask, browRidge), sockets), nose);
  const face = less(0.002, melt(0.005, melt(0.003, face0, lids), mouth), mouthLine);
  const head = melt(0.02, melt(0.008, face, ear), neck);
  solid.push(head);
  const lipped = swell(mouth, 0.0008);
  const broad = melt(0.05, skull, jaw, muzzle);
  const calmFace = (s: Shell): Shell => ({
    ...s,
    out: s.out.map((o, i) => {
      const [x, y, z] = s.at[i]!;
      const own2 = Math.max(ease((0.03 - Math.hypot(x * 1.3, (y - 1.672) * 0.75)) / 0.014), ease((0.024 - Math.hypot(Math.abs(x) - ex, (y - ey) * 1.4)) / 0.01), ease((0.03 - Math.hypot(x, (y - 1.621) * 2.2)) / 0.01)) * (z > 0.03 ? 1 : 0);
      return y > 1.585 && z > -0.02 ? unit(mix3(outward(broad, s.at[i]!, 0.012), o, mix(0.3, 1, own2))) : o;
    }),
  });
  part('head', [calmFace(shell(head, [-0.1, 1.47, -0.13], [0.1, 1.81, 0.13], 0.0046, 0.4, (p) => (p[2] > 0.045 && p[1] > 1.6 && p[1] < 1.715 ? 8 : 1)))], { bones: headed, gloss: SKIN, paint: (p) => ({ a: look.colors.skin, b: look.colors.lips, edge: (p[2] > 0.06 ? lipped(...p) : 1) / 0.008 }) });
  // The eyes: a ball, the iris painted on it; the lashes' line over it, the brows.
  const eye = shell(common(0.001, ball([ex, ey, 0.0605], 0.0142), half([0, 0, 0.066], [0, 0, -1])), [0, 1.66, 0.055], [0.06, 1.71, 0.08], 0.0026, 0.8);
  for (const side of [0, 1] as const)
    part('head', [side ? flipped(eye) : eye], {
      bones: only(BONE.head),
      gloss: EYE,
      paint: (p) => ({ a: C.white, b: mix3(look.colors.iris, C.pupil, 0.45), edge: (Math.hypot(Math.abs(p[0]) - ex, p[1] - ey - 0.0004) - 0.0052 * Math.min(1.1, f.eye)) / 0.006 }),
    });
  const lash = both(chain([[ex - 0.0125 * f.eye, ey - 0.001, 0.0715, 0.0012], [ex - 0.004, ey + 0.0056 * f.eye, 0.0755, 0.0019], [ex + 0.006, ey + 0.0052 * f.eye, 0.0738, 0.0021 * mix(1, f.eye, 2)], [ex + 0.0145 * f.eye, ey + 0.0004, 0.0655, 0.0013]], 0.001));
  const onBrow = (x: number, y: number, r: number) => onFace(x, y, 0, r, face0);
  const brow = both(chain([onBrow(0.0115, 1.7045, 0.0024 + 0.0011 * f.brow), onBrow(0.026 * X, 1.71, 0.0024 + 0.0009 * f.brow), onBrow(0.043 * X, 1.7095, 0.0019 + 0.0006 * f.brow), onBrow(0.053 * X, 1.704, 0.0012)], 0.002));
  part('head', [shell(lash, [-0.06, 1.67, 0.05], [0.06, 1.7, 0.085], 0.0022, 0.6)], { bones: only(BONE.head), gloss: CLOTH, paint: plain(C.pupil) });
  part('head', [shell(brow, [-0.07, 1.685, 0.03], [0.07, 1.725, 0.1], 0.0026, 0.5)], { bones: only(BONE.head), gloss: HAIR, paint: plain(look.colors.brow) });

  // ---------------------------------------------------------------------------------------- hair and cap

  const hers = look.name === 'woman';
  const nape = common(0.006, half([0, hers ? 1.625 : 1.63, -0.04], [0, -1, 0.35]), half([0, 1.7, hers ? 0 : -0.012], [0, 0.3, 1]));
  const hairline = hers ? melt(0.01, half([0, 1.728, 0], [0, -1, -0.2]), nape) : melt(0.01, half([0, 1.726, 0], [0, -1, -0.25]), nape, both(common(0.004, box([0.07, 1.69, 0.004], [0.03, 0.03, 0.009], 0.003), half([0, 1.66, 0], [0, -1, 0]))));
  const combed: Field = (x, _y, z) => 0.002 * Math.max(0, Math.sin(Math.atan2(x, -z - 0.02) * 17)) ** 3;
  const short = less(0.003, common(0.004, pushed(swell(skull, 0.0075), combed), hairline), swell(ear, 0.0025));
  const hair = hers ? melt(0.006, short, both(chain([onFace(0.053, 1.735, 0, 0.008, face), onFace(0.066, 1.695, 0, 0.0075, face), onFace(0.0655, 1.65, 0.001, 0.0055, face), onFace(0.06, 1.612, 0.002, 0.0026, face)], 0.004)), ball([0, 1.7, -0.118], 0.021)) : short;
  solid.push(hair);
  part('hair', [shell(hair, [-0.1, 1.59, -0.15], [0.1, 1.82, 0.1], 0.0058)], { bones: only(BONE.head), gloss: HAIR, paint: plain(look.colors.hair) });
  if (hers) {
    // Tied behind, through the cap: it hangs and swings.
    const tail = pushed(chain([[0, 1.7, -0.125, 0.013], [0, 1.688, -0.152, 0.024], [0, 1.64, -0.168, 0.027], [0, 1.58, -0.168, 0.022], [0, 1.525, -0.158, 0.012], [0, 1.49, -0.15, 0.0035]], 0.012), (x, y) => 0.0025 * Math.sin(x * 260 + y * 18));
    part('hair', [shell(tail, [-0.05, 1.47, -0.21], [0.05, 1.72, -0.1], 0.006)], { bones: (p) => [[extraAt('hair1'), 1 - ease((1.66 - p[1]) / 0.07)], [extraAt('hair2'), ease((1.66 - p[1]) / 0.07)]], gloss: HAIR, paint: plain(look.colors.hair) });
    part('hair', [block([0, 1.7, -0.13], [0.0165, 0.0165, 0.006], 0.005, turnX(0.5))], { bones: only(BONE.head), gloss: CLOTH, paint: plain(C.strap) });
  }
  // A patrol cap: a soft crown, a stitched band, a curved brim.
  const crown = common(0.008, loft([[1.7, 0.0885 * X, 0.1125, 0.1235, 2.1, 0, -0.018], [1.75, 0.0895 * X, 0.1125, 0.1235, 2.1, 0, -0.018], [1.778, 0.0875 * X, 0.107, 0.1205, 2.2, 0, -0.018], [1.802, 0.081 * X, 0.097, 0.1125, 2.3, 0, -0.018], [1.818, 0.07 * X, 0.083, 0.099, 2.3, 0, -0.018]], 0.014), half([0, 1.7235, 0.06], [0, -1, 0.07]));
  const brim: Field = (x, y, z) => {
    const lies = 1.7335 - 3.2 * x * x - Math.max(0, z - 0.08) * 0.26;
    return furthest(0.004, Math.abs(y - lies) - 0.0038, furthest(0.012, z - 0.163 + 5.6 * x * x, Math.abs(x) - 0.078), 0.05 - z) * 0.8;
  };
  solid.push(crown, brim);
  part('cap', [shell(crown, [-0.11, 1.69, -0.16], [0.11, 1.84, 0.1], 0.0062, 0.25)], { bones: only(BONE.head), gloss: CLOTH, paint: (p) => ({ a: C.cap, b: C.capBand, edge: (p[1] - 1.754 - p[2] * 0.07) / 0.02 }) });
  part('cap', [shell(brim, [-0.085, 1.68, 0.045], [0.085, 1.748, 0.17], 0.0042)], { bones: only(BONE.head), gloss: CLOTH, paint: (_, o) => ({ a: o[1] < -0.2 ? C.capSeam : C.cap }) });

  // ---------------------------------------------------------------------------------------- vest and belt

  const body = melt(0.035, trunkField, slopes);
  /** How far out a surface is from his middle, at a height and an angle (0 ahead, a quarter turn to his left). */
  const reach = (y: number, angle: number, over: Field) => {
    let d = 0.02;
    for (let i = 0; i < 60; i++) {
      const v = over(Math.sin(angle) * d, y, Math.cos(angle) * d);
      if (v > -1e-4) break;
      d += Math.max(0.0008, -v * 0.7);
    }
    return d;
  };
  /** Something flat lying on it: its middle `off` m out. */
  const on = (over: Field, y: number, angle: number, size: V3, off: number, bevel = 0.005, taper = 0): Shell => {
    const d = reach(y, angle, over) + off;
    const back = Math.atan2(reach(y + 0.04, angle, over) - reach(y - 0.04, angle, over), 0.08);
    const beside = (e: number): [number, number] => [Math.sin(angle + e) * reach(y, angle + e, over), Math.cos(angle + e) * reach(y, angle + e, over)];
    const [a, b] = [beside(-0.12), beside(0.12)];
    return block([Math.sin(angle) * d, y, Math.cos(angle) * d], size, bevel, times(turnY(Math.atan2(a[1] - b[1], b[0] - a[0])), turnX(back)), taper);
  };
  const armholes = both(melt(0.02, common(0.01, half([look.shoulder + 0.028, 1.3, 0], [-1, 0, 0]), half([0, 1.2, 0], [0, -1, 0])), arm(cone([shoulder[0] + 0.012, 1.45, shoulder[2]], [shoulder[0] + 0.012, 1.1, shoulder[2]], 0.086 * mix(1, k, 0.6), 0.07)), egg([look.shoulder + 0.02, 1.4, 0.04], [0.075, 0.12, 0.2])));
  const vestNeck = melt(0.02, cone([0, 1.56, -0.02], [0, 1.47, 0.03], 0.088 * nk, 0.076 * nk), cone([0, 1.5, 0.1], [0, 1.39, 0.18], 0.06 * nk, 0.03));
  const vest = less(0.018, common(0.012, swell(jacketBody, 0.018), half([0, 1.035, 0], [0, -1, 0])), armholes, vestNeck);
  solid.push(vest);
  part('vest', [shell(vest, [-0.25, 1.02, -0.2], [0.25, 1.54, 0.2], 0.0088, 0.26)], { bones: slung, gloss: CLOTH, paint: (p) => ({ a: C.vest, b: C.vestEdge, edge: (p[1] - 1.056) / 0.02 }) });
  const gear = (name: string, s: Shell, color: Rgb, y: number, gloss = CLOTH) => part(name, [s], { bones: () => trunk(y), gloss, paint: plain(color) });
  for (const y of [1.09, 1.15, 1.21, 1.27, 1.33]) gear('vest', on(swell(body, 0.019), y, 0, [0.006, 0.031, 0.002], 0.0005, 0.0015), C.vestEdge, y, METAL);
  // Magazine pouches in a row, wider ones towards the sides, ahead of where his arms swing; one above; a radio, its antenna.
  const onVest = swell(body, 0.018);
  for (const a of [-0.62, -0.28, 0.28, 0.62]) {
    gear('vest', on(onVest, 1.118, a, [0.027, 0.06, 0.016], 0.012, 0.005, 0.03), C.pouch, 1.12);
    gear('vest', on(onVest, 1.158, a, [0.028, 0.021, 0.0175], 0.013, 0.004), C.pouchFlap, 1.12);
  }
  for (const a of [1.04, -1.04]) {
    gear('vest', on(onVest, 1.12, a, [0.036, 0.062, 0.02], 0.016, 0.009, 0.04), C.pouch, 1.12);
    gear('vest', on(onVest, 1.162, a, [0.037, 0.022, 0.0215], 0.0165, 0.006), C.pouchFlap, 1.12);
  }
  gear('vest', on(onVest, 1.262, 0.5, [0.034, 0.034, 0.012], 0.009, 0.005), C.pouch, 1.3);
  gear('vest', on(onVest, 1.284, 0.5, [0.0345, 0.013, 0.0135], 0.0095, 0.004), C.pouchFlap, 1.3);
  const radio = on(onVest, 1.3, -0.56, [0.02, 0.047, 0.015], 0.012, 0.005);
  gear('vest', radio, C.black, 1.3, METAL);
  const radioTop = radio.at.reduce((a, p) => (p[1] > a[1] ? p : a));
  gear('vest', block(add(radioTop, [0.006, 0.05, -0.008]), [0.0035, 0.056, 0.0035], 0.002, turnX(0.06)), C.black, 1.35, METAL);
  // The belt, its buckle, its pouches.
  const coat = pushed(trunkField, skirtFolds);
  const belt = less(0.001, common(0.005, swell(coat, 0.0115), box([0, 0.965, 0], [0.4, 0.024, 0.3], 0.005)), swell(coat, -0.02));
  part('belt', [shell(belt, [-0.24, 0.93, -0.18], [0.24, 1, 0.18], 0.0085, 0.25)], { bones: only(BONE.hips), gloss: LEATHER, paint: plain(C.strap) });
  gear('belt', on(coat, 0.965, 0, [0.027, 0.021, 0.005], 0.012, 0.003), C.black, 0.96, METAL);
  for (const a of [1.15, 2.2, -2.2]) gear('belt', on(coat, 0.952, a, [0.036, 0.04, 0.02], 0.02, 0.008, 0.04), C.pouch, 0.96);

  // ---------------------------------------------------------------------------------------- the holster, on his right thigh

  const tilt = times(turnZ(LEG_OUT + 3 * RAD), turnX(-0.06));
  const hx = hip[0] + along(look.leg, 0.76, 1);
  const holstered = (s: Shell, bones: Dress['bones'], color: Rgb, gloss: number) => part('holster', [flipped(s)], { bones, gloss, paint: plain(color) });
  const onThigh = only(sided('UpperLeg', 1));
  holstered(block(legged([hx + 0.018, 0.765, 0.02]), [0.015, 0.082, 0.036], 0.007, tilt, 0.1), onThigh, C.strap, LEATHER);
  holstered(block(legged([hx + 0.02, 0.862, 0.008]), [0.011, 0.034, 0.016], 0.005, times(turnZ(LEG_OUT + 3 * RAD), turnX(0.28))), onThigh, C.black, METAL);
  holstered(block(legged([hx + 0.02, 0.842, 0.03]), [0.0115, 0.013, 0.034], 0.004, tilt), onThigh, C.metal, METAL);
  holstered(block(legged([hx + 0.008, 0.9, 0.012]), [0.004, 0.07, 0.018], 0.002, turnZ(LEG_OUT + 1 * RAD)), only(own('HalfHip', 1)), C.strap, CLOTH);
  const leanLeg = pushed(trouserLeg, put(legFolds, turnZ(-LEG_OUT), hip));
  for (const y of [0.728, 0.8]) {
    const band = leg(common(0.005, swell(leanLeg, 0.011), box([hip[0], y, 0], [0.2, 0.0125, 0.2], 0.004)));
    holstered(shell(band, [0, y - 0.05, -0.14], [0.24, y + 0.05, 0.14], 0.0085, 0.4), onThigh, C.strap, CLOTH);
  }

  // ---------------------------------------------------------------------------------------- the pack: it shakes on its straps

  const packed = only(extraAt('pack'));
  const bz = -reach(1.3, Math.PI, body) - 0.006;
  const pw = hers ? 0.9 : 1;
  const bag = (s: Shell, color: Rgb) => part('pack', [s], { bones: packed, gloss: CLOTH, paint: plain(color) });
  const sack = melt(0.02, box([0, 1.255, bz - 0.068], [0.132 * pw, 0.18, 0.07], 0.035), box([0, 1.19, bz - 0.13], [0.095 * pw, 0.09, 0.03], 0.02));
  solid.push(sack);
  part('pack', [shell(sack, [-0.16, 1.05, bz - 0.19], [0.16, 1.46, bz + 0.02], 0.011, 0.35)], { bones: packed, gloss: CLOTH, paint: (p) => ({ a: C.pack, b: C.packFlap, edge: (p[2] < bz - 0.125 ? 1.232 - p[1] : 1.366 - p[1]) / 0.03 }) });
  for (const s of [-1, 1]) {
    bag(block([s * 0.142 * pw, 1.2, bz - 0.07], [0.022, 0.085, 0.045], 0.012), C.pack);
    bag(block([s * 0.143 * pw, 1.262, bz - 0.07], [0.0235, 0.025, 0.0465], 0.008), C.packFlap);
    bag(block([s * 0.062 * pw, 1.27, bz - 0.141], [0.008, 0.125, 0.004], 0.002, turnX(0.02)), C.strap);
  }
  // A rolled mat under its lid.
  const roll = put(loft([[-0.165 * pw, 0.048, 0.048, 0.048, 2], [0.165 * pw, 0.048, 0.048, 0.048, 2]], 0.012), turnZ(Math.PI / 2), [0, 0, 0], [0, 1.468, bz - 0.06]);
  solid.push(roll);
  part('pack', [shell(roll, [-0.2, 1.41, bz - 0.13], [0.2, 1.53, bz + 0.01], 0.0095, 0.35)], { bones: packed, gloss: CLOTH, paint: plain(C.jacketSeam) });
  // Its straps over his shoulders.
  const straps = both(common(0.007, swell(melt(0.01, swell(jacketBody, 0.003), vest), 0.0075), box([0.098 * mix(1, pw, 0.8), 1.4, 0], [0.021, 0.2, 0.3], 0.007), half([0, 1.26, 0], [0, -1, 0]), melt(0.01, half([0, 1.4, 0], [0, -1, 1.4]), half([0, 1.5, 0.04], [0, 0, -1]))));
  part('pack', [shell(straps, [-0.14, 1.24, -0.2], [0.14, 1.55, 0.2], 0.0062, 0.25)], { bones: slung, gloss: CLOTH, paint: plain(C.strap) });

  // ---------------------------------------------------------------------------------------- patches; the iris code's device

  const armTurn = turnZ(ARM_OUT);
  for (const [r, off, color] of [[0.034, 0.006, C.gold], [0.03, 0.0068, C.patch], [0.0165, 0.0076, C.gold], [0.012, 0.0084, C.patch]] as const) {
    const s = badge(armed([shoulder[0] + along(look.sleeve, 1.33, 1) + off, 1.33, shoulder[2]]), turn(armTurn, [1, 0.04, 0]), r);
    for (const one of [s, flipped(s)]) part('jacket', [one], { bones: sleeved, gloss: CLOTH, paint: plain(color) });
  }
  const wy = 0.985;
  const wx = shoulder[0] + along(look.sleeve, wy, 1);
  const onWrist = (s: Shell[], color: Rgb, gloss: number) => part('gdo', s, { bones: only(own('ForearmTwist', 0)), gloss, paint: plain(color) });
  onWrist([block(armed([wx + 0.009, wy, shoulder[2]]), [0.011, 0.052, 0.033], 0.005, armTurn)], C.black, METAL);
  onWrist([block(armed([wx + 0.0195, wy + 0.024, shoulder[2]]), [0.0022, 0.018, 0.024], 0.001, armTurn)], C.screen, EYE);
  onWrist([0, 1, 2].flatMap((i) => [-1, 0, 1].map((j) => block(armed([wx + 0.0195, wy - 0.01 - i * 0.013, shoulder[2] + j * 0.0155]), [0.0022, 0.0042, 0.0055], 0.001, armTurn))), C.steel, CLOTH);
  for (const y of [wy + 0.03, wy - 0.034]) {
    const c = armed([shoulder[0], y, shoulder[2]]);
    onWrist([shell(arm(common(0.002, swell(sleeve, 0.006), box([shoulder[0], y, shoulder[2]], [0.1, 0.0085, 0.1], 0.002))), add(c, [-0.075, -0.075, -0.075]), add(c, [0.075, 0.075, 0.075]), 0.0075, 0.4)], C.strap, CLOTH);
  }

  // ---------------------------------------------------------------------------------------- creases, size, joints of its own

  // How much of the open air each place sees, along its way out.
  const all = melt(0, ...solid);
  for (const p of parts)
    for (const v of p.vertices) {
      let shut = 0;
      for (const [d, weight] of [[0.012, 0.35], [0.028, 0.3], [0.06, 0.22], [0.11, 0.13]] as const) shut += weight * clamp(1 - Math.max(0, all(v.at[0] + v.out[0] * d, v.at[1] + v.out[1] * d, v.at[2] + v.out[2] * d)) / d, 0, 1);
      v.dark = clamp(shut * 1.25 - 0.12, 0, 1) * (p.name === 'head' ? mix(0.4, 1, ease((1.585 - v.at[1]) / 0.03)) : 1);
    }
  for (const p of parts) calmed(p.vertices.map((v) => v.dark), p.triangles, 3).forEach((d, i) => (p.vertices[i]!.dark = d));
  const headed2 = (p: V3): V3 => {
    const grow = 1 + HEAD_GROWN * ease((p[1] - 1.54) / 0.06);
    return p[1] > 1.54 ? [p[0] * grow, 1.57 + (p[1] - 1.57) * grow, -0.01 + (p[2] + 0.01) * grow] : p;
  };
  for (const p of parts) if (['head', 'hair', 'cap'].includes(p.name)) for (const v of p.vertices) v.at = p.name === 'hair' ? add(headed2([v.at[0], Math.max(1.6, v.at[1]), v.at[2]]), [0, Math.min(0, v.at[1] - 1.6), 0]) : headed2(v.at);
  const sized = (v: V3) => scale(v, look.size);
  for (const p of parts) for (const v of p.vertices) v.at = sized(v.at);
  const extra: ExtraJoint[] = [
    ...([0, 1] as const).flatMap((side): ExtraJoint[] => {
      const s = side ? 'right' : 'left';
      const m = (p: V3): V3 => sized(side ? [-p[0], p[1], p[2]] : p);
      return [
        { name: `${s}HalfShoulder`, parent: `${s}Shoulder`, at: m(shoulder), extras: { half: `${s}UpperArm` } },
        { name: `${s}HalfElbow`, parent: `${s}UpperArm`, at: m(made.LowerArm), extras: { half: `${s}LowerArm` } },
        { name: `${s}ForearmTwist`, parent: `${s}LowerArm`, at: m(made.LowerArm), extras: { twist: `${s}Hand`, share: 0.6 } },
        { name: `${s}HalfHip`, parent: 'hips', at: m(hip), extras: { half: `${s}UpperLeg` } },
        { name: `${s}HalfKnee`, parent: `${s}UpperLeg`, at: m(made.LowerLeg), extras: { half: `${s}LowerLeg` } },
      ];
    }),
    { name: 'pack', parent: 'upperChest', at: sized([0, 1.44, bz + 0.01]), extras: { spring: { stiff: 260, slow: 16, most: 0.12, weight: 0.25, end: sized([0, -0.2, -0.07]) } } },
    { name: 'hair1', parent: 'head', at: sized(headed2([0, 1.7, -0.122])), extras: { spring: { stiff: 26, slow: 4.5, most: 1.2, weight: 1, end: sized([0, -0.09, -0.045]) } } },
    { name: 'hair2', parent: 'hair1', at: sized(headed2([0, 1.645, -0.165])), extras: { spring: { stiff: 18, slow: 4, most: 0.9, weight: 1, end: sized([0, -0.11, 0.01]) } } },
  ];
  return { parts, joints: joints.map(sized), extra };
}
