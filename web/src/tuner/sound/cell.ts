// The sound tester's cell breaking out where it is asked for: shared lightning.ts's outbreak, as the game's storms have
// them, from its first flash on.
import { outbreak, seededRandom, type Environment } from '@stargate/shared';
import { inOutbreak, inWater, stormBase, thunderAir, thunderOf, type Conditions, type Hit } from '../../lib/ambience/score.ts';
import type { SoundWorld } from '../../lib/ambience/world.ts';

export type Struck = { after: number; pan: number; ground: boolean; hit: Extract<Hit, { voice: 'thunder' }> };

/** Its flashes: each one's moment (ms after the first) and its thunder, `id` the outbreak's own (the same one again). `now`: when the first strikes. */
export function cellBreaking(world: SoundWorld, env: Environment, seed: number, c: Conditions, km: number, pan: number, id: number, now: number): Struck[] {
  const random = seededRandom(id, 89);
  const flashes = outbreak(random, 8 + Math.floor(7 * random()));
  return flashes.map(({ after, dx, dy }, nth) => {
    const [x, y] = [km * Math.sin((pan * Math.PI) / 3) + dx, km * Math.cos((pan * Math.PI) / 3) + dy];
    const side = Math.max(-1, Math.min(1, (3 * Math.atan2(x, Math.abs(y))) / Math.PI));
    const ground = random() < 0.2;
    const thunder = inOutbreak(inWater(world, thunderOf(seed, (id + 7919 * (nth + 1)) & 0x7fffffff, Math.hypot(x, y), c.speed, side, ground ? 'ground' : 'cloud', thunderAir(env.atmosphere, c.speed), stormBase(world, c))), { nth, of: flashes.length });
    return { after, pan: side, ground, hit: { id: `cell:${now}:${nth}`, at: now + after + thunder.delay * 1000, voice: 'thunder', pan: side, thunder } };
  });
}
