// The biome explorer (/tools/biomes for admins, web/land.html in development; the owner's request, 2026-12-07): every biome and
// each of its looks, on real worlds (found by trying seeds until one is of that kind, as the game rolls them), never one made
// up for it. One at a time, as the scene viewer shows it (the same stage, time bar, weather and facts); or all at once, each
// drawn by the stage behind the sheet and laid on it, opened at a click. A seasonal biome's looks are its seasons: the same
// world at that time of its year. Nothing is kept.
import { BIOMES, BIOME_LABELS, VARIANTS, VARIANT_LABELS, VARIANT_SEASONS, isSeasonal, seasonNow, seededPlanet, skyClock, variantOf, withSeason, yearOf, type Biome, type Environment, type Variant } from '@stargate/shared';
import { useCallback, useEffect, useRef, useState } from 'react';
import { LookAtIt } from '../features/world/LookControls.tsx';
import { StageView } from '../features/world/StageView.tsx';
import { useMoment } from '../features/world/useMoment.ts';
import { WorldPanel } from '../features/world/WorldPanel.tsx';
import { finds } from '../lib/find.ts';
import { compiling } from '../lib/glProgram.ts';
import { LIVE_LOOK, hourAndDay, timeAt, type Look } from '../lib/look.ts';
import { serverNow } from '../lib/store.ts';
import './biomes.css';

/** A world of a kind asked for; `at`: the moment its season was found at (a seasonal biome's look). */
type World = { seed: number; env: Environment; at: number | null };
type Kind = { biome: Biome; variant: Variant | null };
const looksOf = (biome: Biome) => VARIANTS[biome] as readonly Variant[];
const nameOf = ({ biome, variant }: Kind) => (variant ? `${BIOME_LABELS[biome]}: ${VARIANT_LABELS[variant].toLowerCase()}` : BIOME_LABELS[biome]);

/** The seeds tried at a time, the page left free between: a few ms. */
const BATCH = 400;
/** The worlds counted to say how common a biome is. */
const COUNTED = 20_000;
const pause = () => new Promise((done) => setTimeout(done, 0));

/** A moment of the world's year in the season of a look, at ten in the morning; null: it has no such season. */
function momentIn(env: Environment, seed: number, variant: Variant): number | null {
  const year = yearOf(env, seed).hours * 3_600_000;
  const now = serverNow();
  for (let k = 0; k < 48; k++) {
    const at = now + (k / 48) * year;
    const day = hourAndDay(env, at, now).days;
    const morning = timeAt(env, 10, day, now);
    if (seasonNow(env, seed, morning) === VARIANT_SEASONS[variant]) return morning;
  }
  return null;
}

/** When a sheet shows a world: in its season, or at ten in the morning. */
const sheetTime = ({ env, at }: World) => at ?? timeAt(env, 10, 0, serverNow());

/** A real world of a kind, from a random seed on (`lit`: not one locked in the dark, for a sheet); null: given up (`stopped`). */
async function find(kind: Kind, stopped: () => boolean, lit = false): Promise<World | null> {
  const fits = (w: World) => !lit || skyClock(w.env, w.seed, sheetTime(w)).sun.altitude > 8;
  let seed = 1 + Math.floor(Math.random() * 1_000_000);
  while (!stopped()) {
    for (let i = 0; i < BATCH; i++, seed++) {
      const env = seededPlanet(seed);
      if (env.biome !== kind.biome) continue;
      const seasonal = kind.variant !== null && isSeasonal(kind.biome);
      if (kind.variant !== null && !seasonal && variantOf(env, seed) !== kind.variant) continue;
      const at = seasonal ? momentIn(env, seed, kind.variant!) : null;
      if (seasonal && at === null) continue;
      const world = { seed, env, at };
      if (fits(world)) return world;
    }
    await pause();
  }
  return null;
}

/** One world in how many is of each biome, counted once the page is open. */
function useShares(): Partial<Record<Biome, number>> {
  const [shares, setShares] = useState<Partial<Record<Biome, number>>>({});
  useEffect(() => {
    let gone = false;
    void (async () => {
      const counts: Partial<Record<Biome, number>> = {};
      for (let seed = 1; seed <= COUNTED; seed++) {
        const { biome } = seededPlanet(seed);
        counts[biome] = (counts[biome] ?? 0) + 1;
        if (seed % BATCH === 0) await pause();
        if (gone) return;
      }
      setShares(counts);
    })();
    return () => {
      gone = true;
    };
  }, []);
  return shares;
}
const shareOf = (count: number | undefined) => {
  if (!count) return '';
  const n = COUNTED / count;
  return `1 in ${n < 100 ? Math.round(n) : Math.round(n / 100) * 100}`;
};

const START: World = (() => {
  let seed = 1;
  while (seededPlanet(seed).biome !== 'forest') seed++;
  return { seed, env: seededPlanet(seed), at: null };
})();

type Tile = { kind: Kind; world: World | null };

export function BiomeExplorer() {
  const [kind, setKind] = useState<Kind>({ biome: 'forest', variant: null });
  const [world, setWorld] = useState<World>(START);
  const [trail, setTrail] = useState<{ kind: Kind; world: World }[]>([]);
  const [looking, setLooking] = useState(false);
  const [look, setLook] = useState<Look>(LIVE_LOOK);
  const set = useCallback((patch: Partial<Look>) => setLook((old) => ({ ...old, ...patch })), []);
  const [query, setQuery] = useState('');
  const shares = useShares();
  const search = useRef(0);

  // The sheet: its tiles, the one being drawn (its world on the stage behind it), each one's canvas.
  const [tiles, setTiles] = useState<Tile[] | null>(null);
  const [nth, setNth] = useState(0);
  const sheet = useRef<(HTMLCanvasElement | null)[]>([]);
  const stage = useRef<HTMLDivElement>(null);
  const [nudge, setNudge] = useState(0);
  const drawing = tiles !== null && nth < tiles.length ? tiles[nth]! : null;

  const shown = drawing?.world ?? world;
  const { env, seed } = shown;
  const tileLook: Look = { ...look, view: 'planet', live: false, at: sheetTime(shown) + nudge * 1000 };
  const looked = drawing ? tileLook : look;
  const moment = useMoment(env, looked, set);

  const open = (next: Kind, to: World) => {
    setTiles(null);
    setTrail((t) => [...t.slice(-49), { kind, world }]);
    setKind(next);
    setWorld(to);
    set(to.at === null ? moment.keepHour(to.env) : { live: false, at: to.at });
  };
  /** Another world of a kind. */
  const roll = async (next: Kind) => {
    const mine = ++search.current;
    setLooking(true);
    const to = await find(next, () => search.current !== mine);
    if (!to) return;
    setLooking(false);
    open(next, to);
  };
  const back = () => {
    const last = trail[trail.length - 1];
    if (!last) return;
    setTrail((t) => t.slice(0, -1));
    setKind(last.kind);
    setWorld(last.world);
    set(last.world.at === null ? moment.keepHour(last.world.env) : { live: false, at: last.world.at });
  };
  const showAll = (everyLook: boolean) => {
    search.current++;
    setLooking(false);
    setNth(0);
    sheet.current = [];
    const looks = (biome: Biome): readonly (Variant | null)[] => (everyLook ? looksOf(biome) : [null]);
    setTiles(BIOMES.flatMap((biome) => looks(biome).map((variant) => ({ kind: { biome, variant }, world: null }))));
  };

  // The tile being drawn: its world found, then shown behind the sheet until its picture is taken.
  const looksFor = drawing && !drawing.world ? drawing.kind : null;
  useEffect(() => {
    if (!looksFor) return;
    let gone = false;
    void find(looksFor, () => gone, true).then((found) => found && !gone && setTiles((old) => old && old.map((t, i) => (i === nth ? { ...t, world: found } : t))));
    return () => {
      gone = true;
    };
  }, [looksFor, nth]);
  const ready = drawing?.world ?? null;
  useEffect(() => {
    if (!ready) return;
    const start = performance.now();
    let frame = 0;
    const grab = () => {
      const canvas = stage.current?.querySelector<HTMLCanvasElement>('.planet-scene canvas');
      const gl = canvas?.getContext('webgl2');
      // (The page's first seconds: its shaders still compiling, lib/glProgram.ts.)
      if (performance.now() - start > 700 && performance.now() > 5000 && canvas && gl && !compiling(gl) && picture(canvas, sheet.current[nth] ?? null)) setNth(nth + 1);
      // Not an animation: until the scene's canvas holds its picture, right after it was drawn.
      else frame = requestAnimationFrame(grab);
    };
    // Not an animation: the picture's first try.
    frame = requestAnimationFrame(grab);
    // (A still world draws nothing new by itself: its time moved on a second.)
    const timer = setInterval(() => setNudge((n) => (n + 1) % 60), 500);
    return () => {
      cancelAnimationFrame(frame);
      clearInterval(timer);
    };
  }, [ready, nth]);

  const here = isSeasonal(env.biome) ? withSeason(env, seed, moment.now).variant : variantOf(env, seed);
  return (
    <div className="vw">
      <div className="vw-stage" ref={stage}>
        <StageView className="be-scene" env={env} seed={seed} sky="#87ceeb" look={looked} set={set} moment={moment} card sound={!tiles} character={!tiles} dhd={!tiles} />
        {tiles && (
          <div className="be-sheet">
            {tiles.map((tile, i) => (
              <button key={`${tile.kind.biome} ${tile.kind.variant}`} type="button" disabled={i >= nth} onClick={() => tile.world && open(tile.kind, tile.world)} title={tile.world ? `Seed ${tile.world.seed}: open it` : undefined}>
                <canvas ref={(el) => void (sheet.current[i] = el)} width={480} height={270} />
                <span>{nameOf(tile.kind)}</span>
              </button>
            ))}
          </div>
        )}
      </div>
      <aside className="vw-panel world-panel">
        <header className="vw-head">
          <h1 className="vw-unseen">Biome explorer</h1>
          <button type="button" className="vw-reset vw-roll" onClick={() => void roll(kind)} title={`Another world: ${nameOf(kind)}`}>
            {looking ? 'Looking...' : 'New world'}
          </button>
          <button type="button" className="vw-reset" onClick={back} disabled={trail.length === 0} title="Back to the one before" aria-label="Back to the world before">
            ‹
          </button>
          <input type="search" value={query} placeholder="Find a biome" aria-label="Find a biome" onChange={(e) => setQuery(e.target.value)} onKeyDown={(e) => e.key === 'Escape' && setQuery('')} />
        </header>
        <div className="vw-buttons be-all">
          {tiles ? (
            <>
              <button type="button" className="vw-reset" onClick={() => setTiles(null)}>
                One at a time
              </button>
              <span className="vw-note">{drawing ? `Drawing ${nth + 1} of ${tiles.length}` : 'Click one to open it.'}</span>
            </>
          ) : (
            <>
              <button type="button" className="vw-reset" onClick={() => showAll(false)}>
                All biomes at once
              </button>
              <button type="button" className="vw-reset" onClick={() => showAll(true)}>
                Every look at once
              </button>
            </>
          )}
        </div>
        <ul className="be-biomes">
          {BIOMES.filter((b) => finds(query, [BIOME_LABELS[b], ...looksOf(b).map((v) => VARIANT_LABELS[v])].join(' '))).map((biome) => (
            <li key={biome} className={biome === kind.biome ? 'be-on' : undefined}>
              <button type="button" onClick={() => void roll({ biome, variant: null })}>
                <span>{BIOME_LABELS[biome]}</span>
                <output title="How many of the worlds rolled are of this biome">{shareOf(shares[biome])}</output>
              </button>
              {biome === kind.biome && (
                <div className="be-looks">
                  {looksOf(biome).map((variant) => (
                    <button key={variant} type="button" className={here === variant ? 'be-look-on' : undefined} onClick={() => void roll({ biome, variant })}>
                      {VARIANT_LABELS[variant]}
                    </button>
                  ))}
                </div>
              )}
            </li>
          ))}
        </ul>
        {!tiles && (
          <>
            <LookAtIt ids="biomes" env={env} seed={seed} now={moment.now} look={look} set={set} full sound />
            <WorldPanel ids="biomes" env={env} seed={seed} now={moment.now} full={false} possible onPossible={() => {}} onEnv={() => {}} onMap={() => set({ view: 'system' })} top={<p className="vw-note">Seed {seed}</p>} />
          </>
        )}
      </aside>
    </div>
  );
}

/** Takes the scene's picture at 16:9, the gate whole; false: its canvas holds none in this frame (it was not drawn in it). */
function picture(canvas: HTMLCanvasElement, to: HTMLCanvasElement | null): boolean {
  const out = to?.getContext('2d');
  if (!to || !out) return false;
  const dot = new OffscreenCanvas(1, 1).getContext('2d')!;
  dot.drawImage(canvas, canvas.width / 2, canvas.height - 4, 1, 1, 0, 0, 1, 1);
  if (dot.getImageData(0, 0, 1, 1).data[3] === 0) return false;
  const w = Math.min(canvas.width, (canvas.height * 16) / 9);
  const h = (w * 9) / 16;
  out.imageSmoothingQuality = 'high';
  out.drawImage(canvas, (canvas.width - w) / 2, (canvas.height - h) * 0.1, w, h, 0, 0, to.width, to.height);
  return true;
}
