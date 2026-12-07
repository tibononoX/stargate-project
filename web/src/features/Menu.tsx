// The menu, as in the live app (components/Menu.jsx): a button column on each side, the panels in the
// middle (address book, chat, players; the planet details, the star system, the galaxy map and the settings, new), "Connected as ..." in the
// corner. It rises with the DHD. An admin's eye at the top of the right column: the game as a player sees it.
import addressIcon from '../assets/icons/addressbook.png';
import addressIconOn from '../assets/icons/active/addressbook.png';
import asPlayerIcon from '../assets/icons/asplayer.svg';
import asPlayerIconOn from '../assets/icons/active/asplayer.svg';
import chatIcon from '../assets/icons/chat.png';
import chatIconOn from '../assets/icons/active/chat.png';
import loginIcon from '../assets/icons/login.svg';
import logoutIcon from '../assets/icons/logout.png';
import detailsIcon from '../assets/icons/planetinfo.svg';
import detailsIconOn from '../assets/icons/active/planetinfo.svg';
import settingsIcon from '../assets/icons/settings.svg';
import galaxyIcon from '../assets/icons/galaxy.svg';
import galaxyIconOn from '../assets/icons/active/galaxy.svg';
import systemIcon from '../assets/icons/starsystem.svg';
import systemIconOn from '../assets/icons/active/starsystem.svg';
import settingsIconOn from '../assets/icons/active/settings.svg';
import signupIcon from '../assets/icons/signup.png';
import usersIcon from '../assets/icons/users.png';
import usersIconOn from '../assets/icons/active/users.png';
import { canSeeAsPlayer } from '../lib/rights.ts';
import { navigate } from '../lib/router.ts';
import { useStore } from '../lib/store.ts';
import { AddressBook } from './AddressBook.tsx';
import { Chat } from './Chat.tsx';
import { MapPanel } from './MapPanel.tsx';
import { PlanetDetails } from './PlanetDetails.tsx';
import { SettingsPanel } from './SettingsPanel.tsx';
import { UserList } from './UserList.tsx';

export function Menu() {
  const panels = useStore((s) => s.ui.panels);
  const unread = useStore((s) => s.ui.unread);
  const dhdOpen = useStore((s) => s.ui.dhdOpen);
  const players = useStore((s) => s.world.players.length);
  const me = useStore((s) => s.me);
  const you = useStore((s) => s.world.you);
  const toggle = useStore((s) => s.togglePanel);
  const asPlayer = useStore((s) => s.asPlayer);
  const setAsPlayer = useStore((s) => s.setAsPlayer);
  const chatCount = unread.global + unread.planet;

  return (
    <div className={dhdOpen ? 'menuContainer dhdOpened' : 'menuContainer'}>
      <ul className="navMenu left">
        <NavButton label="Address book" active={panels.addressBook} icon={panels.addressBook ? addressIconOn : addressIcon} onClick={() => toggle('addressBook')} />
        <NavButton label="Planet details" active={panels.planet} icon={panels.planet ? detailsIconOn : detailsIcon} onClick={() => toggle('planet')} />
        <NavButton label="Star system" active={panels.system} icon={panels.system ? systemIconOn : systemIcon} onClick={() => toggle('system')} />
        <NavButton label="Galaxy map" active={panels.galaxy} icon={panels.galaxy ? galaxyIconOn : galaxyIcon} onClick={() => toggle('galaxy')} />
      </ul>
      <div className="menuMid">
        <AddressBook />
        <PlanetDetails />
        <MapPanel />
        <Chat />
        <UserList />
        <SettingsPanel />
      </div>
      <ul className="navMenu right">
        {/* Admins and the super admin: the game as a player sees it (the owner's request, 2026-12-05), at the top. */}
        {canSeeAsPlayer(me) && (
          <NavButton
            label={asPlayer ? 'Seeing it as a player: back to admin' : 'See it as a player'}
            active={asPlayer}
            icon={asPlayer ? asPlayerIconOn : asPlayerIcon}
            onClick={() => setAsPlayer(!asPlayer)}
          />
        )}
        <NavButton label="Players online" active={panels.users} icon={panels.users ? usersIconOn : usersIcon} count={players > 1 ? players : 0} onClick={() => toggle('users')} />
        <NavButton label="Chat" active={panels.chat} icon={panels.chat ? chatIconOn : chatIcon} count={chatCount} onClick={() => toggle('chat')} />
        <NavButton label="Settings" active={panels.settings} icon={panels.settings ? settingsIconOn : settingsIcon} onClick={() => toggle('settings')} />
        {me ? (
          <>
            <NavButton label="Log out" icon={logoutIcon} onClick={() => navigate('/logout')} />
          </>
        ) : (
          <>
            <NavButton label="Log in" icon={loginIcon} onClick={() => navigate('/login')} />
            <NavButton label="Sign up" icon={signupIcon} onClick={() => navigate('/signup')} />
          </>
        )}
      </ul>
      <p className="connectedInfo">Connected as {you?.name ?? '...'}</p>
    </div>
  );
}

function NavButton(props: { label: string; icon: string; active?: boolean; count?: number; onClick: () => void }) {
  return (
    <li className={props.active ? 'navButton active' : 'navButton'}>
      <button type="button" className="navButtonLink" onClick={props.onClick} title={props.label} aria-label={props.label} aria-pressed={props.active}>
        <img src={props.icon} className="menuIcon" alt="" />
        {props.count ? <p className="menuCounter">{props.count}</p> : null}
      </button>
    </li>
  );
}
