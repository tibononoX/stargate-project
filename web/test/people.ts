// The game's own characters, read from their files as the page reads them.
import { readFileSync } from 'node:fs';
import type { Figure } from '@stargate/shared';
import { motionOf, setMotion } from '../src/lib/character/anim/motion.ts';
import { modelOf, type Model } from '../src/lib/character/rig/model.ts';

export const fileOf = (who: Figure): ArrayBuffer => {
  const b = readFileSync(new URL(`../src/assets/characters/${who}.glb`, import.meta.url));
  return b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer;
};
const recorded = readFileSync(new URL('../src/assets/characters/motion.bin', import.meta.url));
export const motion = motionOf(recorded.buffer.slice(recorded.byteOffset, recorded.byteOffset + recorded.byteLength) as ArrayBuffer);
setMotion(motion);
export const people: Record<Figure, Model> = { man: modelOf(fileOf('man')), woman: modelOf(fileOf('woman')) };
