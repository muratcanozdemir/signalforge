// The wasm build must make the same samples as the native one, and be much faster than real time.
import assert from "node:assert/strict";
import { execFileSync } from "node:child_process";
import { readFileSync } from "node:fs";

const root = new URL("..", import.meta.url);
const bytes = readFileSync(new URL("book/demo/signalforge.wasm", root));
// The numbers `init` takes, and a key that suits each playable instrument.
const playable = [
  { name: "piano", kind: 0, note: 60 },
  { name: "bass", kind: 2, note: 36 },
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

for (const { name, kind, note } of playable) {
  const args = ["run", "-q", "--locked", "-p", "dsp", "--example", "reference", "--", name];
  const native = execFileSync("cargo", args, { cwd: root, encoding: "utf8" }).trim().split("\n").map(Number);
  let wasm = await fresh(kind);
  wasm.note_on(note, 0.8);
  const samples = [];
  while (samples.length < native.length) samples.push(...block(wasm));
  const worst = Math.max(...native.map((x, i) => Math.abs(x - samples[i])));
  assert(Math.max(...samples.map(Math.abs)) > 0.05, `${name} is silent`);
  assert(worst < 1e-5, `${name}: wasm differs from native by ${worst}`);

  // Sixteen keys at once.
  wasm = await fresh(kind);
  for (let key = note; key < note + 16; key++) wasm.note_on(key, 1);
  const blocks = (2 * 48000) / 128;
  const began = performance.now();
  for (let i = 0; i < blocks; i++) block(wasm);
  const speed = 2000 / (performance.now() - began);
  assert(speed > 3, `${name}: only ${speed.toFixed(1)} times real time`);
  console.log(`${name}: wasm matches native (worst ${worst}), ${speed.toFixed(0)}x real time.`);
}
