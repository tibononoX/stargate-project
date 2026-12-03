// The address book, as in the live app (components/AddressBook.jsx): the one-way / unreachable filters,
// the count, every planet alphabetically. Clicking an address highlights its sequence on the DHD.
import { glyphById, glyphByLetter } from '@stargate/shared';
import { useState } from 'react';
import { send } from '../lib/socket.ts';
import { addressBook, searchAddresses, selectAddress, type AddressEntry } from '../lib/state.ts';
import { currentPlanet, useStore } from '../lib/store.ts';

const KIND_CLASS: Record<AddressEntry['kind'], string> = {
  self: 'planet unreachable',
  twoWay: 'planet',
  oneWay: 'planet oneway',
  unreachable: 'planet unreachable',
};

export function AddressBook() {
  const planets = useStore((s) => s.planets);
  const planet = useStore(currentPlanet);
  const ui = useStore((s) => s.ui);
  const setUi = useStore((s) => s.setUi);
  const close = useStore((s) => s.closePanel);
  const gate = useStore((s) => s.world.gate);
  const open = ui.panels.addressBook;

  const [query, setQuery] = useState('');
  const all = planet ? addressBook(planets, planet, ui.addressFilters) : [];
  const entries = searchAddresses(all, query);
  /** Highlights the sequence; on an EARTH-mode planet it also becomes the auto-dial queue (live app). */
  const pick = (entry: AddressEntry) => {
    const next = selectAddress(ui, entry);
    setUi(() => next);
    const free = gate !== null && !gate.auto && (gate.phase === 'idle' || (gate.direction === 'inbound' && gate.phase === 'dialing'));
    if (planet?.dialMode !== 'earth' || !free) return;
    const glyphs = [...next.selected].map((l) => glyphByLetter(l)?.id ?? 0);
    void send('gate:queue', { glyphs });
  };
  const setFilter = (key: 'oneWay' | 'unreachable', value: boolean) =>
    setUi((u) => ({ ...u, addressFilters: { ...u.addressFilters, [key]: value } }));

  return (
    <div className={open ? 'addressBook open' : 'addressBook'} aria-hidden={!open}>
      <header className="filters">
        <div className="filterContainer">
          <label>
            <input
              type="checkbox"
              checked={ui.addressFilters.oneWay}
              title="Tip: Those destinations point of origin is also in your current planet's address, you can travel to them, but can not come back."
              onChange={(e) => setFilter('oneWay', e.target.checked)}
            />
            Show <span className="oneWayText">one-way</span> addresses
          </label>
          <label>
            <input
              type="checkbox"
              checked={ui.addressFilters.unreachable}
              title="Tip: Those destinations are not reachable, you can not travel to them because your point of origin is also in those destinations addresses."
              onChange={(e) => setFilter('unreachable', e.target.checked)}
            />
            Show <span className="unreachableText">unreachable</span> addresses
          </label>
          <button type="button" className="closeChat" onClick={() => close('addressBook')} aria-label="Close the address book">
            X
          </button>
        </div>
        <input
          type="search"
          className="addressSearch"
          placeholder="Search a planet or an address"
          aria-label="Search the address book"
          value={query}
          maxLength={60}
          onChange={(e) => setQuery(e.target.value)}
        />
        <p>Number of addresses: {query.trim() ? `${entries.length} of ${all.length}` : all.length}</p>
      </header>
      <ul className="planetList">
        {entries.map((entry) => (
          <li
            key={entry.planet.id}
            title="Click to highlight dialing sequence"
            className={`${KIND_CLASS[entry.kind]}${ui.selected === entry.sequence ? ' selected' : ''}`}
            onClick={() => pick(entry)}
          >
            <h3>
              {entry.planet.name} {entry.kind === 'self' ? '(current location)' : ''}
            </h3>
            <h4>
              Address: <span className="glyphs">{entry.planet.address}</span>
            </h4>
            {entry.kind === 'self' && (
              <h4>
                Point of Origin: <span className="glyphs">{glyphById(entry.planet.poo)?.letter}</span>
              </h4>
            )}
          </li>
        ))}
      </ul>
    </div>
  );
}
