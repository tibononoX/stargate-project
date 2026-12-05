// A cave's shaft of daylight on the graphics card (lib/glBeam.ts): a canvas boxed to it, screen-blended over the cave,
// drawn as the sun moves it and a few times a second while its streaks drift, on the game clock's beat.
import { memo, useEffect, useLayoutEffect, useRef } from 'react';
import type { Box } from '../lib/bounds.ts';
import { BeamRenderer } from '../lib/glBeam.ts';
import type { ShaftBeam } from '../lib/realms.ts';
import { useGlCanvas } from './useGlCanvas.ts';

/** How much of the shaft's light blooms (lib/glBloom.ts): the glare round the opening is the bloom's in the one canvas. */
export const BEAM_BLOOM = 0.3;

export const GlBeam = memo(function GlBeam({ box, beam, color, seed, onLost }: { box: Box; beam: ShaftBeam; color: string; seed: number; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const renderer = useGlCanvas(holder, BeamRenderer.create, (r, now) => r.draw(now), 'beam', onLost, { emits: BEAM_BLOOM });
  const latest = useRef({ box, beam, color, seed });
  latest.current = { box, beam, color, seed };
  // The first time, once its canvas exists (useGlCanvas makes it after the layout effects have run).
  useEffect(() => {
    const l = latest.current;
    renderer.current?.set(l.box, l.beam, l.color, l.seed, window.devicePixelRatio || 1);
    renderer.current?.draw(performance.now());
  }, []);
  const key = JSON.stringify([box, beam, color, seed]);
  useLayoutEffect(() => {
    renderer.current?.set(box, beam, color, seed, window.devicePixelRatio || 1);
    renderer.current?.draw(performance.now());
  }, [key]);
  return <div ref={holder} className="scene-layer scene-beam" style={{ mixBlendMode: 'screen' }} aria-hidden="true" />;
});
