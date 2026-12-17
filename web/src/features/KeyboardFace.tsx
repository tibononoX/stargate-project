// The SGC's keyboard as the dialling panel of Earth and the planets that dial as it does (the owner's request, 2026-12-07; docs/DHD_PLAN.md):
// drawn by the graphics card in the scene's canvas (lib/keyboard/glKeyboard.ts), real buttons over its keys, each in its key's own shape, which
// click as they go down and come back up (lib/keyboard/clicks.ts), someone else's presses too. The
// big Enter key is the red button; the spare key at the end of the last row works the iris, for who may.
import type { Glyph, Rgb } from '@stargate/shared';
import { useContext, useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import { audio } from '../lib/audio.ts';
import { panelLight } from '../lib/dhd/look.ts';
import { Rise, SHOWN, wantsStill } from '../lib/dhd/rise.ts';
import type { Spot } from '../lib/dhd/view.ts';
import { KEY_HELD, KEY_LEAST, OTHERS_KEY, pressedByAnother } from '../lib/keyboard/clicks.ts';
import { KeyboardRenderer, type BoardLook } from '../lib/keyboard/glKeyboard.ts';
import { boardOf, type Board, type Cap } from '../lib/keyboard/layout.ts';
import { boardPanel, capButton, type BoardPanel } from '../lib/keyboard/view.ts';
import type { DhdButton } from '../lib/state.ts';
import { KEY_CLASS, MENU, RED_BUTTON } from './DhdFace.tsx';
import { useViewportHeight, useViewportWidth } from './PlanetScene.tsx';
import { CompositorContext, useGlCanvas } from './useGlCanvas.ts';
import { Sign } from './OwnSign.tsx';
import { glyphName } from '../lib/state.ts';

const placed = (s: Spot) => ({ left: s.left, top: s.top, width: s.width, height: s.height, clipPath: s.shape });

/** A key lighting within this of one's own press on it (ms) is that press coming back from the server. */
const OWN_MS = 3000;

type Props = {
  glyphs: readonly Glyph[];
  /** What each symbol's key shows, and the red button. */
  buttonOf: (glyph: Glyph) => DhdButton;
  red: DhdButton;
  /** Its three lamps: an address being dialled, locked, the gate open. */
  lamps: BoardLook['lamps'];
  /** The iris, for who may work it. */
  iris: { shut: boolean; title: string; onClick: () => void } | null;
  shining: boolean;
  open: boolean;
  stone: Rgb | null;
  onPress: (glyph: Glyph) => void;
  onLost: () => void;
};

export function KeyboardFace({ glyphs, buttonOf, red, lamps, iris, shining, open, stone, onPress, onLost }: Props) {
  const compositor = useContext(CompositorContext);
  const width = useViewportWidth();
  const height = useViewportHeight();
  const panel = useMemo(() => boardPanel(width, height), [width, height]);
  const board = useMemo(() => boardOf(panel.kind, glyphs), [panel.kind, glyphs]);
  const spots = useMemo(() => board.keys.map((k) => capButton(panel.pose, board, k)), [panel, board]);
  const [down, setDown] = useState<number | null>(null);
  const [over, setOver] = useState<number | null>(null);
  const [drawn, setDrawn] = useState(false);

  // The menus stand on it (app.css --dhd-rise); in a low window, over its top rather than off the screen. The SGC's display of the address keeps
  // over it too (the desk is in the canvas, under the page's own things).
  useLayoutEffect(() => {
    const { style } = document.documentElement;
    style.setProperty('--dhd-rise', `${Math.max(0, Math.min(panel.height, height - MENU))}px`);
    style.setProperty('--sgc-display', `${panel.display}`);
    return () => {
      style.removeProperty('--dhd-rise');
      style.removeProperty('--sgc-display');
    };
  }, [panel, height]);

  const shows = (k: Cap): DhdButton => (k.glyph ? buttonOf(k.glyph) : k.does === 'iris' ? 'idle' : red);
  const look = { keys: board.keys.map(shows), down, over, iris: iris !== null, shut: iris?.shut ?? false, lamps };

  useEffect(() => void audio.readyKeys(), []);
  const stroke = (i: number, way: 'down' | 'up', level = 1, after = 0) => {
    const k = board.keys[i]!;
    audio.keyStroke({ way, key: i, big: k.w * k.d > 2, pan: (2 * (k.x + k.w / 2)) / board.width - 1, level, after });
  };
  const tap = (i: number, level = 1) => {
    stroke(i, 'down', level);
    stroke(i, 'up', level, KEY_HELD);
  };
  // The key under the finger, going down and coming back up.
  const held = useRef<number | null>(null);
  const since = useRef(0);
  const hold = (i: number | null) => {
    if (held.current !== null && held.current !== i) stroke(held.current, 'up', 1, Math.max(0, since.current + KEY_LEAST - performance.now()));
    if (i !== null && held.current !== i) {
      stroke(i, 'down');
      since.current = performance.now();
    }
    held.current = i;
    setDown(i);
  };
  // Someone else's press, as its key goes down here.
  const own = useRef(new Map<number, number>());
  const lit = board.keys.flatMap((k, i) => (k.glyph && look.keys[i] === 'active' ? [i] : [])).join();
  const before = useRef(lit);
  useEffect(() => {
    const [was, now] = [before.current, lit].map((s) => (s === '' ? [] : s.split(',').map(Number)));
    before.current = lit;
    const pressed = pressedByAnother(was!, now!, [...own.current].flatMap(([k, at]) => (performance.now() - at < OWN_MS ? [k] : [])));
    for (const k of now!) own.current.delete(k);
    if (open && pressed !== null) tap(pressed, OTHERS_KEY);
  }, [lit]);

  /** What the pointer and the keyboard do to a key. */
  const touch = (i: number, press?: () => void) => ({
    style: placed(spots[i]!),
    onPointerLeave: () => held.current === i && hold(null),
    onPointerDown: () => hold(i),
    onPointerUp: () => hold(null),
    onPointerCancel: () => hold(null),
    onClick: (e: React.MouseEvent) => {
      // (Pressed without a pointer: the keyboard, a screen reader.)
      if (e.detail === 0) tap(i);
      own.current.set(i, performance.now());
      press?.();
    },
    onFocus: (e: React.FocusEvent) => e.target.matches(':focus-visible') && setOver(i),
    onBlur: () => setOver((o) => (o === i ? null : o)),
  });

  return (
    <>
      {compositor && <Drawing panel={panel} height={height} board={board} look={look} stone={stone} shining={shining} open={open} onShown={() => setDrawn(true)} onLost={onLost} />}
      <div className={drawn && compositor ? 'dhdFace drawn' : 'dhdFace'} style={{ height: panel.height }} inert={!open}>
        <ul className="faceKeys">
          {board.keys.map((k, i) =>
            k.glyph ? (
              <li key={k.glyph.id}>
                <button type="button" className={KEY_CLASS[look.keys[i]!]} title={glyphName(k.glyph)} aria-label={glyphName(k.glyph)} aria-pressed={look.keys[i] === 'active'} {...touch(i, () => onPress(k.glyph!))}>
                  <Sign letter={k.glyph.letter} address={k.glyph.origin} />
                </button>
              </li>
            ) : null,
          )}
        </ul>
        {board.keys.map((k, i) =>
          k.does === 'enter' ? (
            <button key="enter" type="submit" className="faceDome" title={RED_BUTTON} aria-label={RED_BUTTON} {...touch(i)} />
          ) : k.does === 'iris' && iris ? (
            <button key="iris" type="button" className="faceKey" title={iris.title} aria-label={iris.title} aria-pressed={iris.shut} {...touch(i, iris.onClick)} />
          ) : null,
        )}
      </div>
    </>
  );
}

/** Its layer of the scene's canvas, over the gate: the desk's part of the window. */
function Drawing({ panel, height, board, look, stone, shining, open, onShown, onLost }: { panel: BoardPanel; height: number; board: Board; look: Omit<BoardLook, 'light'>; stone: Rgb | null; shining: boolean; open: boolean; onShown: () => void; onLost: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const told = useRef(false);
  const rise = useRef<Rise>(null);
  rise.current ??= new Rise(open);
  useGlCanvas(
    holder,
    KeyboardRenderer.create,
    (r, now) => {
      const up = rise.current!.step(open, now, wantsStill());
      if (up <= 0) {
        r.prepare(board, panel.deskBack, look.iris);
        r.hide();
        return;
      }
      // Its place in the window, as far down as its drawer is.
      const top = height - panel.height;
      const at = [panel.pose.at[0], panel.pose.at[1] + top + (1 - up) * (panel.height - SHOWN)] as const;
      r.draw(board, panel.deskBack, { pose: { ...panel.pose, at }, box: { ...panel.box, y: top } }, window.devicePixelRatio || 1, { ...look, light: panelLight(stone, shining) }, now);
      if (r.shown && !told.current) {
        told.current = true;
        onShown();
      }
    },
    'keyboard',
    onLost,
    { anchored: true },
  );
  return <div ref={holder} className="dhdDrawing" data-gl-z={10} aria-hidden="true" />;
}
