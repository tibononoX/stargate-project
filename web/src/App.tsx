// The app: starts the session (account, planets, socket) once, then shows the page for the address.
import { useEffect } from 'react';
import { GatePage } from './features/GatePage.tsx';
import { useRoute } from './lib/router.ts';
import { startSession } from './lib/session.ts';
import { LoginPage, LogoutPage } from './pages/AuthPages.tsx';
import { PlanetEditorPage } from './pages/PlanetEditorPage.tsx';
import { SignupPage } from './pages/SignupPage.tsx';

let started = false;

export function App() {
  const route = useRoute();
  useEffect(() => {
    // Once per page load (React's StrictMode runs effects twice in development).
    if (started) return;
    started = true;
    void startSession();
  }, []);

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
    default:
      return <GatePage />;
  }
}
