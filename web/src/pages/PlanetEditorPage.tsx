// The planet editor's own page (/planet): the same editor as the settings' "Your planet" tab (features/
// PlanetEditor.tsx), kept for links to it, and for admins, who may edit any planet (/planet?id=2).
import { PlanetEditor } from '../features/PlanetEditor.tsx';
import { editedPlanet } from '../lib/rights.ts';
import { navigate } from '../lib/router.ts';
import { useStore } from '../lib/store.ts';
import { AuthFrame } from './AuthPages.tsx';

export function PlanetEditorPage() {
  const me = useStore((s) => s.me);
  const planets = useStore((s) => s.planets);
  const id = editedPlanet(me, Number(new URLSearchParams(location.search).get('id')));
  const planet = planets.find((p) => p.id === id);
  return (
    <AuthFrame title={planet ? `Planet editor: ${planet.name}` : 'Planet editor'} wide={!!planet}>
      <PlanetEditor
        id={id}
        extra={
          <button type="button" className="link" onClick={() => navigate('/')}>
            Back to the gate
          </button>
        }
      />
    </AuthFrame>
  );
}
