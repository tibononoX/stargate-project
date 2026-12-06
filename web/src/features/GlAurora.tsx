// The aurora on the graphics card (lib/glAurora.ts): a canvas over the sky down to the horizon, drawn on the game
// clock's beat (lib/frameClock.ts) while it shows. Kept through the day (opacity 0, nothing drawn) on a planet that
// has aurorae: its shader is compiled once, in the background, not each time night falls.
import { memo, useEffect, useRef } from 'react';
import { auroraDance, type AuroraLook, type AuroraOval } from '../lib/aurora.ts';
import { serverNow } from '../lib/store.ts';
import { AuroraRenderer } from '../lib/glAurora.ts';
import { madeWith, useGlCanvas } from './useGlCanvas.ts';

export const GlAurora = memo(function GlAurora(props: {
  look: AuroraLook;
  /** Its oval as seen from the gate (lib/aurora.ts auroraOval), its activity and opacity now. */
  oval: AuroraOval;
  activity: number;
  opacity: number;
  seed: number;
  /** A breakup's strength set by hand (the viewer's), else the server time's (lib/aurora.ts auroraDance). */
  dance?: number;
  width: number;
  horizon: number;
  viewportWidth: number;
  onLost?: () => void;
}) {
  const holder = useRef<HTMLDivElement>(null);
  const latest = useRef(props);
  latest.current = props;
  const lostOnce = useRef(false);
  const place = (r: AuroraRenderer) => r.place(latest.current.width, latest.current.horizon, latest.current.viewportWidth, window.devicePixelRatio || 1);
  const renderer = useGlCanvas(
    holder,
    madeWith(AuroraRenderer.create, place),
    (r, now) => {
      const p = latest.current;
      // Its shader would not compile: the scene draws it the browser's way instead.
      if (r.failed) {
        if (!lostOnce.current) p.onLost?.();
        lostOnce.current = true;
        return;
      }
      // Its breakups by the server's time: every player sees the same dance.
      r.draw(now, p.look, p.oval, p.activity, p.opacity, p.seed, p.dance ?? auroraDance(p.seed, serverNow(), p.activity));
    },
    'aurora',
    props.onLost,
  );
  const { width, horizon, viewportWidth } = props;
  useEffect(() => {
    if (renderer.current) place(renderer.current);
  }, [width, horizon, viewportWidth]);
  return <div ref={holder} className="scene-layer scene-aurora-gl" aria-hidden="true" />;
});
