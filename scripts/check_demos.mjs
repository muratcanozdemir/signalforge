// Plays every instrument of the built book in headless Chrome, with no packages to install.
import assert from "node:assert/strict";
import { spawn } from "node:child_process";
import { existsSync, mkdtempSync, readFileSync, rmSync } from "node:fs";
import { createServer } from "node:http";
import { tmpdir } from "node:os";
import { extname, join, normalize } from "node:path";
import { setTimeout as sleep } from "node:timers/promises";
import { fileURLToPath } from "node:url";

const book = fileURLToPath(new URL("../book", import.meta.url));
const types = { ".html": "text/html", ".js": "text/javascript", ".css": "text/css", ".wasm": "application/wasm" };
const server = createServer((request, response) => {
  const path = join(book, normalize(decodeURIComponent(new URL(request.url, "http://x").pathname)));
  try {
    const body = readFileSync(path);
    response.writeHead(200, { "content-type": types[extname(path)] ?? "application/octet-stream" });
    response.end(body);
  } catch {
    response.writeHead(404).end();
  }
});
await new Promise((done) => server.listen(0, "127.0.0.1", done));

const profile = mkdtempSync(join(tmpdir(), "signalforge-chrome-"));
const chrome = spawn(
  process.env.CHROME ?? "google-chrome",
  ["--headless=new", "--remote-debugging-port=0", `--user-data-dir=${profile}`, "--mute-audio",
    "--no-first-run", "--window-size=1200,2000", "about:blank"],
  // Its own process group, so that its helper processes can be stopped with it.
  { stdio: "ignore", detached: true },
);
const exited = new Promise((done) => chrome.on("exit", done));

async function until(what, check, timeout = 30000) {
  const end = Date.now() + timeout;
  while (Date.now() < end) {
    const value = await check();
    if (value) return value;
    await sleep(100);
  }
  throw new Error(`timed out waiting for ${what}`);
}

let socket;
let report = async () => {};
try {
  const portFile = join(profile, "DevToolsActivePort");
  const port = await until("Chrome", () => existsSync(portFile) && readFileSync(portFile, "utf8").split("\n")[0]);
  const target = await until("a tab", async () =>
    (await (await fetch(`http://127.0.0.1:${port}/json/list`)).json()).find((t) => t.type === "page"),
  );
  socket = new WebSocket(target.webSocketDebuggerUrl);
  await new Promise((done, fail) => Object.assign(socket, { onopen: done, onerror: fail }));

  let id = 0;
  const pending = new Map();
  const errors = [];
  const requested = [];
  socket.onmessage = ({ data }) => {
    const message = JSON.parse(data);
    if (message.id) pending.get(message.id)(message);
    else if (message.method === "Network.requestWillBeSent") requested.push(message.params.request.url);
    else if (message.method === "Runtime.exceptionThrown") errors.push(message.params.exceptionDetails);
    else if (message.method === "Runtime.consoleAPICalled" && message.params.type === "error")
      errors.push(message.params.args);
  };
  const call = async (method, params = {}) => {
    const reply = await new Promise((done) => {
      pending.set(++id, done);
      socket.send(JSON.stringify({ id, method, params }));
    });
    assert(!reply.error, `${method}: ${reply.error?.message}`);
    return reply.result;
  };
  const run = async (expression) =>
    (await call("Runtime.evaluate", { expression, returnByValue: true, userGesture: true })).result.value;
  const key = (type, letter) =>
    call("Input.dispatchKeyEvent", { type, key: letter, code: `Key${letter.toUpperCase()}` });
  await call("Runtime.enable");
  await call("Network.enable");
  // What the page was showing, for when a wait times out.
  report = async () => {
    console.error(await run(`[...document.querySelectorAll(".synth")].map((s) => s.innerText.slice(0, 200))`));
    console.error(JSON.stringify(errors).slice(0, 2000));
  };

  const summary = readFileSync(new URL("../doc/SUMMARY.md", import.meta.url), "utf8");
  const pages = [...summary.matchAll(/^- \[.*?\]\((.+?)\.md\)/gm)].map((m) => m[1]);
  for (const page of pages) {
    await call("Page.navigate", { url: `http://127.0.0.1:${server.address().port}/${page}.html` });
    await until(page, () => run(`document.readyState === "complete" && location.pathname === "/${page}.html"`));
    const count = await run(`document.querySelectorAll(".synth").length`);
    for (let i = 0; i < count; i++) {
      const root = `document.querySelectorAll(".synth")[${i}]`;
      // One instrument at a time: reload so that the others are silent.
      await call("Page.reload");
      await sleep(200);
      await until("the reload", () => run(`document.readyState === "complete" && !!${root}?.querySelector(".start")`));
      await sleep(300);
      await run(`${root}.querySelector("button.start").click()`);
      await until("the sound to start", () => run(`${root}.dataset.ready === "true"`));
      if (await run(`${root}.classList.contains("game")`)) {
        // Render an attempt, then ask for the answer and check that it scores full marks.
        const score = () =>
          until(`a score on ${page}`, () => run(`${root}.querySelector(".result").value.match(/Score (\\d+)/)?.[1]`), 120000);
        const mine = `${root}.querySelector('button[data-play="mine"]')`;
        await run(`${mine}.click()`);
        const before = Number(await score());
        await run(`${root}.querySelector("button.answer").click()`);
        await until("the answer", () => run(`!${mine}.disabled`));
        await run(`${mine}.click()`);
        const after = Number(await score());
        assert(before < 80 && after === 100, `${page}: scored ${before}, then ${after} with the answer`);
        console.log(`${page} #${i}: scored ${before}, then ${after}`);
        continue;
      }
      const playable = await run(`!!${root}.querySelector(".keys")`);
      // With no keys, what there is to hear is whoever is told to play.
      if (!playable && (await run(`!!${root}.querySelector("select.plays")`))) {
        await run(`(() => { const s = ${root}.querySelector("select.plays"); s.value = s.options[s.options.length - 1].value; s.dispatchEvent(new Event("change")); })()`);
        await until(`players lit on ${page} #${i}`, () => run(`!${root}.querySelector("canvas.stage") || Number(${root}.dataset.playing) > 0`));
      }
      // Switching on may thump. Wait for silence, so that what is heard next is the note.
      if (playable) await until(`quiet on ${page} #${i}`, () => run(`Number(${root}.dataset.peak) < 0.005`));
      if (playable) await key("keyDown", "a");
      const peak = await until(`sound on ${page} #${i}`, () => run(`Number(${root}.dataset.peak) > 0.02 && Number(${root}.dataset.peak)`));
      assert(peak <= 1, `${page} #${i} is louder than full scale: ${peak}`);
      if (playable) await key("keyUp", "a");
      console.log(`${page} #${i}: peak ${peak.toFixed(2)}`);

      // A test tone's button must silence it whatever the sliders then do, and bring it back as it
      // was.
      const tone = `[...${root}.querySelectorAll("button")].find((b) => / the tone$/.test(b.textContent))`;
      if (await run(`!!(${tone})`)) {
        await sleep(1500);
        const before = Number(await run(`${root}.dataset.peak`));
        await run(`(${tone}).click()`);
        await run(`for (const s of ${root}.querySelectorAll("input[type=range]")) {
          s.dataset.was = s.value;
          s.value = s.max;
          s.dispatchEvent(new Event("input"));
        }`);
        await until(`silence from the stopped tone on ${page}`, () => run(`Number(${root}.dataset.peak) < 0.001`), 5000);
        await run(`for (const s of ${root}.querySelectorAll("input[type=range]")) {
          s.value = s.dataset.was;
          s.dispatchEvent(new Event("input"));
        }`);
        await run(`(${tone}).click()`);
        await sleep(2500);
        const after = Number(await run(`${root}.dataset.peak`));
        assert(Math.abs(after - before) < 0.3 * before, `${page} #${i}: the tone was ${before}, and came back at ${after}`);
        console.log(`${page} #${i}: the tone stops and comes back`);
      }

      // Dragging on a vowel pad must move the formants: its top right corner is "ee"'s side.
      if (await run(`!!${root}.querySelector("canvas.pad")`)) {
        const box = await run(`(() => {
          const pad = ${root}.querySelector("canvas.pad");
          pad.scrollIntoView({ block: "center" });
          const { left, top, width, height } = pad.getBoundingClientRect();
          return { left, top, width, height };
        })()`);
        const at = { x: box.left + 0.05 * box.width, y: box.top + 0.05 * box.height, button: "left", clickCount: 1 };
        await call("Input.dispatchMouseEvent", { type: "mousePressed", ...at });
        await call("Input.dispatchMouseEvent", { type: "mouseReleased", ...at });
        const formants = await run(`[0, 1].map((n) => Number(${root}.querySelector('input[data-control="' + n + '"]').value))`);
        assert(formants[0] < 300 && formants[1] > 2200, `${page} #${i}: the pad gave ${formants}`);
        console.log(`${page} #${i}: the vowel pad drags`);
      }

      // Dragging to the top of a tube must open it there.
      if (await run(`!!${root}.querySelector("canvas.tube")`)) {
        const box = await run(`(() => {
          const tube = ${root}.querySelector("canvas.tube");
          tube.scrollIntoView({ block: "center" });
          const { left, top, width, height } = tube.getBoundingClientRect();
          return { left, top, width, height };
        })()`);
        const at = { x: box.left + 0.05 * box.width, y: box.top + 0.03 * box.height, button: "left", clickCount: 1 };
        await call("Input.dispatchMouseEvent", { type: "mousePressed", ...at });
        await call("Input.dispatchMouseEvent", { type: "mouseReleased", ...at });
        const area = await run(`Number(${root}.querySelector('input[data-control="0"]').value)`);
        assert(area > 6, `${page} #${i}: the drag gave ${area}`);
        console.log(`${page} #${i}: the tube drags`);

        // The vowel must change while a note is held: by number, and by a second finger.
        // A vowel's button must set all eight areas, not only the first.
        const wrong = await run(`[...${root}.querySelectorAll("button[data-shape]")].filter((button) => {
          button.click();
          return button.dataset.shape.split(",").some((area, n) =>
            Number(${root}.querySelector('input[data-control="' + n + '"]').value) !== Number(area));
        }).map((button) => button.textContent)`);
        assert.deepEqual(wrong, [], `${page} #${i}: these vowels did not take: ${wrong}`);
        const first = `Number(${root}.querySelector('input[data-control="0"]').value)`;
        await key("keyDown", "a");
        await call("Input.dispatchKeyEvent", { type: "keyDown", key: "1", code: "Digit1" });
        await call("Input.dispatchKeyEvent", { type: "keyUp", key: "1", code: "Digit1" });
        assert.equal(await run(first), 1.1, `${page} #${i}: 1 did not pick the first vowel`);
        await key("keyUp", "a");
        const [held, other] = await run(`(() => {
          const places = [${root}.querySelector(".keys button"), ${root}.querySelector("button[data-shape^='4.5']")];
          places[1].scrollIntoView({ block: "center" });
          return places.map((e) => {
            const { left, top, width, height } = e.getBoundingClientRect();
            return { x: left + width / 2, y: top + height / 2 };
          });
        })()`);
        await call("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ ...held, id: 1 }] });
        await call("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [{ ...held, id: 1 }, { ...other, id: 2 }] });
        await until(`a second finger on ${page} #${i}`, () => run(`${first} === 4.5`), 5000);
        await call("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
        console.log(`${page} #${i}: the vowel changes under a held note`);

        // With "Hold note" one finger is enough: the note goes on while a vowel is tapped.
        const peak = `Number(${root}.dataset.peak)`;
        await run(`${root}.querySelector("input.hold").click()`);
        const tapKey = async () => {
          await run(`${root}.querySelector(".keys button").scrollIntoView({ block: "center" })`);
          const at = await run(`(() => {
            const { left, top, width, height } = ${root}.querySelector(".keys button").getBoundingClientRect();
            return { x: left + width / 2, y: top + height / 2 };
          })()`);
          await call("Input.dispatchTouchEvent", { type: "touchStart", touchPoints: [at] });
          await call("Input.dispatchTouchEvent", { type: "touchEnd", touchPoints: [] });
        };
        await tapKey();
        await run(`${root}.querySelector("button[data-shape^='2.0']").click()`);
        await sleep(1000);
        assert(Number(await run(peak)) > 0.02, `${page} #${i}: the held note stopped`);
        await tapKey();
        await until(`the held note to stop on ${page} #${i}`, () => run(`${peak} < 0.005`));
        await run(`${root}.querySelector("input.hold").click()`);
        console.log(`${page} #${i}: a note holds and lets go`);
      }

      // A speaker of one's own: a small WAV file, made here and handed to the file input.
      if (await run(`!!${root}.querySelector("input.impulse")`)) {
        await run(`(() => {
          const samples = 64, wav = new DataView(new ArrayBuffer(44 + 2 * samples));
          const text = (at, word) => [...word].forEach((c, i) => wav.setUint8(at + i, c.charCodeAt(0)));
          text(0, "RIFF"); wav.setUint32(4, 36 + 2 * samples, true); text(8, "WAVE");
          text(12, "fmt "); wav.setUint32(16, 16, true); wav.setUint16(20, 1, true); wav.setUint16(22, 1, true);
          wav.setUint32(24, 48000, true); wav.setUint32(28, 96000, true);
          wav.setUint16(32, 2, true); wav.setUint16(34, 16, true);
          text(36, "data"); wav.setUint32(40, 2 * samples, true); wav.setInt16(44, 20000, true);
          const files = new DataTransfer();
          files.items.add(new File([wav.buffer], "click.wav", { type: "audio/wav" }));
          const input = ${root}.querySelector("input.impulse");
          input.files = files.files;
          input.dispatchEvent(new Event("change"));
        })()`);
        await until(`the speaker file on ${page} #${i}`, () => run(`!${root}.querySelector("input.impulse + button").disabled`));
        await run(`${root}.querySelector("input.impulse + button").click()`);
      }

      // Measuring a speaker: first the built-in stand-in, then the test tone itself handed back
      // as if it were a recording, which is a perfect speaker.
      if (await run(`!!${root}.querySelector("input.sweep-recording")`)) {
        const said = `${root}.querySelector("fieldset .result").value`;
        const measured = () => until(`a measurement on ${page}`, () => run(`(${said}).match(/stands (\\d+) dB/)?.[1]`));
        await run(`${root}.querySelector("button.pretend").click()`);
        assert(Number(await measured()) > 40, `${page} #${i}: the stand-in speaker measured badly`);
        await run(`(async () => {
          ${root}.querySelector("fieldset .result").value = "";
          const tone = await (await fetch(${root}.querySelector("a.sweep").href)).arrayBuffer();
          const files = new DataTransfer();
          files.items.add(new File([tone], "sweep.wav", { type: "audio/wav" }));
          const input = ${root}.querySelector("input.sweep-recording");
          input.files = files.files;
          input.dispatchEvent(new Event("change"));
        })()`);
        assert(Number(await measured()) > 40, `${page} #${i}: the tone itself measured badly`);
        console.log(`${page} #${i}: measures a speaker`);
      }

      // Every instrument in an orchestra's list must be heard.
      if (await run(`!!${root}.querySelector("select.instrument")`)) {
        const list = `${root}.querySelector("select.instrument")`;
        const plays = `${root}.querySelector("select.plays")`;
        const choose = (select, value) => run(`(() => { const s = ${select}; s.value = "${value}"; s.dispatchEvent(new Event("change")); })()`);
        for (const value of await run(`[...${list}.options].map((o) => o.value)`)) {
          await choose(list, value);
          await choose(plays, 2);
          await until(`instrument ${value} on ${page}`, () => run(`Number(${root}.dataset.peak) > 0.02`));
          await choose(plays, 0);
        }
        console.log(`${page} #${i}: every instrument sounds`);
      }

      // A guitar that plays by itself must be heard with no key held.
      const phrases = `${root}.querySelector("select.plays")`;
      if (await run(`!!${phrases}`)) {
        const chosen = await run(`(() => {
          const s = ${phrases};
          s.value = [...s.options].some((o) => o.value === "2") ? "2" : s.options[s.options.length - 1].value;
          s.dispatchEvent(new Event("change"));
          return s.value;
        })()`);
        await until(`the phrase on ${page} #${i}`, () => run(`Number(${root}.dataset.peak) > 0.05`));
        const button = `${phrases}.parentElement.querySelector("select.plays + button")`;
        await run(`${button}.click()`);
        await until(`quiet after stopping on ${page} #${i}`, () => run(`Number(${root}.dataset.peak) < 0.005`));
        await run(`${button}.click()`);
        await until(`the phrase again on ${page} #${i}`, () => run(`Number(${root}.dataset.peak) > 0.05`));
        assert.equal(await run(`${phrases}.value`), chosen, `${page} #${i} started another phrase`);
        await run(`${button}.click()`);
        console.log(`${page} #${i}: plays by itself, stops and starts again`);
      }
    }
  }
  // Every file of ours must carry a version, or a browser may pair it with an older one.
  const stale = requested.filter((url) => /\/demo\/[^?]+$/.test(url));
  assert.deepEqual([...new Set(stale)], [], "fetched without a version");
  assert.equal(errors.length, 0, JSON.stringify(errors));
} catch (error) {
  if (socket?.readyState === 1) await report();
  throw error;
} finally {
  socket?.close();
  process.kill(-chrome.pid);
  await exited;
  // Helpers outlive the main process for a moment, and write to the profile while they do.
  await until("Chrome's helpers to stop", () => {
    try {
      process.kill(-chrome.pid, 0);
      return false;
    } catch {
      return true;
    }
  });
  server.close();
  rmSync(profile, { recursive: true, force: true, maxRetries: 5, retryDelay: 200 });
}
