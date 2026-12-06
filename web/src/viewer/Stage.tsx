// The scene viewer's picture: the planet's scene and its gate (features/SceneStage.tsx), at the moment held or playing
// (play.ts). On its own, so that only it is drawn again as the time plays, not the panel's hundred controls.
import type { ComponentProps } from 'react';
import { SceneStage } from '../features/SceneStage.tsx';
import { usePlayTime, type Play } from './play.ts';

export function Stage({ play, dayMs, time, open, chevrons, ...scene }: Omit<ComponentProps<typeof SceneStage>, 'show'> & { play: Play | null; dayMs: number; open: boolean; chevrons: number }) {
  // (Played on behind the map too: back on the planet, it is at its moment.)
  const playing = usePlayTime(play, dayMs);
  return <SceneStage {...scene} time={playing ?? time} show={{ chevrons: open ? 7 : chevrons, lock: open || chevrons >= 7, open }} />;
}
