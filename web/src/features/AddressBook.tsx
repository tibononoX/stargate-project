// The address book (the live app's features, redrawn at the owner's request), in the DHD's drawer, on its left (the owner's
// request, 2026-12-07: there whenever the DHD is up; on a phone, where there is no room on its left, over it): every planet alphabetically, the
// current one pinned at the top with its point of origin; a search (names without case or accents, addresses
// glyph for glyph); the one-way and unreachable addresses shown or hidden by two toggles, players' planets and the
// canon worlds (shared loreWorlds.ts) by two more, the hidden worlds one has been to by a fifth once there are some; a
// canon world whose gate is gone marked so; the count. A star on
// each address bookmarks it (kept in this browser, as the toggles are: lib/settings.ts), the current planet's too: the bookmarked ones come first, or alone. Clicking an
// address lights its sequence on the DHD (and, on an EARTH-mode planet, queues it for the auto-dial); clicking it
// again clears it. Each kind keeps its colour (green, orange, red) and says what it is in words too. The galaxy map
// (features/GalaxyMap.tsx) has its toggles, its stars and its way of setting a destination from here.
import { glyphById, glyphByLetter } from '@stargate/shared';
import { Fragment, useState, type CSSProperties } from 'react';
import { send } from '../lib/socket.ts';
import { addressBook, addressBookView, isCanon, selectAddress, type AddressEntry, type Ui } from '../lib/state.ts';
import { currentPlanet, useStore } from '../lib/store.ts';
import { Sign } from './OwnSign.tsx';
import './addressBook.css';

const ONE_WAY_TIP = "Their point of origin is also in your current planet's address: you can travel to them, but not come back.";
const UNREACHABLE_TIP = "Your point of origin is also in their address: you can't travel to them.";
const GONE_TIP = 'Its gate is gone: dialling it fails.';

const KIND: Record<Exclude<AddressEntry['kind'], 'self'>, { className: string; tag: string | null; tip: string }> = {
  twoWay: { className: 'abEntry twoWay', tag: null, tip: 'Click to light its sequence on the DHD' },
  oneWay: { className: 'abEntry oneWay', tag: 'One-way', tip: `One-way. ${ONE_WAY_TIP} Click to light its sequence on the DHD.` },
  unreachable: { className: 'abEntry unreachable', tag: 'Unreachable', tip: `Unreachable. ${UNREACHABLE_TIP}` },
};

/** Lights an address's sequence on the DHD, or clears it when it is the one lit; on an EARTH-mode planet it also becomes the auto-dial queue (live app). */
export function setDestination(entry: AddressEntry): void {
  const { ui, setUi, world, ...store } = useStore.getState();
  const next = selectAddress(ui, entry);
  setUi(() => next);
  const { gate } = world;
  const free = gate !== null && !gate.auto && (gate.phase === 'idle' || (gate.direction === 'inbound' && gate.phase === 'dialing'));
  if (currentPlanet({ ...store, world })?.dialMode !== 'earth' || !free) return;
  const glyphs = [...next.selected].map((l) => glyphByLetter(l)?.id ?? 0);
  void send('gate:queue', { glyphs });
}

/** `place`: beside the DHD, or on a phone over it; there (`open`) whenever the DHD is up. `canonOnly`: the canon worlds alone are in it (Play in 3D, for now), none of what shows or hides the others. `onPick`: told once an address is picked (Play in 3D closes its book then). */
export function AddressBook({ place, open, style, canonOnly = false, onPick }: { place: 'beside' | 'above'; open: boolean; style: CSSProperties; canonOnly?: boolean; onPick?: () => void }) {
  const planets = useStore((s) => s.planets);
  const planet = useStore(currentPlanet);
  const ui = useStore((s) => s.ui);
  const bookmarks = useStore((s) => s.bookmarks);

  const [query, setQuery] = useState('');
  const all = planet ? addressBook(planets, planet, canonOnly ? { ...ui.addressFilters, canon: true } : ui.addressFilters, bookmarks) : [];
  const { here, others, count } = addressBookView(all, query);

  return (
    <div className={`addressBook ${place}${open ? ' open' : ''}`} style={style} inert={!open}>
      <header className="abBar">
        <h2>
          Address book <span className="abCount">{count}</span>
        </h2>
        <input
          type="search"
          className="addressSearch"
          placeholder="Planet or address"
          aria-label="Search the address book"
          value={query}
          maxLength={60}
          onChange={(e) => setQuery(e.target.value)}
          onKeyDown={(e) => e.key === 'Escape' && setQuery('')}
        />
        <AddressFilters canonOnly={canonOnly} />
      </header>
      <ul className="planetList">
        {here && (
          <li className="abHere" aria-label="Current location">
            <span className="abHereLabel">You are here</span>
            <span className="abName">{here.planet.name}</span>
            <span className="glyphs" title="Its address">
              {here.planet.address}
            </span>
            <span className="abPoo">
              Point of origin <span className="glyphs"><Sign letter={glyphById(here.planet.poo)?.letter} address={here.planet.address} /></span>
            </span>
            <Star entry={here} />
          </li>
        )}
        {others.map((entry, i) => {
          const kind = KIND[entry.kind as keyof typeof KIND];
          const selected = ui.selected === entry.sequence;
          const gone = entry.planet.gone;
          const className = `${kind.className}${isCanon(entry.planet) ? ' canon' : ''}${gone ? ' gone' : ''}${selected ? ' selected' : ''}`;
          // The favourites first, under their own heading when there are some.
          const heading = entry.favourite ? i === 0 && 'Favourites' : i > 0 && others[i - 1]!.favourite && 'All the others';
          return (
            <Fragment key={entry.planet.id}>
              {heading && <li className="abGroup">{heading}</li>}
              <li className="abRow">
                <button
                  type="button"
                  className={className}
                  aria-pressed={selected}
                  title={[entry.planet.name, selected ? 'Lit on the DHD: click again to clear it' : gone ? `${GONE_TIP} ${kind.tip}` : kind.tip, gone && entry.planet.goneWhy, entry.planet.about].filter(Boolean).join(' — ')}
                  onClick={() => {
                    setDestination(entry);
                    onPick?.();
                  }}
                >
                  <span className="abEntryTop">
                    <span className="abName">{entry.planet.name}</span>
                    {gone && <span className="abTag">Gate gone</span>}
                    {kind.tag && <span className="abTag">{kind.tag}</span>}
                  </span>
                  <span className="glyphs">{entry.planet.address}</span>
                  {selected && gone && entry.planet.goneWhy && <span className="abWhy">{entry.planet.goneWhy}</span>}
                </button>
                <Star entry={entry} />
              </li>
            </Fragment>
          );
        })}
        {others.length === 0 && (
          <li className="abEmpty">
            {query.trim() ? `No planet or address matches “${query.trim()}”.` : ui.addressFilters.favourites ? 'No bookmarked address: click the star of an address to bookmark it.' : 'No other address.'}
          </li>
        )}
      </ul>
    </div>
  );
}

/** Bookmarks an address, or takes it off the favourites. */
export function Star({ entry }: { entry: AddressEntry }) {
  const toggleBookmark = useStore((s) => s.toggleBookmark);
  return (
    <button
      type="button"
      className={entry.favourite ? 'abStar on' : 'abStar'}
      aria-pressed={entry.favourite}
      aria-label={entry.favourite ? `Remove ${entry.planet.name} from your favourites` : `Bookmark ${entry.planet.name}`}
      title={entry.favourite ? 'Bookmarked: click to remove it from your favourites' : 'Bookmark this address'}
      onClick={() => toggleBookmark(entry.planet.id)}
    >
      {entry.favourite ? '★' : '☆'}
    </button>
  );
}

/** What the book shows, and the galaxy map with it: kept in this browser (lib/settings.ts). */
export function AddressFilters({ canonOnly = false }: { canonOnly?: boolean }) {
  const planets = useStore((s) => s.planets);
  const filters = useStore((s) => s.ui.addressFilters);
  const setUi = useStore((s) => s.setUi);
  const toggle = (key: keyof Ui['addressFilters']) => setUi((u) => ({ ...u, addressFilters: { ...u.addressFilters, [key]: !u.addressFilters[key] } }));
  return (
    <div className="abFilters" role="group" aria-label="Show">
      <button type="button" className="abChip oneWay" aria-pressed={filters.oneWay} title={`One-way addresses. ${ONE_WAY_TIP}`} onClick={() => toggle('oneWay')}>
        One-way
      </button>
      <button type="button" className="abChip unreachable" aria-pressed={filters.unreachable} title={`Unreachable addresses. ${UNREACHABLE_TIP}`} onClick={() => toggle('unreachable')}>
        Unreachable
      </button>
      {!canonOnly && (
        <>
          <button type="button" className="abChip players" aria-pressed={filters.players} title="Players' planets" onClick={() => toggle('players')}>
            Players&apos;
          </button>
          <button type="button" className="abChip canon" aria-pressed={filters.canon} title="The canon worlds of the series" onClick={() => toggle('canon')}>
            Canon
          </button>
        </>
      )}
      {planets.some((p) => p.hidden) && (
        <button type="button" className="abChip found" aria-pressed={filters.found} title="The hidden worlds you have been to" onClick={() => toggle('found')}>
          Found
        </button>
      )}
      <button type="button" className="abChip favourites" aria-pressed={filters.favourites} aria-label="Favourites only" title="Only the addresses you bookmarked (with their star)" onClick={() => toggle('favourites')} />
    </div>
  );
}
