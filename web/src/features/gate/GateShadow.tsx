// Our own gate's shadow on the ground in front of it and behind it (lib/gate3d/glCast.ts).
import { useMemo, useRef } from 'react';
import type { Side } from '../../lib/character/glShadow.ts';
import { groundOf, type Footing, type Ground } from '../../lib/character/ground.ts';
import { behindIt, type LandBehind } from '../../lib/character/landBehind.ts';
import { sunlightOf } from '../../lib/character/light.ts';
import { CastRenderer } from '../../lib/gate3d/glCast.ts';
import type { GateSky } from '../../lib/gate3d/look.ts';
import type { GateBox } from '../../lib/mount.ts';
import { useGlCanvas } from '../useGlCanvas.ts';

type Props = { gate: GateBox; footing: Footing; view: { width: number; height: number }; edge: readonly (readonly [number, number])[]; land: LandBehind; sky: GateSky; light: { r: number; g: number; b: number }; filled: boolean; onLost: () => void };

export function GateShadow({ gate, footing, view, edge, land, sky, light, filled, onLost }: Props) {
  const { seed, width, height, biome, horizon } = land;
  const ground = useMemo(() => groundOf({ gate, footing, view, edge, land: behindIt({ seed, width, height, biome, horizon }, view) }), [gate, footing, view, edge, seed, width, height, biome, horizon]);
  // (A close pair's two: each as dark as its share of the light.)
  const { pair } = sky;
  const share = pair ? (pair.weight[0] + pair.weight[1] + pair.weight[2]) / 3 : 0;
  const suns = (pair ? ([[pair.first, 1 - share], [pair.second, share]] as const) : ([[sky.sun, 1]] as const)).flatMap(([sun, k]) => {
    const lit = sunlightOf(sun, light);
    return lit ? [{ ...lit, strength: lit.strength * k }] : [];
  });
  return (
    <>
      {(['behind', 'front'] as const).map((side) => (
        <Cast key={side} side={side} ground={ground} suns={suns} filled={filled} onLost={onLost} />
      ))}
    </>
  );
}

function Cast({ side, ground, suns, filled, onLost }: { side: Side; ground: Ground; suns: Parameters<CastRenderer['draw']>[1]; filled: boolean; onLost: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(holder, (target) => CastRenderer.create(target, side), (r) => r.draw(ground, suns, filled, window.devicePixelRatio || 1), 'gate shadow', onLost);
  return <div ref={holder} className="scene-layer" data-gl-z={side === 'front' ? undefined : 0.9} aria-hidden="true" />;
}
