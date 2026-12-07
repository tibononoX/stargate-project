// The character's tuning page's entry (web/character.html): kept apart from the page, so editing the page hot-reloads it
// instead of mounting a second root.
import { createRoot } from 'react-dom/client';
import { CharacterTuner } from './CharacterTuner.tsx';

createRoot(document.getElementById('root')!).render(<CharacterTuner />);
