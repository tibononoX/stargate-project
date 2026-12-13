// The maps' panel, in the address book's place in the left column (opening one closes the others): the star system's button
// opens the current planet's system (features/StarMap.tsx), the galaxy's the galaxy map (features/GalaxyMap.tsx; the owner's
// request, 2026-12-07). One panel, one window over the page when enlarged and one canvas for both: going from the galaxy
// down into a system, or back up, is one movement. Earth's system is the real Solar System (shared solar.ts, solarBodies.ts).
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import type { Planet } from '../lib/api.ts';
import type { SystemShot } from '../lib/galaxyMap.ts';
import type { MapRenderer } from '../lib/glMap.ts';
import { giveMapRenderer, takeMapRenderer } from '../lib/mapRenderers.ts';
import { worldOf } from '../lib/planetDetails.ts';
import { addressBook } from '../lib/state.ts';
import { currentPlanet, useStore } from '../lib/store.ts';
import { Destination, GalaxyMap, type GalaxyMemory } from './GalaxyMap.tsx';
import { StarMap, type MapStage } from './StarMap.tsx';
import { SystemFacts } from './world/facts.tsx';

export function MapPanel() {
  const planet = useStore(currentPlanet);
  const planets = useStore((s) => s.planets);
  const { system, galaxy } = useStore((s) => s.ui.panels);
  const close = useStore((s) => s.closePanel);
  const toggle = useStore((s) => s.togglePanel);
  const open = system || galaxy;
  /** The system gone down into from the galaxy. */
  const [visited, visit] = useState<number | null>(null);
  useEffect(() => {
    if (!galaxy) visit(null);
  }, [galaxy]);
  const target = (system ? planet : galaxy && visited !== null ? planets.find((p) => p.id === visited) : null) ?? null;

  return (
    <div className={open ? 'planetDetails starSystemPanel open' : 'planetDetails starSystemPanel'} aria-hidden={!open}>
      <header className="detailsHeader">
        <h2>{target ? `${target.name}: its star system` : 'Galaxy map'}</h2>
        <button type="button" className="closeChat" onClick={() => close(system ? 'system' : 'galaxy')} aria-label={system ? 'Close the star system' : 'Close the galaxy map'}>
          X
        </button>
      </header>
      {planet && open && (
        <div className="detailsBody">
          <Maps target={target} here={planet} fromGalaxy={galaxy} onSystem={visit} onGalaxy={() => (galaxy ? visit(null) : toggle('galaxy'))} />
        </div>
      )}
    </div>
  );
}

/** Everything the book could show. */
const ALL = { oneWay: true, unreachable: true, players: true, canon: true, found: true };

/**
 * The two levels: the system of `target`, or the galaxy (null). `whole`: over the whole window from the start, in a page of its own (Play in 3D's map,
 * tuner/camera/MapScreen.tsx): not modal, so that what that page puts over it still answers; its way out closes it there (`onShut`), and a body's card
 * may add to the gate's world's (`onCard`).
 */
export function Maps({
  target,
  here,
  fromGalaxy,
  onSystem,
  onGalaxy,
  whole,
}: {
  target: Planet | null;
  here: Planet;
  fromGalaxy: boolean;
  onSystem: (id: number) => void;
  onGalaxy: () => void;
  whole?: { onShut: () => void; onCard?: (gate: boolean, elsewhere: boolean) => ReactNode };
}) {
  const planets = useStore((s) => s.planets);
  const bookmarks = useStore((s) => s.bookmarks);
  const lit = useStore((s) => s.ui.selected);
  const dialog = useRef<HTMLDialogElement>(null);
  const [full, setFull] = useState(!!whole);
  /** The level on screen: a system's id, or the galaxy (null), with the system it comes up from. */
  const [level, setLevel] = useState<{ system: number | null; out: { id: number; shot: SystemShot } | null }>({ system: target?.id ?? null, out: null });
  const memory = useRef<GalaxyMemory>({ camera: null, selected: null, query: '' });
  const canvas = useRef<MapRenderer | null>(null);
  const shot = useRef<(() => SystemShot | null) | null>(null);
  const back = useRef<(() => void) | null>(null);
  useEffect(
    () => () => {
      if (canvas.current) giveMapRenderer(canvas.current);
      canvas.current = null;
    },
    [],
  );
  const stage: MapStage = {
    full,
    shot,
    back,
    renderer: () => (canvas.current ??= takeMapRenderer()),
    open: () => {
      const d = dialog.current;
      if (whole) return setFull(true);
      if (!d) return;
      d.close();
      d.showModal();
      setFull(true);
      d.querySelector<HTMLElement>('.sm-canvas')?.focus();
    },
    close: () => {
      const d = dialog.current;
      if (whole) return whole.onShut();
      if (!d) return;
      if (d.open) d.close();
      d.setAttribute('open', '');
      setFull(false);
    },
  };
  // Up to the galaxy from what the system's map shows; another system in place of one at once. (Down into one: the galaxy map's way.)
  useLayoutEffect(() => {
    if (level.system === null || target?.id === level.system) return;
    const from = shot.current?.();
    setLevel(target ? { system: target.id, out: null } : { system: null, out: from ? { id: level.system, shot: from } : null });
  }, [target?.id]);

  // (The keys follow from one level to the other.)
  const first = useRef(true);
  useEffect(() => {
    if (full && !first.current && document.activeElement === document.body) dialog.current?.querySelector<HTMLElement>('.sm-canvas')?.focus();
    first.current = false;
  }, [level.system]);

  const shown = level.system === null ? null : (planets.find((p) => p.id === level.system) ?? here);
  const world = useMemo(() => (shown ? worldOf(shown) : null), [shown]);
  const away = !!shown && shown.id !== here.id;
  const entry = useMemo(() => (away ? addressBook(planets, here, ALL, bookmarks).find((e) => e.planet.id === shown.id) : undefined), [shown, away, planets, here, bookmarks]);
  const go = entry && <Destination entry={entry} set={lit !== '' && lit === entry.sequence} />;

  return (
    <dialog
      ref={dialog}
      open
      className="sm-window"
      data-full={full || undefined}
      role={full ? undefined : 'group'}
      aria-label="Maps"
      // A phone's back gesture, or Esc with nothing focused: a step back; closed by the browser whatever it was told: back in its box.
      onCancel={(e) => {
        e.preventDefault();
        back.current?.();
      }}
      onClose={() => {
        if (dialog.current && !dialog.current.open) stage.close();
      }}
    >
      {shown && world ? (
        <StarMap env={world.env} seed={shown.seed} system={world.system} name={shown.name} place="panel" stage={stage} away={fromGalaxy} elsewhere={away} onGalaxy={onGalaxy} tools={go && <span className="sm-more">{go}</span>} lead={go && <p className="sm-go">{go}</p>} onCard={whole?.onCard && ((gate) => whole.onCard!(gate, away))}>
          <SystemFacts system={world.system} />
        </StarMap>
      ) : (
        // (There on a beat: the system's map drawn in that same beat, so nothing blinks.)
        <GalaxyMap stage={stage} memory={memory.current} enter={target?.id ?? null} out={level.out} onEnter={onSystem} onArrived={(id) => flushSync(() => setLevel({ system: id, out: null }))} />
      )}
    </dialog>
  );
}
