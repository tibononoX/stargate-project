// The super admin's Accounts tab (the owner's request, 2026-12-04): find an account by name or id and make it an
// admin, or not. An admin gets, on their own planet, the full editor, its name and an iris (server access.ts).
// No emails are shown here; the super admin himself is set in the server's settings and can't be changed here.
import { useEffect, useState } from 'react';
import { api, ApiError, type AccountEntry } from '../lib/api.ts';
import { HelpTip } from './HelpTip.tsx';

export function AccountsPanel() {
  const [query, setQuery] = useState('');
  const [accounts, setAccounts] = useState<AccountEntry[] | null>(null);
  const [message, setMessage] = useState('');
  const [busy, setBusy] = useState<number | null>(null);

  useEffect(() => {
    let live = true;
    // Asks the server once the typing pauses.
    const timer = setTimeout(() => {
      void api
        .accounts(query.trim())
        .then((list) => live && setAccounts(list))
        .catch((e: unknown) => live && setMessage(e instanceof ApiError ? e.message : 'Something went wrong'));
    }, 250);
    return () => {
      live = false;
      clearTimeout(timer);
    };
  }, [query]);

  const setRole = async (account: AccountEntry, role: AccountEntry['role']) => {
    setBusy(account.id);
    setMessage('');
    try {
      const saved = await api.setRole(account.id, role);
      setAccounts((list) => list?.map((a) => (a.id === saved.id ? saved : a)) ?? null);
      setMessage(`${saved.username} is ${role === 'admin' ? 'now an admin' : 'no longer an admin'}.`);
    } catch (e) {
      setMessage(e instanceof ApiError ? e.message : 'Something went wrong');
    } finally {
      setBusy(null);
    }
  };

  return (
    <div className="form accounts">
      <h2 className="settingsHeading">
        Admins
        <HelpTip label="Admins">
          An admin gets, on their own planet: the full editor (the whole world by hand, its gas giant, its local time),
          its name, and an iris if they want one. Usernames aren&apos;t unique: check the id and the planet.
        </HelpTip>
      </h2>
      <input type="search" placeholder="Search by name or id" aria-label="Search accounts" value={query} maxLength={60} onChange={(e) => setQuery(e.target.value)} />
      {message && <p className="hint">{message}</p>}
      <ul className="accountList">
        {accounts?.map((a) => (
          <li key={a.id} className="accountRow">
            <span className="accountWho">
              <strong>{a.username}</strong> <span className="hint">#{a.id}</span>
              <span className="hint">{a.planet ? a.planet.name : 'no planet'}</span>
            </span>
            {a.superAdmin ? (
              <span className="abTag">Super admin</span>
            ) : (
              <button type="button" disabled={busy === a.id} onClick={() => void setRole(a, a.role === 'admin' ? 'user' : 'admin')}>
                {a.role === 'admin' ? 'Remove admin' : 'Make admin'}
              </button>
            )}
          </li>
        ))}
        {accounts?.length === 0 && <li className="hint">No account matches.</li>}
      </ul>
    </div>
  );
}
