// The tuning page's entry (web/horizon.html): kept apart from the page, so editing the page hot-reloads it
// instead of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import { Tuner } from './HorizonTuner.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <Tuner />
  </StrictMode>,
);
