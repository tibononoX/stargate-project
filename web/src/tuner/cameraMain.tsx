// The rising camera's entry (web/camera.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root.
import { createRoot } from 'react-dom/client';
import { CameraTrial } from './camera/CameraTrial.tsx';

createRoot(document.getElementById('root')!).render(<CameraTrial />);
