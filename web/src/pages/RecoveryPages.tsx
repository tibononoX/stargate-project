// Password recovery (the owner's request, 2026-12-04): /forgot asks for a link by email, /reset chooses a new
// password with it (server/src/auth/recovery.ts). The link's token comes after a # (it never reaches the server's
// logs); the page takes it out of the address at once, so it isn't left in the history or on screen.
import { GAME_PATH, PASSWORD_MAX, PASSWORD_MIN } from '@stargate/shared';
import { useEffect, useState, type FormEvent } from 'react';
import { api, ApiError } from '../lib/api.ts';
import { navigate } from '../lib/router.ts';
import { sessionChanged } from '../lib/session.ts';
import { AuthFrame, emailTypedAtLogin } from './AuthPages.tsx';

function message(e: unknown): string {
  if (!(e instanceof ApiError)) return 'Something went wrong';
  if (e.code === 'rate_limited') return 'Too many requests, try again later';
  if (e.code === 'unavailable') return "This server can't send emails. Write to the site's author (see the legal page) to get back into your account.";
  return e.message;
}

export function ForgotPage() {
  const [email, setEmail] = useState(emailTypedAtLogin);
  const [sent, setSent] = useState(false);
  const [error, setError] = useState('');
  const [busy, setBusy] = useState(false);

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    setBusy(true);
    setError('');
    try {
      await api.forgotPassword(email);
      setSent(true);
    } catch (e) {
      setError(message(e));
    } finally {
      setBusy(false);
    }
  };

  if (sent) {
    return (
      <AuthFrame title="Check your email">
        <p>
          If an account uses <strong>{email.trim()}</strong>, a link to choose a new password is on its way. It works for an hour,
          once.
        </p>
        <p className="formNote">Nothing after a few minutes? Look in your spam folder, or check the address and ask again.</p>
        <div className="row">
          <button type="button" onClick={() => setSent(false)}>
            Ask again
          </button>
          <button type="button" onClick={() => navigate('/login')}>
            Back to log in
          </button>
        </div>
      </AuthFrame>
    );
  }
  return (
    <AuthFrame title="Forgot your password?">
      <form className="form" onSubmit={(e) => void submit(e)}>
        <p className="formNote">Enter the email address of your account: we&apos;ll send it a link to choose a new password.</p>
        <label>
          Email
          <input type="email" autoComplete="email" value={email} onChange={(e) => setEmail(e.target.value)} maxLength={255} required autoFocus />
        </label>
        {error && <p className="form-error">{error}</p>}
        <button type="submit" disabled={busy}>
          {busy ? 'Sending...' : 'Send me a link'}
        </button>
      </form>
      <p>
        <button type="button" className="link" onClick={() => navigate('/login')}>
          Back to log in
        </button>
      </p>
    </AuthFrame>
  );
}

export function ResetPage() {
  // Read, then out of the address bar (React's StrictMode renders twice: both see it, the state keeps it). A link
  // opened again in this tab only changes the #: the page starts over with it.
  const [token, setToken] = useState(() => location.hash.slice(1));
  const [password, setPassword] = useState('');
  const [confirm, setConfirm] = useState('');
  const [error, setError] = useState('');
  const [expired, setExpired] = useState(false);
  const [done, setDone] = useState(false);
  const [busy, setBusy] = useState(false);
  useEffect(() => {
    const take = () => {
      if (!location.hash) return;
      setToken(location.hash.slice(1));
      setExpired(false);
      setDone(false);
      setError('');
      history.replaceState(null, '', location.pathname);
    };
    take();
    window.addEventListener('hashchange', take);
    return () => window.removeEventListener('hashchange', take);
  }, []);

  const tooShort = password.length > 0 && password.length < PASSWORD_MIN;
  const mismatch = confirm.length > 0 && confirm !== password;

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (tooShort || mismatch) return;
    setBusy(true);
    setError('');
    try {
      await api.resetPassword(token, password);
      await sessionChanged();
      setDone(true);
    } catch (e) {
      if (e instanceof ApiError && (e.code === 'invalid_token' || e.fields.token)) setExpired(true);
      else setError(e instanceof ApiError && e.fields.password ? e.fields.password : message(e));
    } finally {
      setBusy(false);
    }
  };

  if (done) {
    return (
      <AuthFrame title="Password changed">
        <p>Your new password is set, and you are logged in. Any other device logged in to your account was logged out.</p>
        <button type="button" onClick={() => navigate(GAME_PATH, { replace: true })}>
          Go to the gate
        </button>
      </AuthFrame>
    );
  }
  if (!token || expired) {
    return (
      <AuthFrame title="Choose a new password">
        <p className="form-error">
          {token ? 'This link has expired or was already used.' : 'This page needs the link from the recovery email.'}
        </p>
        <p>A link works for an hour, once. Ask for a new one:</p>
        <button type="button" onClick={() => navigate('/forgot', { replace: true })}>
          Send me a new link
        </button>
      </AuthFrame>
    );
  }
  return (
    <AuthFrame title="Choose a new password">
      <form className="form" onSubmit={(e) => void submit(e)}>
        <label>
          New password
          <input type="password" autoComplete="new-password" value={password} onChange={(e) => setPassword(e.target.value)} maxLength={PASSWORD_MAX} required autoFocus />
          {tooShort && <span className="form-error">At least {PASSWORD_MIN} characters</span>}
        </label>
        <label>
          Confirm the new password
          <input type="password" autoComplete="new-password" value={confirm} onChange={(e) => setConfirm(e.target.value)} maxLength={PASSWORD_MAX} required />
          {mismatch && <span className="form-error">The passwords don&apos;t match</span>}
        </label>
        {error && <p className="form-error">{error}</p>}
        <button type="submit" disabled={busy || tooShort || mismatch || !password || !confirm}>
          {busy ? 'Saving...' : 'Set my new password'}
        </button>
      </form>
    </AuthFrame>
  );
}
