// Who can be played (docs/CHARACTER_PLAN.md): each a glTF binary file with a person's skeleton (rig/model.ts), packed (pack.ts) or not, read once, the
// first time someone is here as them. To add one: its file in src/assets/characters, its name in the shared FIGURES, its line
// here, and its option in Settings > Experimental.
import type { Figure } from '@stargate/shared';
import man from '../../assets/characters/man.pack?url';
import manMotion from '../../assets/characters/motion-man.pack?url';
import womanMotion from '../../assets/characters/motion.pack?url';
import woman from '../../assets/characters/woman.pack?url';
import { setMotion } from './anim/motion.ts';
import { reader } from './reader.ts';
import { loadModel, type Model } from './rig/model.ts';

const FILES: Record<Figure, string> = { man, woman };
const MOTIONS: Record<Figure, string> = { man: manMotion, woman: womanMotion };
const loaded = new Map<Figure, Model>();
const loading = new Map<Figure, number>();
/** One that did not load is asked for again after this long, ms. */
const AGAIN = 10_000;

const moves = new Map<Figure, Promise<void>>();
/** How they walk and run (anim/motion.ts): until it has come, by the gait worked out. */
async function loadMotion(figure: Figure) {
  const answer = await fetch(MOTIONS[figure]);
  if (!answer.ok) throw new Error(`motion: ${answer.status}`);
  setMotion(await reader.motion(await answer.arrayBuffer()), figure);
}

/** A figure's model; null while it loads. */
export function modelFor(figure: Figure): Model | null {
  if (!moves.has(figure)) moves.set(figure, loadMotion(figure).catch((e: unknown) => console.warn(e)));
  const here = loaded.get(figure);
  if (here) return here;
  const asked = loading.get(figure);
  if (asked === undefined || performance.now() - asked > AGAIN) {
    loading.set(figure, performance.now());
    loadModel(FILES[figure], reader.model).then(
      (m) => loaded.set(figure, m),
      (e: unknown) => console.warn(e),
    );
  }
  return null;
}
