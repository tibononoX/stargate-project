// The chat log: in memory, the last CHAT_HISTORY messages (as the old app). Not saved in the database.
import { CHAT_HISTORY, type ChatMessage } from '@stargate/shared';

export class ChatLog {
  private messages: ChatMessage[] = [];
  private nextId = 1;

  constructor(
    private readonly now: () => number,
    private readonly limit = CHAT_HISTORY,
  ) {}

  add(message: Omit<ChatMessage, 'id' | 'at'>): ChatMessage {
    const full: ChatMessage = { id: this.nextId++, at: new Date(this.now()).toISOString(), ...message };
    this.messages.push(full);
    if (this.messages.length > this.limit) this.messages.splice(0, this.messages.length - this.limit);
    return full;
  }

  /** The last `count` messages of each channel, oldest first. */
  recent(channels: readonly ChatMessage['channel'][], count: number): ChatMessage[] {
    const out: ChatMessage[] = [];
    for (const channel of channels) {
      out.push(...this.messages.filter((m) => m.channel === channel).slice(-count));
    }
    return out.sort((a, b) => a.id - b.id);
  }
}
