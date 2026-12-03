// Signup: the account and its planet in one form, sent in one request. A logged-in player whose old
// account has no planet gets the planet part only. The rules are the server's (shared), checked here
// too so mistakes show while typing; the server's answer is the one that counts.
import {
  ADDRESS_LENGTH,
  GLYPHS,
  PASSWORD_MIN,
  PLANET_NAME_MAX,
  USERNAME_MAX,
  checkAddress,
  glyphByLetter,
  isGuestLikeName,
  isOnDhd,
  isPlanetColor,
  type AddressProblem,
} from '@stargate/shared';
import { useState, type FormEvent } from 'react';
import { api, ApiError, type PlanetInput } from '../lib/api.ts';
import { frontClipPath, midClipPath } from '../lib/landscape.ts';
import { navigate } from '../lib/router.ts';
import { sessionChanged } from '../lib/session.ts';
import { useStore } from '../lib/store.ts';
import { AuthFrame } from './AuthPages.tsx';

/** The old signup form's starting colours. */
export const DEFAULT_COLORS = {
  front: 'linear-gradient(0deg, rgb(201, 168, 92) 0%, rgba(255, 209, 136, 1) 40%)',
  mid: 'linear-gradient(0deg, rgb(255, 235, 199) 0%, rgb(255, 193, 136) 50%)',
  sky: 'linear-gradient(0deg, rgba(211,242,255,1) 0%, rgba(136,199,255,1) 100%)',
};

const ADDRESS_MESSAGES: Record<AddressProblem, string> = {
  length: `Pick ${ADDRESS_LENGTH} glyphs, then a point of origin`,
  unknown_glyph: 'Unknown glyph',
  repeated_glyph: 'Each glyph can only be used once',
  exclusive_glyph: "Earth's and Abydos's glyphs can't be used",
  unknown_poo: 'Pick a point of origin',
  exclusive_poo: "Earth's and Abydos's points of origin can't be used",
  poo_in_address: "The point of origin can't be in the address",
};

/** Glyphs a new planet may use: never the exclusive ones. */
const PICKABLE = GLYPHS.filter((g) => isOnDhd(g, -1));

const randomSeed = () => Math.floor(Math.random() * 1_000_000);

export function SignupPage() {
  const me = useStore((s) => s.me);
  const planets = useStore((s) => s.planets);
  const planetOnly = me != null && me.planetId === null;

  const [account, setAccount] = useState({ username: '', email: '', password: '', confirm: '' });
  const [name, setName] = useState('');
  const [seed, setSeed] = useState(randomSeed);
  const [colors, setColors] = useState(DEFAULT_COLORS);
  const [sequence, setSequence] = useState(''); // address letters, then the point of origin
  const [dialMode, setDialMode] = useState<'dhd' | 'earth'>('dhd');
  const [errors, setErrors] = useState<Record<string, string>>({});
  const [busy, setBusy] = useState(false);

  if (me && me.planetId !== null) {
    return (
      <AuthFrame title="Sign up">
        <p>You already have an account and a planet.</p>
        <button type="button" onClick={() => navigate('/')}>
          Back to the gate
        </button>
      </AuthFrame>
    );
  }

  const address = sequence.slice(0, ADDRESS_LENGTH);
  const poo = glyphByLetter(sequence.charAt(ADDRESS_LENGTH))?.id ?? 0;
  const addressProblems = sequence.length > 0 ? checkAddress(address, poo) : [];
  const addressTaken = address.length === ADDRESS_LENGTH && planets.some((p) => p.address === address);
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
  if (addressProblems[0]) local['planet.address'] = ADDRESS_MESSAGES[addressProblems[0]];
  if (addressTaken) local['planet.address'] = 'A planet already has this address';
  const shown = { ...errors, ...local };
  const ready = sequence.length === ADDRESS_LENGTH + 1 && Object.keys(local).length === 0 && name.trim() !== '';

  const submit = async (event: FormEvent) => {
    event.preventDefault();
    if (!ready) return;
    setBusy(true);
    setErrors({});
    const planet: PlanetInput = { name, seed, colors, address, poo, dialMode };
    try {
      if (planetOnly) await api.createPlanet(planet);
      else await api.signup({ username: account.username, email: account.email, password: account.password, planet });
      await sessionChanged();
      navigate('/', { replace: true });
    } catch (e) {
      if (e instanceof ApiError) setErrors({ ...e.fields, ...(Object.keys(e.fields).length === 0 ? { _: e.message } : {}) });
      else setErrors({ _: 'Something went wrong' });
    } finally {
      setBusy(false);
    }
  };

  const pick = (letter: string) => {
    if (sequence.length > ADDRESS_LENGTH || sequence.includes(letter)) return;
    setSequence(sequence + letter);
  };

  return (
    <AuthFrame title={planetOnly ? 'Create your planet' : 'Sign up'} wide>
      <form className="form signup" onSubmit={(e) => void submit(e)}>
        {!planetOnly && (
          <fieldset>
            <legend>Account</legend>
            <Field label="Username" error={shown.username}>
              <input value={account.username} onChange={(e) => setAccount({ ...account, username: e.target.value })} autoComplete="nickname" required />
            </Field>
            <Field label="Email" error={shown.email}>
              <input type="email" value={account.email} onChange={(e) => setAccount({ ...account, email: e.target.value })} autoComplete="email" required />
            </Field>
            <Field label="Password" error={shown.password}>
              <input type="password" value={account.password} onChange={(e) => setAccount({ ...account, password: e.target.value })} autoComplete="new-password" required />
            </Field>
            <Field label="Confirm password" error={shown.confirm}>
              <input type="password" value={account.confirm} onChange={(e) => setAccount({ ...account, confirm: e.target.value })} autoComplete="new-password" required />
            </Field>
          </fieldset>
        )}

        <fieldset>
          <legend>Planet</legend>
          <Field label="Name" error={shown['planet.name']}>
            <input value={name} onChange={(e) => setName(e.target.value)} maxLength={PLANET_NAME_MAX + 10} required />
          </Field>
          <Field label="Seed (shapes the landscape)" error={shown['planet.seed']}>
            <span className="row">
              <input type="number" value={seed} onChange={(e) => setSeed(Math.trunc(Number(e.target.value)) || 0)} />
              <button type="button" onClick={() => setSeed(randomSeed())}>
                Random
              </button>
            </span>
          </Field>
          <div className="planet-preview" aria-hidden="true">
            <div style={{ background: isPlanetColor(colors.sky) ? colors.sky : undefined }} />
            <div style={{ clipPath: midClipPath(seed, 1920), background: isPlanetColor(colors.mid) ? colors.mid : undefined }} />
            <div style={{ clipPath: frontClipPath(seed, 1920), background: isPlanetColor(colors.front) ? colors.front : undefined }} />
          </div>
          {(['sky', 'mid', 'front'] as const).map((key) => (
            <Field key={key} label={{ sky: 'Sky colour', mid: 'Background colour', front: 'Foreground colour' }[key]} error={shown[`planet.colors.${key}`]}>
              <input value={colors[key]} onChange={(e) => setColors({ ...colors, [key]: e.target.value })} spellCheck={false} />
            </Field>
          ))}
          <button type="button" className="link" onClick={() => setColors(DEFAULT_COLORS)}>
            Reset the colours
          </button>
        </fieldset>

        <fieldset>
          <legend>Gate address</legend>
          <p className="hint">
            Pick {ADDRESS_LENGTH} glyphs for the address, then one more for the point of origin.
          </p>
          <p className="sequence" aria-live="polite">
            <span className="glyphs">{address || ' '}</span>
            {sequence.length > ADDRESS_LENGTH && (
              <>
                {' '}+ point of origin <span className="glyphs">{sequence.charAt(ADDRESS_LENGTH)}</span>
              </>
            )}
            <button type="button" className="link" onClick={() => setSequence(sequence.slice(0, -1))} disabled={!sequence}>
              Undo
            </button>
            <button type="button" className="link" onClick={() => setSequence('')} disabled={!sequence}>
              Clear
            </button>
          </p>
          {(shown['planet.address'] || shown['planet.poo']) && <p className="form-error">{shown['planet.address'] ?? shown['planet.poo']}</p>}
          <ul className="dhd-glyphs picker">
            {PICKABLE.map((g) => (
              <li key={g.id}>
                <button
                  type="button"
                  className={sequence.includes(g.letter) ? 'dhd-glyph active' : 'dhd-glyph'}
                  title={`${g.letter} - ${g.label}`}
                  aria-label={g.label}
                  onClick={() => pick(g.letter)}
                  disabled={sequence.length > ADDRESS_LENGTH}
                >
                  {g.letter}
                </button>
              </li>
            ))}
          </ul>
          <div className="dial-mode" role="radiogroup" aria-label="Dial mode">
            <label>
              <input type="radio" name="dialMode" checked={dialMode === 'dhd'} onChange={() => setDialMode('dhd')} /> DHD (instant chevrons)
            </label>
            <label>
              <input type="radio" name="dialMode" checked={dialMode === 'earth'} onChange={() => setDialMode('earth')} /> Earth (the ring turns)
            </label>
          </div>
        </fieldset>

        {shown._ && <p className="form-error">{shown._}</p>}
        <div className="row">
          <button type="submit" disabled={!ready || busy}>
            {busy ? 'Creating...' : planetOnly ? 'Create my planet' : 'Create my account'}
          </button>
          <button type="button" className="link" onClick={() => navigate('/')}>
            Back to the gate
          </button>
        </div>
      </form>
    </AuthFrame>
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
