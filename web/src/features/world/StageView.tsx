// The stage of the scene viewer, the planet editor and sign-up, one for all (the owner's requests: 2026-12-05, one editor;
// 2026-12-07, the editor up to the viewer's standards): the planet's real scene and gate under the conditions looked at
// (lib/look.ts), or its star system's map; over it the time bar and, where they are wanted, the game's master volume with
// the world's soundscape under it, and the experimental character. With `screen`, that screen of the game's, scaled to fit;
// without, the scene drawn at its box's shape (1080 game pixels high, as wide as the box makes it) and filling it, up to a
// step of land cut on the right.
import { GLYPHS, biomeColors, type Environment, type GasGiant } from '@stargate/shared';
import { useEffect, useLayoutEffect, useMemo, useRef, useState } from 'react';
import characterIconOn from '../../assets/icons/active/character.svg';
import characterIcon from '../../assets/icons/character.svg';
import { dhdKeys } from '../../lib/dhd/layout.ts';
import type { SceneDhd } from '../../lib/dhd/link.ts';
import type { Look } from '../../lib/look.ts';
import { prepareMap } from '../../lib/mapRenderers.ts';
import { useStore } from '../../lib/store.ts';
import { StarMap } from '../StarMap.tsx';
import { useViewerAmbience } from '../useAmbience.ts';
import { webgl2Available } from '../useGlCanvas.ts';
import { useMasterVolume, VolumeControl } from '../VolumeControl.tsx';
import { Stage } from './Stage.tsx';
import { TimeBar } from './TimeBar.tsx';
import type { Moment } from './useMoment.ts';
import './world.css';

/** A DHD's keys, none of them its planet's alone. */
const KEYS = dhdKeys(GLYPHS.filter((g) => !g.exclusive));
/** The filling scene's height, in the game's pixels. */
const HEIGHT = 1080;
/** Its width is rounded up to this many pixels, so a window resized a pixel at a time doesn't rebuild the land each time. */
const STEP = 16;

type Props = {
  className: string;
  /** The world shown and its seed: the same object while it is the same world (a new one builds the scene again). */
  env: Environment;
  seed: number;
  /** Its painted sky (CSS). */
  sky: string;
  /** Its ground's colours, where they aren't its biome's. */
  colors?: { front: string; mid: string; sky: string } | undefined;
  look: Look;
  set: (patch: Partial<Look>) => void;
  moment: Moment;
  /** A screen of the game's, in its pixels; none: filling the box. */
  screen?: readonly [number, number];
  /** Drawn by the graphics card or the browser; none: as the player's own setting. */
  card?: boolean;
  /** The map's world and name, and the giant its sky shows (the viewer's, placed by hand). */
  systemEnv?: Environment;
  giant?: GasGiant | null | undefined;
  name?: string | undefined;
  /** Its soundscape, under the master volume over the top of the scene. */
  sound?: boolean;
  /** The character may be let in (the player's own setting: Settings > Experimental). */
  character?: boolean;
  /** It dials with a DHD, which stands by its gate (docs/DHD_PLAN.md); else as Earth does. */
  dhd?: boolean;
  /** The hour moved on a tidally locked world, where it never does by itself; none: it can't be. */
  onLockedHour?: (hour: number) => void;
};

export function StageView({ className, env, seed, sky, colors, look, set, moment, screen, card, systemEnv, giant, name, sound = false, character = false, dhd = true, onLockedHour }: Props) {
  const setting = useStore((s) => s.settings.graphicsCard);
  const cardHere = useMemo(() => webgl2Available(), []);
  const gl = card ?? setting;
  const walking = useStore((s) => s.settings.character);
  const setPlayerSettings = useStore((s) => s.setSettings);
  const box = useRef<HTMLDivElement>(null);
  const [fit, setFit] = useState<{ w: number; h: number } | null>(null);
  useLayoutEffect(() => {
    const el = box.current;
    if (!el) return;
    const measure = () => el.clientWidth > 0 && el.clientHeight > 0 && setFit((old) => (old?.w === el.clientWidth && old.h === el.clientHeight ? old : { w: el.clientWidth, h: el.clientHeight }));
    measure();
    const observer = new ResizeObserver(measure);
    observer.observe(el);
    return () => observer.disconnect();
  }, []);
  // The map ready before it is opened.
  useEffect(prepareMap, []);

  const { w, h } = fit ?? { w: 1000, h: 600 };
  const [W, H] = screen ?? [Math.max(STEP, Math.ceil((w * HEIGHT) / h / STEP) * STEP), HEIGHT];
  const scale = screen ? Math.min(w / W, h / H) : h / H;
  // What is round the screen shown, on each side and above.
  const [side, over] = screen ? [(w - W * scale) / 2, (h - H * scale) / 2] : [0, 0];
  // (The same objects while nothing in them changes: the scene is built again whenever its colours change, and this is
  // rendered each second while live.)
  const planet = useMemo(() => ({ seed, colors: colors ?? { ...biomeColors(env, seed), sky }, alarm: false }), [seed, colors, env, sky]);
  const gate = useMemo(() => ({ cx: W / 2, top: Math.round(H * 0.06), size: Math.min(650, W) }), [W, H]);
  const dome = look.open ? 'lit' : look.chevrons >= 7 ? 'armed' : 'dark';
  const standing = useMemo<SceneDhd | null>(() => (dhd ? { keys: KEYS, look: { keys: KEYS.map(() => 'idle'), dome, domeNext: false } } : null), [dhd, dome]);
  const tweaked = look.tweaks !== undefined && Object.keys(look.tweaks).length > 0;
  const onPlanet = look.view === 'planet';
  return (
    <div className={screen ? className : `${className} world-fill`} ref={box}>
      {sound && <Soundscape env={env} seed={seed} look={look} time={moment.time} />}
      <div className="vw-mode" role="radiogroup" aria-label="What the stage shows">
        <button type="button" className={onPlanet ? 'vw-mode-on' : undefined} onClick={() => set({ view: 'planet' })}>
          Planet
        </button>
        <button type="button" className={onPlanet ? undefined : 'vw-mode-on'} onClick={() => set({ view: 'system' })}>
          Star system
        </button>
      </div>
      {fit && (
        <div style={{ position: 'absolute', left: side, top: over, width: W, height: H, transform: `scale(${scale})`, transformOrigin: '0 0', overflow: 'hidden' }}>
          <Stage
            away={!onPlanet}
            play={moment.play}
            dayMs={moment.dayMs}
            time={moment.time}
            planet={planet}
            environment={env}
            frame={{ width: W, height: H, viewportWidth: W, viewportHeight: H }}
            gate={gate}
            {...(giant === undefined ? {} : { giant })}
            gl={gl}
            {...(look.weather ? { weather: look.weather } : {})}
            {...(look.water.on ? { water: { puddles: look.water.puddles, flood: look.water.flood, rain: look.water.rain } } : {})}
            {...(look.aurora ? { aurora: look.aurora } : {})}
            {...(tweaked ? { tweaks: look.tweaks } : {})}
            open={look.open}
            chevrons={look.chevrons}
            dhd={standing}
            // (Only one world here: through its gate, he comes back out of it.)
            character={character && walking ? { filled: look.open, open: look.open, empty: !look.open, deadly: look.open, bursts: false, enter: (behind) => Promise.resolve(behind ? 'lost' : 'back') } : null}
          />
        </div>
      )}
      {!onPlanet && <StarMap env={systemEnv ?? env} seed={seed} giant={giant} at={moment.time} name={name} place="stage" />}
      {onPlanet && sound && <VolumeControl className="vw-volume" {...(screen ? { style: { top: over + 8 } } : {})} />}
      {onPlanet && character && (
        <button
          type="button"
          className={walking ? 'vw-character vw-character-on' : 'vw-character'}
          style={{ right: side }}
          aria-pressed={walking}
          aria-label="The character"
          title={!gl || !cardHere ? 'The character shows only while the graphics card draws the scene' : walking ? 'Hide the character' : 'Walk about with a character (experimental): WASD or a controller, Left Alt walks or runs, Shift sprints, Space jumps and climbs, C crouches'}
          disabled={!gl || !cardHere}
          onClick={(e) => {
            // (The keyboard is his then.)
            e.currentTarget.blur();
            setPlayerSettings({ character: !walking });
          }}
        >
          <img src={walking ? characterIconOn : characterIcon} alt="" />
        </button>
      )}
      {onPlanet && (
        <TimeBar
          env={env}
          seed={seed}
          live={moment.live}
          play={moment.play}
          time={moment.now}
          style={{ left: side + 12, width: Math.max(220, w - 2 * side - 24), bottom: over + 10 }}
          onLive={moment.goLive}
          onHold={moment.hold}
          onPlay={moment.playFrom}
          onHour={env.day.locked === undefined ? (hour) => moment.pick(hour, moment.picked.days) : onLockedHour}
          onDays={(days) => moment.pick(moment.picked.hour, days)}
        />
      )}
    </div>
  );
}

/** What the world sounds like as it is looked at, its weather set by hand too. (Not there, it leaves the game's own sound alone.) */
function Soundscape({ env, seed, look, time }: { env: Environment; seed: number; look: Look; time: number | undefined }) {
  const { heard } = useMasterVolume();
  useViewerAmbience({ on: heard > 0, env, seed, ...(look.weather ? { weather: look.weather } : {}), ...(time === undefined ? {} : { time }), ...(look.tweaks ? { tweaks: look.tweaks } : {}) });
  return null;
}
