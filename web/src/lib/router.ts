// A tiny router on the History API (the app has four routes; no router package needed).
import { useSyncExternalStore } from 'react';

export type Route = 'gate' | 'login' | 'logout' | 'signup';

const listeners = new Set<() => void>();

/** Like the old app: /login, /logout, /signup, and the gate everywhere else. */
export function routeOf(pathname: string): Route {
  const path = pathname.replace(/\/+$/, '').toLowerCase();
  if (path === '/login') return 'login';
  if (path === '/logout') return 'logout';
  if (path === '/signup') return 'signup';
  return 'gate';
}

export function navigate(path: string, options: { replace?: boolean } = {}): void {
  if (options.replace) history.replaceState(null, '', path);
  else history.pushState(null, '', path);
  for (const listener of listeners) listener();
}

function subscribe(listener: () => void) {
  listeners.add(listener);
  window.addEventListener('popstate', listener);
  return () => {
    listeners.delete(listener);
    window.removeEventListener('popstate', listener);
  };
}

export function useRoute(): Route {
  return useSyncExternalStore(subscribe, () => routeOf(location.pathname));
}
