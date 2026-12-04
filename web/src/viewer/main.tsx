// The scene viewer's entry (web/viewer.html, development only, not built): kept apart from the page, so
// editing the page hot-reloads it instead of mounting a second root.
import { StrictMode } from 'react';
import { createRoot } from 'react-dom/client';
import '../app.css';
import './viewer.css';
import { SceneViewer } from './SceneViewer.tsx';

createRoot(document.getElementById('root')!).render(
  <StrictMode>
    <SceneViewer />
  </StrictMode>,
);
