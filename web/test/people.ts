// The game's own characters, read from their files as the page reads them.
import { readFileSync } from 'node:fs';
import type { Figure } from '@stargate/shared';
import { motionOf, setMotion } from '../src/lib/character/anim/motion.ts';
import { unpacked } from '../src/lib/character/pack.ts';
import { modelOf, type Model } from '../src/lib/character/rig/model.ts';

/** A file as it is sent. */
export const sent = (name: Figure | 'motion'): ArrayBuffer => {
  const b = readFileSync(new URL(`../src/assets/characters/${name}.pack`, import.meta.url));
  return b.buffer.slice(b.byteOffset, b.byteOffset + b.byteLength) as ArrayBuffer;
};
const files = { man: await unpacked(sent('man')), woman: await unpacked(sent('woman')) };
export const fileOf = (who: Figure): ArrayBuffer => files[who];
export const motion = motionOf(await unpacked(sent('motion')));
setMotion(motion);
export const people: Record<Figure, Model> = { man: modelOf(fileOf('man')), woman: modelOf(fileOf('woman')) };
