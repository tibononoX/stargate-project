// Login and logout. After either, the socket is reopened so the server sees the new identity.
import { GAME_PATH } from '@stargate/shared';
import { useEffect, useState, type FormEvent } from 'react';
import { api, ApiError } from '../lib/api.ts';
import { navigate } from '../lib/router.ts';
import { sessionChanged } from '../lib/session.ts';
import { useStore } from '../lib/store.ts';

/** The address typed on the login page, carried over to /forgot (pages/RecoveryPages.tsx; in memory only). */
let typedEmail = '';
export const emailTypedAtLogin = (): string => typedEmail;

export function LoginPage() {
  const me = useStore((s) => s.me);
  const [email, setEmail] = useState('');
  const [password, setPassword] = useState('');
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);
  // "Forgot your password?" only where the server can send the email (SMTP set up).
  const [recovery, setRecovery] = useState(false);
  useEffect(() => {
    let live = true;
    void api
      .recoveryAvailable()
      .then((available) => live && setRecovery(available))
      .catch(() => undefined);
    return () => {
      live = false;
    };
  }, []);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError('');
    try {
      await api.login(email, password);
      await sessionChanged();
      navigate(GAME_PATH, { replace: true });
    } catch (e) {
      setError(e instanceof ApiError ? (e.code === 'rate_limited' ? 'Too many attempts, try again later' : e.message) : 'Something went wrong');
    } finally {
      setBusy(false);
    }
  };

  if (me) {
    return (
      <AuthFrame title="Log in">
        <p>You are logged in as {me.username}.</p>
        <button type="button" onClick={() => navigate(GAME_PATH)}>
          Back to the gate
        </button>
      </AuthFrame>
    );
  }
  return (
    <AuthFrame title="Log in">
      <form className="form" onSubmit={(e) => void submit(e)}>
        <label>
          Email
          <input type="text" autoComplete="username" value={email} onChange={(e) => setEmail(e.target.value)} required />
        </label>
        <label>
          Password
          <input type="password" autoComplete="current-password" value={password} onChange={(e) => setPassword(e.target.value)} required />
        </label>
        {recovery && (
          <p className="forgotLink">
            <button
              type="button"
              className="link"
              onClick={() => {
                typedEmail = email.trim();
                navigate('/forgot');
              }}
            >
              Forgot your password?
            </button>
          </p>
        )}
        {error && <p className="form-error">{error}</p>}
        <button type="submit" disabled={busy}>
          {busy ? 'Logging in...' : 'Log in'}
        </button>
      </form>
      <p>
        No account?{' '}
        <button type="button" className="link" onClick={() => navigate('/signup')}>
          Sign up
        </button>{' '}
        or{' '}
        <button type="button" className="link" onClick={() => navigate(GAME_PATH)}>
          play as a guest
        </button>
      </p>
    </AuthFrame>
  );
}

export function LogoutPage() {
  useEffect(() => {
    void api
      .logout()
      .catch(() => undefined)
      .then(() => sessionChanged())
      .then(() => navigate(GAME_PATH, { replace: true }));
  }, []);
  return (
    <AuthFrame title="Log out">
      <p>Logging out...</p>
    </AuthFrame>
  );
}

/**
 * The frame of the pages that are not the gate (login, sign-up, the planet editor, the legal page), with the
 * link to the legal page at their foot (`legal`: false on that page itself).
 */
/** The link to /legal at the foot of every page outside the gate (never from the gate itself). */
export function LegalLink() {
  return (
    <p className="legalLink">
      <button type="button" className="link" onClick={() => navigate('/legal')}>
        Legal notice, credits and privacy
      </button>
    </p>
  );
}

export function AuthFrame(props: { title: string; children: React.ReactNode; wide?: boolean; legal?: boolean }) {
  return (
    <div className={props.wide ? 'auth-page wide' : 'auth-page'}>
      <section className="auth-card">
        <h1>{props.title}</h1>
        {props.children}
        {props.legal !== false && <LegalLink />}
      </section>
    </div>
  );
}
