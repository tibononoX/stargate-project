// Legal notice, credits and privacy (/legal, linked from the login, sign-up and planet editor pages): what this
// fan project is and is not, whose work it uses under which licence, what it keeps about players and why.
import { BOOTS_STAY, CHAT_HISTORY, GAME_PATH } from '@stargate/shared';
import { useEffect, useState } from 'react';
import { api } from '../lib/api.ts';
import { navigate } from '../lib/router.ts';
import { AuthFrame } from './AuthPages.tsx';

/** The project's source code, public. */
export const SOURCE_URL = 'https://github.com/tibononoX/stargate-project';

const CC_BY_SA_3 = 'https://creativecommons.org/licenses/by-sa/3.0/';
const CC_BY_NC_SA_4 = 'https://creativecommons.org/licenses/by-nc-sa/4.0/';
const OFL = 'https://openfontlicense.org/';

const External = ({ href, children }: { href: string; children: React.ReactNode }) => (
  <a href={href} target="_blank" rel="noopener noreferrer">
    {children}
  </a>
);

export function LegalPage() {
  // The author's address comes from the server's settings (CONTACT_EMAIL), never from this public code.
  const [email, setEmail] = useState<string | null>(null);
  useEffect(() => {
    void api
      .contact()
      .then(setEmail)
      .catch(() => setEmail(null));
  }, []);
  // Opened at a section (/legal#privacy, from the sign-up form): show it.
  useEffect(() => {
    if (location.hash) document.getElementById(location.hash.slice(1))?.scrollIntoView();
  }, []);
  return (
    <AuthFrame title="Legal notice, credits and privacy" wide legal={false}>
      <div className="legal">
        <nav className="legalToc" aria-label="Sections">
          <a href="#fan-project">Fan project</a>
          <a href="#credits">Credits and licences</a>
          <a href="#privacy">Privacy</a>
          <a href="#terms">Terms of use</a>
        </nav>

        <section id="fan-project">
          <h2>A fan project</h2>
          <p>
            This website is a free, non-commercial fan project: a Stargate dialling simulator made by one fan, for fans. It
            shows no advertising, sells nothing and makes no money.
          </p>
          <p>
            <strong>
              It is not affiliated with, endorsed by or sponsored by Metro-Goldwyn-Mayer (MGM), Amazon, Amazon MGM Studios or
              anyone involved in making Stargate.
            </strong>{' '}
            Its author holds no licence to the Stargate franchise. Stargate, Stargate SG-1 and the related names, symbols and
            designs (the gate, its glyphs, the DHD) are trademarks or copyrighted works of their owners, Metro-Goldwyn-Mayer
            Studios Inc. and its parent companies. They are used here in good faith, for a non-commercial tribute only, and no
            ownership of them is claimed.
          </p>
          <p>
            If you hold rights in any of this material and object to its use here, please get in touch (see the end of this
            page): it will be removed.
          </p>
          <p>
            The website's own code (its server, its game logic, its landscapes, sky and weather) is the author's own work. Its
            source is public on <External href={SOURCE_URL}>GitHub</External>.
          </p>
        </section>

        <section id="credits">
          <h2>Credits and licences</h2>
          <p>This website uses the work of others, under the licences they chose. Thank you to all of them.</p>
          <h3>The Stargate drawing</h3>
          <p>
            The gate in 3D is the author&apos;s own work. The one shown when the graphics card doesn&apos;t draw the landscape is drawn from{' '}
            <External href="https://commons.wikimedia.org/wiki/File:Stargate.svg">Stargate.svg</External> by{' '}
            <External href="https://commons.wikimedia.org/wiki/User:Alphathon">Alphathon</External> (Wikimedia Commons, 2013),
            whose glyphs are derived from Stargate-color.svg by RufusLynx, itself derived from Stargate-color.png by Stefan-Xp,
            used under the <External href={CC_BY_SA_3}>Creative Commons Attribution-ShareAlike 3.0</External> licence.
          </p>
          <p>
            Changes made for this website: the drawing was split into its parts (ring, symbols, chevrons, frame) and animated
            (the ring turns, the chevrons light), and an event horizon, an iris and lighting effects were added. This adapted
            drawing of the gate is shared under the same licence, <External href={CC_BY_SA_3}>CC BY-SA 3.0</External>.
          </p>
          <h3>Sounds</h3>
          <p>
            The gate, DHD, iris and alarm sounds come from the{' '}
            <External href="https://github.com/RafaelDeJongh/cap">Stargate Carter Addon Pack</External> (CAP) for Garry&apos;s
            Mod, by the CAP team and its contributors (
            <External href="https://github.com/RafaelDeJongh/cap/blob/master/CREDITS.md">credits</External>), used under the{' '}
            <External href={CC_BY_NC_SA_4}>Creative Commons Attribution-NonCommercial-ShareAlike 4.0</External> licence.
            Changes made: converted from WAV to MP3. These sounds, as used here, are shared under the same licence,{' '}
            <External href={CC_BY_NC_SA_4}>CC BY-NC-SA 4.0</External>.
          </p>
          <p>
            The planets&apos; ambient sounds (their wind, rain, thunder and the rest), the characters&apos; (their steps,
            gear and breath) and the clicks of the SGC&apos;s keyboard are made by the website&apos;s own code in your browser as
            you listen: nothing is recorded or downloaded for them.
          </p>
          <p>
            In Stargate Galaxy, the 3D game, the steps on grass, gravel, rock, wet sand, mud, snow, dry leaves and in shallow
            water are recordings of real boots by <External href="https://freesound.org/people/Nox_Sound/">Nox_Sound</External>,{' '}
            <External href="https://freesound.org/people/rempen/">rempen</External> and{' '}
            <External href="https://freesound.org/people/ChristopherJngs/">ChristopherJngs</External>, from Freesound, given to
            all under <External href="https://creativecommons.org/publicdomain/zero/1.0/">CC0 1.0</External>. They were cut into
            single steps. Its birds, owls and frogs, and the wolves, elk and bison far off, sing by the notes of real ones, put
            in a new order at other pitches: recordings of the{' '}
            <External href="https://www.nps.gov/subjects/sound/gallery.htm">US National Park Service</External>, in the public
            domain (credit: NPS), and others from Freesound under the same CC0 1.0, by richwise, LilMati, straget, iwanPlays,
            squashy555, Vrymaa and TheKingOfGeeks360. Its other sounds of nature are made by its own code.
          </p>
          <h3>How the characters move</h3>
          <p>
            The characters walk and run as people were recorded to. The data used in this project was obtained from{' '}
            <External href="http://mocap.cs.cmu.edu">mocap.cs.cmu.edu</External>, Carnegie Mellon University&apos;s Motion
            Capture Database, created with funding from NSF EIA-0196217, and free for all uses. Some of its walks and
            runs were put on the characters&apos; own skeleton. The characters themselves are the website&apos;s own.
          </p>
          <p>
            In Stargate Galaxy, the 3D game, their heads and hands are cut from the body made by{' '}
            <External href="https://static.makehumancommunity.org">MakeHuman</External>, given to all under{' '}
            <External href="https://creativecommons.org/publicdomain/zero/1.0/">CC0 1.0</External>, then shaped, coloured and
            dressed by the game&apos;s own code. They are nobody&apos;s likeness.
          </p>
          <p>
            The man&apos;s walks and runs are from the{' '}
            <External href="https://accad.osu.edu/research/motion-lab/mocap-system-and-data">Open Motion Project</External>{' '}
            by ACCAD, The Ohio State University (Male 2), used under the{' '}
            <External href="https://creativecommons.org/licenses/by/3.0/">Creative Commons Attribution 3.0 Unported licence</External>.
            They were changed: put on his own skeleton, adjusted to fit him, and some of their strides made to repeat.
          </p>
          <h3>Stargate Galaxy&apos;s libraries</h3>
          <p>
            Stargate Galaxy, the 3D game, is written in <External href="https://www.rust-lang.org">Rust</External> with some
            150 open source libraries, among them <External href="https://wgpu.rs">wgpu</External>,{' '}
            <External href="https://github.com/rust-windowing/winit">winit</External>,{' '}
            <External href="https://github.com/emilk/egui">egui</External> and{' '}
            <External href="https://github.com/RustAudio/cpal">cpal</External>, under the MIT, Apache 2.0 and like licences.
            Its text is set in Michroma and Chakra Petch, under the <External href={OFL}>SIL Open Font License 1.1</External>.
            All of their names and licences come with the game, in{' '}
            <External href="/assets/tools/galaxy/licences.txt">one file</External>.
          </p>
          <h3>The text font</h3>
          <p>
            The website&apos;s text is set in <External href="https://github.com/googlefonts/Exo-2.0">Exo 2</External>,
            copyright 2013 the Exo 2 Project Authors, used under the{' '}
            <External href={OFL}>SIL Open Font License 1.1</External>. Its files are served from this website, unchanged
            (the Latin subset prepared by Fontsource).
          </p>
          <h3>The glyph font</h3>
          <p>
            The DHD, the SGC&apos;s keyboard and the address book show the gate&apos;s symbols in the &ldquo;Stargate Address Glyphs SG1&rdquo; font,
            edited by AlexALX, freely downloadable from{' '}
            <External href="http://www.thescifiworld.net/fonts.htm">The Sci-Fi World</External>. No licence is given with it;
            it is credited to its authors here and will be replaced if they ask. The symbols on the ring of the new gate being made for the game are redrawn by
            hand after them.
          </p>
          <h3>The canon worlds</h3>
          <p>
            The worlds of the series that the game shows, with their names, what their land, sky and air are like and who
            lives there, come from <External href="https://www.gateworld.net/wiki/Category:Planets">GateWorld&apos;s
            Omnipedia</External>, summed up in the game&apos;s own words. Their gate addresses come from the{' '}
            <External href="https://stargate.fandom.com">Stargate Wiki</External> (Fandom), RD Anderson&apos;s{' '}
            <External href="https://www.rdanderson.com/stargate/glyphs/index.htm">Glyphs &amp; Addresses</External> page and
            the French <External href="https://stargate.fandom.com/fr/wiki/Adresse">Stargate Wiki&apos;s address table</External>.
            Where they disagree, most of them win. Only facts are taken from them, no text; the game changes a glyph of
            the few addresses whose glyphs repeat or are Earth&apos;s or Abydos&apos;s, and draws an address for the worlds
            whose address the series never shows. Our thanks to the people who keep these references.
          </p>
          <h3>The lore</h3>
          <p>
            The encyclopedia of Stargate on this site is written in our own words from the three series and the three films; what was in doubt was looked up
            in the transcripts kept by the Stargate Wiki. Stargate and all that is told of it belong to their owners, with whom this site has no tie.
          </p>
        </section>

        <section id="privacy">
          <h2>Privacy</h2>
          <p>This website keeps as little about you as it can, only to run the game, and never sells or shares it.</p>
          <h3>What is kept, and why</h3>
          <ul>
            <li>
              <strong>Your account</strong>, if you create one: your username, your email address (to log in, and to send you
              a link to choose a new password if you ask for one), your password
              (only as a one-way argon2id hash: it cannot be read back), the date you signed up, your planet (its name, address
              and look), the planet you are on, and the hidden worlds you have travelled to, with when you first did (to list them
              in your address book). Needed to give you your account, your planet and your discoveries.
            </li>
            <li>
              <strong>A session cookie</strong> (<code>sg_session</code>), when you log in: it keeps you logged in for up to 30
              days. The server keeps only a fingerprint of it. It is strictly necessary for logging in, so no consent is asked
              for it. There are no other cookies.
            </li>
            <li>
              <strong>A password recovery</strong>, if you ask for one (&ldquo;Forgot your password?&rdquo;): the server
              emails your account&apos;s address a link and keeps only a fingerprint of it and which account it is for, for an
              hour at most (it is deleted once used). The email leaves through the website&apos;s email provider, which
              handles your address only to deliver it. Asking for an address that has no account sends nothing.
            </li>
            <li>
              <strong>Chat messages</strong>: shown to everyone in the channel, with your name. They are kept in the
              server&apos;s memory only (the last {CHAT_HISTORY.toLocaleString('en')}), never written to disk, and are gone
              when the server restarts.
            </li>
            <li>
              <strong>Your character</strong>, if you turn it on (Settings &gt; Experimental): which one you picked (the man
              or the woman), where it is in front of the gate and what it does are passed on, as it happens and
              with your name, to the players on the same planet who have turned theirs on. The server keeps only this as it
              is now, in its memory, until you turn it off, travel or leave. If a gate&apos;s vortex kills it, the boots it
              leaves there are shown to them too, and kept in that memory for {BOOTS_STAY / 60_000} minutes.
            </li>
            <li>
              <strong>Going through a gate</strong>: the players on both planets hear it, and see the event horizon ripple where
              you clicked it or stepped into it. Passed on as it happens, not kept.
            </li>
            <li>
              <strong>Your IP address</strong>, in the server&apos;s memory only, for an hour at most, to limit how often
              requests can be made (protection against abuse). The website does not store or log it.
            </li>
            <li>
              <strong>Your settings</strong> (volume, whether the sound is muted, chat sound, frame rate limit, whether the frame rate counter, the performance log and its overlay are on, whether the browser runs the animations, whether the graphics card draws the landscape, whether the planets&apos; ambient sound plays and its volume, whether the experimental character is on and which one you picked, how much the view goes with his head in the 3D game and how much the views from the puddle jumper lag after it, the keys that use the DHD, open the address book and turn the flashlight on there, the controls you bind there for walking and flying, which panels are open, which sections of the settings are open (the planet editor&apos;s, and the tools&apos;), the addresses you bookmark in the address book and what it shows; and, in the
              website&apos;s tools, which only its admins can open, the scene viewer&apos;s last view and the presets saved in it,
              under the names you give them, and what the pages that tune the sounds, the event horizon, the low sun, the
              character and the gate&apos;s textures are set to, and the cameras fitted in the camera match, by the names of the pictures they
              were fitted on (the pictures themselves are not kept)): stored in your own browser, never sent to the server. After an update of the game, a
              tab also notes for itself, until it is closed, that it has reloaded once to get the new version.
            </li>
            <li>
              <strong>What Stargate Galaxy keeps</strong>, the 3D game: its settings, where you left your ships, the places you marked
              and the systems you bookmarked, with the names you gave them, and what it
              worked out of the last worlds you went to (what grows and lies where, their heights), up to 400 MB, so that they open
              faster the next time.
              Stored in your own browser, never sent to the server; emptying this website&apos;s data there removes it. What your
              game controllers do is read in your browser alone and never sent; one you pick to be read whole is remembered by
              your browser, which can forget it in its settings for this website.
            </li>
            <li>
              <strong>A performance log</strong>, off unless you turn it on (Settings &gt; Display), to find what slows the
              game down on your machine: every second, how fast the page draws and what that costs, what the scene shows
              (planet number, hour, weather, layers), the game&apos;s state (gate, connection, sound, open panels, whether you
              are logged in), your window&apos;s and screen&apos;s size and position, your browser and its features, your
              device as the browser reports it (processor cores, memory, graphics card, battery, network type), errors of
              the page, how many inputs you make (counts only, never what you type), and what else is added to the page
              (browser extensions). No name, email or chat goes in it. It is kept in your own browser, the last five sessions
              of two hours at most (an older one is deleted as a new one starts), and you can delete them there; it is never
              sent, and leaves only as a file you save yourself, to share it if you wish.
            </li>
          </ul>
          <p>
            There is no advertising, no analytics, no tracking and nothing loaded from other websites. Your data stays on the
            server that runs this website, where only its author can reach it; only a recovery email you ask for leaves it,
            to reach you.
          </p>
          <h3>Your rights</h3>
          <p>
            You can ask to see, correct, export or delete your account and everything kept about you at any time; deleting your
            account frees your planet&apos;s name and address. Accounts are kept until you ask for them to be deleted;
            expired sessions are cleared away. If you think your data is mishandled, you may also complain to your data
            protection authority (in France, the CNIL).
          </p>
        </section>

        <section id="terms">
          <h2>Terms of use</h2>
          <ul>
            <li>The website is free to use, as it is, with no guarantee: it may change, be unavailable or reset at any time.</li>
            <li>
              Be kind in the chat and in what you name your planet: anything offensive, illegal or meant to harm others may be
              removed, and the account behind it closed.
            </li>
            <li>Do not try to break, overload or abuse the website or other players&apos; accounts.</li>
          </ul>
        </section>

        <section id="contact">
          <h2>Contact</h2>
          <p>
            For any question, rights request or concern, write to the author
            {email ? (
              <>
                {' '}
                at <a href={`mailto:${email}`}>{email}</a> (best for anything about your account or your data), or
              </>
            ) : null}{' '}
            through the project&apos;s <External href={SOURCE_URL}>GitHub page</External>.
          </p>
        </section>

        <p>
          <button type="button" className="link" onClick={() => navigate(GAME_PATH)}>
            Back to the gate
          </button>
        </p>
      </div>
    </AuthFrame>
  );
}
