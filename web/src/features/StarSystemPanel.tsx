// The star system panel (the owner's request, 2026-12-05), under the planet details in the left column and in the
// same place (opening one closes the others): the current planet's star system map (features/StarMap.tsx: live, every
// body clickable down to the moons; drawn only while the panel is open), then its list of bodies and its facts
// (features/world/facts.tsx SystemFacts), or the card of the body picked. Earth's is the real Solar System (shared
// solar.ts, solarBodies.ts).
import { useMemo } from 'react';
import { worldOf } from '../lib/planetDetails.ts';
import { currentPlanet, useStore } from '../lib/store.ts';
import { StarMap } from './StarMap.tsx';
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
          <StarMap env={world.env} seed={planet.seed} system={world.system} name={planet.name} place="panel">
            <SystemFacts system={world.system} />
          </StarMap>
        </div>
      )}
    </div>
  );
}
