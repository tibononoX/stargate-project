// The planet editor: a player names their planet and sees what its seed made of it (its stars, its world, its biome
// and land, its gate address: docs/PLANET_PLAN.md, the pyramid), final once made (the owner's rule, 2026-12-05).
// Saving tells every player: those standing on the planet see the change at once. Shown in the settings' "Your planet" tab (the owner's request) and on
// /planet (/planet?id=2 for the super admin).
// Admins (on their own planet) and the super admin (on any, picked from the list) also get the full editor (the
// star system and the whole world by hand, its gas giant, its local time) and an iris. Seeds stay unique (server
// access.ts, which checks it all again). `split` (/planet): laid out as the scene viewer and sign-up, the render
// filling the left of the screen, the editor a panel on the right (the owner's request, 2026-12-05).
import { useEffect, useState } from 'react';
import { EARTH_ENVIRONMENT, PLANET_NAME_MAX } from '@stargate/shared';
import { WorldEditor, resolvedLook, type PlanetLook } from './world/WorldEditor.tsx';
import { PreviewControls, WorldRender, usePreview } from './world/WorldStage.tsx';
import { LegalLink } from '../pages/AuthPages.tsx';
import { api, ApiError, type Planet } from '../lib/api.ts';
import { editorRights } from '../lib/rights.ts';
import { navigate } from '../lib/router.ts';
import { useMe, useStore } from '../lib/store.ts';

const lookOf = (p: Planet): PlanetLook => ({ seed: p.seed, colors: { ...p.colors }, environment: structuredClone(p.environment) });

type Edit = { id: number; look: PlanetLook; name: string; hasIris: boolean };
const editOf = (p: Planet): Edit => ({ id: p.id, look: lookOf(p), name: p.name, hasIris: p.hasIris });

/**
 * The editor of planet `id` (null: the player has none), with `extra` buttons after Save and Undo; `split`: the whole
 * screen, its render on the left (once there is a planet to show; until then, `fallback` frames what is said).
 */
export function PlanetEditor({ id, extra, split = false, frame = (body) => body }: { id: number | null; extra?: React.ReactNode; split?: boolean; frame?: (body: React.ReactNode, planet: Planet | null) => React.ReactNode }) {
  const me = useMe();
  const preview = usePreview();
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
    return frame(
      <div className="form">
        <p>Log in to edit your planet.</p>
        <div className="row">
          <button type="button" onClick={() => navigate('/login')}>
            Log in
          </button>
          {extra}
        </div>
      </div>,
      null,
    );
  }
  if (shownId === null) {
    return frame(
      <div className="form">
        {picker}
        <p>Your account has no planet yet.</p>
        <div className="row">
          <button type="button" onClick={() => navigate('/signup')}>
            Create it
          </button>
          {extra}
        </div>
      </div>,
      null,
    );
  }
  if (!planet || !current) return frame(<p>Loading...</p>, planet ?? null);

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

  // Earth's world is the real one, whatever its seed: shown, nothing in it to set.
  const look = planet.alarm ? { ...current.look, environment: EARTH_ENVIRONMENT } : current.look;
  const seen = resolvedLook(look);
  const body = (
    <div className="form signup">
      {picker}
      {planet.alarm && <p className="hint">This planet has the SGC alarm: players see the gate room there, not its landscape.</p>}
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
      <WorldEditor
        look={look}
        onChange={(next) => change({ look: planet.alarm ? { ...next, environment: current.look.environment } : next })}
        errors={fieldErrors}
        full={rights.fullEditor && !planet.alarm}
        earth={planet.alarm}
        seedFixed={!rights.seed}
        stage={!split}
      />
      {split && (
        <div className="world-panel">
          <PreviewControls env={seen.environment} seed={seen.seed} preview={preview} ids="editor" />
        </div>
      )}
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
  if (!split) return body;
  return (
    <div className="world-split">
      <WorldRender env={seen.environment} seed={seen.seed} sky={seen.colors.sky} preview={preview} className="world-split-stage" />
      <section className="auth-card world-split-panel">
        <h1>Planet editor: {planet.name}</h1>
        {body}
        <LegalLink />
      </section>
    </div>
  );
}
