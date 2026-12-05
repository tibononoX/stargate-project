// The sun shimmer tuner's entry (web/sun.html): kept apart from the page, so editing the page hot-reloads it instead
// of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { SunTuner } from './SunTuner.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <SunTuner />
  </StrictMode>,
);
