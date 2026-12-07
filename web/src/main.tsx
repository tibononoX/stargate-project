import { GAME_PATH } from '@stargate/shared';
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { App } from './App.tsx';
import './app.css';

if (/^[/]tools([/]|$)/i.test(location.pathname)) {
  // A tool (hub/tools.ts), each a page of its own: its code is the admins' (server app.ts guardTools), else the game.
  import('./hub/open.ts')
    .then((m) => m.openTool(location.pathname))
    .catch((error: unknown) => {
      if (import.meta.env.DEV) throw error;
      location.replace(GAME_PATH);
    });
} else {
  createRoot(document.getElementById('root')!).render(
    <StrictMode>
      <App />
    </StrictMode>,
  );
}
