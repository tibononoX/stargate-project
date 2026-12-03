// The planet editor (/planet): a player changes their planet's look (seed, colours, biome, atmosphere,
// star, day). Admins may edit any planet (/planet?id=2). Saving tells every player: those standing on the
// planet see the change at once. The name and gate address can't change here.
import { deriveEnvironment } from '@stargate/shared';
import { useEffect, useState } from 'react';
import { PlanetDesigner, type PlanetLook } from '../features/PlanetDesigner.tsx';
import { api, ApiError, type Planet } from '../lib/api.ts';
import { navigate } from '../lib/router.ts';
import { useStore } from '../lib/store.ts';
import { AuthFrame } from './AuthPages.tsx';

const lookOf = (p: Planet): PlanetLook => ({ seed: p.seed, colors: { ...p.colors }, environment: structuredClone(p.environment) });

export function PlanetEditorPage() {
  const me = useStore((s) => s.me);
  const planets = useStore((s) => s.planets);
  const setPlanets = useStore((s) => s.setPlanets);
  const asked = Number(new URLSearchParams(location.search).get('id'));
  const id = me?.role === 'admin' && Number.isSafeInteger(asked) && asked > 0 ? asked : me?.planetId ?? null;
  const planet = planets.find((p) => p.id === id);

  const [look, setLook] = useState<PlanetLook | null>(null);
  const [state, setState] = useState<{ busy: boolean; message: string | null; errors: Record<string, string> }>({ busy: false, message: null, errors: {} });
  useEffect(() => {
    if (planet && look === null) setLook(lookOf(planet));
  }, [planet, look]);

  if (!me) {
    return (
      <AuthFrame title="Planet editor">
        <p>Log in to edit your planet.</p>
        <div className="row">
          <button type="button" onClick={() => navigate('/login')}>
            Log in
          </button>
          <button type="button" className="link" onClick={() => navigate('/')}>
            Back to the gate
          </button>
        </div>
      </AuthFrame>
    );
  }
  if (id === null) {
    return (
      <AuthFrame title="Planet editor">
        <p>Your account has no planet yet.</p>
        <button type="button" onClick={() => navigate('/signup')}>
          Create it
        </button>
      </AuthFrame>
    );
  }
  if (!planet || !look) return <AuthFrame title="Planet editor">Loading...</AuthFrame>;

  const save = async () => {
    setState({ busy: true, message: null, errors: {} });
    try {
      const saved = await api.updatePlanet(planet.id, look);
      setPlanets(useStore.getState().planets.map((p) => (p.id === saved.id ? saved : p)));
      setLook(lookOf(saved));
      setState({ busy: false, message: 'Saved: everyone on the planet sees it now.', errors: {} });
    } catch (e) {
      const errors = e instanceof ApiError ? e.fields : {};
      setState({ busy: false, message: e instanceof ApiError ? e.message : 'Something went wrong', errors });
    }
  };
  const fieldErrors: Record<string, string> = {};
  for (const [key, value] of Object.entries(state.errors)) fieldErrors[`planet.${key}`] = value;

  return (
    <AuthFrame title={`Planet editor: ${planet.name}`} wide>
      <div className="form signup">
        {planet.alarm && <p className="hint">This planet has the SGC alarm: players see the gate room there, not its landscape.</p>}
        {!planet.environmentChosen && (
          <p className="hint">
            Your planet's biome, air and day were worked out from its seed and old colours. Change anything and save to make them yours.
          </p>
        )}
        <PlanetDesigner look={look} onChange={setLook} errors={fieldErrors} />
        {state.message && <p className={state.busy || state.message.startsWith('Saved') ? 'hint' : 'form-error'}>{state.message}</p>}
        <div className="row">
          <button type="button" onClick={() => void save()} disabled={state.busy}>
            {state.busy ? 'Saving...' : 'Save'}
          </button>
          <button type="button" className="link" onClick={() => setLook(lookOf(planet))}>
            Undo changes
          </button>
          <button
            type="button"
            className="link"
            onClick={() => setLook({ ...look, environment: { ...deriveEnvironment(look.seed, look.colors), biome: look.environment.biome, sky: look.environment.sky } })}
          >
            Default air, star and day
          </button>
          <button type="button" className="link" onClick={() => navigate('/')}>
            Back to the gate
          </button>
        </div>
      </div>
    </AuthFrame>
  );
}
