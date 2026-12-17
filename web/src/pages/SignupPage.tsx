// Signup: the account and its planet in one form, sent in one request. A logged-in player whose old
// account has no planet gets the planet part only. The rules are the server's (shared), checked here
// too so mistakes show while typing; the server's answer is the one that counts. Laid out as the scene viewer (the
// owner's request, 2026-12-05): the planet's render filling the left of the screen, always in sight, the form in a
// panel on the right (on a narrow screen, the render on top and the form under it). Its gate address is its seed's
// (shared address.ts seededAddress, drawn again by the server), and the planet is final once made (the owner's rule,
// 2026-12-05): its seed, its world and its address never change after, so the player confirms before it is made.
import { GAME_PATH, PASSWORD_MIN, PLANET_NAME_MAX, USERNAME_MAX, glyphById, isGuestLikeName, isPlanetColor, newPlanetEnvironment, seededAddress } from '@stargate/shared';
import { useMemo, useState, type FormEvent } from 'react';
import { WorldEditor, resolvedLook } from '../features/world/WorldEditor.tsx';
import { LookAtIt } from '../features/world/LookControls.tsx';
import { StageView } from '../features/world/StageView.tsx';
import { useMoment } from '../features/world/useMoment.ts';
import { api, ApiError, type PlanetInput } from '../lib/api.ts';
import { DEFAULT_COLORS } from '../lib/gradient.ts';
import { LIVE_LOOK, type Look } from '../lib/look.ts';
import { navigate } from '../lib/router.ts';
import { sessionChanged } from '../lib/session.ts';
import { useStore } from '../lib/store.ts';
import { AuthFrame, LegalLink } from './AuthPages.tsx';
import { Sign } from '../features/OwnSign.tsx';

const randomSeed = () => Math.floor(Math.random() * 1_000_000);

export function SignupPage() {
  const me = useStore((s) => s.me);
  const planets = useStore((s) => s.planets);
  const planetOnly = me != null && me.planetId === null;

  const [account, setAccount] = useState({ username: '', email: '', password: '', confirm: '' });
  const [name, setName] = useState('');
  const [seed, setSeed] = useState(randomSeed);
  const [colors, setColors] = useState(DEFAULT_COLORS);
  const [environment, setEnvironment] = useState(() => newPlanetEnvironment(seed, DEFAULT_COLORS));
  // Asked once the form is filled: the planet is final once made.
  const [confirming, setConfirming] = useState(false);
  const [dialMode, setDialMode] = useState<'dhd' | 'earth'>('dhd');
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);
  // The planet as the panel shows it (its world resolved, its land's colours), for the render: the same object while it is
  // the same planet (the scene is built again for a new one). How it is looked at: nothing of it saved.
  const seen = useMemo(() => resolvedLook({ seed, colors, environment }), [seed, colors, environment]);
  const [look, setLook] = useState<Look>(LIVE_LOOK);
  const set = (patch: Partial<Look>) => setLook((old) => ({ ...old, ...patch }));
  const moment = useMoment(seen.environment, look, set);

  if (me && me.planetId !== null) {
    return (
      <AuthFrame title="Sign up">
        <p>You already have an account and a planet.</p>
        <button type="button" onClick={() => navigate(GAME_PATH)}>
          Back to the gate
        </button>
      </AuthFrame>
    );
  }

  // Its gate address, the seed's (the server draws the same, and again if another planet took it meanwhile).
  const gate = seededAddress(seed, (a) => planets.some((p) => p.address === a));
  const nameTaken = planets.some((p) => p.name.toLowerCase() === name.trim().toLowerCase());

  const local: Record<string, string> = {};
  if (!planetOnly) {
    const username = account.username.trim();
    if (username.length > USERNAME_MAX) local.username = `At most ${USERNAME_MAX} characters`;
    if (username && isGuestLikeName(username)) local.username = 'Guest names are reserved';
    if (account.password && account.password.length < PASSWORD_MIN) local.password = `At least ${PASSWORD_MIN} characters`;
    if (account.confirm && account.confirm !== account.password) local.confirm = "The passwords don't match";
  }
  if (name.trim().length > PLANET_NAME_MAX) local['planet.name'] = `At most ${PLANET_NAME_MAX} characters`;
  if (nameTaken) local['planet.name'] = 'A planet already has this name';
  for (const key of ['front', 'mid', 'sky'] as const) {
    if (!isPlanetColor(colors[key])) local[`planet.colors.${key}`] = 'Use a CSS colour or gradient';
  }
  const shownErrors = { ...errors, ...local };
  const ready = Object.keys(local).length === 0 && name.trim() !== '';

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (!ready) return;
    // First the question: once made, the planet is final.
    if (!confirming) {
      setConfirming(true);
      return;
    }
    setConfirming(false);
    setBusy(true);
    setErrors({});
    const planet: PlanetInput = { name, seed, colors, environment, dialMode };
    try {
      if (planetOnly) await api.createPlanet(planet);
      else await api.signup({ username: account.username, email: account.email, password: account.password, planet });
      await sessionChanged();
      navigate(GAME_PATH, { replace: true });
    } catch (e) {
      if (e instanceof ApiError) setErrors({ ...e.fields, ...(Object.keys(e.fields).length === 0 ? { _: e.message } : {}) });
      else setErrors({ _: 'Something went wrong' });
    } finally {
      setBusy(false);
    }
  };

  return (
    <div className="world-split">
      <StageView className="world-split-stage" env={seen.environment} seed={seed} sky={seen.colors.sky} look={look} set={set} moment={moment} dhd={dialMode === 'dhd'} />
      <section className="auth-card world-split-panel">
        <h1>{planetOnly ? 'Create your planet' : 'Sign up'}</h1>
        <form className="form signup" onSubmit={(e) => void submit(e)}>
          {!planetOnly && (
            <fieldset>
              <legend>Account</legend>
              <Field label="Username" error={shownErrors.username}>
                <input value={account.username} onChange={(e) => setAccount({ ...account, username: e.target.value })} autoComplete="nickname" required />
              </Field>
              <Field label="Email" error={shownErrors.email}>
                <input type="email" value={account.email} onChange={(e) => setAccount({ ...account, email: e.target.value })} autoComplete="email" required />
              </Field>
              <Field label="Password" error={shownErrors.password}>
                <input type="password" value={account.password} onChange={(e) => setAccount({ ...account, password: e.target.value })} autoComplete="new-password" required />
              </Field>
              <Field label="Confirm password" error={shownErrors.confirm}>
                <input type="password" value={account.confirm} onChange={(e) => setAccount({ ...account, confirm: e.target.value })} autoComplete="new-password" required />
              </Field>
            </fieldset>
          )}

          <fieldset>
            <legend>Planet</legend>
            <Field label="Name" error={shownErrors['planet.name']}>
              <input value={name} onChange={(e) => setName(e.target.value)} maxLength={PLANET_NAME_MAX + 10} required />
            </Field>
            <div className="world-editor world-panel">
              <WorldEditor
                look={seen}
                onChange={(next) => {
                  if (next.seed !== seed) setConfirming(false);
                  set(moment.keepHour(next.environment));
                  setSeed(next.seed);
                  setColors(next.colors);
                  setEnvironment(next.environment);
                }}
                errors={shownErrors}
                onMap={() => set({ view: 'system' })}
              />
              <LookAtIt ids="signup" env={seen.environment} seed={seed} now={moment.now} look={look} set={set} full={false} />
            </div>
          </fieldset>

          <fieldset>
            <legend>Gate address</legend>
            <p className="sequence" aria-live="polite">
              <span className="glyphs">{gate.address}</span> + point of origin <span className="glyphs"><Sign letter={glyphById(gate.poo)?.letter} address={gate.address} /></span>
            </p>
            <p className="hint">Drawn from the seed: each roll gives another. Once the planet is made, it is its address for good.</p>
            {shownErrors['planet.seed'] && <p className="form-error">{shownErrors['planet.seed']}</p>}
            <div className="dial-mode" role="radiogroup" aria-label="Dial mode">
              <label>
                <input type="radio" name="dialMode" checked={dialMode === 'dhd'} onChange={() => setDialMode('dhd')} /> DHD (instant chevrons)
              </label>
              <label>
                <input type="radio" name="dialMode" checked={dialMode === 'earth'} onChange={() => setDialMode('earth')} /> Earth (the ring turns)
              </label>
            </div>
          </fieldset>

          {shownErrors._ && <p className="form-error">{shownErrors._}</p>}
          {!planetOnly && (
            <p className="formNote">
              Your account keeps your username, your email and a hash of your password, nothing else; you can have it deleted at any
              time. Details in the{' '}
              <button type="button" className="link" onClick={() => navigate('/legal#privacy')}>
                privacy notice
              </button>
              .
            </p>
          )}
          {confirming && (
            <div className="signup-confirm" role="alertdialog" aria-label="Make this planet yours">
              <p>
                <strong>{name.trim()}</strong> will be yours for good: its seed, its world and its gate address (
                <span className="glyphs">{gate.address}</span>) can&apos;t change once it is made; only its name can.
              </p>
              <div className="row">
                <button type="submit" disabled={busy}>
                  Yes, make it mine
                </button>
                <button type="button" className="link" onClick={() => setConfirming(false)}>
                  Keep looking
                </button>
              </div>
            </div>
          )}
          <div className="row">
            <button type="submit" disabled={!ready || busy || confirming}>
              {busy ? 'Creating...' : planetOnly ? 'Create my planet' : 'Create my account'}
            </button>
            <button type="button" className="link" onClick={() => navigate(GAME_PATH)}>
              Back to the gate
            </button>
          </div>
        </form>
        <LegalLink />
      </section>
    </div>
  );
}

function Field(props: { label: string; error: string | undefined; children: React.ReactNode }) {
  return (
    <label className={props.error ? 'field invalid' : 'field'}>
      <span>{props.label}</span>
      {props.children}
      {props.error && <span className="form-error">{props.error}</span>}
    </label>
  );
}
