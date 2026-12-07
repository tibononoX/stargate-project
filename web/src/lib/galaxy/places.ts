// Where the game's galaxy map puts a gate address (features/GalaxyMap.tsx): the gate system's own rule (system.ts, its delays
// calibrated on the canon worlds: atlas.ts), the same for everyone. The calibration takes a tenth of a second or two: done in the
// background a few milliseconds at a time (`prepareChart`), or finished at once when the map opens first. It places an
// address one already has; it says nothing of which addresses have a gate.
import { charting } from './atlas.ts';
import { finish, fromLetters, placeOf, type System, type Vec3 } from './system.ts';

let system: System | null = null;
let steps: ReturnType<typeof charting> | null = null;
let working = false;
const places = new Map<string, Vec3 | null>();

/** The calibrated gate system, whatever is left of its calibration done now. */
function calibrated(): System {
  system ??= finish((steps ??= charting())).system;
  steps = null;
  return system;
}

export const chartReady = () => system !== null;

/** Calibrated in the background: a step, then a breath. */
export function prepareChart(after = 0): void {
  if (working || system) return;
  working = true;
  const work = () => {
    const from = performance.now();
    while (!system && performance.now() - from < 4) {
      const step = (steps ??= charting()).next();
      if (step.done) {
        system = step.value.system;
        steps = null;
      }
    }
    if (system) working = false;
    else setTimeout(work, 30);
  };
  setTimeout(work, after);
}

/** The place an address names, light years from the galactic centre (system.ts); null: not six of the dial's 38 glyphs. */
export function addressPlace(letters: string): Vec3 | null {
  const had = places.get(letters);
  if (had !== undefined) return had;
  const address = fromLetters(letters);
  const at = address.length === 6 && new Set(address).size === 6 && !address.includes(-1) ? placeOf(calibrated(), address) : null;
  places.set(letters, at);
  return at;
}
