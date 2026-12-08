// The DHD standing in front of the gate (docs/DHD_PLAN.md phase 2): a layer of the scene's canvas, over the ground and what grows there, under
// the characters and the near weather. Lit as they are, by the hour, the air and the open gate; its shadow under the sun. Its keys and its
// dome as the dialling panel has them.
import { serverNow } from '../lib/store.ts';
import { useEffect, useMemo, useRef, type RefObject } from 'react';
import type { Ground } from '../lib/character/ground.ts';
import { characterLight, sunlightOf, type CharacterAir, type CharacterSun } from '../lib/character/light.ts';
import { DhdRenderer } from '../lib/dhd/glDhd.ts';
import type { SceneDhd } from '../lib/dhd/link.ts';
import { standingLight } from '../lib/dhd/look.ts';
import { STANDING_OUTLINE, standingPose, type DhdPlace } from '../lib/dhd/place.ts';
import { boxOf, within } from '../lib/dhd/pose.ts';
import { centreOf, shineOn, type Shine } from '../lib/gateShine.ts';
import { useGlCanvas } from './useGlCanvas.ts';

type Props = {
  dhd: SceneDhd;
  place: DhdPlace;
  ground: Ground;
  light: { r: number; g: number; b: number } | null;
  air: CharacterAir | null;
  sun: CharacterSun | null;
  /** The gate's own lights, and how bright the event horizon is now, 0 to 1 (read at each beat). */
  shine: Shine | null;
  flicker: RefObject<number>;
  /** The gate's opening is filled: its shadow is whole. */
  filled: boolean;
  onLost?: () => void;
};

/** Its shadow reaches this much further than it does, px a px of a metre there: room for it in its layer. */
const ROOM = 3.4;

export function DhdStands({ dhd, place, ground, light, air, sun, shine, flicker, filled, onLost }: Props) {
  const holder = useRef<HTMLDivElement>(null);
  const { eye, view } = ground;
  const pose = useMemo(() => standingPose(eye, place), [eye, place]);
  // Itself, and with its shadow as far as that goes.
  const [box, roomy] = useMemo(() => {
    const own = boxOf(pose, STANDING_OUTLINE, view);
    const m = pose.focal / pose.far;
    return [own, within({ x: own.x - ROOM * m, y: own.y, w: own.w + 2 * ROOM * m, h: own.h + 0.6 * m }, view)] as const;
  }, [pose, view]);
  const { link, onPlaced } = dhd;
  useEffect(() => {
    onPlaced?.(box);
    return () => onPlaced?.(null);
  }, [box, onPlaced]);
  useEffect(
    () => () => {
      if (link) link.light = null;
    },
    [link],
  );
  useGlCanvas(
    holder,
    DhdRenderer.create,
    (r, now) => {
      const cast = sunlightOf(sun, light);
      const lit = standingLight(place, characterLight(light, air, sun, eye.distance - place.z, shineOn(shine, place, flicker.current, serverNow())), cast, ground.raised ? { centre: centreOf(ground.footing, ground.raised), filled } : null);
      if (link) link.light = lit;
      r.draw(dhd.keys, { pose, box: lit.shadow[3] > 0.01 ? roomy : box }, window.devicePixelRatio || 1, { ...dhd.look, down: null, over: null, light: lit }, now);
    },
    'dhd standing',
    onLost,
  );
  return <div ref={holder} className="scene-layer scene-dhd" aria-hidden="true" />;
}
