// The game's planet editor and sign-up's planet: the scene viewer in its light version (the owner's request,
// 2026-12-05: one editor, "so we have less to maintain and that changes can spread to both"): its stage (the planet
// or its star system's map) and its world panel (features/world/WorldPanel.tsx), by rights (lib/rights.ts). A
// player rolls the seed at sign-up (each roll previewed) and sees what it made, in words; an
// admin (on their own planet) and the super admin set the star system and the whole world by hand, kept to what
// it can be unless they untick it. A world set by hand stays as set (`world: 'chosen'`); any other is wholly its
// seed's (shared environment.ts `seededPlanet`). A planet's seed is final once made (the owner's rule, 2026-12-05):
// rolled at sign-up, then moved by the super admin only.
import { biomeColors, resolveEnvironment, withinLimits, type Environment } from '@stargate/shared';
import { useState } from 'react';
import { DEFAULT_COLORS } from '../../lib/gradient.ts';
import { serverNow } from '../../lib/store.ts';
import { GradientPicker } from '../GradientPicker.tsx';
import { SeedRow } from './controls.tsx';
import { WorldPanel } from './WorldPanel.tsx';
import { WorldStage } from './WorldStage.tsx';
import './world.css';

export type PlanetLook = { seed: number; colors: { front: string; mid: string; sky: string }; environment: Environment };

/** A look as it is shown: its world resolved (set by hand, or wholly its seed's), its hills and ground the biome's. */
export function resolvedLook(l: PlanetLook): PlanetLook {
  const environment = resolveEnvironment(l.environment, l.seed);
  return { ...l, environment, colors: { ...biomeColors(environment, l.seed), sky: l.colors.sky } };
}

export function WorldEditor({
  look: given,
  onChange: emit,
  errors = {},
  full = false,
  seedFixed = false,
  earth = false,
  stage = true,
}: {
  look: PlanetLook;
  onChange: (look: PlanetLook) => void;
  errors?: Record<string, string | undefined>;
  /** Every control (admins): the star system and the planet set by hand. */
  full?: boolean;
  /** The planet's seed, its own for good: shown, not changed. */
  seedFixed?: boolean;
  /** Earth: its world is the real one, not a seed's. */
  earth?: boolean;
  /** Its render on top (stacked); false: the panel alone, the page drawing the render (sign-up's split layout). */
  stage?: boolean;
}) {
  const look = resolvedLook(given);
  const onChange = (next: PlanetLook) => emit(resolvedLook(next));
  const env = look.environment;
  const chosen = env.world === 'chosen';
  // Kept to what such a world can be, unless an admin unticks it: on each time the editor opens.
  const [possible, setPossible] = useState(true);
  const now = serverNow();

  return (
    <div className="world-editor world-panel">
      {stage && <WorldStage env={env} seed={look.seed} sky={look.colors.sky} ids="editor" />}
      <WorldPanel
        ids="editor"
        env={env}
        seed={look.seed}
        now={now}
        full={full}
        possible={possible}
        onPossible={(v) => {
          setPossible(v);
          if (v && chosen) onChange({ ...look, environment: withinLimits(env, look.seed) });
        }}
        // Anything set by hand makes the world the admin's, kept as set.
        onEnv={(next) => onChange({ ...look, environment: { ...next, world: 'chosen' } })}
        top={
          earth ? (
            <p className="vw-note">Our own world, as it is: the Sun, the Moon and the planets on their real orbits, sixty times as fast (a day lasts 24 minutes), over the forest above Stargate Command.</p>
          ) : (
            <>
              <SeedRow seed={look.seed} fixed={seedFixed} onSeed={(seed) => onChange({ ...look, seed })} />
              <p className="vw-note">
                {seedFixed
                  ? "The planet's seed, its own for good: it made its stars, its world, its land and its gate address."
                  : full && chosen
                    ? 'Its stars, its world and its land are set by hand: a new seed changes only what is left to it (its stones, its plants), and its gate address.'
                    : 'The seed makes its stars, its world and its land, down to the stones, and its gate address. Roll until you like it: once the planet is made, they are final.'}
              </p>
              {errors['planet.seed'] && <p className="form-error">{errors['planet.seed']}</p>}
            </>
          )
        }
        paintedSky={
          <GradientPicker
            label="Sky colour"
            value={look.colors.sky}
            fallback={DEFAULT_COLORS.sky}
            error={errors['planet.colors.sky']}
            onChange={(css) => onChange({ ...look, colors: { ...look.colors, sky: css }, environment: { ...env, world: 'chosen' } })}
          />
        }
        localTime
        {...(full && chosen
          ? {
              reset: {
                label: 'Roll it all from the seed again',
                onClick: () => {
                  const { world: _world, ...seeded } = env;
                  onChange({ ...look, environment: seeded });
                },
              },
            }
          : {})}
      />
    </div>
  );
}
