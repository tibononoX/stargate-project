// Play in 3D's star system, planet and galaxy maps (MapScreen.tsx; the owner's requests, 2026-12-13), one canvas for all three as in the game's
// panel (features/MapPanel.tsx `Maps`, copied: the 2D game keeps its own): the planet level is the star system's map itself framed close on one
// body (StarMap.tsx `close`), so that going from one to the other is one movement; a planet picked in the system goes down to it, a step back up from
// it goes back to the system. The gate's world shows its real ground; the places on it marked (`marks`). Over the whole window, not modal: what
// Play in 3D puts over it (its tabs) still answers; its way out shuts the map there.
import { useEffect, useLayoutEffect, useMemo, useRef, useState, type ReactNode } from 'react';
import { flushSync } from 'react-dom';
import { Destination, GalaxyMap, type GalaxyMemory } from '../../../features/GalaxyMap.tsx';
import { SystemFacts } from '../../../features/world/facts.tsx';
import type { Planet } from '../../../lib/api.ts';
import type { SystemShot } from '../../../lib/galaxyMap.ts';
import type { MapRenderer as GameRenderer } from '../../../lib/glMap.ts';
import { worldOf } from '../../../lib/planetDetails.ts';
import { addressBook } from '../../../lib/state.ts';
import { useStore } from '../../../lib/store.ts';
import type { MapRenderer } from './glMap.ts';
import { giveMapRenderer, takeMapRenderer } from './renderers.ts';
import { StarMap, type MapStage, type SurfaceMark } from './StarMap.tsx';
import type { YouInSpace } from './you.ts';
import type { PlanetShot } from '../dive.ts';

/** Everything the book could show. */
const ALL = { oneWay: true, unreachable: true, players: true, canon: true, found: true };

export type DeepLevel = 'orbit' | 'system' | 'galaxy';

export function Maps({
  level,
  onLevel,
  here,
  onShut,
  marks,
  you,
  navTarget,
  body: opensOn,
  onTarget,
  onMark,
  extra,
  onShot,
  moment,
}: {
  level: DeepLevel;
  onLevel: (level: DeepLevel) => void;
  here: Planet;
  onShut: () => void;
  /** The places on the gate's world's ground, and what picking one does. */
  marks: () => readonly SurfaceMark[];
  /** Where the player is in the star system, out in space too (you.ts). */
  you?: () => YouInSpace | null;
  /** The jumper's nav's target, its map id (docs/jumper-plan/13-nav.md phase 3). */
  navTarget?: () => string | null;
  /** The body the planet's level opens on (the jumper's nav, its map icon); none, the gate's world. */
  body?: string | null;
  /** Setting the jumper's target from a body's card (docs/jumper-plan/13-nav.md). */
  onTarget?: (id: string | null) => void;
  onMark: (id: string) => void;
  /** What the gate's world's card adds, here. */
  extra?: ReactNode;
  /** How the world one is on is drawn, each time it is. */
  onShot?: (shot: PlanetShot) => void;
  /** The moment the 3D world shows (ms, server time: its hour and day, not the game's clock): the maps show it too, its planet lit as the view is. */
  moment?: number | (() => number);
}) {
  const planets = useStore((s) => s.planets);
  const bookmarks = useStore((s) => s.bookmarks);
  const lit = useStore((s) => s.ui.selected);
  /** The system gone down into from the galaxy (another's, or ours). */
  const [visited, visit] = useState<number | null>(null);
  /** The body the planet level shows: its id, or the gate's world. */
  const [body, setBody] = useState<string>(opensOn ?? 'gate');
  useEffect(() => void (opensOn && setBody(opensOn)), [opensOn]);
  useEffect(() => {
    if (level !== 'galaxy' && level !== 'orbit') visit((v) => (level === 'system' ? null : v));
  }, [level]);
  const target = level === 'galaxy' ? (visited !== null ? (planets.find((p) => p.id === visited) ?? null) : null) : visited !== null ? (planets.find((p) => p.id === visited) ?? here) : here;
  /** The level on screen: a system's id, or the galaxy (null), with the system it comes up from. */
  const [shownLevel, setShownLevel] = useState<{ system: number | null; out: { id: number; shot: SystemShot } | null }>({ system: target?.id ?? null, out: null });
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
  const stage: MapStage = { full: true, shot, back, renderer: () => (canvas.current ??= takeMapRenderer()), open: () => undefined, close: onShut };
  // (The game's galaxy map draws on the same canvas: this copy of its renderer has all it asks of its own.)
  const galaxyStage = stage as unknown as Omit<MapStage, 'renderer'> & { renderer(): GameRenderer | null };
  // Up to the galaxy from what the system's map shows; another system in place of one at once. (Down into one: the galaxy map's way.)
  useLayoutEffect(() => {
    if (shownLevel.system === null || target?.id === shownLevel.system) return;
    const from = shot.current?.();
    setShownLevel(target ? { system: target.id, out: null } : { system: null, out: from ? { id: shownLevel.system, shot: from } : null });
  }, [target?.id]);

  const shown = shownLevel.system === null ? null : (planets.find((p) => p.id === shownLevel.system) ?? here);
  const world = useMemo(() => (shown ? worldOf(shown) : null), [shown]);
  const away = !!shown && shown.id !== here.id;
  const entry = useMemo(() => (away ? addressBook(planets, here, ALL, bookmarks).find((e) => e.planet.id === shown.id) : undefined), [shown, away, planets, here, bookmarks]);
  const go = entry && <Destination entry={entry} set={lit !== '' && lit === entry.sequence} />;

  return (
    <dialog open className="sm-window" data-full aria-label="Maps">
      {shown && world ? (
        <StarMap
          env={world.env}
          seed={shown.seed}
          system={world.system}
          name={shown.name}
          at={moment}
          place="panel"
          stage={stage}
          away={level === 'galaxy' || visited !== null}
          elsewhere={away}
          onGalaxy={() => (level === 'galaxy' ? visit(null) : onLevel('galaxy'))}
          tools={go && <span className="sm-more">{go}</span>}
          lead={go && <p className="sm-go">{go}</p>}
          grounded={!shown.alarm}
          close={level === 'orbit'}
          pickId={level === 'orbit' ? body : level === 'system' ? null : undefined}
          onPicked={(id, role) => {
            // (A planet or a moon picked: down to it; back up to the whole system: the system's level.)
            if (id && role !== 'star') {
              setBody(id);
              if (level !== 'orbit') onLevel('orbit');
            } else if (!id && level === 'orbit') onLevel('system');
          }}
          marks={away ? () => [] : marks}
          you={away ? undefined : you}
          navTarget={away ? undefined : navTarget}
          onTarget={away ? undefined : onTarget}
          onShot={away ? undefined : onShot}
          onMark={onMark}
          onCard={(gate) => (gate && !away ? extra : null)}
        >
          <SystemFacts system={world.system} />
        </StarMap>
      ) : (
        // (There on a beat: the system's map drawn in that same beat, so nothing blinks.)
        <GalaxyMap stage={galaxyStage} memory={memory.current} enter={target?.id ?? null} out={shownLevel.out} onEnter={visit} onArrived={(id) => flushSync(() => setShownLevel({ system: id, out: null }))} />
      )}
    </dialog>
  );
}
