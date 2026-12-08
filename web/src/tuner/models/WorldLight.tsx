// A real world's light on the gate turned round in the 3D model viewer (the owner's request, 2026-12-08: its even light shows little of the shading): the world's own scene in a corner, at an hour
// and in a weather picked, the gate in it; what light it gives that gate is told to the viewer, for its front and for its back.
import { biomeColors, skyClock, type WeatherKind } from '@stargate/shared';
import { useEffect, useMemo, useRef, type ComponentProps } from 'react';
import { GateModel } from '../../features/gate/GateModel.tsx';
import { SceneStage } from '../../features/SceneStage.tsx';
import type { CharacterSun } from '../../lib/character/light.ts';
import type { Veil } from '../../lib/gateLight.ts';
import { skyLookOf, type GateLook, type GateSky } from '../../lib/gate3d/look.ts';
import { momentOf, worldOf } from '../gateWorlds.ts';

export type WorldLook = { front: GateLook; behind: GateLook };
const turnedRound = (sun: CharacterSun): CharacterSun => ({ ...sun, ahead: -sun.ahead });
function looksOf(light: { r: number; g: number; b: number } | null, veil: Veil | null, sky: GateSky | null): WorldLook {
  const { sun = null, pair = null } = sky ?? {};
  return { front: skyLookOf(light, veil, { sun, pair }), behind: skyLookOf(light, veil, { sun: sun && turnedRound(sun), pair: pair && { ...pair, first: turnedRound(pair.first), second: turnedRound(pair.second) } }) };
}
/** The scene's own size, px, and how wide it is shown. */
const SCREEN = { w: 1366, h: 768, shown: 400 } as const;

/** The hour (0 to 24) a world is first shown at: by day, the sun on the gate. */
export const firstHour = (world: number) => {
  const here = worldOf(world);
  return skyClock(here.env, here.seed, momentOf(here, 'day')).hour;
};

export function WorldLight({ world, hour, weather, lit, tell }: { world: number; hour: number; weather: WeatherKind | ''; lit: number; tell: (look: WorldLook) => void }) {
  const told = useRef(tell);
  told.current = tell;
  const Model = useMemo(
    () =>
      function Told(props: ComponentProps<typeof GateModel>) {
        const { light = null, veil = null, sky = null } = props;
        // (Its back: the same sun, the other way round.)
        useEffect(() => told.current(looksOf(light, veil, sky)), [light, veil, sky]);
        return <GateModel {...props} />;
      },
    [],
  );
  const { seed, env, earth } = worldOf(world);
  const day = useMemo(() => momentOf(worldOf(world), 'day'), [world]);
  const time = day + ((hour - skyClock(env, seed, day).hour) / 24) * env.day.minutes * 60_000;
  const planet = useMemo(() => ({ seed, alarm: !!earth, colors: { sky: '#87ceeb', ...biomeColors(env, seed) } }), [seed, env, earth]);
  const { w, h, shown } = SCREEN;
  const frame = useMemo(() => ({ width: 1920, height: 1080, viewportWidth: w, viewportHeight: h }), [w, h]);
  const gate = useMemo(() => ({ cx: w / 2, top: Math.round(h * 0.06), size: Math.round(h * 0.6) }), [w, h]);
  const show = useMemo(() => ({ chevrons: Math.min(8, lit), lock: lit > 8, open: false }), [lit]);
  return (
    <div className="models-world" style={{ width: shown, height: (shown * h) / w }} aria-hidden>
      <div style={{ width: w, height: h, transform: `scale(${shown / w})`, transformOrigin: '0 0' }}>
        <SceneStage away={false} planet={planet} environment={env} frame={frame} gate={gate} gl time={time} show={show} model={Model} {...(weather ? { weather } : {})} />
      </div>
    </div>
  );
}
