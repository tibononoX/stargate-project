// The gate as the server runs it: some dialled trips, every state and every cue on the way.
import { EMPTY_WORLD, nextWakeAt, seededPlanet, step, addressGlyphs, type GateEvent, type GateWorld, type PlanetInfo } from '@stargate/shared';
import { gateOfSeed } from '../../../../web/src/tuner/camera/gates.ts';
import type { Out } from './out.ts';

const planetOf = (id: number, seed: number, dialMode: 'DHD' | 'EARTH') => ({ id, name: `world ${id}`, ...gateOfSeed(seed), dialMode, mode: dialMode, seed, environment: seededPlanet(seed) }) as unknown as PlanetInfo;

export function dialled(out: Out): void {
  const put = out.lines('gate');
  for (const [a, b, mode] of [[3000, 114, 'DHD'], [41, 6, 'EARTH'], [86, 86, 'DHD']] as const) {
    const [from, to] = [planetOf(1, a, mode), planetOf(2, b, 'DHD')];
    const planets = new Map([[1, from], [2, to]]);
    let world: GateWorld = EMPTY_WORLD;
    let now = 1_000_000;
    const told = (event: GateEvent) => {
      const r = step(world, event, { now, planets });
      world = r.world;
      put({ now, event, cues: r.cues, changed: r.changed, outcome: r.outcome, world });
    };
    const on = (until: number) => {
      for (let wake = nextWakeAt(world); wake !== null && wake <= until; wake = nextWakeAt(world)) {
        now = Math.max(now + 1, wake);
        told({ type: 'tick' });
      }
      now = until;
    };
    for (const glyph of [...addressGlyphs(to.address), from.poo]) {
      told({ type: 'pressGlyph', planetId: 1, glyph });
      on(now + 900);
    }
    told({ type: 'pressActivate', planetId: 1 });
    on(now + 60_000);
    told({ type: 'toggleIris', planetId: 2 });
    on(now + 4000);
    told({ type: 'toggleIris', planetId: 2 });
    on(now + 4000);
    told({ type: 'enterWormhole', planetId: 1 });
    on(now + 5000);
    told({ type: 'pressActivate', planetId: 1 });
    on(now + 30_000);
  }
}
