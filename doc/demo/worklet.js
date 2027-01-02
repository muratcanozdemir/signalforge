// Runs on the audio thread. It only forwards messages to the wasm module and copies out blocks.
class Signalforge extends AudioWorkletProcessor {
  constructor(options) {
    super();
    const module = new WebAssembly.Module(options.processorOptions.wasm);
    this.wasm = new WebAssembly.Instance(module).exports;
    this.wasm.init(sampleRate, options.processorOptions.kind);
    // How often the page hears who is playing, for the instruments that have players to show.
    this.blocks = 0;
    this.port.onmessage = ({ data: [name, ...args] }) => {
      if (name !== "recording" && name !== "impulse") return this.wasm[name](...args);
      // The page sends at most as much as the module keeps.
      const [samples] = args;
      const start = this.wasm[name](samples.length);
      if (start) new Float32Array(this.wasm.memory.buffer, start, samples.length).set(samples);
    };
  }

  process(_inputs, [output]) {
    const start = this.wasm.render();
    const frames = output[0].length;
    // The views are rebuilt only if the module's memory has moved. Left comes first, then right.
    if (this.views?.[0].buffer !== this.wasm.memory.buffer || this.views[0].byteOffset !== start) {
      this.views = [0, 1].map((side) => new Float32Array(this.wasm.memory.buffer, start + side * frames * 4, frames));
    }
    output.forEach((channel, side) => channel.set(this.views[side % 2]));
    if (++this.blocks % 12 === 0) {
      const seats = this.wasm.stage_size();
      if (seats) this.port.postMessage(new Float32Array(this.wasm.memory.buffer, this.wasm.stage(), seats).slice());
    }
    return true;
  }
}

registerProcessor("signalforge", Signalforge);
