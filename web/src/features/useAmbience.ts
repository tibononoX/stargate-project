// The planet's soundscape (lib/ambience/, docs/SOUND_PLAN.md): the planet the player is on, as the scene shows it
// (its environment through the year, its season's look, its seed; Earth the SGC's gate room), handed to the audio
// manager while the player has the ambience on. The mixer reads the moment itself, once a second: nothing here
// renders the page again.
import { planetEnvironment, type Environment, type WeatherKind } from '@stargate/shared';
import { useEffect, useMemo } from 'react';
import { audio } from '../lib/audio.ts';
import { planetPlace } from '../lib/ambience/engine.ts';
import { soundWorld } from '../lib/ambience/world.ts';
import { heardVolume } from '../lib/settings.ts';
import type { WeatherTweaks } from '../lib/weatherTweaks.ts';
import { currentPlanet, serverNow, useStore } from '../lib/store.ts';

export function useAmbience() {
  const planet = useStore(currentPlanet);
  const on = useStore((s) => s.settings.ambience);
  const volume = useStore((s) => s.settings.ambienceVolume);
  // The planet list comes again whenever any planet changes: the place is made anew only when this one does.
  const stored = planet?.environment ?? null;
  const envKey = useMemo(() => JSON.stringify(stored), [stored]);
  const place = useMemo(() => {
    if (!planet || !on) return null;
    const env = planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: stored });
    return planetPlace({ key: `planet:${planet.id}:${planet.seed}:${planet.alarm}:${envKey}`, now: serverNow, env, seed: planet.seed, earth: planet.alarm });
  }, [planet?.id, planet?.seed, planet?.alarm, envKey, on]);

  // The place the gate's own sounds are heard in (its echo, its air, the sea's muffle), the ambience on or off.
  const world = useMemo(() => {
    if (!planet) return null;
    return soundWorld(planetEnvironment({ seed: planet.seed, colors: planet.colors, environment: stored }), planet.seed, planet.alarm);
  }, [planet?.id, planet?.seed, planet?.alarm, envKey]);

  useEffect(() => audio.setAmbience(place), [place]);
  useEffect(() => audio.setGatePlace(world), [world]);
  useEffect(() => audio.setAmbienceVolume(volume), [volume]);
  // Leaving the gate page (login, signup) silences it.
  useEffect(
    () => () => {
      audio.setAmbience(null);
      audio.setGatePlace(null);
    },
    [],
  );
}

/**
 * The scene viewer's soundscape (its Sound group): any world under the viewer's conditions (its weather, its frozen
 * moment), at the player's volumes. The same place while the world and the weather picked are the same, so
 * moving the hour keeps the voices playing; another weather starts afresh (a storm's thunder would roll on under a clear
 * sky for most of a minute).
 */
export function useViewerAmbience(options: { on: boolean; env: Environment; seed: number; weather?: WeatherKind; time?: number; tweaks?: WeatherTweaks }) {
  const { on, env, seed, weather, time, tweaks } = options;
  const volume = useStore((s) => heardVolume(s.settings));
  const ambienceVolume = useStore((s) => s.settings.ambienceVolume);
  const envKey = useMemo(() => JSON.stringify(env), [env]);
  // (Its weather set by hand changes what is heard, not the place: the same key, its beds carried on.)
  const tweaksKey = JSON.stringify(tweaks ?? {});
  const place = useMemo(
    () => (on ? planetPlace({ key: `viewer:${seed}:${weather ?? ''}:${envKey}`, prompt: true, now: serverNow, env, seed, ...(weather ? { weather } : {}), ...(time === undefined ? {} : { time }), ...(tweaks ? { tweaks } : {}) }) : null),
    [on, seed, envKey, weather, time, tweaksKey],
  );
  useEffect(() => audio.setAmbience(place), [place]);
  useEffect(() => audio.setVolume(volume), [volume]);
  useEffect(() => audio.setAmbienceVolume(ambienceVolume), [ambienceVolume]);
  useEffect(() => () => audio.setAmbience(null), []);
}
