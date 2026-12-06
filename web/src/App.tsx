// The app: starts the session (account, planets, socket) once, then shows the page for the address.
import { lazy, Suspense, useEffect } from 'react';
import { GatePage } from './features/GatePage.tsx';
import { PerfOverlay } from './features/PerfOverlay.tsx';
import { lockAnimations, setFrameLimit } from './lib/frameClock.ts';
import { useStore } from './lib/store.ts';
import { useRoute } from './lib/router.ts';
import { startSession } from './lib/session.ts';
import { setSessionLogging } from './lib/sessionRecorder.ts';
import { LoginPage, LogoutPage } from './pages/AuthPages.tsx';
import { LegalPage } from './pages/LegalPage.tsx';
import { PlanetEditorPage } from './pages/PlanetEditorPage.tsx';
import { ForgotPage, ResetPage } from './pages/RecoveryPages.tsx';
import { SignupPage } from './pages/SignupPage.tsx';

// The scene viewer (/viewer): its own chunk, loaded only there.
const SceneViewer = lazy(() => import('./viewer/SceneViewer.tsx').then((m) => ({ default: m.SceneViewer })));

// The galaxy explorer (/galaxyexplorer), the same.
const GalaxyExplorer = lazy(() => import('./galaxy/GalaxyExplorer.tsx').then((m) => ({ default: m.GalaxyExplorer })));

let started = false;

export function App() {
  const route = useRoute();
  useEffect(() => {
    // Once per page load (React's StrictMode runs effects twice in development). Not for the scene viewer, the
    // galaxy explorer or the legal page: they play no part in the game (no socket, their visitors are not players yet).
    if (started || route === 'viewer' || route === 'galaxy' || route === 'legal') return;
    started = true;
    void startSession();
  }, [route]);

  // The whole game on the clock's beat, at most the player's frame rate limit (60 by default; lib/frameClock.ts):
  // its CSS animations held to it too, unless the player lets the browser run them (lib/settings.ts).
  // The performance log records while the player has it on (off by default; lib/sessionLog.ts).
  useEffect(() => {
    const { settings } = useStore.getState();
    setFrameLimit(settings.fpsLimit);
    setSessionLogging(settings.sessionLog);
    let unlock = settings.browserAnimations ? null : lockAnimations();
    const unsubscribe = useStore.subscribe((s, prev) => {
      if (s.settings.fpsLimit !== prev.settings.fpsLimit) setFrameLimit(s.settings.fpsLimit);
      if (s.settings.sessionLog !== prev.settings.sessionLog) setSessionLogging(s.settings.sessionLog);
      if (s.settings.browserAnimations !== prev.settings.browserAnimations) {
        unlock?.();
        unlock = s.settings.browserAnimations ? null : lockAnimations();
      }
    });
    return () => {
      unsubscribe();
      unlock?.();
    };
  }, []);

  return (
    <div className="App">
      {page(route)}
      <PerfOverlay />
    </div>
  );
}

function page(route: ReturnType<typeof useRoute>) {
  switch (route) {
    case 'login':
      return <LoginPage />;
    case 'logout':
      return <LogoutPage />;
    case 'signup':
      return <SignupPage />;
    case 'forgot':
      return <ForgotPage />;
    case 'reset':
      return <ResetPage />;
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
    case 'galaxy':
      return (
        <Suspense fallback={null}>
          <GalaxyExplorer />
        </Suspense>
      );
    default:
      return <GatePage />;
  }
}
