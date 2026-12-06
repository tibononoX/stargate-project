// Who is online, as in the live app (components/UserList.jsx): this planet by default, or everyone with
// their planet. Name colours by role (admin, player, guest).
import { useState } from 'react';
import { ROLE_CLASS } from './Chat.tsx';
import { currentPlanet, useStore } from '../lib/store.ts';

export function UserList() {
  const players = useStore((s) => s.world.players);
  const planets = useStore((s) => s.planets);
  const planet = useStore(currentPlanet);
  const open = useStore((s) => s.ui.panels.users);
  const close = useStore((s) => s.closePanel);
  const [planetOnly, setPlanetOnly] = useState(true);

  const here = players.filter((p) => p.planetId === planet?.id);
  const shown = planetOnly ? here : players;
  const planetName = (id: number) => planets.find((p) => p.id === id)?.name ?? 'Unknown planet';

  return (
    <div className={open ? 'userInfos' : 'userInfos closed'} aria-hidden={!open}>
      <header className="userInfoHeader">
        <p>
          {shown.length}{' '}
          {planetOnly ? `user${shown.length > 1 ? 's' : ''} on ${planet?.name ?? ''}` : `user${players.length > 1 ? 's' : ''} connected`}
        </p>
        <label>
          <input type="checkbox" checked={planetOnly} title="Switch between all users and current planet users." onChange={(e) => setPlanetOnly(e.target.checked)} />
          Planet filter
        </label>
        <button type="button" className="closeChat" onClick={() => close('users')} aria-label="Close the player list">
          X
        </button>
      </header>
      <ul className="userList">
        {shown.map((p) => (
          <li className="userLine" key={p.id}>
            <p>
              <span className={ROLE_CLASS[p.role]}>{p.name}</span> {!planetOnly && planetName(p.planetId)}
            </p>
          </li>
        ))}
      </ul>
    </div>
  );
}
