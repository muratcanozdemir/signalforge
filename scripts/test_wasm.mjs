// The wasm build must make the same samples as the native one, and be much faster than real time.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const bytes = readFileSync(new URL("book/demo/signalforge.wasm", root));
// The biggest valve amps run at only about three times real time on the shared machines that check
// this, and those vary, so their floor is lower: still twice as fast as they play.
const VALVES = 2;
// The numbers `init` takes, and a key that suits each playable instrument.
const playable = [
  { name: "piano", kind: 0, note: 60 },
  { name: "bass", kind: 2, note: 36 },
  { name: "pad", kind: 5, note: 60 },
  { name: "organ", kind: 6, note: 60 },
  { name: "drums", kind: 7, note: 3, steps: true },
  { name: "guitar", kind: 8, note: 52 },
  { name: "overdrive", kind: 9, note: 52 },
  { name: "tweed", kind: 11, note: 52 },
  { name: "bassman", kind: 12, note: 52, floor: VALVES },
  { name: "jtm45", kind: 13, note: 52, floor: VALVES },
  { name: "plexi", kind: 14, note: 52, floor: VALVES },
  { name: "chime", kind: 15, note: 52, floor: VALVES },
  { name: "b15", kind: 17, note: 40 },
  { name: "svt", kind: 18, note: 40, floor: VALVES },
  { name: "gk", kind: 19, note: 40 },
  { name: "blackface", kind: 20, note: 52, floor: VALVES },
  { name: "jcm800", kind: 21, note: 52, floor: VALVES },
  { name: "jc120", kind: 22, note: 52 },
  { name: "voice", kind: 23, note: 52 },
  { name: "tract", kind: 24, note: 52 },
  { name: "vocoder", kind: 25, note: 52 },
  { name: "pedals", kind: 26, note: 52, set: [[0, 1], [2, 2], [3, 1], [7, 1]] },
  { name: "echobox", kind: 28, note: 52, set: [[0, 1], [4, 0.05]] },
  { name: "rhodes", kind: 29, note: 60 },
  { name: "clavinet", kind: 30, note: 52 },
  { name: "clarinet", kind: 31, note: 69 },
  { name: "flute", kind: 32, note: 69 },
  { name: "violin", kind: 33, note: 69 },
  { name: "strings", kind: 34, note: 69, set: [[0, 12], [2, 8]] },
  { name: "cymbal", kind: 34, note: 69, set: [[0, 20]] },
  { name: "tutti", kind: 35, note: 69, set: [[0, 5], [8, 1]], floor: 2 },
  // The chain runs an amp, a pedal and the effects after them at once, so its floor is lower: still twice
  // as fast as it plays. These are the controls that `reference` sets.
  { name: "chain", kind: 16, note: 52, floor: 2, set: [[2, 1], [6, 5], [13, 1], [14, 2], [15, 0.5], [17, 0.5], [20, 0.5]] },
  // A sequencer: the note is one step of its pattern, not a key.
  { name: "acid", kind: 4, note: 36, steps: true },
];
const fresh = async (kind) => {
  const wasm = (await WebAssembly.instantiate(bytes)).instance.exports;
  wasm.init(48000, kind);
  return wasm;
};
const block = (wasm) => {
  const start = wasm.render();
  return new Float32Array(wasm.memory.buffer, start, 128);
};

for (const { name, kind, note, steps, set = [], floor = 3 } of playable) {
  const args = ["run", "-q", "--locked", "-p", "dsp", "--example", "reference", "--", name];
  const native = execFileSync("cargo", args, { cwd: root, encoding: "utf8" }).trim().split("\n").map(Number);
  const start = async () => {
    const wasm = await fresh(kind);
    for (const [control, value] of set) wasm.set_control(control, value);
    return wasm;
  };
  let wasm = await start();
  if (steps) wasm.set_control(16, note);
  else wasm.note_on(note, 0.8);
  const samples = [];
  while (samples.length < native.length) samples.push(...block(wasm));
  const worst = Math.max(...native.map((x, i) => Math.abs(x - samples[i])));
  assert(Math.max(...samples.map(Math.abs)) > 0.01, `${name} is silent`);
  assert(worst < 1e-5, `${name}: wasm differs from native by ${worst}`);

  // Sixteen keys at once. A shared machine can be held up for a moment, which only ever makes
  // a run slower, so the best of up to three counts. Each starts afresh: notes left to fade get
  // cheaper to make.
  const blocks = (2 * 48000) / 128;
  let speed = 0;
  for (let attempt = 0; attempt < 3 && speed <= floor; attempt++) {
    wasm = await start();
    for (let i = 0; i < 16; i++) {
      if (steps) wasm.set_control(16 + i, note + i);
      else wasm.note_on(note + i, 1);
    }
    // A second to warm up: the browser first runs a module with a quick, slow compiler and swaps
    // in the fast one while it plays. The floor is for what comes after.
    for (let i = 0; i < blocks / 2; i++) block(wasm);
    const began = performance.now();
    for (let i = 0; i < blocks; i++) block(wasm);
    speed = Math.max(speed, 2000 / (performance.now() - began));
  }
  assert(speed > floor, `${name}: only ${speed.toFixed(1)} times real time`);

  // Silence must be as cheap. Filters left to die away can end up in numbers that processors
  // handle many times more slowly. Let go, wait, and time what is left.
  if (steps) wasm.set_control(0, 0);
  else for (let i = 0; i < 16; i++) wasm.note_off(note + i);
  for (let i = 0; i < 4 * blocks; i++) block(wasm);
  let quiet = 0;
  for (let attempt = 0; attempt < 3 && quiet <= floor; attempt++) {
    const began = performance.now();
    for (let i = 0; i < blocks; i++) block(wasm);
    quiet = Math.max(quiet, 2000 / (performance.now() - began));
  }
  assert(quiet > floor, `${name}: only ${quiet.toFixed(1)} times real time once quiet`);
  console.log(
    `${name}: wasm matches native (worst ${worst}), ${speed.toFixed(0)}x real time, ${quiet.toFixed(0)}x once quiet.`,
  );
}
