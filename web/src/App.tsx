// The app: starts the session (account, planets, socket) once, then shows the page for the address.
import { lazy, Suspense, useEffect } from 'react';
import { GatePage } from './features/GatePage.tsx';
import { useRoute } from './lib/router.ts';
import { startSession } from './lib/session.ts';
import { LoginPage, LogoutPage } from './pages/AuthPages.tsx';
import { LegalPage } from './pages/LegalPage.tsx';
import { PlanetEditorPage } from './pages/PlanetEditorPage.tsx';
import { SignupPage } from './pages/SignupPage.tsx';

// The scene viewer (/viewer): its own chunk, loaded only there.
const SceneViewer = lazy(() => import('./viewer/SceneViewer.tsx').then((m) => ({ default: m.SceneViewer })));

let started = false;

export function App() {
  const route = useRoute();
  useEffect(() => {
    // Once per page load (React's StrictMode runs effects twice in development). Not for the scene viewer or the
    // legal page: they play no part in the game (no socket, their visitors are not players yet).
    if (started || route === 'viewer' || route === 'legal') return;
    started = true;
    void startSession();
  }, [route]);

  return <div className="App">{page(route)}</div>;
}

function page(route: ReturnType<typeof useRoute>) {
  switch (route) {
    case 'login':
      return <LoginPage />;
    case 'logout':
      return <LogoutPage />;
    case 'signup':
      return <SignupPage />;
    case 'planet':
      return <PlanetEditorPage />;
    case 'legal':
      return <LegalPage />;
    case 'viewer':
      return (
        <Suspense fallback={null}>
          <SceneViewer />
        </Suspense>
      );
    default:
      return <GatePage />;
  }
}
