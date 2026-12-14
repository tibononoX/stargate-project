// Play in 3D's pause menu (pause.ts; the owner's request, 2026-12-11): Esc in the game, or its button in the corner. The menu over a dimmed view:
// Resume, Options, Quit; the options on the left, the view still drawn beside them so a change shows as it is made, in four pages: Game (how it
// plays), Graphics, Sound, Debug (what is tuned while making the game: the character, the camera, the controls, the world). Esc, or Back, goes up a step. In the
// desktop app's dev build, Server list too: its list of the servers on this machine (pause.ts `inDevApp`).
import type { ReactNode } from 'react';
import { SERVER_LIST, TABS, TAB_NAMES, inDevApp, type Menu, type Tab } from './pause.ts';

export function PauseMenu({ menu, go, resume, quit, pages }: { menu: Menu; go: (menu: Menu) => void; resume: () => void; quit: () => void; pages: Record<Tab, ReactNode> }) {
  if (menu === null) return null;
  if (menu === 'main')
    return (
      <div className="camera-menu" role="dialog" aria-modal="true" aria-label="Paused">
        <div className="camera-menu-main">
          {/* (No "?" by it: the owner, 2026-12-14, "remove the ? completely from the esc menu, next to Paused".) */}
          <h1>Paused</h1>
          <button type="button" autoFocus onClick={resume}>
            Resume
          </button>
          <button type="button" onClick={() => go(last)}>
            Options
          </button>
          {inDevApp(navigator.userAgent) && (
            <button type="button" onClick={() => (window.top ?? window).location.assign(SERVER_LIST)} title="The servers on this machine, to switch to another (F2)">
              Server list
            </button>
          )}
          <button type="button" onClick={quit}>
            Quit
          </button>
        </div>
      </div>
    );
  last = menu;
  return (
    <div className="camera-menu options" role="dialog" aria-modal="true" aria-label="Options">
      <form className="camera-trial-panel camera-menu-options" onSubmit={(e) => e.preventDefault()}>
        <header>
          <button type="button" className="camera-menu-back" onClick={() => go('main')} title="Back to the menu (Esc)">
            ‹ Back
          </button>
          <h1>Options</h1>
        </header>
        <div className="camera-menu-tabs" role="tablist" aria-label="Options">
          {TABS.map((tab) => (
            <button key={tab} type="button" role="tab" id={`camera-tab-${tab}`} aria-selected={tab === menu} aria-controls="camera-tab-page" onClick={() => go(tab)}>
              {TAB_NAMES[tab]}
            </button>
          ))}
        </div>
        <div className="camera-menu-page" role="tabpanel" id="camera-tab-page" aria-labelledby={`camera-tab-${menu}`}>
          {pages[menu]}
        </div>
      </form>
    </div>
  );
}

/** The options' page last seen: Options opens there again. */
let last: Tab = 'game';
