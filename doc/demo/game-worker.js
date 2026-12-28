// Renders the game's sounds away from the page, with its own copy of the module.
const loading = fetch(new URL(`signalforge.wasm${location.search}`, location.href))
  .then((r) => {
    if (!r.ok) throw new Error(`signalforge.wasm: ${r.status}`);
    return r.arrayBuffer();
  })
  .then((bytes) => WebAssembly.instantiate(bytes))
  .then(({ instance }) => instance.exports);

onmessage = async ({ data }) => {
  const wasm = await loading;
  if ("answer" in data) {
    postMessage({ values: data.controls.map((c) => wasm.game_answer(data.answer, c)) });
    return;
  }
  for (const [control, value] of data.settings) wasm.game_set(control, value);
  const score = wasm.game_play(data.play, data.rate);
  const length = wasm.game_length();
  // Copies, because the module's memory is its own.
  const sounds = [0, 1].map((whose) =>
    [0, 1].map((side) => new Float32Array(wasm.memory.buffer, wasm.game_sound(whose, side), length).slice()),
  );
  postMessage({ score, hint: wasm.game_hint(), sounds });
};
