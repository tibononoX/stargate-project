// Opens a tool under /tools (hub/tools.ts) in place of the game's page (main.tsx): each makes its own page in #root, as its
// development page does. None at that address: the hub.
import './page.css';
import { toolAt } from './tools.ts';

export async function openTool(pathname: string): Promise<void> {
  const tool = toolAt(pathname);
  if (!tool?.open) return location.replace('/');
  document.title = `Stargate: ${tool.name.toLowerCase()}`;
  document.documentElement.classList.add('tool-page');
  await tool.open();
}
