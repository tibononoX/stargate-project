// The planet, in words (the owner's request): its weather now and to come (./Forecast.tsx), then what it is like, what it is made of and
// what its sky does (lib/planetDetails.ts), refreshed every second while shown (the weather and the local time move; the time
// matches the corner's clock, ./Dhd.tsx). On the open DHD's right, in its drawer, as the address book is on its left (`PlanetSide`; the owner's
// request, 2026-12-08), with the planet of the address lit on the DHD beside the one we are on; where there is no room there (a phone, a narrow
// window, the SGC's whole keyboard), in the menu's panel on the left, behind its button, as before (`PlanetDetails`).
import { skyClock } from '@stargate/shared';
import { useEffect, useMemo, useState, type CSSProperties } from 'react';
import type { Planet } from '../lib/api.ts';
import { planetDetails, worldOf } from '../lib/planetDetails.ts';
import { destinationOf, planetClock } from '../lib/state.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';
import { Forecast } from './Forecast.tsx';
import './planetSide.css';

/** The server's time, each second while `on`. */
function useSeconds(on: boolean): number {
  const [now, setNow] = useState(serverNow);
  useEffect(() => {
    if (!on) return;
    setNow(serverNow());
    const timer = setInterval(() => setNow(serverNow()), 1000);
    return () => clearInterval(timer);
  }, [on]);
  return now;
}

function Body({ planet, now }: { planet: Planet; now: number }) {
  return (
    <div className="detailsBody">
      <Forecast key={planet.id} planet={planet} now={now} />
      <div className="detailsInfo">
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
    </div>
  );
}

/** The planet we are on, or the one whose address is lit on the DHD: which is shown, and the two to pick from. */
function usePicked(): { here: Planet | null; there: Planet | null; shown: Planet | null; pick: (there: boolean) => void } {
  const here = useStore(currentPlanet) ?? null;
  const there = useStore((s) => destinationOf(s.planets, s.ui.selected, s.world.planetId)) ?? null;
  // (Another address lit: it is the one shown; none, or once there: where we are.)
  const [picked, setPicked] = useState<{ of: number | null; there: boolean }>({ of: null, there: true });
  const far = there !== null && (picked.of === there.id ? picked.there : true);
  return { here, there, shown: far ? there : here, pick: (to) => setPicked({ of: there?.id ?? null, there: to }) };
}

function Head({ here, there, shown, pick }: ReturnType<typeof usePicked>) {
  if (!there || !here) return <h2>{here ? here.name : '...'}</h2>;
  return (
    <div className="psTabs" role="tablist" aria-label="Which planet">
      {[here, there].map((p) => (
        <button key={p.id} type="button" role="tab" aria-selected={p === shown} title={p === here ? `${p.name}: you are here` : `${p.name}: the address lit on the DHD`} onClick={() => pick(p === there)}>
          {p.name}
        </button>
      ))}
    </div>
  );
}

export function PlanetDetails() {
  const picked = usePicked();
  const open = useStore((s) => s.ui.panels.planet && !s.planetDocked);
  const close = useStore((s) => s.closePanel);
  const now = useSeconds(open);
  return (
    <div className={open ? 'planetDetails open' : 'planetDetails'} aria-hidden={!open}>
      <header className="detailsHeader">
        <Head {...picked} />
        <button type="button" className="closeChat" onClick={() => close('planet')} aria-label="Close the planet details">
          X
        </button>
      </header>
      {picked.shown && open && <Body key={picked.shown.id} planet={picked.shown} now={now} />}
    </div>
  );
}

/** The time there (none under Cheyenne Mountain, as in the corner). */
function Clock({ planet, now }: { planet: Planet; now: number }) {
  const { env } = useMemo(() => worldOf(planet), [planet]);
  return planet.alarm ? null : <time title={`Local time on ${planet.name}`}>{planetClock(skyClock(env, planet.seed, now).hour)}</time>;
}

/** On the open DHD's right, in its drawer. */
export function PlanetSide({ open, style }: { open: boolean; style: CSSProperties }) {
  const picked = usePicked();
  const now = useSeconds(open);
  return (
    <div className={open ? 'planetDetails planetSide open' : 'planetDetails planetSide'} style={style} inert={!open}>
      <header className="detailsHeader">
        <Head {...picked} />
        {picked.shown && <Clock planet={picked.shown} now={now} />}
      </header>
      {picked.shown && <Body key={picked.shown.id} planet={picked.shown} now={now} />}
    </div>
  );
}
