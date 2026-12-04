// The DHD, as in the live app (components/stargate/Dhd.jsx): a drawer with a button per glyph (the
// planet's exclusive glyph only on its own planet), the iris switch and the big red button. It only
// sends intents; the server's gate state says what happened.
import { GLYPHS, planetEnvironment, skyClock, type Glyph } from '@stargate/shared';
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type FormEvent } from 'react';
import type { Planet } from '../lib/api.ts';
import { send } from '../lib/socket.ts';
import { afterPress, dhdButton, dhdGlyphs, planetClock, pressedSoFar, redButtonClass, untilNextPlanetMinute, type DhdButton } from '../lib/state.ts';
import { currentPlanet, isMobile, serverNow, useStore } from '../lib/store.ts';

const BUTTON_CLASS: Record<DhdButton, string> = {
  next: 'symbButton next',
  active: 'symbButton active',
  disabled: 'symbButton noClick',
  idle: 'symbButton',
};

/**
 * The planet's local time (its own day length, from the server's clock, as its sky), ticking each of its
 * minutes. Null on a planet without a sky (Earth's SGC).
 */
function usePlanetClock(planet: Planet | null): string | null {
  const env = useMemo(
    () => (planet && !planet.alarm ? planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: planet.environment ?? null }) : null),
    [planet?.seed, planet?.colors, planet?.environment, planet?.alarm],
  );
  const seed = planet?.seed ?? 0;
  const [, tick] = useState(0);
  useEffect(() => {
    if (!env) return;
    let timer: ReturnType<typeof setTimeout>;
    const next = () => {
      const phase = skyClock(env, seed, serverNow()).phase;
      timer = setTimeout(() => {
        tick((n) => n + 1);
        next();
      }, Math.max(250, untilNextPlanetMinute(phase, env.day.minutes * 60_000) + 20));
    };
    next();
    return () => clearTimeout(timer);
  }, [env, seed]);
  return env ? planetClock(skyClock(env, seed, serverNow()).hour) : null;
}

export function Dhd() {
  const planet = useStore(currentPlanet);
  const gate = useStore((s) => s.world.gate);
  const cameFrom = useStore((s) => s.world.cameFrom);
  const selected = useStore((s) => s.ui.selected);
  const open = useStore((s) => s.ui.dhdOpen);
  const me = useStore((s) => s.me);
  const loggedIn = me != null;
  const setUi = useStore((s) => s.setUi);
  const ref = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState(0);
  const clock = usePlanetClock(planet ?? null);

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
    const dialedBefore = pressedSoFar(gate, planet.dialMode === 'earth');
    void send('gate:press', { glyph: glyph.id }).then((ack) => {
      if (ack.ok) setUi((ui) => afterPress(ui, glyph.letter, dialedBefore, isMobile()));
    });
  };
  const red = (event: FormEvent) => {
    event.preventDefault();
    void send('gate:activate', {});
  };
  const irisClosed = gate?.iris?.closed === true || (gate?.iris?.movingUntil ?? null) !== null;

  return (
    <div ref={ref} className={open ? 'dhd open' : 'dhd'} style={{ bottom: open ? 0 : -(height - 22) }}>
      <button type="button" className={open ? 'showHide hide' : 'showHide'} onClick={() => setUi((ui) => ({ ...ui, dhdOpen: !ui.dhdOpen }))}>
        {open ? 'Hide DHD' : 'Show DHD'}
      </button>
      {clock && (
        <time className="planetClock" title={`Local time on ${planet.name}`} aria-label={`Local time on ${planet.name}: ${clock}`}>
          {clock}
        </time>
      )}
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
        {planet.hasIris && loggedIn && (!planet.privateIris || me.planetId === planet.id || me.superAdmin) && (
          <button
            type="button"
            title={gate?.iris?.closed ? 'Click to open the iris' : 'Click to close the iris'}
            className={irisClosed ? 'iris closed' : 'iris'}
            onClick={() => void send('gate:iris', {})}
          >
            IRIS
          </button>
        )}
        <button type="submit" title="Big red button woosh woosh" className={redButtonClass(gate, cameFrom, selected)} />
      </form>
    </div>
  );
}
