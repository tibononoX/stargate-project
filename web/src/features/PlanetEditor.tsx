// The planet editor: a player changes their planet's look (seed, biome, bedrock, mount, detail; the air, star
// and day follow from the seed). Saving tells every player: those standing on the planet see the change at once.
// The name and gate address can't change here. Shown in the settings' "Your planet" tab (the owner's request)
// and on /planet (where admins may edit any planet, /planet?id=2).
import { useEffect, useState } from 'react';
import { PlanetDesigner, type PlanetLook } from './PlanetDesigner.tsx';
import { api, ApiError, type Planet } from '../lib/api.ts';
import { navigate } from '../lib/router.ts';
import { useStore } from '../lib/store.ts';

const lookOf = (p: Planet): PlanetLook => ({ seed: p.seed, colors: { ...p.colors }, environment: structuredClone(p.environment) });

/** The editor of planet `id` (null: the player has none), with `extra` buttons after Save and Undo. */
export function PlanetEditor({ id, extra }: { id: number | null; extra?: React.ReactNode }) {
  const me = useStore((s) => s.me);
  const planets = useStore((s) => s.planets);
  const setPlanets = useStore((s) => s.setPlanets);
  const planet = planets.find((p) => p.id === id);

  // The look being edited, and whose it is (another planet asked for, an admin's link: start from its own).
  const [edit, setEdit] = useState<{ id: number; look: PlanetLook } | null>(null);
  const [state, setState] = useState<{ busy: boolean; message: string | null; errors: Record<string, string> }>({ busy: false, message: null, errors: {} });
  useEffect(() => {
    if (planet && edit?.id !== planet.id) setEdit({ id: planet.id, look: lookOf(planet) });
  }, [planet, edit]);
  const look = edit && planet && edit.id === planet.id ? edit.look : null;
  const setLook = (next: PlanetLook) => planet && setEdit({ id: planet.id, look: next });

  if (!me) {
    return (
      <div className="form">
        <p>Log in to edit your planet.</p>
        <div className="row">
          <button type="button" onClick={() => navigate('/login')}>
            Log in
          </button>
          {extra}
        </div>
      </div>
    );
  }
  if (id === null) {
    return (
      <div className="form">
        <p>Your account has no planet yet.</p>
        <div className="row">
          <button type="button" onClick={() => navigate('/signup')}>
            Create it
          </button>
          {extra}
        </div>
      </div>
    );
  }
  if (!planet || !look) return <p>Loading...</p>;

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
    <div className="form signup">
      {planet.alarm && <p className="hint">This planet has the SGC alarm: players see the gate room there, not its landscape.</p>}
      {!planet.environmentChosen && (
        <p className="hint">Your planet's biome was worked out from its old colours. Change anything and save to make it yours.</p>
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
        {extra}
      </div>
    </div>
  );
}

/** The planet a player edits: their own; an admin may ask for any (`?id=`). */
export function editedPlanet(me: { role?: string; planetId: number | null } | null | undefined, asked: number): number | null {
  return me?.role === 'admin' && Number.isSafeInteger(asked) && asked > 0 ? asked : me?.planetId ?? null;
}
