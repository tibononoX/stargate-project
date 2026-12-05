// The star system panel (the owner's request, 2026-12-05), under the planet details in the left column and in the
// same place (opening one closes the others): the current planet's star system in 3D (features/SystemMap3D.tsx: drag
// to turn, wheel to zoom, a planet clicked to follow it; on the frame clock's beat, and only while the panel is open),
// then its facts (features/world/facts.tsx SystemFacts). Earth's is the real Solar System (shared solar.ts).
import { useMemo } from 'react';
import { worldOf } from '../lib/planetDetails.ts';
import { currentPlanet, useStore } from '../lib/store.ts';
import { SystemMap3D } from './SystemMap3D.tsx';
import { SystemFacts } from './world/facts.tsx';

export function StarSystemPanel() {
  const planet = useStore(currentPlanet);
  const open = useStore((s) => s.ui.panels.system);
  const close = useStore((s) => s.closePanel);
  const world = useMemo(() => (planet ? worldOf(planet) : null), [planet]);

  return (
    <div className={open ? 'planetDetails starSystemPanel open' : 'planetDetails starSystemPanel'} aria-hidden={!open}>
      <header className="detailsHeader">
        <h2>{planet ? `${planet.name}: its star system` : '...'}</h2>
        <button type="button" className="closeChat" onClick={() => close('system')} aria-label="Close the star system">
          X
        </button>
      </header>
      {planet && world && open && (
        <div className="detailsBody">
          <div className="starSystemMap">
            <SystemMap3D environment={world.env} seed={planet.seed} {...(planet.alarm ? { system: world.system } : {})} />
          </div>
          <SystemFacts system={world.system} />
        </div>
      )}
    </div>
  );
}
