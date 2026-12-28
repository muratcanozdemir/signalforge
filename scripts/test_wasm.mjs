// The wasm build must make the same samples as the native one, and be much faster than real time.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const bytes = readFileSync(new URL("book/demo/signalforge.wasm", root));
const fresh = async () => {
  const wasm = (await WebAssembly.instantiate(bytes)).instance.exports;
  wasm.init(48000);
  return wasm;
};
const block = (wasm) => {
  const start = wasm.render();
  return new Float32Array(wasm.memory.buffer, start, 128);
};

const native = execFileSync("cargo", ["run", "-q", "--locked", "-p", "dsp", "--example", "reference"], {
  cwd: root,
  encoding: "utf8",
})
  .trim()
  .split("\n")
  .map(Number);
let wasm = await fresh();
wasm.note_on(60, 0.8);
const samples = [];
while (samples.length < native.length) samples.push(...block(wasm));
const worst = Math.max(...native.map((x, i) => Math.abs(x - samples[i])));
assert(Math.max(...samples.map(Math.abs)) > 0.1, "the module is silent");
assert(worst < 1e-6, `wasm differs from native by ${worst}`);

// Sixteen voices, the most there are.
wasm = await fresh();
for (let note = 48; note < 64; note++) wasm.note_on(note, 1);
const blocks = (2 * 48000) / 128;
const began = performance.now();
for (let i = 0; i < blocks; i++) block(wasm);
const speed = 2000 / (performance.now() - began);
assert(speed > 3, `only ${speed.toFixed(1)} times real time`);
console.log(`wasm matches native (worst ${worst}); 16 voices run at ${speed.toFixed(0)}x real time.`);
