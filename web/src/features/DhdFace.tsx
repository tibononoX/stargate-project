// The show's DHD as the dialling panel (the owner's request, 2026-12-07; docs/DHD_PLAN.md): drawn by the graphics card in
// the scene's canvas (lib/dhd/glDhd.ts), real buttons over its keys and its dome, each in its key's own shape
// (lib/dhd/view.ts), so the mouse, a finger, the keyboard and screen readers find them as they did the grid's.
import type { GateState, Glyph, Rgb } from '@stargate/shared';
import { useContext, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { dhdKeys, type DhdKey } from '../lib/dhd/layout.ts';
import { DhdRenderer } from '../lib/dhd/glDhd.ts';
import { domeOf, panelLight, type DhdLook } from '../lib/dhd/look.ts';
import { TAB, domeSpot, keySpots, panelOf, type DhdPanel, type Spot } from '../lib/dhd/view.ts';
import { dhdButton, type DhdButton } from '../lib/state.ts';
import { useViewportHeight, useViewportWidth } from './PlanetScene.tsx';
import { CompositorContext, useGlCanvas } from './useGlCanvas.ts';

export const RED_BUTTON = 'Big red button woosh woosh';

/** The menus' height, px (app.css .menuContainer). */
const MENU = 292;

const KEY_CLASS: Record<DhdButton, string> = { next: 'faceKey next', active: 'faceKey active', disabled: 'faceKey noClick', idle: 'faceKey' };

const placed = (s: Spot) => ({ left: s.left, top: s.top, width: s.width, height: s.height, clipPath: s.shape });

type Props = {
  glyphs: readonly Glyph[];
  gate: GateState | null;
  selected: string;
  /** The red button's classes (lib/state.ts redButtonClass). */
  red: string;
  open: boolean;
  stone: Rgb | null;
  onPress: (glyph: Glyph) => void;
  /** The card can't draw it. */
  onLost: () => void;
};

export function DhdFace({ glyphs, gate, selected, red, open, stone, onPress, onLost }: Props) {
  const compositor = useContext(CompositorContext);
  const width = useViewportWidth();
  const height = useViewportHeight();
  const panel = useMemo(() => panelOf(width, height), [width, height]);
  const keys = useMemo(() => dhdKeys(glyphs), [glyphs]);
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

  const buttons = keys.map((k) => dhdButton(k.glyph, gate, selected));
  const lit = domeOf(gate);
  const look: DhdLook = { keys: buttons, dome: lit, domeNext: lit === 'armed' && red.includes('next'), down, over, light: panelLight(stone, gate?.phase === 'open') };
  /** What the pointer and the keyboard do to a part of it. */
  const touch = (part: number | 'dome') => ({
    onPointerEnter: (e: React.PointerEvent) => e.pointerType === 'mouse' && setOver(part),
    onPointerLeave: () => {
      setOver((o) => (o === part ? null : o));
      setDown((d) => (d === part ? null : d));
    },
    onPointerDown: () => setDown(part),
    onPointerUp: () => setDown(null),
    onPointerCancel: () => setDown(null),
    onFocus: (e: React.FocusEvent) => e.target.matches(':focus-visible') && setOver(part),
    onBlur: () => setOver((o) => (o === part ? null : o)),
  });

  return (
    // (Put away, all of it goes under the screen's foot, the tab's height with it.)
    <div className={drawn && compositor ? 'dhdFace drawn' : 'dhdFace'} style={{ height: panel.height, transform: open ? 'none' : `translateY(${panel.over + TAB}px)` }} inert={!open}>
      {compositor && <Drawing panel={panel} keys={keys} look={look} onShown={() => setDrawn(true)} onLost={onLost} />}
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
  );
}

/** Its layer of the scene's canvas, over the gate and what stands before it. */
function Drawing({ panel, keys, look, onShown, onLost }: { panel: DhdPanel; keys: readonly DhdKey[]; look: DhdLook; onShown: () => void; onLost: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const told = useRef(false);
  useGlCanvas(
    holder,
    DhdRenderer.create,
    (r, now) => {
      r.draw(keys, panel, window.devicePixelRatio || 1, look, now);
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
