// The planet editor: a player changes their planet's look (seed, biome, bedrock, mount, detail; the air, star
// and day follow from the seed). Saving tells every player: those standing on the planet see the change at once.
// The gate address can't change here. Shown in the settings' "Your planet" tab (the owner's request) and on
// /planet (/planet?id=2 for the super admin).
// Admins (on their own planet) and the super admin (on any, picked from the list) also get the full editor (the
// whole world by hand, its gas giant, its local time), the name and an iris. A planet's seed is its own for good
// (unique): only the super admin moves one (server access.ts, which checks it all again).
import { useEffect, useState } from 'react';
import { PLANET_NAME_MAX } from '@stargate/shared';
import { PlanetDesigner, type PlanetLook } from './PlanetDesigner.tsx';
import { api, ApiError, type Planet } from '../lib/api.ts';
import { editorRights } from '../lib/rights.ts';
import { navigate } from '../lib/router.ts';
import { useStore } from '../lib/store.ts';

const lookOf = (p: Planet): PlanetLook => ({ seed: p.seed, colors: { ...p.colors }, environment: structuredClone(p.environment) });

type Edit = { id: number; look: PlanetLook; name: string; hasIris: boolean };
const editOf = (p: Planet): Edit => ({ id: p.id, look: lookOf(p), name: p.name, hasIris: p.hasIris });

/** The editor of planet `id` (null: the player has none), with `extra` buttons after Save and Undo. */
export function PlanetEditor({ id, extra }: { id: number | null; extra?: React.ReactNode }) {
  const me = useStore((s) => s.me);
  const planets = useStore((s) => s.planets);
  const setPlanets = useStore((s) => s.setPlanets);
  // The super admin may pick any planet here.
  const [picked, setPicked] = useState<number | null>(null);
  const shownId = me?.superAdmin && picked !== null ? picked : id;
  const planet = planets.find((p) => p.id === shownId);

  // What is being edited, and whose it is (another planet picked: start from its own).
  const [edit, setEdit] = useState<Edit | null>(null);
  const [state, setState] = useState<{ busy: boolean; message: string | null; errors: Record<string, string> }>({ busy: false, message: null, errors: {} });
  useEffect(() => {
    if (planet && edit?.id !== planet.id) {
      setEdit(editOf(planet));
      setState({ busy: false, message: null, errors: {} });
    }
  }, [planet, edit]);
  const current = edit && planet && edit.id === planet.id ? edit : null;
  const change = (patch: Partial<Edit>) => current && setEdit({ ...current, ...patch });
  const rights = editorRights(me, planet ?? null);

  const picker = me?.superAdmin ? (
    <label className="field">
      <span>Planet (super admin: any)</span>
      <select value={shownId ?? ''} onChange={(e) => setPicked(Number(e.target.value))}>
        {shownId === null && <option value="">Pick a planet</option>}
        {[...planets]
          .sort((a, b) => a.name.localeCompare(b.name))
          .map((p) => (
            <option key={p.id} value={p.id}>
              {p.name}
              {p.id === me.planetId ? ' (yours)' : ''}
            </option>
          ))}
      </select>
    </label>
  ) : null;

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
  if (shownId === null) {
    return (
      <div className="form">
        {picker}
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
  if (!planet || !current) return <p>Loading...</p>;

  const save = async () => {
    setState({ busy: true, message: null, errors: {} });
    try {
      const name = current.name.trim();
      const saved = await api.updatePlanet(planet.id, {
        ...current.look,
        ...(rights.rename && name !== planet.name ? { name } : {}),
        ...(rights.iris && current.hasIris !== planet.hasIris ? { hasIris: current.hasIris } : {}),
      });
      setPlanets(useStore.getState().planets.map((p) => (p.id === saved.id ? saved : p)));
      setEdit(editOf(saved));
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
      {picker}
      {planet.alarm && <p className="hint">This planet has the SGC alarm: players see the gate room there, not its landscape.</p>}
      {!planet.environmentChosen && (
        <p className="hint">This planet's biome was worked out from its old colours. Change anything and save to make it its own.</p>
      )}
      {rights.rename && (
        <label className="field">
          <span>Planet name (its gate address stays the same)</span>
          <input type="text" value={current.name} maxLength={PLANET_NAME_MAX} onChange={(e) => change({ name: e.target.value })} />
          {state.errors.name && <span className="form-error">{state.errors.name}</span>}
        </label>
      )}
      {rights.iris && (
        <div className="dial-mode">
          <label>
            <input type="checkbox" checked={current.hasIris} onChange={(e) => change({ hasIris: e.target.checked })} /> An iris on the gate
            {planet.id === me.planetId || planet.privateIris ? ' (only its owner and the super admin work it)' : ''}
          </label>
        </div>
      )}
      <PlanetDesigner
        look={current.look}
        onChange={(look) => change({ look })}
        errors={fieldErrors}
        full={rights.fullEditor}
        seedFixed={!rights.seed}
      />
      {state.message && <p className={state.busy || state.message.startsWith('Saved') ? 'hint' : 'form-error'}>{state.message}</p>}
      <div className="row">
        <button type="button" onClick={() => void save()} disabled={state.busy}>
          {state.busy ? 'Saving...' : 'Save'}
        </button>
        <button type="button" className="link" onClick={() => setEdit(editOf(planet))}>
          Undo changes
        </button>
        {extra}
      </div>
    </div>
  );
}
