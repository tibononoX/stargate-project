// The skeleton every character moves by (docs/CHARACTER_PLAN.md): a person's bones, by the names glTF avatars use (VRM's
// humanoid bones; lib/character/rig/model.ts finds them in other files by theirs). A pose is how far each bone is turned
// from him standing straight, arms down, facing the viewer (x to his left, y up, z ahead), in its parent's turn: so one
// pose suits every model, whatever pose that was made in and however long its limbs are. Pure.
import type { V3 } from './math.ts';

const SIDED = ['Shoulder', 'UpperArm', 'LowerArm', 'Hand', 'Thumb', 'Fingers', 'Fingertips', 'UpperLeg', 'LowerLeg', 'Foot', 'Toes'] as const;
type Sided = (typeof SIDED)[number];
const TRUNK = ['hips', 'spine', 'chest', 'upperChest', 'neck', 'head'] as const;
export type BoneName = (typeof TRUNK)[number] | `${'left' | 'right'}${Sided}`;

/** Every bone, a parent always before its children; his left side's, then his right's. */
export const BONES: readonly BoneName[] = [...TRUNK, ...SIDED.map((b) => `left${b}` as const), ...SIDED.map((b) => `right${b}` as const)];
/** A bone's number. */
export const BONE = Object.fromEntries(BONES.map((b, i) => [b, i])) as Record<BoneName, number>;
/** A limb's bone on a side: 0 his left, 1 his right. */
export const sided = (b: Sided, side: 0 | 1) => BONE[`${side ? 'right' : 'left'}${b}`];

const PARENT: Record<(typeof TRUNK)[number], BoneName | null> & Record<Sided, (typeof TRUNK)[number] | Sided> = {
  hips: null, spine: 'hips', chest: 'spine', upperChest: 'chest', neck: 'upperChest', head: 'neck',
  Shoulder: 'upperChest', UpperArm: 'Shoulder', LowerArm: 'UpperArm', Hand: 'LowerArm', Thumb: 'Hand', Fingers: 'Hand', Fingertips: 'Fingers',
  UpperLeg: 'hips', LowerLeg: 'UpperLeg', Foot: 'LowerLeg', Toes: 'Foot',
};
/** Each bone's parent, by number; the hips': -1. */
export const PARENTS: readonly number[] = BONES.map((b) => {
  const side = b.startsWith('left') ? 'left' : b.startsWith('right') ? 'right' : '';
  const parent = PARENT[(side ? b.slice(side.length) : b) as Sided];
  if (!parent) return -1;
  return BONE[(parent in BONE ? parent : `${side}${parent}`) as BoneName];
});

/**
 * An average man's joints, m, 1.80 m tall with his boots on, standing straight, arms down (ANSUR II's
 * measures of soldiers, and Drillis and Contini's shares of a man's height): the gait is worked out on him (lib/character/anim/), and anyone else by how long their legs are in his.
 */
const REF: Record<(typeof TRUNK)[number] | Sided, V3> = {
  hips: [0, 0.97, 0], spine: [0, 1.07, -0.012], chest: [0, 1.2, -0.02], upperChest: [0, 1.34, -0.025], neck: [0, 1.512, -0.03], head: [0, 1.598, -0.012],
  Shoulder: [0.03, 1.462, -0.01], UpperArm: [0.177, 1.432, -0.024], LowerArm: [0.177, 1.132, -0.024], Hand: [0.177, 0.868, -0.024],
  Thumb: [0.169, 0.84, 0.005], Fingers: [0.177, 0.776, -0.021], Fingertips: [0.177, 0.734, -0.021],
  UpperLeg: [0.092, 0.95, 0], LowerLeg: [0.092, 0.52, 0], Foot: [0.092, 0.095, 0], Toes: [0.092, 0.02, 0.155],
};
export type Joints = readonly V3[];
/** Every joint of someone from the trunk's and his left side's. */
export const jointsOf = (half: Record<(typeof TRUNK)[number] | Sided, V3>): Joints =>
  BONES.map((b) => {
    if (b.startsWith('left')) return half[b.slice(4) as Sided];
    if (!b.startsWith('right')) return half[b as (typeof TRUNK)[number]];
    const [x, y, z] = half[b.slice(5) as Sided];
    return [-x, y, z];
  });
export const REFERENCE: typeof REF = REF;
export const REFERENCE_JOINTS: Joints = jointsOf(REF);
