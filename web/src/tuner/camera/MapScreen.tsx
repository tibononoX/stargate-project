// Play in 3D's map (mapLevels.ts; the owner's requests, 2026-12-13): M, or the map button. Its levels as tabs at its top, the one where the player is
// marked. The ground drawn by the 3D view itself (CameraTrial.tsx: the camera over the player), with the places worth going to marked on it and a
// panel of what is known there; the planet, its star system and the galaxy in the star system map (maps/Maps.tsx: the planet level that map framed
// close on one body, its real ground on the gate's world, the places marked on it). A place picked shows on the compass (Compass.tsx).
import { useEffect, useRef, useState, type ReactNode } from 'react';
import { HelpTip } from '../../features/HelpTip.tsx';
import { currentPlanet, useStore } from '../../lib/store.ts';
import { Maps } from './maps/Maps.tsx';
import { LEGEND, PoiIcon } from './PoiIcon.tsx';
import type { SurfaceMark } from './maps/StarMap.tsx';
import type { PlanetShot } from './dive.ts';
import { LEVELS, LEVEL_NAMES, POIS, levelFor, type Level, type Situation } from './mapLevels.ts';

/** The planet's map made ready, hidden, so long after the map opens on the ground, ms. */
const WARM_AFTER = 1200;

/** What the 3D view fills in, a beat at a time: the places' marks on the screen and their distances, the panel's live figures. */
export type MapHooks = {
  /** A place's mark, and its distance in the panel, by its id. */
  marks: Map<string, HTMLElement>;
  far: Map<string, HTMLElement>;
  facts: { current: HTMLDListElement | null };
  /** The star system map's layer, faded by the 3D view as it dives down to the ground or comes back up (dive.ts). */
  layer: { current: HTMLDivElement | null };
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
  zoom,
  marks,
  keepMaps,
  diving,
  onShot,
  moment,
  pan,
  recenter,
  panned,
}: {
  level: Level;
  go: (level: Level) => void;
  close: () => void;
  situation: Situation;
  /** Whether the places are marked on the ground. */
  shown: boolean;
  show: (shown: boolean) => void;
  /** The place on the compass. */
  picked: string | null;
  pick: (id: string | null) => void;
  hooks: MapHooks;
  /** The ground's view nearer or farther. */
  zoom: (notches: number) => void;
  /** The places on the gate's world's ground, where they are on its ball (the planet level's marks). */
  marks: () => readonly SurfaceMark[];
  /** The planet's map kept over the ground's view while it fades out, going down; diving, which way (the ground's own hidden meanwhile). */
  keepMaps: boolean;
  diving: 'down' | 'up' | null;
  onShot: (shot: PlanetShot) => void;
  /** The 3D world's moment, which its maps show. */
  moment: number;
  /** The ground's view dragged so many pixels; back over the player; whether it has been moved. */
  pan: (dx: number, dy: number) => void;
  recenter: () => void;
  panned: boolean;
}) {
  const here = useStore(currentPlanet);
  const toggle = (id: string) => pick(picked === id ? null : id);
  const [legend, setLegend] = useState(false);
  const held = useRef<{ x: number; y: number } | null>(null);
  // The planet's map made ready, hidden, a moment after the ground's opens (once its view has risen): so that climbing to it starts at once, the 3D
  // view knowing from the first beat where the map draws the planet.
  const [warm, setWarm] = useState(false);
  useEffect(() => {
    if (warm) return;
    const t = setTimeout(() => setWarm(true), WARM_AFTER);
    return () => clearTimeout(t);
  }, [warm]);
  const deep = level !== 'ground' || keepMaps || diving === 'up';
  const tabs = (
    <nav className="camera-map-levels" aria-label="The map's levels">
      {LEVELS.map((l) => (
        <button key={l} type="button" aria-current={l === level || undefined} onClick={() => go(l)} title={l === levelFor(situation) ? 'Where you are' : undefined}>
          {l === levelFor(situation) && <span className="camera-map-here" aria-label="(where you are)" />}
          {LEVEL_NAMES[l]}
        </button>
      ))}
      <span className="camera-map-legend">
        <button type="button" aria-expanded={legend} onClick={() => setLegend(!legend)} title="What the marks are" aria-label="Legend">
          <PoiIcon kind={LEGEND[0]!.kind} />
        </button>
        {legend && (
          <ul>
            {LEGEND.map((l) => (
              <li key={l.kind}>
                <PoiIcon kind={l.kind} />
                {l.name}
              </li>
            ))}
          </ul>
        )}
      </span>
      <button type="button" className="camera-map-close" onClick={close} title="Close the map (M, or Esc)" aria-label="Close the map">
        ×
      </button>
    </nav>
  );
  return (
    <div className="camera-map" data-level={level} role="dialog" aria-label="Map">
      {(deep || warm) && here && (
        // (Climbing up to it, hidden till the view is where it draws the planet; the 3D view fades it in, or out going down. Over the ground, hidden.)
        <div className="camera-map-deep" data-shown={deep || undefined} inert={!deep} ref={(el) => void (hooks.layer.current = el)} style={!deep || diving === 'up' ? { opacity: 0 } : undefined}>
          <Maps
            level={level === 'ground' ? 'orbit' : level}
            onLevel={go}
            here={here}
            onShut={close}
            marks={marks}
            onMark={(id) => (id === 'you' ? go('ground') : toggle(id))}
            extra={<Places picked={picked} toggle={toggle} hooks={hooks} />}
            onShot={onShot}
            moment={moment}
          />
        </div>
      )}
      {level === 'ground' && !diving && (
        <>
          {/* (The view under it: dragged, it moves, the land held under the mouse; the wheel brings it nearer or takes it farther.) */}
          <div
            className="camera-map-catch"
            onWheel={(e) => zoom(Math.sign(e.deltaY))}
            onPointerDown={(e) => {
              if (e.button !== 0) return;
              held.current = { x: e.clientX, y: e.clientY };
              e.currentTarget.setPointerCapture(e.pointerId);
            }}
            onPointerMove={(e) => {
              if (!held.current) return;
              pan(e.clientX - held.current.x, e.clientY - held.current.y);
              held.current = { x: e.clientX, y: e.clientY };
            }}
            onPointerUp={() => (held.current = null)}
            onPointerCancel={() => (held.current = null)}
          />
          {panned && (
            <button type="button" className="camera-map-recenter" onClick={recenter} title="Back over you" aria-label="Back over you">
              <svg viewBox="0 0 20 20" aria-hidden="true">
                <circle cx="10" cy="10" r="5.5" fill="none" stroke="currentColor" strokeWidth="1.6" />
                <circle cx="10" cy="10" r="2" fill="rgb(238, 127, 79)" />
                <path d="M10 1v4M10 15v4M1 10h4M15 10h4" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
              </svg>
            </button>
          )}
          {shown &&
            POIS.map((p) => (
              <button
                key={p.id}
                type="button"
                className="camera-map-mark"
                data-picked={picked === p.id || undefined}
                ref={(el) => void (el ? hooks.marks.set(p.id, el) : hooks.marks.delete(p.id))}
                onClick={() => toggle(p.id)}
                title={picked === p.id ? `${p.name}: off the compass` : `${p.name}: on the compass`}
                aria-label={p.name}
              >
                <PoiIcon kind={p.kind} />
              </button>
            ))}
          <aside className="camera-trial-panel camera-map-panel">
            <h2>
              Round you
              <HelpTip label="The ground">
                The land round you from above, turned as you look. Drag it to look elsewhere (the button at the bottom right brings it back over you); the wheel brings it nearer or takes it farther. The places worth going to are marked: pick one to see it on the compass at the top of the view. On foot you may walk on while it is open. The planet, its star system and the galaxy are the next levels out.
              </HelpTip>
            </h2>
            <dl className="camera-map-facts" ref={(el) => void (hooks.facts.current = el)} />
            <label>
              <input type="checkbox" checked={shown} onChange={(e) => show(e.target.checked)} /> Mark the places
            </label>
            <Places picked={picked} toggle={toggle} hooks={hooks} />
          </aside>
        </>
      )}
      {tabs}
    </div>
  );
}

/** The places worth going to, each put on the compass or taken off it, how far it is. */
function Places({ picked, toggle, hooks }: { picked: string | null; toggle: (id: string) => void; hooks: MapHooks }): ReactNode {
  return (
    <ul className="camera-map-pois">
      {POIS.map((p) => (
        <li key={p.id}>
          <button type="button" aria-pressed={picked === p.id} onClick={() => toggle(p.id)} title={picked === p.id ? 'Off the compass' : 'On the compass'}>
            <PoiIcon kind={p.kind} />
            {p.name}
          </button>
          <span ref={(el) => void (el ? hooks.far.set(p.id, el) : hooks.far.delete(p.id))} />
        </li>
      ))}
    </ul>
  );
}
