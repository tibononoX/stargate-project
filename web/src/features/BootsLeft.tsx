// The smoking boots left of those the vortex caught (lib/character/boots.ts): each pair a layer of the scene's canvas, as the
// characters are, drawn once it stands there and when its light changes, behind the vortex until it draws back; their smoke over
// them all, on the beat while there is any. They fade at the end. With reduced motion, no smoke.
import { BOOTS_STAY, type Boots } from '@stargate/shared';
import { useEffect, useRef, useSyncExternalStore, type RefObject } from 'react';
import { walkerAt } from '../lib/character/anim/body.ts';
import { bootsHere, bootsOf, onBoots, smokeOf, sweepBoots } from '../lib/character/boots.ts';
import { TraceRenderer } from '../lib/character/glEffects.ts';
import { PersonRenderer } from '../lib/character/glPerson.ts';
import { surfaceAt, type Ground, type Place } from '../lib/character/ground.ts';
import { cast, characterLight, lightKey, uncast, type Casters } from '../lib/character/light.ts';
import { modelFor } from '../lib/character/models.ts';
import { standing } from '../lib/character/moves.ts';
import type { V3 } from '../lib/character/rig/math.ts';
import { carried } from '../lib/character/rig/model.ts';
import { centreOf, shineOn } from '../lib/gateShine.ts';
import { serverNow } from '../lib/store.ts';
import { caught, inSea, ownOf, type Vortex } from '../lib/vortex.ts';
import type { Surroundings } from './OtherCharacters.tsx';
import { useGlCanvas } from './useGlCanvas.ts';

type Here = Surroundings & { vortex: Vortex | null; undersea: boolean };
/** They fade over this long, ms. */
const FADES = 1500;

/** A pair on this screen's ground: its joints as whoever wore it stood there, where its smoke comes out. */
type Stood = { ground: Ground; at: Place; skin: Float32Array; mouths: V3[] };
function stood(b: Boots, g: Ground): Stood | null {
  const model = modelFor(b.figure);
  const boots = model && bootsOf(model);
  if (!boots) return null;
  const at = { x: b.x, y: surfaceAt(g, b.x, b.z), z: b.z };
  const { skin } = walkerAt(standing(at, b.facing), g, model, b.figure, 7);
  return { ground: g, at, skin, mouths: boots.mouths.map((m) => carried(skin, m.node, m.at)) };
}
/** Whether a vortex is over it now: its smoke, drawn over everything, is not there. */
const covered = (at: Place, { vortex: v, ground, undersea }: Here) => !!v?.clear && caught(at, centreOf(ground.footing, ground.raised), serverNow() - v.at, inSea(ownOf(v.at), undersea));

export function BootsLeft({ here, casters, onLost }: { here: RefObject<Here>; casters: RefObject<Casters>; onLost?: () => void }) {
  const all = useSyncExternalStore(onBoots, bootsHere);
  const pairs = useRef(new Map<number, Stood>());
  if (all.length === 0) return null;
  return (
    <>
      {all.map((b) => (
        <Pair key={b.id} boots={b} here={here} casters={casters} pairs={pairs} {...(onLost ? { onLost } : {})} />
      ))}
      <Smoke here={here} pairs={pairs} {...(onLost ? { onLost } : {})} />
    </>
  );
}

function Pair({ boots: b, here, casters, pairs, onLost }: { boots: Boots; here: RefObject<Here>; casters: RefObject<Casters>; pairs: RefObject<Map<number, Stood>>; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  const drawn = useRef<{ by: PersonRenderer; ground: Ground; key: string } | null>(null);
  const id = `boots ${b.id}`;
  useGlCanvas(
    holder,
    PersonRenderer.create,
    (r) => {
      const l = here.current;
      const g = l.ground;
      const now = serverNow();
      sweepBoots(now);
      let s = pairs.current.get(b.id);
      if (s?.ground !== g) {
        s = stood(b, g) ?? undefined;
        if (!s) return;
        pairs.current.set(b.id, s);
      }
      const { at, skin } = s;
      r.fade(Math.min(1, Math.max(0, (b.since + BOOTS_STAY - now) / FADES)));
      const lit = characterLight(l.light, l.air, l.sun, g.eye.distance - at.z, shineOn(l.shine, at, l.flicker.current, serverNow()));
      const key = lightKey(lit, l.through.filled);
      if (drawn.current?.by === r && drawn.current.ground === g && drawn.current.key === key) return;
      const { model } = bootsOf(modelFor(b.figure)!)!;
      const done = r.draw({ model, skin, bare: true, ground: { x: at.x, y: g.earth(at.x, at.z), z: at.z }, eye: g.eye, view: g.view, dpr: window.devicePixelRatio || 1, cover: g.cover, light: lit, filled: l.through.filled });
      if (done && drawn.current?.ground !== g) cast(casters.current, id, { model, skin, at, facing: b.facing });
      drawn.current = done ? { by: r, ground: g, key } : null;
    },
    'boots',
    onLost,
  );
  useEffect(
    () => () => {
      uncast(casters.current, id);
      pairs.current.delete(b.id);
    },
    [casters, pairs, id, b.id],
  );
  return <div ref={holder} className="scene-layer scene-character" aria-hidden="true" />;
}

function Smoke({ here, pairs, onLost }: { here: RefObject<Here>; pairs: RefObject<Map<number, Stood>>; onLost?: () => void }) {
  const holder = useRef<HTMLDivElement>(null);
  useGlCanvas(
    holder,
    (target) => TraceRenderer.create(target, 'puffs'),
    (r) => {
      const l = here.current;
      const now = serverNow();
      const still = window.matchMedia('(prefers-reduced-motion: reduce)').matches;
      const { light } = characterLight(l.light, l.air, l.sun, l.ground.eye.distance);
      const puffs = still
        ? []
        : bootsHere().flatMap((b) => {
            const s = pairs.current.get(b.id);
            return s && !covered(s.at, l) ? smokeOf(b, s.mouths, now - b.since, light, l.around.traced?.thick ?? 1, l.around.wind) : [];
          });
      if (puffs.length) r.draw(puffs, l.ground, window.devicePixelRatio || 1);
      else r.hide();
    },
    'boots smoke',
    onLost,
  );
  return <div ref={holder} className="scene-layer scene-character" aria-hidden="true" />;
}
