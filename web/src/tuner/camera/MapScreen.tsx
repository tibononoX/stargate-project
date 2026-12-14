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
import type { YouInSpace } from './maps/you.ts';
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
  you,
  navTarget,
  body,
  onTarget,
  keepMaps,
  diving,
  onShot,
  moment,
  pan,
  recenter,
  panned,
  pad,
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
  /** Where the player is in the star system, out in space too (maps/you.ts). */
  you?: () => YouInSpace | null;
  /** The jumper's nav's target, its map id (docs/jumper-plan/13-nav.md phase 3): marked on the star system map. */
  navTarget?: () => string | null;
  /** The body it opens on, at the planet's level (the jumper's nav, its map icon); none, the gate's world. */
  body?: string | null;
  /** Setting the jumper's target from a body's card (docs/jumper-plan/13-nav.md). */
  onTarget?: (id: string | null) => void;
  /** The planet's map kept over the ground's view while it fades out, going down; diving, which way (the ground's own hidden meanwhile). */
  keepMaps: boolean;
  diving: 'down' | 'up' | null;
  onShot: (shot: PlanetShot) => void;
  /** The 3D world's moment, which its maps show: its clock, read as they draw (dayClock.ts). */
  moment: () => number;
  /** The ground's view dragged so many pixels; back over the player; whether it has been moved. */
  pan: (dx: number, dy: number) => void;
  recenter: () => void;
  panned: boolean;
  /** A controller used last: the hint shows its Back button, not Esc. */
  pad: boolean;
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
  // The levels as icons (the owner's request, 2026-12-13), the one shown named under its own, the one where the player is marked.
  const tabs = (
    <nav className="camera-map-levels" aria-label="The map's levels">
      {LEVELS.map((l) => {
        const isHere = l === levelFor(situation);
        return (
          <button key={l} type="button" aria-current={l === level || undefined} aria-label={LEVEL_NAMES[l]} onClick={() => go(l)} title={isHere ? `${LEVEL_NAMES[l]}: where you are` : LEVEL_NAMES[l]}>
            <LevelIcon level={l} />
            {isHere && <span className="camera-map-here" />}
            {l === level && <span className="camera-map-level-name">{LEVEL_NAMES[l]}</span>}
          </button>
        );
      })}
    </nav>
  );
  // The bottom right corner (the owner's request, 2026-12-13): the legend where there are marks to tell (the ground's and the planet's), over it the
  // button back over the player, under it how to shut the map (Esc, or a controller's Back: whichever was used last), which shuts it clicked too.
  const marked = (level === 'ground' || level === 'orbit') && !diving;
  const corner = (
    <div className="camera-map-corner">
      {level === 'ground' && !diving && panned && (
        <button type="button" className="camera-map-recenter" onClick={recenter} title="Back over you" aria-label="Back over you">
          <svg viewBox="0 0 20 20" aria-hidden="true">
            <circle cx="10" cy="10" r="5.5" fill="none" stroke="currentColor" strokeWidth="1.6" />
            <circle cx="10" cy="10" r="2" fill="rgb(238, 127, 79)" />
            <path d="M10 1v4M10 15v4M1 10h4M15 10h4" stroke="currentColor" strokeWidth="1.6" strokeLinecap="round" />
          </svg>
        </button>
      )}
      {marked && (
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
      )}
      <button type="button" className="camera-map-exit" onClick={close} aria-label="Close the map">
        Press {pad ? <PadBack /> : <kbd>Esc</kbd>} to exit
      </button>
    </div>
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
            you={you}
            navTarget={navTarget}
            body={body}
            onTarget={onTarget}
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
      {corner}
      {tabs}
    </div>
  );
}

/** Each level's icon: the land round one, the planet, its star with its planets going round, the galaxy. */
function LevelIcon({ level }: { level: Level }) {
  const line = { fill: 'none', stroke: 'currentColor', strokeWidth: 1.6, strokeLinejoin: 'round' as const, strokeLinecap: 'round' as const };
  return (
    <svg className="camera-map-level-icon" viewBox="0 0 24 24" aria-hidden="true">
      {level === 'ground' && (
        <>
          <path d="M2.5 20L8.5 11.5L12.5 16.5L15.5 13L21.5 20Z" {...line} />
          <path d="M16.5 3.2a3 3 0 0 1 3 3c0 2.2-3 5.1-3 5.1s-3-2.9-3-5.1a3 3 0 0 1 3-3z" {...line} />
          <circle cx="16.5" cy="6.2" r="0.9" fill="currentColor" />
        </>
      )}
      {/* (A ringed planet, the ring's back half behind the ball.) */}
      {level === 'orbit' && (
        <>
          <circle cx="12" cy="12" r="6" {...line} />
          <path d="M21.96 8.37 L22.02 8.92 L21.83 9.54 L21.4 10.22 L20.74 10.94 L19.87 11.7 L18.8 12.45 L17.56 13.2 L16.18 13.92 L14.71 14.59 L13.16 15.19 L11.59 15.72 L10.03 16.16 L8.51 16.49 L7.09 16.72 L5.78 16.82 L4.63 16.81 L3.65 16.68 L2.89 16.44 L2.34 16.08 L2.04 15.63" {...line} />
          <path d="M2.04 15.63 L1.98 15.08 L2.17 14.46 L2.6 13.78 L3.26 13.06 L4.13 12.3 L4.65 11.93 M17.58 7.22 L18.82 7.17 L19.89 7.24 L20.76 7.43 L21.41 7.73 L21.84 8.14 L21.96 8.37" {...line} />
        </>
      )}
      {/* (Its star, two orbits seen from above, a planet on each.) */}
      {level === 'system' && (
        <>
          <circle cx="12" cy="12" r="2.8" fill="currentColor" />
          <circle cx="12" cy="12" r="6.6" {...line} strokeWidth={1.2} />
          <circle cx="12" cy="12" r="10.2" {...line} strokeWidth={1.2} />
          <circle cx="16.67" cy="7.33" r="1.7" fill="currentColor" />
          <circle cx="2.42" cy="15.49" r="2" fill="currentColor" />
        </>
      )}
      {/* (Two arms on a logarithmic spiral from its middle, a few stars.) */}
      {level === 'galaxy' && (
        <>
          <circle cx="12" cy="12" r="2.1" fill="currentColor" />
          <path d="M13.55 12.32 L13.57 12.68 L13.48 13.07 L13.26 13.47 L12.9 13.85 L12.38 14.18 L11.72 14.44 L10.93 14.57 L10.03 14.55 L9.07 14.33 L8.11 13.89 L7.2 13.22 L6.44 12.29 L5.91 11.13 L5.7 9.77 L5.91 8.26 L6.61 6.67 L7.87 5.1 L9.72 3.68" {...line} />
          <path d="M10.45 11.68 L10.43 11.32 L10.52 10.93 L10.74 10.53 L11.1 10.15 L11.62 9.82 L12.28 9.56 L13.07 9.43 L13.97 9.45 L14.93 9.67 L15.89 10.11 L16.8 10.78 L17.56 11.71 L18.09 12.87 L18.3 14.23 L18.09 15.74 L17.39 17.33 L16.13 18.9 L14.28 20.32" {...line} />
          <circle cx="19.6" cy="4.8" r="0.9" fill="currentColor" />
          <circle cx="4.3" cy="19.4" r="0.8" fill="currentColor" />
          <circle cx="21" cy="19.6" r="0.6" fill="currentColor" />
        </>
      )}
    </svg>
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

/** A controller's Back button, as an Xbox draws its View button: two windows, one over the other. */
function PadBack() {
  return (
    <svg className="camera-map-pad" viewBox="0 0 20 20" role="img" aria-label="Back">
      <circle cx="10" cy="10" r="9" fill="rgba(26, 26, 30, 0.75)" stroke="currentColor" strokeWidth="1.2" />
      <rect x="5" y="5.6" width="6.6" height="5.4" rx="1" fill="none" stroke="currentColor" strokeWidth="1.2" />
      <rect x="8.4" y="9" width="6.6" height="5.4" rx="1" fill="rgb(26, 26, 30)" stroke="currentColor" strokeWidth="1.2" />
    </svg>
  );
}
