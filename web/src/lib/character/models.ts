// Who can be played (docs/CHARACTER_PLAN.md): each a glTF binary file with a person's skeleton (rig/model.ts), read once, the
// first time someone is here as them. To add one: its file in src/assets/characters, its name in the shared FIGURES, its line
// here, and its option in Settings > Experimental.
import type { Figure } from '@stargate/shared';
import man from '../../assets/characters/man.glb?url';
import woman from '../../assets/characters/woman.glb?url';
import { loadModel, type Model } from './rig/model.ts';

const FILES: Record<Figure, string> = { man, woman };
const loaded = new Map<Figure, Model>();
const loading = new Map<Figure, number>();
/** One that did not load is asked for again after this long, ms. */
const AGAIN = 10_000;

/** A figure's model; null while it loads. */
export function modelFor(figure: Figure): Model | null {
  const here = loaded.get(figure);
  if (here) return here;
  const asked = loading.get(figure);
  if (asked === undefined || performance.now() - asked > AGAIN) {
    loading.set(figure, performance.now());
    loadModel(FILES[figure]).then(
      (m) => loaded.set(figure, m),
      (e: unknown) => console.warn(e),
    );
  }
  return null;
}
