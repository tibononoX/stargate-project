// The DHD, as in the live app (components/stargate/Dhd.jsx): a drawer with a button per glyph (the
// planet's exclusive glyph only on its own planet), the iris switch and the big red button. It only
// sends intents; the server's gate state says what happened.
import { GLYPHS, type Glyph } from '@stargate/shared';
import { useLayoutEffect, useRef, useState, type FormEvent } from 'react';
import { send } from '../lib/socket.ts';
import { afterPress, dhdButton, dhdGlyphs, redButtonLit, type DhdButton } from '../lib/state.ts';
import { currentPlanet, isMobile, useStore } from '../lib/store.ts';

const BUTTON_CLASS: Record<DhdButton, string> = {
  next: 'symbButton next',
  active: 'symbButton active',
  disabled: 'symbButton noClick',
  idle: 'symbButton',
};

export function Dhd() {
  const planet = useStore(currentPlanet);
  const gate = useStore((s) => s.world.gate);
  const cameFrom = useStore((s) => s.world.cameFrom);
  const selected = useStore((s) => s.ui.selected);
  const open = useStore((s) => s.ui.dhdOpen);
  const loggedIn = useStore((s) => s.me != null);
  const setUi = useStore((s) => s.setUi);
  const ref = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState(0);

  // Closed, only the "Show DHD" tab sticks out (live app: bottom = -(height - 22)).
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => setHeight(el.clientHeight);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [planet?.id]);

  if (!planet) return null;

  const press = (glyph: Glyph) => {
    const dialedBefore = gate?.direction === 'outbound' ? gate.dialed.length : 0;
    void send('gate:press', { glyph: glyph.id }).then((ack) => {
      if (ack.ok) setUi((ui) => afterPress(ui, glyph.letter, dialedBefore, isMobile()));
    });
  };
  const red = (event: FormEvent) => {
    event.preventDefault();
    void send('gate:activate', {});
  };
  const lit = redButtonLit(gate, cameFrom);
  const irisClosed = gate?.iris?.closed === true || (gate?.iris?.movingUntil ?? null) !== null;

  return (
    <div ref={ref} className={open ? 'dhd open' : 'dhd'} style={{ bottom: open ? 0 : -(height - 22) }}>
      <button type="button" className={open ? 'showHide hide' : 'showHide'} onClick={() => setUi((ui) => ({ ...ui, dhdOpen: !ui.dhdOpen }))}>
        {open ? 'Hide DHD' : 'Show DHD'}
      </button>
      <form onSubmit={red}>
        <ul className="buttonList">
          {dhdGlyphs(GLYPHS, planet).map((glyph) => (
            <li className="buttonItem" key={glyph.id}>
              <button type="button" className={BUTTON_CLASS[dhdButton(glyph, gate, selected)]} title={`${glyph.letter} - ${glyph.label}`} onClick={() => press(glyph)}>
                {glyph.letter}
              </button>
            </li>
          ))}
        </ul>
        {planet.hasIris && loggedIn && (
          <button
            type="button"
            title={gate?.iris?.closed ? 'Click to open the iris' : 'Click to close the iris'}
            className={irisClosed ? 'iris closed' : 'iris'}
            onClick={() => void send('gate:iris', {})}
          >
            IRIS
          </button>
        )}
        <button type="submit" title="Big red button woosh woosh" className={lit ? (selected ? 'dhdButton active next' : 'dhdButton active') : 'dhdButton'} />
      </form>
    </div>
  );
}
