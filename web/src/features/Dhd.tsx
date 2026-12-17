// Dialling, in a drawer at the foot of the page: on a planet that dials with a DHD, the show's (./DhdFace.tsx; the owner's
// request, 2026-12-07, docs/DHD_PLAN.md); on Earth and the planets that dial as it does, the SGC's keyboard (./KeyboardFace.tsx,
// the owner's request, the same day); where the graphics card doesn't draw, the live app's grid (components/stargate/Dhd.jsx), a
// button per glyph (the planet's exclusive glyph only on its own planet) and the big red button. The iris switch; small, in the
// window's corner, who and where one is and the time there (the owner's request, 2026-12-08), riding up with the drawer; the address book, on its left (the owner's request, 2026-12-07), on a phone over it; the planet's weather and info on its right where there is room (the owner's request, 2026-12-08). It only sends intents; the server's
// gate state says what happened.
import { GLYPHS, planetEnvironment, skyClock, type Glyph, type Rgb } from '@stargate/shared';
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type CSSProperties, type FormEvent } from 'react';
import type { Planet } from '../lib/api.ts';
import { dhdKeys } from '../lib/dhd/layout.ts';
import type { DhdLink } from '../lib/dhd/link.ts';
import { lookOf } from '../lib/dhd/look.ts';
import { SHOWN } from '../lib/dhd/rise.ts';
import { PHONE, besideGrid, gridKey, panelOf } from '../lib/dhd/view.ts';
import { boardPanel } from '../lib/keyboard/view.ts';
import { send } from '../lib/socket.ts';
import type { GateAlert } from '../lib/gateAlert.ts';
import { afterPress, dhdButton, dhdGlyphs, glyphName, planetClock, pressedSoFar, redButtonClass, untilNextPlanetMinute, type DhdButton } from '../lib/state.ts';
import { currentPlanet, isMobile, serverNow, useMe, useStore } from '../lib/store.ts';
import { AddressBook } from './AddressBook.tsx';
import { DhdFace, MENU, RED_BUTTON } from './DhdFace.tsx';
import { KeyboardFace } from './KeyboardFace.tsx';
import { PlanetSide } from './PlanetDetails.tsx';
import { useViewportHeight, useViewportWidth } from './PlanetScene.tsx';
import { Sign } from './OwnSign.tsx';

/** How tall the address book over a phone's DHD is, px: about a quarter of the screen, so the gate still shows. */
const bookTall = (tall: number) => Math.round(Math.min(230, Math.max(120, tall * 0.24)));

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

/**
 * The show's DHD on this planet: its keys, what is lit on them and on its dome, for the panel and the one standing by the gate. Null where
 * there is none: on Earth and the planets that dial as it does, or where the graphics card doesn't draw (`card`).
 */
export function useDhdLook(card: boolean) {
  const planet = useStore(currentPlanet);
  const gate = useStore((s) => s.world.gate);
  const cameFrom = useStore((s) => s.world.cameFrom);
  const selected = useStore((s) => s.ui.selected);
  const [poo, address] = card && planet?.dialMode === 'dhd' ? [planet.poo, planet.address] : [null, ''];
  const keys = useMemo(() => (poo === null ? null : dhdKeys(dhdGlyphs(GLYPHS, { poo, address }))), [poo, address]);
  const look = useMemo(() => lookOf(keys ?? [], gate, cameFrom, selected), [keys, gate, cameFrom, selected]);
  return useMemo(() => keys && { keys, look }, [keys, look]);
}

/** `dhd`: the show's, to dial on (none: the keyboard, or the grid where the graphics card doesn't draw, `card`), tied to the one in the scene by `link`; `stone`: the hour's light, as on the gate's stone; `alert`: what the player must know, for the corner, `onAct`: its link is clicked. */
export function Dhd({ dhd, card, link, stone, onLost, alert, onAct }: { dhd: ReturnType<typeof useDhdLook>; card: boolean; link: DhdLink; stone: Rgb | null; onLost: () => void; alert: GateAlert | null; onAct: () => void }) {
  const planet = useStore(currentPlanet);
  const gate = useStore((s) => s.world.gate);
  const cameFrom = useStore((s) => s.world.cameFrom);
  const selected = useStore((s) => s.ui.selected);
  const open = useStore((s) => s.ui.dhdOpen);
  const me = useMe();
  const loggedIn = me != null;
  const setUi = useStore((s) => s.setUi);
  const ref = useRef<HTMLDivElement>(null);
  const [height, setHeight] = useState(0);
  const clock = usePlanetClock(planet ?? null);
  const name = useStore((s) => s.world.you?.name);
  const keyboard = card && planet?.dialMode === 'earth';
  // Drawn by the graphics card, the one or the other.
  const face = dhd !== null || keyboard;
  const [poo, address] = [planet?.poo, planet?.address];
  const glyphs = useMemo(() => (poo === undefined || address === undefined ? [] : dhdGlyphs(GLYPHS, { poo, address })), [poo, address]);
  const [wide, tall] = [useViewportWidth(), useViewportHeight()];
  // Where the address book is, and the grid making room for it.
  const grid = useMemo(() => (face ? null : besideGrid(wide, tall)), [face, wide, tall]);
  const panel = useMemo(() => (keyboard ? boardPanel(wide, tall) : face ? panelOf(wide, tall) : grid), [face, keyboard, grid, wide, tall]);
  const book = panel?.book ?? null;
  // And the planet's panel, on the other side where there is room; else it stays in the menu.
  const side = panel?.side ?? null;
  const setPlanetDocked = useStore((s) => s.setPlanetDocked);
  const docked = side !== null && planet !== undefined;
  const told = open && side !== null;
  useLayoutEffect(() => {
    setPlanetDocked(docked);
    return () => setPlanetDocked(false);
  }, [docked, setPlanetDocked]);

  // Closed, only the "Show DHD" tab sticks out (live app: bottom = -(height - 22), `SHOWN`).
  useLayoutEffect(() => {
    const el = ref.current;
    if (!el) return;
    const measure = () => setHeight(el.clientHeight);
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, [planet?.id, face, keyboard]);

  // The menus stand over the grid as in the live app (353 px up, on a phone their own height), lower in a low window, so none of them goes off its top;
  // over the address book where that stands over the grid. (The show's DHD and the keyboard say their own.)
  useLayoutEffect(() => {
    if (face) return;
    const rise = Math.min(isMobile() ? 288 : 353, grid?.from ? Math.max(height, MENU) : height, tall - MENU);
    document.documentElement.style.setProperty('--dhd-rise', `${Math.max(0, rise)}px`);
    return () => {
      document.documentElement.style.removeProperty('--dhd-rise');
    };
  }, [face, grid, height, wide, tall]);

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
  const iris =
    planet.hasIris && loggedIn && (!planet.privateIris || me.planetId === planet.id || me.superAdmin)
      ? { shut: irisClosed, title: gate?.iris?.closed ? 'Click to open the iris' : 'Click to close the iris', onClick: () => void send('gate:iris', {}) }
      : null;
  const redButton = redButtonClass(gate, cameFrom, selected);
  const phase = gate?.phase;

  return (
    <div ref={ref} className={`dhd${open ? ' open' : ''}${face ? ' face' : ''}${grid?.from ? ' tight' : ''}`} style={{ bottom: open ? 0 : -(height - SHOWN), paddingLeft: grid?.from ?? undefined, '--key': `${gridKey(tall)}px` } as CSSProperties}>
      <button type="button" className={open ? 'showHide hide' : 'showHide'} onClick={() => setUi((ui) => ({ ...ui, dhdOpen: !ui.dhdOpen }))}>
        {open ? 'Hide DHD' : 'Show DHD'}
      </button>
      <AddressBook place={book ? 'beside' : 'above'} open={open} style={book ? ({ left: book.left, width: book.width, '--air': `${book.air}px` } as CSSProperties) : { top: -bookTall(tall), height: bookTall(tall) }} />
      {side && <PlanetSide open={open} style={{ left: side.left, width: side.width, '--air': `${side.air}px` } as CSSProperties} />}
      {/* (The planet's panel, where there is one, says the last two itself.) */}
      <p className={`whereabouts${told ? ' told' : ''}${keyboard ? ' desk' : ''}${alert ? ' alerted' : ''}`}>
        {!open && !(alert && wide < PHONE) && <span className="connectedInfo">Connected as {name ?? '...'}</span>}
        {alert && (
          <span className={`cornerAlert ${alert.tone}`}>
            <i className="alertDot" />
            <span className="long">{alert.text}</span>
            <span className="short">{alert.short}</span>
            {alert.action && (
              <button type="button" className="noticeLink" onClick={onAct}>
                {alert.action}
              </button>
            )}
          </span>
        )}
        {!told && <span className="currentPlanet">{planet.name}</span>}
        {!told && clock && <time aria-label={`Local time on ${planet.name}: ${clock}`}>{clock}</time>}
      </p>
      <form onSubmit={red}>
        {keyboard ? (
          <KeyboardFace
            glyphs={glyphs}
            buttonOf={(glyph) => dhdButton(glyph, gate, selected)}
            red={redButton.includes('next') ? 'next' : redButton.includes('active') ? 'active' : 'idle'}
            lamps={[phase !== undefined && phase !== 'idle' && phase !== 'open', phase === 'locked' || phase === 'opening' || phase === 'open', phase === 'open']}
            iris={iris}
            shining={phase === 'open'}
            open={open}
            stone={stone}
            onPress={press}
            onLost={onLost}
          />
        ) : dhd ? (
          <DhdFace keys={dhd.keys} shown={dhd.look} shining={phase === 'open'} link={link} open={open} stone={stone} onPress={press} onLost={onLost} />
        ) : (
          <ul className="buttonList">
            {glyphs.map((glyph) => (
              <li className="buttonItem" key={glyph.id}>
                <button type="button" className={BUTTON_CLASS[dhdButton(glyph, gate, selected)]} title={glyphName(glyph)} onClick={() => press(glyph)}>
                  <Sign letter={glyph.letter} address={glyph.origin} />
                </button>
              </li>
            ))}
          </ul>
        )}
        {iris && !keyboard && (
          <button type="button" title={iris.title} className={iris.shut ? 'iris closed' : 'iris'} onClick={iris.onClick}>
            IRIS
          </button>
        )}
        {!face && <button type="submit" title={RED_BUTTON} className={redButton} />}
      </form>
    </div>
  );
}
