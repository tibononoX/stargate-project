// A tiny router on the History API (the app has ten routes; no router package needed).
import { useSyncExternalStore } from 'react';

export type Route = 'gate' | 'login' | 'logout' | 'signup' | 'forgot' | 'reset' | 'planet' | 'viewer' | 'galaxy' | 'legal';

const listeners = new Set<() => void>();

/**
 * Like the old app: /login, /logout, /signup, and the gate everywhere else; plus /forgot and /reset (password
 * recovery: the emailed link opens /reset), /planet, the planet editor, /legal (legal notice, credits, privacy)
 * and /viewer, the scene viewer, and /galaxyexplorer, the galaxy explorer (linked from nowhere: for those who have the link).
 */
export function routeOf(pathname: string): Route {
  const path = pathname.replace(/\/+$/, '').toLowerCase();
  if (path === '/login') return 'login';
  if (path === '/logout') return 'logout';
  if (path === '/signup') return 'signup';
  if (path === '/forgot') return 'forgot';
  if (path === '/reset') return 'reset';
  if (path === '/planet') return 'planet';
  if (path === '/viewer') return 'viewer';
  if (path === '/galaxyexplorer') return 'galaxy';
  if (path === '/legal') return 'legal';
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
