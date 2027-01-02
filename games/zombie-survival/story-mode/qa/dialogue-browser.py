"""Run from story-mode with Playwright and Chromium. No game server required."""
import json
import os
import shutil
from functools import partial
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path
from threading import Thread

from playwright.sync_api import sync_playwright


class Handler(SimpleHTTPRequestHandler):
    def log_message(self, *args):
        pass


def run():
    root = Path(__file__).resolve().parents[1]
    server = ThreadingHTTPServer(("127.0.0.1", 0), partial(Handler, directory=root))
    Thread(target=server.serve_forever, daemon=True).start()
    with sync_playwright() as pw:
        browser = pw.chromium.launch(executable_path=shutil.which("chromium"),
                                     args=["--autoplay-policy=no-user-gesture-required"])
        page = browser.new_page()
        errors = []
        page.on("pageerror", lambda e: errors.append(str(e)))
        page.on("response", lambda r: errors.append(r.url) if r.status >= 400 else None)
        page.goto(f"http://127.0.0.1:{server.server_port}/qa/")
        result = page.evaluate("""async () => {
          history.replaceState(null, "", "/");
          const { soundscape } = await import('/soundscape.js');
          const { restorePeople, advancePeople } = await import('/people-p06.js');
          const { fieldDialogue } = await import('/field-dialogue.js');
          const { voices, effects } = await import('/recordings.js');
          const { recordingUrl } = await import('/voice-p06.js');
          const stops = await (await fetch('/phase8-stops.json')).json();
          const entry = stops.find(q => q.id === 'convene_baths');
          const audio = soundscape();
          const players = [];
          const Audio = window.Audio;
          window.Audio = class extends Audio {
            constructor(url) { super(url); players.push(this); }
          };
          const before = { choices: {Voice:'B'}, cues:[] };
          const fight = structuredClone(before);
          fieldDialogue(fight, fight, entry, false, entry.line);
          async function listen(s) {
            const cue = s.cues[0];
            audio.voice(cue);
            const start = performance.now();
            while (!(players.at(-1)?.currentTime > (cue.cursor / 60 + 0.12))) {
              if (performance.now() - start > 5000) throw Error('No playback: ' + cue.text);
              await new Promise(resolve => setTimeout(resolve, 20));
            }
            if (!players.at(-1).src.endsWith('/' + cue.takeId + '.ogg')) throw Error('Wrong take');
          }
          await listen(fight);
          for (let i=0; i<12; i++) advancePeople(fight, [], () => true);
          audio.voice(fight.cues[0]);
          audio.voice(null, 'paused');
          const after = restorePeople(JSON.parse(JSON.stringify(fight)));
          await listen(after);
          audio.toggle();
          if (!players.every(p => p.paused)) throw Error('Voice still active after mute');
          const trace = audio.getAudioTrace();
          if (trace[0].take !== 'vo_m30_entry_saye_1609_2' || trace[2].cursor !== 12)
            throw Error(JSON.stringify(trace));
          const ctx = new AudioContext();
          const ids = [...voices.map(v => v[0]), ...effects];
          let decoded = 0;
          async function decode() {
            while (ids.length) {
              const id = ids.pop();
              const response = await fetch(recordingUrl(id));
              const buf = await ctx.decodeAudioData(await response.arrayBuffer());
              if (!buf.duration) throw Error(id);
              decoded++;
            }
          }
          await Promise.all(Array.from({length: 6}, decode));
          await ctx.close();
          return { before, after, trace, decoded };
        }""")
        assert not errors, errors
        assert result["decoded"] == 1454
        result["chromium"] = browser.version
        if os.getenv("DIALOGUE_EVIDENCE"):
            Path(os.environ["DIALOGUE_EVIDENCE"]).write_text(json.dumps(result, indent=2) + "\n")
        print(browser.version, result["decoded"], "files decoded, private hearing resumed and muted")
        browser.close()
    server.shutdown()


if __name__ == "__main__":
    run()
