// The chat, as in the live app (components/Chat.jsx): Global and this planet's room, unread counters,
// the notification-sound switch, the tutorial on the first planet of a visit. Names come from the server.
import type { ChatMessage, Role } from '@stargate/shared';
import { useEffect, useRef, useState, type FormEvent } from 'react';
import notifIcon from '../assets/icons/notifSound.png';
import notifIconOn from '../assets/icons/active/notifSound.png';
import { send } from '../lib/socket.ts';
import { chatChannelOf } from '../lib/state.ts';
import { currentPlanet, useStore } from '../lib/store.ts';

const TUTORIAL = [
  (planet: string) => `Welcome to Stargate React! You are currently on ${planet}`,
  () => 'Open the DHD: its address book shows the reachable planets',
  () => 'Click on an address to highlight its sequence, and enter it in the DHD',
  () => 'Once the gate is open, click on the event horizon to travel to your destination',
  () => 'Each planet have its own dedicated chat room, and you can use the global chat for questions',
  () => 'Everything is WORK IN PROGRESS!',
  () => "Have fun and tek'mate o7",
];

export const ROLE_CLASS: Record<Role, string> = { admin: 'colorAdmin', user: 'colorUser', guest: 'colorGuest' };

/** "2:27:09 PM", like moment's LTS in the live app. */
const time = (iso: string) => new Date(iso).toLocaleTimeString('en-US', { hour: 'numeric', minute: '2-digit', second: '2-digit' });

export function Chat() {
  const planet = useStore(currentPlanet);
  const world = useStore((s) => s.world);
  const ui = useStore((s) => s.ui);
  const chatSound = useStore((s) => s.settings.chatSound);
  const setSettings = useStore((s) => s.setSettings);
  const showChannel = useStore((s) => s.showChannel);
  const close = useStore((s) => s.closePanel);
  const [text, setText] = useState('');
  const box = useRef<HTMLDivElement>(null);
  const open = ui.panels.chat;

  const messages = world.chat.filter((m) => chatChannelOf(m, world.planetId) === ui.chatChannel);
  const roomName = ui.chatChannel === 'global' ? 'Global' : (planet?.name ?? '');
  useEffect(() => {
    box.current?.scrollTo({ top: box.current.scrollHeight });
  }, [messages.length, ui.chatChannel, open]);

  const submit = (event: FormEvent) => {
    event.preventDefault();
    if (!text.trim()) return;
    void send('chat:send', { channel: ui.chatChannel, text }).then((ack) => {
      if (ack.ok) setText('');
    });
  };

  return (
    <section className={open ? 'chat open' : 'chat'} aria-hidden={!open}>
      <header className="chatRooms">
        <button type="button" onClick={() => showChannel('global')} className={ui.chatChannel === 'global' ? 'chatRoomsButton active' : 'chatRoomsButton'}>
          Global
          <p className="chatNotif">{ui.unread.global !== 0 ? ui.unread.global : ''}</p>
        </button>
        <button type="button" onClick={() => showChannel('planet')} className={ui.chatChannel === 'planet' ? 'chatRoomsButton active' : 'chatRoomsButton'}>
          {planet?.name}
          <p className="chatNotif">{ui.unread.planet !== 0 ? ui.unread.planet : ''}</p>
        </button>
        <button type="button" className="notifSound" onClick={() => setSettings({ chatSound: !chatSound })} title={chatSound ? 'Notification sound on' : 'Notification sound off'}>
          <img src={chatSound ? notifIconOn : notifIcon} className="bellIcon" alt="" />
        </button>
        <button type="button" className="closeChat" onClick={() => close('chat')} aria-label="Close the chat">
          X
        </button>
      </header>
      <div className="chatBox" ref={box}>
        <ul className="messages">
          {ui.chatChannel === 'planet' &&
            world.arrivals === 1 &&
            TUTORIAL.map((line, i) => (
              <li key={`tutorial-${i}`} className="message">
                <span className="colorAdmin">Tutorial</span>: {line(planet?.name ?? '')}
              </li>
            ))}
          {messages.map((m) => (
            <Message key={m.id} message={m} />
          ))}
          {!messages.some((m) => m.kind === 'message') && (
            <li className="message">
              <span className="emptyChat">{roomName} chatroom is quiet, you can change that!</span>
            </li>
          )}
        </ul>
      </div>
      <form className="inputContainer" onSubmit={submit}>
        <input
          type="text"
          className="inputBox"
          value={text}
          maxLength={300}
          required
          placeholder="Enter your message here ..."
          onChange={(e) => setText(e.target.value)}
          aria-label="Message"
        />
      </form>
    </section>
  );
}

function Message({ message }: { message: ChatMessage }) {
  const date = (
    <span title={new Date(message.at).toLocaleString('en-US')} className="date">
      {`${time(message.at)}: `}
    </span>
  );
  if (!message.author) {
    return (
      <li className={`message ${message.kind}`}>
        {date}
        {message.text}
      </li>
    );
  }
  return (
    <li className="message">
      {date}
      <span className={ROLE_CLASS[message.author.role]}>{message.author.name}</span>
      {': '}
      {message.text}
    </li>
  );
}
