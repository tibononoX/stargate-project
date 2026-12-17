// The star system viewer (web/system.html via systemMain.tsx; on the hub at /tools/system; the owner's requests, 2026-12-09: "a star system
// viewer", then "should just let you see the star system, and when clicking on a planet, besides giving you some info, should give you the option to
// open the 3D Planet Viewer"): a seed's star system, the game's own map (features/StarMap.tsx) filling the page, each body's card as in the game; the
// gate's world's opens it in the 3D planet viewer (/tools/planet3d, src/tuner/planet3d/; docs/PLANET_VIEWER_PLAN.md). ?seed=3000. Nothing kept.
import { seededPlanet } from '@stargate/shared';
import { useEffect, useMemo, useState } from 'react';
import '../../app.css';
import { StarMap } from '../../features/StarMap.tsx';
import { Back } from './Back.tsx';
import './system.css';

const asked = new URLSearchParams(location.search);
/** The 3D planet's world (camera/planet.ts). */
export const THE_3D_WORLD = 3000;

export function SystemViewer() {
  const [seed, setSeed] = useState(() => Math.max(1, Math.round(Number(asked.get('seed') ?? THE_3D_WORLD)) || THE_3D_WORLD));
  const [typed, setTyped] = useState(String(seed));
  const env = useMemo(() => seededPlanet(seed), [seed]);
  useEffect(() => history.replaceState(null, '', `${location.pathname}?seed=${seed}`), [seed]);
  const go = (next: number) => {
    const s = Math.max(1, Math.min(2 ** 31 - 1, Math.round(next) || 1));
    setSeed(s);
    setTyped(String(s));
  };

  return (
    <div className="sv ss">
      <header className="ss-bar">
        <Back />
        <h1>Star system viewer</h1>
        <form
          className="sv-seed"
          onSubmit={(e) => {
            e.preventDefault();
            go(Number(typed));
          }}
        >
          <label>
            Seed <input type="number" min={1} value={typed} onChange={(e) => setTyped(e.target.value)} />
          </label>
          <button type="submit">Show</button>
          <button type="button" onClick={() => go(Math.floor(Math.random() * 2_000_000_000) + 1)} title="Another seed, at random">
            Another
          </button>
          <button type="button" onClick={() => go(THE_3D_WORLD)} disabled={seed === THE_3D_WORLD} title="The world of Stargate Galaxy">
            The 3D world
          </button>
        </form>
        <p className="sv-note">Click a body for its card; the gate's world opens in the 3D planet viewer. From the seed alone: nothing here is kept.</p>
      </header>
      <main className="sv-stage ss-stage">
        <div className="sv-map-box">
          <StarMap
            key={seed}
            env={env}
            seed={seed}
            name={`Seed ${seed}`}
            place="stage"
            onCard={(gate) =>
              gate ? (
                <button type="button" className="ss-open" onClick={() => location.assign(`/tools/planet3d?seed=${seed}`)}>
                  Open in the 3D planet viewer
                </button>
              ) : null
            }
          />
        </div>
      </main>
    </div>
  );
}
