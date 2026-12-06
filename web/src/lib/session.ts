// Who is playing: loads the account and the planet list, opens the socket, and starts over after a
// login, signup or logout (the socket's identity comes from the session cookie when it opens).
import { api } from './api.ts';
import { connect } from './socket.ts';
import { useStore } from './store.ts';

export async function startSession(): Promise<void> {
  const store = useStore.getState();
  const [me, planets] = await Promise.all([api.me().catch(() => null), api.planets().catch(() => [])]);
  store.setPlanets(planets);
  store.setMe(me);
  connect();
}

/** After the cookie changed: reread the account and reopen the socket. */
export async function sessionChanged(): Promise<void> {
  const me = await api.me().catch(() => null);
  useStore.getState().setMe(me);
  useStore.getState().forgetFound();
  void api.planets().then((planets) => useStore.getState().setPlanets(planets));
  connect();
}
