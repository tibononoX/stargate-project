// The planet editor: a player names their planet and sees what its seed made of it (its stars, its world, its biome
// and land, its gate address: docs/PLANET_PLAN.md, the pyramid), final once made (the owner's rule, 2026-12-05).
// Saving tells every player: those standing on the planet see the change at once. Shown in the settings' "Your planet" tab (the owner's request) and on
// /planet (/planet?id=2 for the super admin).
// Admins (on their own planet) and the super admin (on any, picked from the list) also get the full editor (the
// star system and the whole world by hand, its gas giant, its local time) and an iris. Seeds stay unique (server
// access.ts, which checks it all again).
// Made as the scene viewer is, of the same parts (the owner's request, 2026-12-07): its stage and time bar (world/StageView.tsx),
// its panel's head, kept in sight: Save and Undo, the search; what was changed since the last save marked in blue. `page`
// (/planet): the whole screen, with the planet's soundscape and the character; else (the settings window) the render on top,
// in sight as the panel scrolls, and the game's own sound goes on.
import { useMemo, useRef, useState, type ReactNode } from 'react';
import { EARTH_ENVIRONMENT, PLANET_NAME_MAX } from '@stargate/shared';
import { LegalLink } from '../pages/AuthPages.tsx';
import { api, ApiError, type Planet } from '../lib/api.ts';
import { LIVE_LOOK, editedControls, type Look } from '../lib/look.ts';
import { editorRights } from '../lib/rights.ts';
import { navigate } from '../lib/router.ts';
import { useMe, useStore } from '../lib/store.ts';
import { AllOpen } from './Section.tsx';
import { Check, Group, Pick } from './world/controls.tsx';
import { useFind } from './world/find.ts';
import { LookAtIt } from './world/LookControls.tsx';
import { StageView } from './world/StageView.tsx';
import { useMoment } from './world/useMoment.ts';
import { WorldEditor, resolvedLook, type PlanetLook } from './world/WorldEditor.tsx';

type Edit = { id: number; look: PlanetLook; name: string; hasIris: boolean };
const editOf = (p: Planet): Edit => ({ id: p.id, look: { seed: p.seed, colors: { ...p.colors }, environment: structuredClone(p.environment) }, name: p.name, hasIris: p.hasIris });
/** What is shown: Earth's world is the real one, whatever its seed. */
const shownLook = (look: PlanetLook, earth: boolean) => resolvedLook(earth ? { ...look, environment: EARTH_ENVIRONMENT } : look);

/** The editor of planet `id` (null: the player has none); `extra`: what else its foot offers; `frame`: round what is said while there is no planet to show. */
export function PlanetEditor({ id, extra, page = false, frame = (body) => body }: { id: number | null; extra?: ReactNode; page?: boolean; frame?: (body: ReactNode) => ReactNode }) {
  const me = useMe();
  const planets = useStore((s) => s.planets);
  // The super admin may pick any planet here.
  const [picked, setPicked] = useState<number | null>(null);
  const shownId = me?.superAdmin && picked !== null ? picked : id;
  const planet = planets.find((p) => p.id === shownId);

  const picker = me?.superAdmin ? (
    <Pick<string>
      label="Planet"
      tip="Any planet: the super admin's. What isn't saved is lost when another is picked."
      value={String(shownId ?? '')}
      options={[...(shownId === null ? [['', 'Pick a planet'] as const] : []), ...[...planets].sort((a, b) => a.name.localeCompare(b.name)).map((p) => [String(p.id), p.id === me.planetId ? `${p.name} (yours)` : p.name] as const)]}
      onChange={(v) => v && setPicked(Number(v))}
    />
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
    );
  }
  if (shownId === null) {
    return frame(
      <div className="form">
        {picker && <div className="world-panel">{picker}</div>}
        <p>Your account has no planet yet.</p>
        <div className="row">
          <button type="button" onClick={() => navigate('/signup')}>
            Create it
          </button>
          {extra}
        </div>
      </div>,
    );
  }
  if (!planet) return frame(<p>Loading...</p>);
  return <Editing planet={planet} picker={picker} extra={extra} page={page} />;
}

function Editing({ planet, picker, extra, page }: { planet: Planet; picker: ReactNode; extra: ReactNode; page: boolean }) {
  const me = useMe();
  const setPlanets = useStore((s) => s.setPlanets);
  const ambience = useStore((s) => s.settings.ambience);
  const rights = editorRights(me, planet);
  const earth = planet.alarm;
  const full = rights.fullEditor && !earth;

  const [edit, setEdit] = useState<Edit>(() => editOf(planet));
  const [state, setState] = useState<{ busy: boolean; message: string | null; errors: Record<string, string> }>({ busy: false, message: null, errors: {} });
  // Another planet picked: from its own. (Never a new component: the stage keeps its canvas and its shaders.)
  if (edit.id !== planet.id) {
    setEdit(editOf(planet));
    setState({ busy: false, message: null, errors: {} });
  }
  const change = (patch: Partial<Edit>) => {
    setEdit((old) => ({ ...old, ...patch }));
    setState((old) => (old.message ? { ...old, message: null } : old));
  };
  // (The same object while it is the same world: the scene is built again for a new one.)
  const seen = useMemo(() => shownLook(edit.look, earth), [edit.look, earth]);
  const env = seen.environment;
  const saved = useMemo(() => shownLook(editOf(planet).look, earth), [planet, earth]);
  const of = (l: PlanetLook, name: string, hasIris: boolean) => ({ seed: l.seed, sky: l.colors.sky, environment: l.environment, name, hasIris });
  const changes = editedControls(of(seen, edit.name, edit.hasIris), of(saved, planet.name, planet.hasIris));
  const ch = (...keys: string[]) => keys.some((k) => changes.has(k));
  const marked = changes.size - (changes.has('world') ? 1 : 0);

  // How it is looked at: nothing of it saved.
  const [look, setLook] = useState<Look>(LIVE_LOOK);
  const set = (patch: Partial<Look>) => setLook((old) => ({ ...old, ...patch }));
  const moment = useMoment(env, look, set);
  const panel = useRef<HTMLDivElement>(null);
  const [query, setQuery] = useState('');
  const found = useFind(panel, query);

  const changeLook = (next: PlanetLook) => {
    const [was, is] = [env.day, resolvedLook(next).environment.day];
    // Its local time set: seen as it goes on from there. Its days changed some other way: the hour looked at stays.
    if (was.offset !== is.offset && was.minutes === is.minutes && was.locked === is.locked && next.seed === edit.look.seed) set({ live: true });
    else if (was.offset !== is.offset || was.minutes !== is.minutes) set(moment.keepHour(resolvedLook(next).environment));
    change({ look: earth ? { ...next, environment: edit.look.environment } : next });
  };
  const save = async () => {
    setState({ busy: true, message: null, errors: {} });
    try {
      const name = edit.name.trim();
      const done = await api.updatePlanet(planet.id, {
        ...edit.look,
        ...(rights.rename && name !== planet.name ? { name } : {}),
        ...(rights.iris && edit.hasIris !== planet.hasIris ? { hasIris: edit.hasIris } : {}),
      });
      setPlanets(useStore.getState().planets.map((p) => (p.id === done.id ? done : p)));
      setEdit(editOf(done));
      setState({ busy: false, message: 'Saved: everyone on the planet sees it now.', errors: {} });
    } catch (e) {
      const errors = e instanceof ApiError ? e.fields : {};
      setState({ busy: false, message: e instanceof ApiError ? e.message : 'Something went wrong', errors });
    }
  };
  const fieldErrors = Object.fromEntries(Object.entries(state.errors).map(([key, value]) => [`planet.${key}`, value]));
  const failed = state.message !== null && !state.message.startsWith('Saved');

  const stage = (
    <StageView className={page ? 'vw-stage' : 'world-frame'} env={env} seed={seen.seed} sky={seen.colors.sky} look={look} set={set} moment={moment} name={edit.name} sound={page && ambience} character={page} dhd={planet.dialMode === 'dhd'} />
  );
  const head = (
    <header className="vw-head">
      <h1 className="vw-unseen">Planet editor: {planet.name}</h1>
      <button type="button" className={changes.size > 0 ? 'vw-reset vw-roll' : 'vw-reset'} onClick={() => void save()} disabled={state.busy || changes.size === 0}>
        {state.busy ? 'Saving...' : 'Save'}
      </button>
      <button type="button" className="vw-reset" onClick={() => change(editOf(planet))} disabled={state.busy || changes.size === 0} title="Back to the planet as it was last saved">
        Undo
      </button>
      <input type="search" value={query} placeholder="Find a setting" aria-label="Find a setting" onChange={(e) => setQuery(e.target.value)} onKeyDown={(e) => e.key === 'Escape' && query && (e.stopPropagation(), setQuery(''))} />
    </header>
  );
  // (One line whatever it says, but for an error: the panel must not jump while a slider is moved.)
  const status = failed ? (
    <p className="form-error" role="alert">
      {state.message}
    </p>
  ) : (
    <p className={changes.size > 0 ? 'vw-note vw-status vw-unsaved' : 'vw-note vw-status'} role="status">
      {state.message ?? (marked > 0 ? `${marked} changed, in blue: not saved yet` : changes.size > 0 ? (env.world ? 'Set by hand now: not saved yet' : 'Its seed’s again: not saved yet') : 'As saved.')}
    </p>
  );
  const controls = (
    <>
      {found === 0 && <p className="vw-none">No setting has that name.</p>}
      <AllOpen value={found !== null}>
        <Group id="editor:this" title={planet.name} changed={ch('name', 'iris')}>
          {picker}
          {rights.rename && (
            <label className={ch('name') ? 'vw-row vw-text vw-changed' : 'vw-row vw-text'}>
              <span>Name</span>
              <input type="text" value={edit.name} maxLength={PLANET_NAME_MAX} title="Its gate address stays the same" onChange={(e) => change({ name: e.target.value })} />
            </label>
          )}
          {state.errors.name && <p className="form-error">{state.errors.name}</p>}
          {rights.iris && (
            <Check
              label="Iris"
              changed={ch('iris')}
              checked={edit.hasIris}
              title="An iris on the gate"
              shown={!edit.hasIris ? 'none' : planet.id === me?.planetId || planet.privateIris ? 'its owner and the super admin work it' : 'players work it'}
              onChange={(hasIris) => change({ hasIris })}
            />
          )}
          {earth && <p className="vw-note">This planet has the SGC alarm: players see the gate room there, not its landscape.</p>}
        </Group>
        <WorldEditor look={seen} onChange={changeLook} errors={fieldErrors} full={full} earth={earth} seedFixed={!rights.seed} ch={ch} onMap={() => set({ view: 'system' })} />
        <LookAtIt ids="editor" env={env} seed={seen.seed} now={moment.now} look={look} set={set} full={rights.fullEditor} sound={page && ambience} />
      </AllOpen>
    </>
  );
  const finding = found === null ? '' : ' vw-finding';

  if (!page) {
    return (
      <div className={`world-editor world-panel${finding}`} ref={panel}>
        <div className="world-top">
          {stage}
          {head}
        </div>
        {status}
        {controls}
      </div>
    );
  }
  return (
    <div className="vw">
      {stage}
      <aside className={`vw-panel world-panel${finding}`} ref={panel}>
        {head}
        {status}
        {controls}
        <footer className="vw-foot">
          {extra}
          <LegalLink />
        </footer>
      </aside>
    </div>
  );
}
