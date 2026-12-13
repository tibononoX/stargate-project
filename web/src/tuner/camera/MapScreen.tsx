// Play in 3D's map (mapLevels.ts; the owner's request, 2026-12-13): M, or the map button. Its levels as tabs at its top, the one where the player is
// marked; the ground and the orbit drawn by the 3D view itself (CameraTrial.tsx: the camera over the player, or over the planet), with the places
// worth going to marked on them and a panel of what is known there; the star system and the galaxy the game's own maps (features/MapPanel.tsx
// `Maps`), over the whole window. A place picked shows on the compass (Compass.tsx).
import { useMemo, useRef, useState, type ReactNode } from 'react';
import { HelpTip } from '../../features/HelpTip.tsx';
import { Maps } from '../../features/MapPanel.tsx';
import { useSystemBodies } from '../../features/StarMap.tsx';
import type { Planet } from '../../lib/api.ts';
import { worldOf } from '../../lib/planetDetails.ts';
import { bodyCard } from '../../lib/starMapCards.ts';
import { currentPlanet, serverNow, useStore } from '../../lib/store.ts';
import { LEVELS, LEVEL_NAMES, POIS, levelFor, type Level, type Situation } from './mapLevels.ts';

/** What the 3D view fills in, a beat at a time: the places' marks on the screen and their distances, the panel's live figures. */
export type MapHooks = {
  /** A place's mark, and its distance in the panel, by its id. */
  marks: Map<string, HTMLElement>;
  far: Map<string, HTMLElement>;
  facts: { current: HTMLDListElement | null };
};

export function MapScreen({
  level,
  go,
  close,
  situation,
  shown,
  show,
  picked,
  pick,
  hooks,
  drag,
  zoom,
}: {
  level: Level;
  go: (level: Level) => void;
  close: () => void;
  situation: Situation;
  /** Whether the places are marked on the ground and the orbit. */
  shown: boolean;
  show: (shown: boolean) => void;
  /** The place on the compass. */
  picked: string | null;
  pick: (id: string | null) => void;
  hooks: MapHooks;
  /** The view under the map, dragged and zoomed (the orbit turned, the ground nearer). */
  drag: (dx: number, dy: number) => void;
  zoom: (notches: number) => void;
}) {
  const here = useStore(currentPlanet);
  const planets = useStore((s) => s.planets);
  /** The system gone down into from the galaxy. */
  const [visited, visit] = useState<number | null>(null);
  const held = useRef<{ x: number; y: number } | null>(null);
  const deep = level === 'system' || level === 'galaxy';
  // (A system gone into from the galaxy shows as the system's level.)
  const onTab: Level = level === 'galaxy' && visited !== null ? 'system' : level;
  const to = (l: Level) => {
    visit(null);
    go(l);
  };
  const tabs = (
    <nav className="camera-map-levels" aria-label="The map's levels">
      {LEVELS.map((l) => (
        <button key={l} type="button" aria-current={l === onTab || undefined} onClick={() => to(l)} title={l === levelFor(situation) ? 'Where you are' : undefined}>
          {l === levelFor(situation) && <span className="camera-map-here" aria-label="(where you are)" />}
          {LEVEL_NAMES[l]}
        </button>
      ))}
      <button type="button" className="camera-map-close" onClick={close} title="Close the map (M, or Esc)" aria-label="Close the map">
        ×
      </button>
    </nav>
  );
  return (
    <div className="camera-map" data-level={level} role="dialog" aria-label="Map">
      {deep && here ? (
        <Maps
          target={level === 'system' ? here : visited !== null ? (planets.find((p) => p.id === visited) ?? null) : null}
          here={here}
          fromGalaxy={level === 'galaxy'}
          onSystem={visit}
          onGalaxy={() => (level === 'galaxy' ? visit(null) : go('galaxy'))}
          whole={{
            onShut: close,
            onCard: (gate, elsewhere) =>
              gate && !elsewhere ? (
                <p className="camera-map-down">
                  <button type="button" onClick={() => to('orbit')}>
                    See it from orbit
                  </button>
                </p>
              ) : null,
          }}
        />
      ) : (
        <>
          {/* (The view under it: dragged, the planet turns; the wheel, nearer or farther.) */}
          <div
            className="camera-map-catch"
            onWheel={(e) => zoom(Math.sign(e.deltaY))}
            onPointerDown={(e) => {
              held.current = { x: e.clientX, y: e.clientY };
              e.currentTarget.setPointerCapture(e.pointerId);
            }}
            onPointerMove={(e) => {
              if (!held.current) return;
              drag(e.clientX - held.current.x, e.clientY - held.current.y);
              held.current = { x: e.clientX, y: e.clientY };
            }}
            onPointerUp={() => (held.current = null)}
            onPointerCancel={() => (held.current = null)}
          />
          {level === 'orbit' && (
            <span className="camera-map-mark" data-you ref={(el) => void (el ? hooks.marks.set('you', el) : hooks.marks.delete('you'))} hidden>
              <span className="camera-map-mark-dot" />
              <span className="camera-map-mark-name">You</span>
            </span>
          )}
          {shown &&
            POIS.map((p) => (
              <button
                key={p.id}
                type="button"
                className="camera-map-mark"
                data-picked={picked === p.id || undefined}
                ref={(el) => void (el ? hooks.marks.set(p.id, el) : hooks.marks.delete(p.id))}
                onClick={() => pick(picked === p.id ? null : p.id)}
                title={picked === p.id ? `${p.name}: off the compass` : `${p.name}: on the compass`}
              >
                <span className="camera-map-mark-dot" data-kind={p.kind} />
                <span className="camera-map-mark-name">{p.name}</span>
              </button>
            ))}
          <aside className="camera-trial-panel camera-map-panel">
            {level === 'ground' ? (
              <h2>
                Round you
                <HelpTip label="The ground">
                  The land round you from above, turned as you look. The wheel brings it nearer or takes it farther. The places worth going to are marked: pick one to see it on the compass at the top of the view. On foot you may walk on while it is open.
                </HelpTip>
              </h2>
            ) : (
              <OrbitHead here={here} />
            )}
            <dl className="camera-map-facts" ref={(el) => void (hooks.facts.current = el)} />
            <label>
              <input type="checkbox" checked={shown} onChange={(e) => show(e.target.checked)} /> Mark the places
            </label>
            <ul className="camera-map-pois">
              {POIS.map((p) => (
                <li key={p.id}>
                  <button type="button" aria-pressed={picked === p.id} onClick={() => pick(picked === p.id ? null : p.id)} title={picked === p.id ? 'Off the compass' : 'On the compass'}>
                    <span className="camera-map-mark-dot" data-kind={p.kind} />
                    {p.name}
                  </button>
                  <span ref={(el) => void (el ? hooks.far.set(p.id, el) : hooks.far.delete(p.id))} />
                </li>
              ))}
            </ul>
          </aside>
        </>
      )}
      {tabs}
    </div>
  );
}

/** The planet's own card, as its star system's map has it, over its orbit's panel. */
function OrbitHead({ here }: { here: Planet | null | undefined }): ReactNode {
  const world = useMemo(() => (here ? worldOf(here) : null), [here]);
  if (!here || !world) return <h2>The planet</h2>;
  return <PlanetCard here={here} env={world.env} system={world.system} />;
}

function PlanetCard({ here, env, system }: { here: Planet; env: ReturnType<typeof worldOf>['env']; system: ReturnType<typeof worldOf>['system'] }) {
  const map = useSystemBodies({ env, seed: here.seed, system });
  const card = useMemo(() => bodyCard(map, map.gate.id, serverNow(), here.name), [map, here.name]);
  return (
    <>
      <h2>
        {card.title}
        <HelpTip label="The orbit">
          The planet from its orbit, as it is now: its day and night, its clouds, its moons where they are. Drag to turn it, the wheel to come nearer or go farther. Its star system and the galaxy are the next levels out.
        </HelpTip>
      </h2>
      <p className="camera-map-kind">{card.kind}</p>
      <dl className="camera-map-card">
        {card.rows.map((r) => (
          <div key={r.label}>
            <dt>{r.label}</dt>
            <dd>{r.value}</dd>
          </div>
        ))}
      </dl>
    </>
  );
}
