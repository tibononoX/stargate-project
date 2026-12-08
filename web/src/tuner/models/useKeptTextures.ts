// The textures set with the texture tool (Textures.tsx), on our own gate in another tool (src/tuner/GateTool.tsx): as they are changed there, in another tab.
import { useEffect, useState } from 'react';
import { setTexture } from '../../lib/gate3d/texture.ts';
import { STORE, isEdited, keptEdits, withEdits } from './textures.ts';

/** Shows them while `on`; whether there are any. */
export function useKeptTextures(on: boolean): boolean {
  const [edits, setEdits] = useState(keptEdits);
  useEffect(() => {
    const heard = (e: StorageEvent) => {
      if (e.key === STORE || e.key === null) setEdits(keptEdits());
    };
    window.addEventListener('storage', heard);
    return () => window.removeEventListener('storage', heard);
  }, []);
  useEffect(() => {
    setTexture(on ? withEdits(edits) : undefined);
    return () => setTexture();
  }, [on, edits]);
  return isEdited(edits);
}
