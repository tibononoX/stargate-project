// The planet editor's own page (/planet): the same editor as the settings' "Your planet" tab (features/
// PlanetEditor.tsx), kept for links to it, and for admins, who may edit any planet (/planet?id=2); laid out as the
// scene viewer and sign-up: the render filling the left of the screen, the editor a panel on the right.
import { GAME_PATH } from '@stargate/shared';
import { PlanetEditor } from '../features/PlanetEditor.tsx';
import { editedPlanet } from '../lib/rights.ts';
import { navigate } from '../lib/router.ts';
import { useMe } from '../lib/store.ts';
import { AuthFrame } from './AuthPages.tsx';

export function PlanetEditorPage() {
  const me = useMe();
  const id = editedPlanet(me, Number(new URLSearchParams(location.search).get('id')));
  const back = (
    <button type="button" className="link" onClick={() => navigate(GAME_PATH)}>
      Back to the gate
    </button>
  );
  // Laid out as the scene viewer once there is a planet to show (PlanetEditor `page`); until then, the usual card.
  return (
    <PlanetEditor
      id={id}
      extra={back}
      page
      frame={(body) => <AuthFrame title="Planet editor">{body}</AuthFrame>}
    />
  );
}
