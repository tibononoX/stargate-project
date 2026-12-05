// The planet details panel (the owner's request), in the address book's place on the left: the current planet
// described in words, then what it is made of and what its sky does (lib/planetDetails.ts), refreshed every second while open (the
// weather and the local time move; the time matches the DHD dock's clock).
import { useEffect, useState } from 'react';
import { planetDetails } from '../lib/planetDetails.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';

export function PlanetDetails() {
  const planet = useStore(currentPlanet);
  const open = useStore((s) => s.ui.panels.planet);
  const close = useStore((s) => s.closePanel);
  const [now, setNow] = useState(serverNow);
  useEffect(() => {
    if (!open) return;
    setNow(serverNow());
    const timer = setInterval(() => setNow(serverNow()), 1000);
    return () => clearInterval(timer);
  }, [open]);

  return (
    <div className={open ? 'planetDetails open' : 'planetDetails'} aria-hidden={!open}>
      <header className="detailsHeader">
        <h2>{planet ? planet.name : '...'}</h2>
        <button type="button" className="closeChat" onClick={() => close('planet')} aria-label="Close the planet details">
          X
        </button>
      </header>
      {planet && open && (
        <div className="detailsBody">
          {planetDetails(planet, now).map((section) => (
            <section key={section.title}>
              <h3>{section.title}</h3>
              {section.text?.map((paragraph, i) => (
                <p className="detailsText" key={i}>
                  {paragraph}
                </p>
              ))}
              <dl>
                {section.rows.map((row) => (
                  <div className="detailsRow" key={row.label}>
                    <dt>{row.label}</dt>
                    <dd>{row.value}</dd>
                  </div>
                ))}
              </dl>
            </section>
          ))}
        </div>
      )}
    </div>
  );
}
