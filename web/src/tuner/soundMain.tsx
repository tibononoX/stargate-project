// The soundscape tuner's entry (web/sound.html): kept apart from the page, so editing the page hot-reloads it instead
// of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { SoundTuner } from './SoundTuner.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <SoundTuner />
  </StrictMode>,
);
