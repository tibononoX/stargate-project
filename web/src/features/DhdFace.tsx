// The show's DHD as the dialling panel (the owner's request, 2026-12-07; docs/DHD_PLAN.md): drawn by the graphics card in
// the scene's canvas (lib/dhd/glDhd.ts), real buttons over its keys and its dome, each in its key's own shape
// (lib/dhd/view.ts), so the mouse, a finger, the keyboard and screen readers find them as they did the grid's. It slides up
// from the window's foot with its drawer.
import type { Glyph, Rgb } from '@stargate/shared';
import { useContext, useLayoutEffect, useMemo, useRef, useState } from 'react';
import type { DhdKey } from '../lib/dhd/layout.ts';
import { DhdRenderer } from '../lib/dhd/glDhd.ts';
import type { DhdLink } from '../lib/dhd/link.ts';
import { panelLight, type DhdLook } from '../lib/dhd/look.ts';
import { TAB, domeSpot, keySpots, panelOf, panelPose, type DhdPanel, type Spot } from '../lib/dhd/view.ts';
import { cubicBezier } from '../lib/gateMotion.ts';
import type { DhdButton } from '../lib/state.ts';
import { useViewportHeight, useViewportWidth } from './PlanetScene.tsx';
import { CompositorContext, useGlCanvas } from './useGlCanvas.ts';

export const RED_BUTTON = 'Big red button woosh woosh';

/** The menus' height, px (app.css .menuContainer). */
export const MENU = 292;

const KEY_CLASS: Record<DhdButton, string> = { next: 'faceKey next', active: 'faceKey active', disabled: 'faceKey noClick', idle: 'faceKey' };

const placed = (s: Spot) => ({ left: s.left, top: s.top, width: s.width, height: s.height, clipPath: s.shape });

type Props = {
  keys: readonly DhdKey[];
  /** What is lit on it (features/Dhd.tsx useDhdLook). */
  shown: Pick<DhdLook, 'keys' | 'dome' | 'domeNext'>;
  /** The event horizon shines on it. */
  shining: boolean;
  link: DhdLink;
  open: boolean;
  stone: Rgb | null;
  onPress: (glyph: Glyph) => void;
  /** The card can't draw it. */
  onLost: () => void;
};

export function DhdFace({ keys, shown, shining, link, open, stone, onPress, onLost }: Props) {
  const compositor = useContext(CompositorContext);
  const width = useViewportWidth();
  const height = useViewportHeight();
  const panel = useMemo(() => panelOf(width, height), [width, height]);
  const spots = useMemo(() => keySpots(panel.view, keys), [panel, keys]);
  const dome = useMemo(() => domeSpot(panel.view), [panel]);
  const [down, setDown] = useState<DhdLook['down']>(null);
  const [over, setOver] = useState<DhdLook['over']>(null);
  const [drawn, setDrawn] = useState(false);

  // The menus stand on it (app.css --dhd-rise); in a low window, over its top rather than off the screen.
  useLayoutEffect(() => {
    document.documentElement.style.setProperty('--dhd-rise', `${Math.max(0, Math.min(panel.height, height - MENU))}px`);
    return () => {
      document.documentElement.style.removeProperty('--dhd-rise');
    };
  }, [panel.height, height]);

  const buttons = shown.keys;
  const look = { ...shown, down, over };
  /** What the pointer and the keyboard do to a part of it (nothing lights up under the mouse, the owner's rule: only where the keyboard is). */
  const touch = (part: number | 'dome') => ({
    onPointerLeave: () => setDown((d) => (d === part ? null : d)),
    onPointerDown: () => setDown(part),
    onPointerUp: () => setDown(null),
    onPointerCancel: () => setDown(null),
    onFocus: (e: React.FocusEvent) => e.target.matches(':focus-visible') && setOver(part),
    onBlur: () => setOver((o) => (o === part ? null : o)),
  });

  return (
    <>
    {compositor && <Drawing panel={panel} height={height} keys={keys} look={look} stone={stone} shining={shining} link={link} open={open} onShown={() => setDrawn(true)} onLost={onLost} />}
    {/* (Put away, all of it goes under the screen's foot, the tab's height with it.) */}
    <div className={drawn && compositor ? 'dhdFace drawn' : 'dhdFace'} style={{ height: panel.height, transform: open ? 'none' : `translateY(${panel.over + TAB}px)` }} inert={!open}>
      <ul className="faceKeys">
        {keys.map((k, i) => (
          <li key={k.glyph.id}>
            <button type="button" className={KEY_CLASS[buttons[i]!]} style={placed(spots[i]!)} title={`${k.glyph.letter} - ${k.glyph.label}`} aria-label={`${k.glyph.letter} - ${k.glyph.label}`} aria-pressed={buttons[i] === 'active'} onClick={() => onPress(k.glyph)} {...touch(i)}>
              {k.glyph.letter}
            </button>
          </li>
        ))}
      </ul>
      <button type="submit" className="faceDome" style={placed(dome)} title={RED_BUTTON} aria-label={RED_BUTTON} {...touch('dome')} />
    </div>
    </>
  );
}

/** How it comes up, with its drawer and its buttons (app.css: 500 ms, CSS's own ease); what of the drawer shows put away, px. */
const RISE = 500;
const EASE = cubicBezier(0.25, 0.1, 0.25, 1);
export const SHOWN = 22;

/** Its layer of the scene's canvas, over the gate and what stands before it: the window's size, whatever the drawer does. */
function Drawing({ panel, height, keys, look, stone, shining, link, open, onShown, onLost }: { panel: DhdPanel; height: number; keys: readonly DhdKey[]; look: Omit<DhdLook, 'light'>; stone: Rgb | null; shining: boolean; link: DhdLink; open: boolean; onShown: () => void; onLost: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const told = useRef(false);
  /** On its way up or down: from where, since when. */
  const way = useRef({ open, at: open ? 1 : 0, from: open ? 1 : 0, since: -Infinity });
  // The panel's place in the window.
  const up = useMemo(() => {
    const pose = panelPose(panel.view);
    const down = height - panel.height;
    return { pose: { ...pose, at: [pose.at[0], pose.at[1] + down] as const }, box: { ...panel.box, y: panel.box.y + down } };
  }, [panel, height]);
  useGlCanvas(
    holder,
    DhdRenderer.create,
    (r, now) => {
      const w = way.current;
      if (w.open !== open) Object.assign(w, { open, from: w.at, since: window.matchMedia('(prefers-reduced-motion: reduce)').matches ? -Infinity : now });
      w.at = w.from + ((open ? 1 : 0) - w.from) * EASE(Math.min(1, (now - w.since) / RISE));
      if (w.at <= 0) {
        r.prepare(keys);
        r.hide();
        return;
      }
      const dpr = window.devicePixelRatio || 1;
      const light = panelLight(stone, shining, link.light);
      if (w.at >= 1) r.draw(keys, up, dpr, { ...look, light }, now);
      else {
        // As far as its drawer goes (the buttons the same).
        const down = (1 - w.at) * (panel.height - SHOWN + panel.over + TAB);
        r.draw(keys, { pose: { ...up.pose, at: [up.pose.at[0], up.pose.at[1] + down] }, box: { x: up.box.x, y: up.box.y, w: up.box.w, h: height - up.box.y } }, dpr, { ...look, light }, now);
      }
      if (r.shown && !told.current) {
        told.current = true;
        onShown();
      }
    },
    'dhd',
    onLost,
    { anchored: true },
  );
  return <div ref={holder} className="dhdDrawing" data-gl-z={10} aria-hidden="true" />;
}
