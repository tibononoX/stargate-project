// The hub, the site's home page (the owner's request, 2026-12-07): every tool of the game, for the admins and the super admin; the
// server sends anyone else to the game (shared tools.ts). Plain links: each page is asked of the server, which checks again.
import { GAME_PATH } from '@stargate/shared';
import { useEffect } from 'react';
import './hub.css';
import { TOOLS } from './tools.ts';

export function Hub() {
  useEffect(() => {
    const title = document.title;
    document.title = 'Stargate: hub';
    return () => {
      document.title = title;
    };
  }, []);
  return (
    <main className="hub">
      <h1>Stargate hub</h1>
      {TOOLS.map((group) => (
        <section key={group.title}>
          <h2>{group.title}</h2>
          <ul>
            {group.tools.map((tool) => (
              <li key={tool.path}>
                <a className={tool.path === GAME_PATH ? 'hub-play' : undefined} href={tool.path + (tool.query ?? '')}>
                  <span className="hub-glyph" aria-hidden="true">
                    {tool.glyph}
                  </span>
                  <span>
                    <strong>{tool.name}</strong>
                    {tool.about}
                  </span>
                </a>
              </li>
            ))}
          </ul>
        </section>
      ))}
    </main>
  );
}
