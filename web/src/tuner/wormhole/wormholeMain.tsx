// The wormhole travel's entry (web/wormhole.html): kept apart from the page, so editing the page hot-reloads it instead of mounting a second root.
import { createRoot } from 'react-dom/client';
import { WormholeTool } from './WormholeTool.tsx';

createRoot(document.getElementById('root')!).render(<WormholeTool />);
